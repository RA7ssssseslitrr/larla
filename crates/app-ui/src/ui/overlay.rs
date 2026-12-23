use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::HtmlElement;

use super::button::{Button, IconButton, Tone};
use super::few_lines::few_lines;
use super::keyboard::Spot;
use crate::dom::{self, uid};
use crate::i18n::t;
use crate::icons::Icon;

/// How a dialog is placed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    /// In the middle: a question or a short form.
    #[default]
    Center,
    /// In the middle, with room for a list or a comparison.
    Wide,
    /// At the right side, over the window, with what it is about still in sight.
    Side,
}

/// Something that has to be answered or closed before going on. It is open while it is in the page:
/// `<Show when=move || open.get()><Dialog …/></Show>`.
///
/// It is the `<dialog>` of the browser: the keyboard stays inside, Esc closes it and the focus goes back to where it was.
#[component]
pub fn Dialog(
    #[prop(into)] title: String,
    #[prop(into)] on_close: Callback<()>,
    #[prop(optional)] place: Place,
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<html::Dialog>::new();
    let heading = uid("dialog");
    let labelled_by = heading.clone();
    let opened_from = document()
        .active_element()
        .and_then(|e| e.dyn_into::<HtmlElement>().ok())
        .and_then(Spot::of);
    let before = StoredValue::new_local(opened_from);

    Effect::new(move |_| {
        let Some(dialog) = node.get().filter(|d| !d.open()) else {
            return;
        };
        if dialog.show_modal().is_err() {
            let _ = dialog.set_attribute("open", "");
        }
        // The browser would go to the button that closes it, which is the first one. `data-first` chooses another place.
        let _ = dom::focus_first(&dialog, "[data-first]")
            || dom::focus_first(
                &dialog,
                ".dialog-body :is(input, select, textarea, button, a[href])",
            )
            || dom::focus_first(&dialog, ".dialog-actions button");
    });
    on_cleanup(move || {
        if let Some(Some(before)) = before.try_update_value(Option::take) {
            dom::next_frame(move || {
                before.go_on();
            });
        }
    });

    let place = match place {
        Place::Center => "dialog",
        Place::Wide => "dialog dialog-wide",
        Place::Side => "dialog dialog-side",
    };
    view! {
        <dialog
            class=place
            node_ref=node
            aria-labelledby=labelled_by
            on:cancel=move |event: web_sys::Event| {
                event.prevent_default();
                on_close.run(());
            }
            on:mousedown=move |event| {
                // Only the empty space around it: its content is inside `.dialog-box`.
                if event.target() == event.current_target() {
                    on_close.run(());
                }
            }
        >
            <div class="dialog-box">
                <header class="dialog-head">
                    <h2 id=heading use:few_lines>{title}</h2>
                    <IconButton icon=Icon::Close label=t("common.close") on_press=on_close />
                </header>
                {children()}
            </div>
        </dialog>
    }
}

/// What moves inside a dialog when it does not fit.
#[component]
pub fn DialogBody(children: Children) -> impl IntoView {
    view! { <div class="dialog-body">{children()}</div> }
}

/// The buttons, always in sight at the bottom. The main one goes last.
#[component]
pub fn DialogActions(children: Children) -> impl IntoView {
    view! { <footer class="dialog-actions">{children()}</footer> }
}

/// A question before something that cannot be undone. `confirm` says what will be done: «Delete», never «Yes».
#[component]
pub fn Confirm(
    #[prop(into)] title: String,
    #[prop(into)] text: String,
    #[prop(into)] confirm: String,
    #[prop(default = Tone::Primary)] tone: Tone,
    #[prop(optional, into)] busy: Signal<bool>,
    #[prop(into)] on_confirm: Callback<()>,
    #[prop(into)] on_close: Callback<()>,
    /// What else has to be known before saying yes.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    view! {
        <Dialog title on_close>
            <DialogBody>
                <p>{text}</p>
                {children.map(|children| children())}
            </DialogBody>
            <DialogActions>
                <Button on_press=on_close>{t("common.cancel")}</Button>
                <Button tone busy on_press=on_confirm>
                    {confirm}
                </Button>
            </DialogActions>
        </Dialog>
    }
}

/// Where a popover opens from its button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Start,
    End,
}

