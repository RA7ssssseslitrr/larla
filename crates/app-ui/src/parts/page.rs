use leptos::prelude::*;

/// A screen with a big title that scrolls as a whole: settings, forms, lists that are not of items.
#[component]
pub fn Page(
    #[prop(into)] title: String,
    /// One line under the title: what this place is for. An empty one takes no room.
    #[prop(optional, into)]
    text: Option<String>,
    /// Buttons at the right of the title.
    #[prop(optional, into)]
    actions: Option<ViewFnOnce>,
    /// Use all the width: for tables and comparisons.
    #[prop(optional)]
    wide: bool,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="page">
            <div class="page-column" class:page-wide=wide>
                <header class="page-head">
                    <div class="page-title">
                        <h1>{title}</h1>
                        {text.filter(|text| !text.is_empty()).map(|text| view! { <p>{text}</p> })}
                    </div>
                    {actions.map(|actions| view! { <div class="page-actions">{actions.run()}</div> })}
                </header>
                {children()}
            </div>
        </div>
    }
}
