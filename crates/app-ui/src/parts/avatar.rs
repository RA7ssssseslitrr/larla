use leptos::prelude::*;

/// The first letter of somebody inside a circle: there are no pictures, which would have to be asked for outside.
#[component]
pub fn Avatar(#[prop(into)] name: String) -> impl IntoView {
    let letter: String = name
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_else(|| "?".into());
    view! {
        <span class="avatar" aria-hidden="true">
            {letter}
        </span>
    }
}
