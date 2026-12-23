//! The names of the buttons that are only an icon. Any element with `data-tip="text"` has one; there is one box for all
//! of them, so no panel cuts it.

use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

use crate::dom;

fn owner(event: &web_sys::Event) -> Option<Element> {
    event
        .target()?
        .dyn_into::<Element>()
        .ok()?
        .closest("[data-tip]")
        .ok()?
}

/// Where the names appear. There is one, in `lib.rs`.
#[component]
pub fn TooltipLayer() -> impl IntoView {
    let node = NodeRef::<html::Div>::new();
    let text = RwSignal::new(String::new());
    let turn = StoredValue::new(0u32);

    let hide = move || {
        turn.update_value(|n| *n += 1);
        if let Some(tip) = node.get_untracked() {
            let _ = tip.hide_popover();
        }
    };
    let show = move |element: Element, wait: u64| {
        turn.update_value(|n| *n += 1);
        let mine = turn.get_value();
        dom::after(wait, move || {
            let label = element.get_attribute("data-tip").filter(|l| !l.is_empty());
            // With another language the window is drawn again, and this box is gone.
            let tip = node.try_get_untracked().flatten();
            let (Some(tip), Some(label)) = (tip, label) else {
                return;
            };
            if turn.try_get_value() != Some(mine) || !element.is_connected() {
                return;
            }
            text.set(label);
            place(&element, &tip);
            let _ = tip.show_popover();
        });
    };

    let over = window_event_listener(leptos::ev::pointerover, move |event| match owner(&event) {
        Some(element) if event.pointer_type() == "mouse" => show(element, 600),
        _ => hide(),
    });
    let focus = window_event_listener(leptos::ev::focusin, move |event| match owner(&event) {
        // Only when the focus came with the keyboard.
        Some(element) if element.matches(":focus-visible").unwrap_or(false) => show(element, 200),
        _ => hide(),
    });
    let press = window_event_listener(leptos::ev::pointerdown, move |_| hide());
    let key = window_event_listener(leptos::ev::keydown, move |event| {
        if event.key() == "Escape" {
            hide();
        }
    });
    on_cleanup(move || {
        over.remove();
        focus.remove();
        press.remove();
        key.remove();
    });

    // It repeats a name that the button already has: a screen reader does not need it twice.
    view! {
        <div class="tooltip" node_ref=node popover="manual" aria-hidden="true">
            {move || text.get()}
        </div>
    }
}

fn place(element: &Element, tip: &HtmlElement) {
    let size = |v: Result<wasm_bindgen::JsValue, wasm_bindgen::JsValue>| {
        v.ok().and_then(|v| v.as_f64()).unwrap_or_default()
    };
    let (width, height) = (size(window().inner_width()), size(window().inner_height()));
    let rect = element.get_bounding_client_rect();
    let below = rect.bottom() + 40.0 < height;
    let set = |name: &str, value: String| dom::set_property(tip, name, &value);
    set(
        "top",
        if below {
            format!("{:.0}px", rect.bottom() + 6.0)
        } else {
            "auto".into()
        },
    );
    set(
        "bottom",
        if below {
            "auto".into()
        } else {
            format!("{:.0}px", height - rect.top() + 6.0)
        },
    );
    let middle = rect.left() + rect.width() / 2.0;
    // Near an edge it hangs from its side, so that it stays inside the window.
    if middle < 120.0 {
        set("left", format!("{:.0}px", rect.left().max(6.0)));
        set("right", "auto".into());
        set("translate", "0".into());
    } else if width - middle < 120.0 {
        set("left", "auto".into());
        set("right", format!("{:.0}px", (width - rect.right()).max(6.0)));
        set("translate", "0".into());
    } else {
        set("left", format!("{middle:.0}px"));
        set("right", "auto".into());
        set("translate", "-50%".into());
    }
}
