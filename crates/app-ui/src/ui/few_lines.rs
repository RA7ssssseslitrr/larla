//! What others wrote, as long as they wanted, in a few lines with their own scroll: what has to be known before using it
//! stays in sight. How many lines, in `styles/ui.css`.

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::Element;

/// `more` until its end is seen, `end` there. Without it, everything fits.
const LONG: &str = "data-long";

/// `<p use:few_lines>`. The keyboard gets into it only when it does not fit, to move it with the arrows.
pub fn few_lines(element: Element) {
    let _ = element.class_list().add_1("few-lines");
    let usual = element.get_attribute("tabindex");
    let node = element.clone();
    let look = Closure::<dyn Fn()>::new(move || {
        // The heights come rounded.
        let below = node.scroll_height() - node.client_height();
        let long = (below > 2).then(|| {
            if node.scroll_top() < below - 2 {
                "more"
            } else {
                "end"
            }
        });
        set(&node, LONG, long);
        set(&node, "tabindex", long.map(|_| "0").or(usual.as_deref()));
    });
    let run = look.as_ref().unchecked_ref();
    let _ = element.add_event_listener_with_callback("scroll", run);
    if let Ok(observer) = web_sys::ResizeObserver::new(run) {
        observer.observe(&element);
        let kept = StoredValue::new_local((observer, look, element));
        on_cleanup(move || {
            kept.try_update_value(|(observer, look, element)| {
                observer.disconnect();
                // The last step of a scroll can come when the page is gone.
                let run = look.as_ref().unchecked_ref();
                let _ = element.remove_event_listener_with_callback("scroll", run);
            });
        });
    }
}

/// Only if it changes: it is asked with every step of the scroll.
fn set(element: &Element, name: &str, value: Option<&str>) {
    if element.get_attribute(name).as_deref() == value {
        return;
    }
    let _ = match value {
        Some(value) => element.set_attribute(name, value),
        None => element.remove_attribute(name),
    };
}
