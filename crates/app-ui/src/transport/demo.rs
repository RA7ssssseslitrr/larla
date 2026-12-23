//! A small library in memory, to see and photograph every screen without the program (`--features demo`).
//!
//! It answers every order with something plausible; it keeps nothing. The address of the page changes how it starts:
//!
//! - `?settings={"look":{"theme":"sea"}}`: those settings on top of the usual ones;
//! - `?start=empty`: nothing written yet and the welcome still to do;
//! - `?slow=800`: every answer takes that long;
//! - `?fail=save_item:offline:1`: that order fails with that code, that many times (without number, always), and
//!   `propose:already_exists:proposal` also says the field; several go separated by commas;
//! - `?panic=save_item`: that order stops the interface for good, as a mistake in its code would;
//! - `?meanwhile=changed`, `deleted` or `language`: somebody touches an item just before it is saved here for the first
//!   time (`texts.rs`, with what else an item can have to show);
//! - `?cancel=1`: the person closes every dialog of the system without choosing anything.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use app_shared::{ApiError, ApiResult, Changed, ErrorCode, dispatch};
use serde_json::Value;

mod api;
mod events;
mod in_out;
mod samples;
mod texts;
mod together;

type Hear = Rc<dyn Fn(Changed)>;

thread_local! {
    static DEMO: OnceCell<api::Demo> = const { OnceCell::new() };
    static HEAR: RefCell<Option<Hear>> = const { RefCell::new(None) };
    static FAILED: RefCell<HashMap<String, u32>> = RefCell::default();
}

#[expect(clippy::panic, reason = "asked for in the address of the demo")]
pub async fn send(name: &str, data: Value) -> ApiResult<Value> {
    let slow = crate::dom::page_parameter("slow")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    if slow > 0 {
        crate::dom::sleep(slow).await;
    }
    if crate::dom::page_parameter("panic").as_deref() == Some(name) {
        panic!("asked for in the address of the demo");
    }
    if let Some(error) = failure(name) {
        return Err(error);
    }
    DEMO.with(|demo| dispatch(demo.get_or_init(api::Demo::new), name, data))
}

/// What `?fail=` asks for this order.
fn failure(name: &str) -> Option<ApiError> {
    let all = crate::dom::page_parameter("fail")?;
    let asked = all.split(',').find_map(|one| {
        let mut parts = one.split(':');
        (parts.next() == Some(name)).then_some(parts)
    });
    let mut parts = asked?;
    let code = parts.next().unwrap_or("disk_failed");
    let (times, field): (Vec<&str>, Vec<&str>) = parts.partition(|p| p.parse::<u32>().is_ok());
    if let Some(times) = times.first().and_then(|n| n.parse::<u32>().ok()) {
        let failed = FAILED.with_borrow_mut(|all| {
            let failed = all.entry(name.to_owned()).or_default();
            *failed += 1;
            *failed
        });
        if failed > times {
            return None;
        }
    }
    let code: ErrorCode = serde_json::from_value(code.into()).ok()?;
    let error = ApiError::new(code).detail("asked for in the address of the demo");
    let place = match name {
        "share_library" | "sync_library" => "https://github.com/ana-ruiz/recetas-de-casa",
        _ => "https://github.com/ana-ruiz/community/tree/proposal/1f2e3d4c5b6a",
    };
    Some(match field.first() {
        // It says where: the person deletes it there.
        Some(&"left_behind") => error.field("left_behind").detail(place),
        Some(field) => error.field(*field),
        None => error,
    })
}

pub fn listen(hear: impl Fn(Changed) + 'static) {
    HEAR.set(Some(Rc::new(hear)));
}

fn announce(what: Changed) {
    if let Some(hear) = HEAR.with_borrow(Clone::clone) {
        hear(what);
    }
}

fn missing() -> ApiError {
    ErrorCode::NotFound.into()
}
