use leptos::prelude::*;

use crate::i18n::t;
use crate::icons::{Glyph, Icon};
use crate::nav::Route;
use crate::state::app;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Normal,
    /// The main thing to do in a place: one at most.
    Primary,
    /// Beside others that matter more.
    Quiet,
    /// Something that is lost or hard to undo.
    Danger,
}

impl Tone {
    fn class(self) -> &'static str {
        match self {
            Tone::Normal => "btn",
            Tone::Primary => "btn btn-primary",
            Tone::Quiet => "btn btn-quiet",
            Tone::Danger => "btn btn-danger",
        }
    }
}

/// A button with a text. Its text says what happens: «Copy text», never «OK».
#[component]
pub fn Button(
    #[prop(optional)] tone: Tone,
    #[prop(optional, into)] icon: Option<Icon>,
    /// The size of the most important button of a screen.
    #[prop(optional)]
    large: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// The order was given and has not finished: it shows it and does not let it be pressed twice.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Sends the form it is in.
    #[prop(optional)]
    submit: bool,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] on_press: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            type=if submit { "submit" } else { "button" }
            class=format!("{} {class}", tone.class())
            class:btn-large=large
            disabled=move || disabled.get()
            aria-busy=move || busy.get().then_some("true")
            on:click=move |event| {
                if busy.get_untracked() {
                    event.prevent_default();
                } else if let Some(press) = on_press {
                    press.run(());
                }
            }
        >
            {move || {
                if busy.get() {
                    Some(view! { <span class="spinner" aria-hidden="true"></span> }.into_any())
                } else {
                    icon.map(|icon| view! { <Glyph icon /> }.into_any())
                }
            }}
            <span class="btn-text">{children()}</span>
        </button>
    }
}

/// A button that is only an icon. `label` is its name, and what the tooltip says.
#[component]
pub fn IconButton(
    #[prop(into)] icon: Signal<Icon>,
    #[prop(into)] label: Signal<String>,
    /// For a button that stays pressed (a favourite, a panel).
    #[prop(optional, into)]
    pressed: Option<Signal<bool>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] class: String,
    #[prop(into)] on_press: Callback<()>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class=format!("icon-btn {class}")
            disabled=move || disabled.get()
            aria-label=move || label.get()
            aria-pressed=move || pressed.map(|p| p.get().to_string())
            data-tip=move || label.get()
            on:click=move |_| on_press.run(())
        >
            <Glyph icon />
        </button>
    }
}

/// Goes to a place of the program. It is a real link: it can be reached and read as one.
#[component]
pub fn Go(
    #[prop(into)] to: Signal<Route>,
    #[prop(optional, into)] class: String,
    /// It leads to where the person already is.
    #[prop(optional, into)]
    current: Signal<bool>,
    #[prop(optional, into)] label: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <a
            class=class
            href=move || to.with(Route::to_hash)
            aria-current=move || current.get().then_some("page")
            aria-label=label
            on:click=move |event| {
                event.prevent_default();
                app().nav.go(to.get_untracked());
            }
        >
            {children()}
        </a>
    }
}

/// The star of an item.
#[component]
pub fn FavoriteButton(
    #[prop(into)] on: Signal<bool>,
    #[prop(into)] on_change: Callback<(bool,)>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class="icon-btn favorite"
            aria-pressed=move || on.get().to_string()
            aria-label=t("common.favorite")
            data-tip=move || t(if on.get() { "common.favorite_remove" } else { "common.favorite_add" })
            on:click=move |event| {
                event.stop_propagation();
                on_change.run((!on.get_untracked(),));
            }
        >
            <Glyph icon=Icon::Star filled=on />
        </button>
    }
}
