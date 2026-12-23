//! How an order reaches the program and how its answer comes back. Nothing else in the interface touches the outside.

use app_shared::{ApiError, ApiResult, Changed, ErrorCode, Order};
use serde_json::Value;
use wasm_bindgen::JsValue;

#[cfg(feature = "dev-bridge")]
mod bridge;
#[cfg(feature = "demo")]
pub mod demo;
mod tauri;

/// Writes in the page that this interface has the demo or the bridge inside. The same words are in the compiled file,
/// where `crates/app-desktop/build.rs` looks for them: a program for handing out is not built with it.
#[cfg(any(feature = "demo", feature = "dev-bridge"))]
pub fn say_it_is_for_trying() {
    const MARK: &str = include_str!("transport/mark.txt");
    if let Some(root) = crate::dom::root() {
        let _ = root.set_attribute("data-build", MARK.trim());
    }
}

/// Gives an order to the program and waits for its answer.
pub async fn call<O: Order>(order: O) -> ApiResult<O::Answer> {
    let broken = |e: serde_json::Error| {
        ApiError::new(ErrorCode::Internal).detail(format!("{}: {e}", O::NAME))
    };
    let data = serde_json::to_value(&order).map_err(broken)?;
    let answer = send(O::NAME, data).await?;
    serde_json::from_value(answer).map_err(broken)
}

async fn send(name: &'static str, data: Value) -> ApiResult<Value> {
    #[cfg(feature = "dev-bridge")]
    if let Some(address) = bridge::address() {
        return bridge::send(&address, name, data).await;
    }
    #[cfg(feature = "demo")]
    if !tauri::present() {
        return demo::send(name, data).await;
    }
    tauri::send(name, data).await
}

/// Hears what the program tells without being asked.
pub fn listen(hear: impl Fn(Changed) + 'static) {
    #[cfg(feature = "dev-bridge")]
    if bridge::address().is_some() {
        return bridge::listen(hear);
    }
    #[cfg(feature = "demo")]
    if !tauri::present() {
        return demo::listen(hear);
    }
    tauri::listen(hear);
}

/// JSON is the only shape in which data crosses: the same that the tests of the program use.
fn to_js(value: &Value) -> Result<JsValue, ApiError> {
    js_sys::JSON::parse(&value.to_string())
        .map_err(|_| ApiError::new(ErrorCode::Internal).detail("data that is not JSON"))
}

fn from_js(value: &JsValue) -> ApiResult<Value> {
    if value.is_undefined() {
        return Ok(Value::Null);
    }
    let text = js_sys::JSON::stringify(value)
        .ok()
        .and_then(|t| t.as_string())
        .unwrap_or_else(|| "null".into());
    serde_json::from_str(&text)
        .map_err(|e| ApiError::new(ErrorCode::Internal).detail(e.to_string()))
}

/// A failure that arrives as data, or as a text when the shell itself refused the order.
fn failure(value: &JsValue) -> ApiError {
    from_js(value)
        .ok()
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_else(|| {
            let detail = value.as_string().unwrap_or_else(|| format!("{value:?}"));
            ApiError::new(ErrorCode::Internal).detail(detail.chars().take(300).collect::<String>())
        })
}
