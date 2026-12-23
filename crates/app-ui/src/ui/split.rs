use leptos::html;
use leptos::prelude::*;

/// The line between two panels: it is dragged, or moved with the arrows when it has the focus. A double click puts it
/// back where it was at first.
#[component]
pub fn Divider(
    /// What it changes the width of.
    #[prop(into)]
    label: String,
    #[prop(into)] value: Signal<u16>,
    min: u16,
    max: u16,
    first: u16,
    #[prop(into)] on_change: Callback<(u16,)>,
) -> impl IntoView {
    let node = NodeRef::<html::Div>::new();
    // Where the pointer was and how wide the panel was when the drag began.
    let drag = RwSignal::new(None::<(i32, u16)>);
    let set = move |to: i32| on_change.run((to.clamp(i32::from(min), i32::from(max)) as u16,));
    view! {
        <div
            class="divider"
            class:dragging=move || drag.with(Option::is_some)
            node_ref=node
            role="separator"
            tabindex="0"
            aria-orientation="vertical"
            aria-label=label
            aria-valuemin=min
            aria-valuemax=max
            aria-valuenow=move || value.get()
            on:pointerdown=move |event| {
                event.prevent_default();
                if let Some(node) = node.get_untracked() {
                    let _ = node.set_pointer_capture(event.pointer_id());
                }
                drag.set(Some((event.client_x(), value.get_untracked())));
            }
            on:pointermove=move |event| {
                if let Some((from, width)) = drag.get_untracked() {
                    set(i32::from(width) + event.client_x() - from);
                }
            }
            on:pointerup=move |_| drag.set(None)
            on:lostpointercapture=move |_| drag.set(None)
            on:dblclick=move |_| on_change.run((first,))
            on:keydown=move |event| {
                let now = i32::from(value.get_untracked());
                match event.key().as_str() {
                    "ArrowLeft" => set(now - 16),
                    "ArrowRight" => set(now + 16),
                    "Home" => set(i32::from(min)),
                    "End" => set(i32::from(max)),
                    _ => return,
                }
                event.prevent_default();
            }
        ></div>
    }
}
