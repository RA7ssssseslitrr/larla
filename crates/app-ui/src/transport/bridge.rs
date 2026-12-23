//! Orders over HTTP, to see the interface in a browser against the real program while developing.
//!
//! `POST <address>/order` with `{ "name": …, "data": … }`. The answer is JSON: with status 200, what the order returns;
//! with any other, an `ApiError`.

use std::cell::RefCell;
use std::rc::Rc;

use app_shared::{ApiError, ApiResult, Changed, ErrorCode};
use serde_json::{Value, json};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestInit, Response};

use super::from_js;

type Hear = Rc<dyn Fn(Changed)>;

thread_local! {
    static HEAR: RefCell<Option<Hear>> = const { RefCell::new(None) };
}

/// Only this computer: the parameter is part of an address that somebody could send.
pub fn address() -> Option<String> {
    let address = crate::dom::page_parameter("bridge")?;
    let port = address.strip_prefix("http://127.0.0.1:")?;
    port.parse::<u16>()
        .ok()
        .map(|port| format!("http://127.0.0.1:{port}"))
}

pub async fn send(address: &str, name: &str, data: Value) -> ApiResult<Value> {
    let lost = |e: JsValue| ApiError::new(ErrorCode::Internal).detail(format!("bridge: {e:?}"));
    let library = data
        .get("library")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let options = RequestInit::new();
    options.set_method("POST");
    options.set_body(&json!({ "name": name, "data": data }).to_string().into());
    let request =
        Request::new_with_str_and_init(&format!("{address}/order"), &options).map_err(lost)?;
    request
        .headers()
        .set("content-type", "application/json")
        .map_err(lost)?;
    let answer = JsFuture::from(leptos::prelude::window().fetch_with_request(&request))
        .await
        .map_err(lost)?;
    let answer: Response = answer.dyn_into().map_err(lost)?;
    let value = from_js(
        &JsFuture::from(answer.json().map_err(lost)?)
            .await
            .map_err(lost)?,
    )?;
    // Also when it failed: a library can be waiting for an answer now, or a session have ended.
    announce(name, library);
    if !answer.ok() {
        return Err(serde_json::from_value(value).unwrap_or_else(|_| ErrorCode::Internal.into()));
    }
    Ok(value)
}

pub fn listen(hear: impl Fn(Changed) + 'static) {
    HEAR.set(Some(Rc::new(hear)));
}

/// The bridge has no way to speak first: after an order that changes something, everything it may have changed is
/// brought again.
fn announce(name: &str, library: String) {
    let reads = [
        "get_",
        "list_",
        "check_",
        "app_",
        "recent_",
        "my_",
        "copy_text",
        "preview",
        "compare",
        "open_",
        "sign_in_",
        "library_problems",
        "read_",
        "show_",
    ];
    if reads.iter().any(|r| name.starts_with(r))
        && name != "sign_in_poll"
        && name != "sign_in_with_token"
    {
        return;
    }
    let Some(hear) = HEAR.with_borrow(Clone::clone) else {
        return;
    };
    match name {
        "save_settings" => hear(Changed::Settings),
        _ => {
            hear(Changed::Libraries);
            hear(Changed::Library { id: library });
            hear(Changed::Account);
        }
    }
}
