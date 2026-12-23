//! The few things of the browser that several parts need.

use std::cell::Cell;
use std::time::Duration;

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, HtmlElement};

use crate::keys::Held;

/// An identifier that no other element has: to tie a label to its field.
pub fn uid(what: &str) -> String {
    thread_local! {
        static NEXT: Cell<u32> = const { Cell::new(0) };
    }
    NEXT.set(NEXT.get() + 1);
    format!("{what}-{}", NEXT.get())
}

pub fn held(event: &KeyboardEvent) -> Held {
    Held {
        ctrl: event.ctrl_key(),
        meta: event.meta_key(),
        alt: event.alt_key(),
        shift: event.shift_key(),
    }
}

/// While somebody writes Japanese, Enter chooses the word: it must not also press the button.
pub fn composing(event: &KeyboardEvent) -> bool {
    event.is_composing() || event.key_code() == 229
}

/// Runs something after the page is painted: to focus what has just appeared.
pub fn next_frame(run: impl FnOnce() + 'static) {
    request_animation_frame(run);
}

pub fn after(milliseconds: u64, run: impl FnOnce() + 'static) {
    set_timeout(run, Duration::from_millis(milliseconds));
}

/// Waits inside an `async` block.
pub async fn sleep(milliseconds: i32) {
    let wait = js_sys::Promise::new(&mut |done, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&done, milliseconds);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(wait).await;
}

/// The value of a parameter of the address of the page (`?window=quick`).
pub fn page_parameter(name: &str) -> Option<String> {
    let search = window().location().search().ok()?;
    let found = search.trim_start_matches('?').split('&').find_map(|p| {
        let (n, v) = p.split_once('=')?;
        (n == name).then(|| v.to_owned())
    })?;
    js_sys::decode_uri_component(&found).ok().map(String::from)
}

/// Follows a condition of the system (`(prefers-color-scheme: dark)`) while the program is open.
pub fn media(query: &str) -> Signal<bool> {
    let list = window().match_media(query).ok().flatten();
    let now = RwSignal::new(list.as_ref().is_some_and(web_sys::MediaQueryList::matches));
    if let Some(list) = list {
        let source = list.clone();
        let changed = wasm_bindgen::closure::Closure::<dyn Fn()>::new(move || {
            let _ = now.try_set(source.matches());
        });
        let _ = list.add_event_listener_with_callback("change", changed.as_ref().unchecked_ref());
        changed.forget();
    }
    now.into()
}

pub fn root() -> Option<HtmlElement> {
    document()
        .document_element()
        .and_then(|e| e.dyn_into().ok())
}

/// Custom properties go through the object model, not through a `style` attribute: the content policy allows only this.
pub fn set_property(element: &HtmlElement, name: &str, value: &str) {
    let _ = element.style().set_property(name, value);
}

/// Every element inside `root` that a selector finds, in order.
pub fn all(root: &Element, selector: &str) -> Vec<HtmlElement> {
    let Ok(found) = root.query_selector_all(selector) else {
        return Vec::new();
    };
    (0..found.length())
        .filter_map(|i| found.item(i)?.dyn_into().ok())
        .collect()
}

pub fn focus_first(root: &Element, selector: &str) -> bool {
    all(root, selector)
        .first()
        .is_some_and(|e| e.focus().is_ok())
}

/// The keyboard goes on in one of the lines that a selector finds, once they have changed: what was pressed may be gone.
pub fn go_on_at(selector: &'static str, at: usize) {
    next_frame(move || {
        let lines = root().map(|root| all(&root, selector)).unwrap_or_default();
        go_on(lines.get(at));
    });
}

/// The same with the lines of a list.
pub fn go_on_in(list: NodeRef<leptos::html::Ul>, at: usize) {
    next_frame(move || {
        let list = list.try_get_untracked().flatten();
        go_on(list.map(|l| all(&l, "li")).unwrap_or_default().get(at));
    });
}

/// In the first thing of the line that can be pressed, or in the line itself.
pub fn go_on(line: Option<&HtmlElement>) {
    let Some(line) = line else { return };
    if !focus_first(line, "button, a[href], input, select") {
        let _ = line.set_attribute("tabindex", "-1");
        let _ = line.focus();
    }
}

/// Writes where the cursor is, as if it had been typed: the field hears about it and Ctrl+Z takes it back. `false`: this
/// webview cannot.
pub fn insert_text(text: &str) -> bool {
    let page = document();
    js_sys::Reflect::get(&page, &"execCommand".into())
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
        .and_then(|f| {
            f.call3(&page, &"insertText".into(), &false.into(), &text.into())
                .ok()
        })
        .is_some_and(|done| done.is_truthy())
}

/// The element that has the keyboard, if it is one where people write.
pub fn writing() -> bool {
    let Some(active) = document().active_element() else {
        return false;
    };
    matches!(active.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT")
        || active
            .dyn_ref::<HtmlElement>()
            .is_some_and(HtmlElement::is_content_editable)
}

pub fn scroll_to_see(element: &Element) {
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_block(web_sys::ScrollLogicalPosition::Nearest);
    element.scroll_into_view_with_scroll_into_view_options(&options);
}

/// Something small that this window remembers between one day and another and is not a setting: when it last asked.
/// Without a place to keep it (or with it full) nothing is remembered, and that is not a failure.
pub fn remembered(name: &str) -> Option<String> {
    window().local_storage().ok()??.get_item(name).ok()?
}

pub fn remember(name: &str, value: &str) {
    if let Ok(Some(storage)) = window().local_storage() {
        let _ = storage.set_item(name, value);
    }
}

pub fn forget(name: &str) {
    if let Ok(Some(storage)) = window().local_storage() {
        let _ = storage.remove_item(name);
    }
}

/// The names of everything that this window remembers, whoever wrote it.
pub fn all_remembered() -> Vec<String> {
    let Ok(Some(storage)) = window().local_storage() else {
        return Vec::new();
    };
    (0..storage.length().unwrap_or(0))
        .filter_map(|n| storage.key(n).ok().flatten())
        .collect()
}

/// Whether the menu of the webview is of use over an element: where somebody writes, to paste or to correct a word, and
/// over what they have selected, to copy it.
pub fn menu_is_useful(element: &Element) -> bool {
    const WRITTEN: &str = "textarea, [contenteditable], input:not([type=checkbox], [type=radio], [type=range], [type=color], [type=button])";
    let selected = || {
        let selection = window().get_selection().ok().flatten()?;
        let inside = selection.contains_node_with_allow_partial_containment(element, true);
        Some(!selection.is_collapsed() && inside.unwrap_or(false))
    };
    element.closest(WRITTEN).is_ok_and(|found| found.is_some()) || selected().unwrap_or(false)
}

pub fn log_error(message: &str) {
    web_sys::console::error_1(&JsValue::from_str(message));
}
