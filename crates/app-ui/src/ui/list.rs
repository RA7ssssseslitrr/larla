use leptos::prelude::*;

use super::button::Go;
use crate::icons::{Glyph, Icon};
use crate::nav::Route;

/// Rows that belong together, in one box with a title: the shape of settings and of short lists.
#[component]
pub fn Group(
    #[prop(optional, into)] title: Option<String>,
    /// Under the box, in small: what it means or what will happen.
    #[prop(optional, into)]
    note: Option<String>,
    /// Beside the title: «See all».
    #[prop(optional, into)]
    aside: Option<ViewFnOnce>,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="group">
            {(title.is_some() || aside.is_some())
                .then(|| {
                    view! {
                        <header class="group-head">
                            {title.map(|title| view! { <h2>{title}</h2> })} {aside.map(|aside| aside.run())}
                        </header>
                    }
                })} <div class="group-box">{children()}</div> {note.map(|note| view! { <p class="group-note">{note}</p> })}
        </section>
    }
}

/// A line of a [`Group`]: what it is at the left and its control at the right.
#[component]
pub fn Row(
    #[prop(into)] title: String,
    #[prop(optional, into)] text: Option<String>,
    #[prop(optional, into)] icon: Option<Icon>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="row">
            {icon.map(|icon| view! { <span class="row-icon"><Glyph icon /></span> })}
            <span class="row-text">
                <span class="row-title">{title}</span>
                {text.map(|text| view! { <span class="row-sub">{text}</span> })}
            </span>
            {children.map(|children| view! { <span class="row-end">{children()}</span> })}
        </div>
    }
}

/// A line that leads somewhere.
#[component]
pub fn RowLink(
    #[prop(into)] to: Route,
    #[prop(into)] title: String,
    #[prop(optional, into)] text: Option<String>,
    #[prop(optional, into)] icon: Option<Icon>,
    /// At the right: an amount, a state.
    #[prop(optional, into)]
    end: Option<String>,
) -> impl IntoView {
    view! {
        <Go to class="row row-link">
            {icon.map(|icon| view! { <span class="row-icon"><Glyph icon /></span> })}
            <span class="row-text">
                <span class="row-title">{title}</span>
                {text.map(|text| view! { <span class="row-sub">{text}</span> })}
            </span>
            <span class="row-end">{end} <Glyph icon=Icon::ChevronRight /></span>
        </Go>
    }
}

/// A line that does something when it is pressed: one of a few ways to go on.
#[component]
pub fn RowButton(
    #[prop(into)] title: String,
    #[prop(optional, into)] text: Option<String>,
    #[prop(optional, into)] icon: Option<Icon>,
    /// The order was given and has not finished.
    #[prop(optional, into)]
    busy: Signal<bool>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(into)] on_press: Callback<()>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class="row row-link row-button"
            disabled=move || disabled.get()
            aria-busy=move || busy.get().then_some("true")
            on:click=move |_| {
                if !busy.get_untracked() {
                    on_press.run(());
                }
            }
        >
            {icon.map(|icon| view! { <span class="row-icon"><Glyph icon /></span> })}
            <span class="row-text">
                <span class="row-title">{title}</span>
                {text.map(|text| view! { <span class="row-sub">{text}</span> })}
            </span>
            <span class="row-end">
                {move || {
                    if busy.get() {
                        view! { <span class="spinner" aria-hidden="true"></span> }.into_any()
                    } else {
                        view! { <Glyph icon=Icon::ChevronRight /> }.into_any()
                    }
                }}
            </span>
        </button>
    }
}

/// A box with a border for something that stands on its own.
#[component]
pub fn Card(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div class=format!("card {class}")>{children()}</div> }
}

/// A table with its headings. The rows are `<tr>` written by whoever uses it.
#[component]
pub fn Table(
    /// What the table is about, for screen readers.
    #[prop(into)]
    label: String,
    columns: Vec<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="table-box">
            <table class="table" aria-label=label>
                <thead>
                    <tr>{columns.into_iter().map(|c| view! { <th scope="col">{c}</th> }).collect_view()}</tr>
                </thead>
                <tbody>{children()}</tbody>
            </table>
        </div>
    }
}
