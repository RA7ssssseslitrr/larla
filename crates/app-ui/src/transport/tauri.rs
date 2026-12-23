//! The real program: the command `order` and the event `changed` of Tauri.

use app_shared::{ApiError, ApiResult, Changed, ErrorCode};
use serde_json::{Value, json};
use wasm_bindgen::prelude::*;

use super::{failure, from_js, to_js};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI_INTERNALS__"], catch)]
    async fn invoke(command: &str, arguments: JsValue) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI_INTERNALS__"], js_name = transformCallback)]
    fn transform_callback(callback: &js_sys::Function, once: bool) -> f64;
}

pub fn present() -> bool {
    js_sys::Reflect::get(&js_sys::global(), &"__TAURI_INTERNALS__".into())
        .is_ok_and(|v| v.is_object())
}

pub async fn send(name: &str, data: Value) -> ApiResult<Value> {
    if !present() {
        return Err(
            ApiError::new(ErrorCode::Internal).detail("this page only works inside the program")
        );
    }
    let arguments = to_js(&json!({ "name": name, "data": data }))?;
    match invoke("order", arguments).await {
        Ok(answer) => from_js(&answer),
        Err(error) => Err(failure(&error)),
    }
}

pub fn listen(hear: impl Fn(Changed) + 'static) {
    if !present() {
        return;
    }
    let heard = Closure::<dyn Fn(JsValue)>::new(move |event: JsValue| {
        let payload = js_sys::Reflect::get(&event, &"payload".into()).unwrap_or(JsValue::NULL);
        if let Some(what) = from_js(&payload)
            .ok()
            .and_then(|v| serde_json::from_value(v).ok())
        {
            hear(what);
        }
    });
    let handler = transform_callback(heard.as_ref().unchecked_ref(), false);
    // It hears until the window closes.
    heard.forget();
    wasm_bindgen_futures::spawn_local(async move {
        let order =
            json!({ "event": "changed", "target": { "kind": "Any" }, "handler": handler as u64 });
        let Ok(order) = to_js(&order) else { return };
        if let Err(error) = invoke("plugin:event|listen", order).await {
            crate::dom::log_error(&format!("cannot hear the changes: {:?}", failure(&error)));
        }
    });
}
