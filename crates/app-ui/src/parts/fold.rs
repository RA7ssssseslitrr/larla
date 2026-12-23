use leptos::prelude::*;

use crate::icons::{Glyph, Icon};

/// What is rarely needed: a line that opens when somebody asks for it.
#[component]
pub fn Fold(
    #[prop(into)] title: String,
    /// It starts open, or is opened from outside.
    #[prop(optional, into)]
    open: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <details class="fold" prop:open=move || open.get()>
            <summary>
                <Glyph icon=Icon::ChevronRight />
                <span>{title}</span>
            </summary>
            <div class="fold-body">{children()}</div>
        </details>
    }
}