/// The button that opens a [`Popover`] and the popover itself, which closes with Esc or pressing outside.
///
/// It uses the `popover` of the browser, so it is never cut by the panel it is in, not even inside a dialog.
#[component]
pub fn Popover(
    /// Name of the button. It is seen unless there is only an icon.
    #[prop(into)]
    label: Signal<String>,
    #[prop(optional, into)] icon: Option<Icon>,
    /// Only the icon is seen.
    #[prop(optional)]
    icon_only: bool,
    /// A small arrow says that it opens something.
    #[prop(optional)]
    arrow: bool,
    #[prop(optional)] align: Align,
    #[prop(optional, into)] class: String,
    /// `menu` or `dialog`: what a screen reader announces that will open.
    #[prop(default = "dialog")]
    role: &'static str,
    /// Give one to close it from inside.
    #[prop(optional)]
    open: RwSignal<bool>,
    /// What gets the keyboard when it opens.
    #[prop(default = "input, select, textarea, button, a[href]")]
    focus: &'static str,
    /// Runs when the button is pressed: `true` says that it did it all and there is nothing to ask, so nothing opens.
    #[prop(optional, into)]
    instead: Option<Callback<(), bool>>,
    #[prop(into)] content: ViewFn,
) -> impl IntoView {
    let id = uid("popover");
    let button = NodeRef::<html::Button>::new();
    let panel = NodeRef::<html::Div>::new();
    // What is inside stays until the browser has finished closing: if the element that has the keyboard went away
    // before, the browser would not give the focus back to the button.
    let filled = RwSignal::new(false);

    let show = move || {
        if let (Some(button), Some(panel)) = (button.get_untracked(), panel.get_untracked()) {
            // What is wide needs to know it before being seen, and only then has a size.
            put_beside(
                &button,
                &panel,
                align,
                if role == "menu" { 260.0 } else { 420.0 },
            );
        }
        filled.set(true);
        open.set(true);
        dom::next_frame(move || {
            if let Some(panel) = panel.try_get_untracked().flatten() {
                dom::focus_first(&panel, focus);
            }
        });
    };

    // Closing from inside: the browser is told, and it gives the focus back to the button.
    Effect::new(move |_| {
        if open.get() {
            return;
        }
        if !has_popovers() {
            filled.set(false);
        } else if let Some(panel) = panel.get_untracked()
            && panel.matches(":popover-open").unwrap_or(false)
        {
            let _ = panel.hide_popover();
        }
    });

    view! {
        <button
            type="button"
            class=if icon_only { format!("icon-btn {class}") } else { format!("btn {class}") }
            node_ref=button
            popovertarget=id.clone()
            aria-haspopup=role
            aria-expanded=move || open.get().to_string()
            aria-label=move || icon_only.then(|| label.get())
            data-tip=move || icon_only.then(|| label.get())
            on:click=move |event| {
                if !open.get_untracked() && instead.is_some_and(|i| i.run(())) {
                    event.prevent_default();
                } else if !has_popovers() {
                    if open.get_untracked() { open.set(false) } else { show() }
                }
            }
        >
            {icon.map(|icon| view! { <crate::icons::Glyph icon /> })}
            {(!icon_only).then(|| view! { <span class="btn-text">{move || label.get()}</span> })}
            {arrow.then(|| view! { <crate::icons::Glyph icon=Icon::ChevronDown /> })}
        </button>
        <div
            class="popover"
            id=id
            node_ref=panel
            popover="auto"
            role=role
            aria-label=move || label.get()
            data-open=move || open.get().to_string()
            on:beforetoggle=move |event| {
                if becomes_open(&event) {
                    show();
                }
            }
            on:toggle=move |event| {
                if !becomes_open(&event) {
                    open.set(false);
                    filled.set(false);
                }
            }
            on:keydown=move |event| {
                if event.key() == "Escape" && !has_popovers() {
                    open.set(false);
                }
            }
        >
            {move || filled.get().then(|| content.run())}
        </div>
    }
}

fn becomes_open(event: &web_sys::Event) -> bool {
    js_sys::Reflect::get(event, &"newState".into())
        .ok()
        .and_then(|s| s.as_string())
        .as_deref()
        == Some("open")
}

/// Webviews of a few years ago do not have them: there, the panel is shown and hidden with `data-open`.
fn has_popovers() -> bool {
    js_sys::Reflect::has(
        &HtmlElement::from(JsValue::from(document().body())),
        &"showPopover".into(),
    )
    .unwrap_or(false)
}

/// Under the button, or over it if there is more room; aligned with one of its sides and always inside the window.
fn put_beside(button: &HtmlElement, panel: &HtmlElement, align: Align, room: f64) {
    let size =
        |value: Result<JsValue, JsValue>| value.ok().and_then(|v| v.as_f64()).unwrap_or_default();
    let (width, height) = (size(window().inner_width()), size(window().inner_height()));
    let place = button.get_bounding_client_rect();
    let (below, above) = (height - place.bottom(), place.top());
    let up = below < 280.0 && above > below;
    let set = |name: &str, value: String| dom::set_property(panel, name, &value);
    let pixels = |n: f64| format!("{:.0}px", n.max(8.0));
    let auto = || "auto".to_owned();

    set(
        "top",
        if up {
            auto()
        } else {
            pixels(place.bottom() + 6.0)
        },
    );
    set(
        "bottom",
        if up {
            pixels(height - place.top() + 6.0)
        } else {
            auto()
        },
    );
    // Close to an edge, it opens towards the middle whatever was asked.
    let end = if align == Align::End {
        place.right() > room
    } else {
        width - place.left() < room
    };
    set("left", if end { auto() } else { pixels(place.left()) });
    set(
        "right",
        if end {
            pixels(width - place.right())
        } else {
            auto()
        },
    );
    set("max-height", pixels(if up { above } else { below } - 20.0));
    set("max-width", pixels(width - 16.0));
}
