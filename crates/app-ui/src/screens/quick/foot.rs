//! What each key does, in the place where it does it.

use app_shared::{ItemCard, ItemDetail};
use leptos::prelude::*;

use super::copying::Copying;
use crate::i18n::t;
use crate::icons::{Glyph, Icon};
use crate::parts::before_using;
use crate::state::app;

#[component]
pub fn QuickFoot(
    /// The one of the line where the person is, or of the form.
    #[prop(into)]
    card: Signal<Option<ItemCard>>,
    filling: RwSignal<Option<ItemDetail>>,
    copying: Copying,
    #[prop(into)] waiting: Signal<bool>,
    #[prop(into)] on_copy: Callback<(ItemCard,)>,
    #[prop(into)] on_open: Callback<(ItemCard,)>,
) -> impl IntoView {
    let main = if app().is_mac() {
        "⌘ ↵"
    } else {
        "Ctrl ↵"
    };
    let not_copied = move |card: ItemCard, why: String| {
        let (copied, opened) = (card.clone(), card);
        let in_form = filling.with(Option::is_some);
        view! {
            <span class="quick-careful mood-warn">
                <Glyph icon=Icon::ShieldAlert />
                {why}
            </span>
            <button type="button" class="quick-hint quick-do" on:click=move |_| on_open.run((opened.clone(),))>
                {(!in_form).then(|| key(main))}
                {t("quick.hint_open")}
            </button>
            {if in_form {
                // The button of the form copies.
                hint(main, t("quick.hint_copy_anyway")).into_any()
            } else {
                view! {
                    <button type="button" class="quick-hint quick-do" on:click=move |_| on_copy.run((copied.clone(),))>
                        {key("↵")}
                        {t("quick.hint_copy_anyway")}
                    </button>
                }
                    .into_any()
            }}
        }
    };
    view! {
        <footer class="quick-foot" role="status">
            {move || {
                if let Some(done) = copying.done.get() {
                    return view! {
                        <span class="quick-done">
                            <Glyph icon=Icon::Check />
                            {done}
                        </span>
                    }
                        .into_any();
                }
                let Some(card) = card.get() else {
                    return (!waiting.get())
                        .then(|| view! { <span>{t("library.nothing_found")}</span> {hint("Esc", t("common.close"))} })
                        .into_any();
                };
                if let Some(why) = copying.why_not(&card.item) {
                    return not_copied(card, why).into_any();
                }
                if filling.with(Option::is_some) {
                    return view! {
                        {careful(&card)}
                        {hint(main, t("quick.hint_copy"))}
                        {hint("Esc", t("common.back"))}
                    }
                        .into_any();
                }
                view! {
                    {careful(&card)}
                    {hint("↵", t("quick.hint_copy"))}
                    {(card.variables > 0).then(|| hint("Tab", t("quick.hint_fill")))}
                    {hint(main, t("quick.hint_open"))}
                    {hint("Esc", t("common.close"))}
                }
                    .into_any()
            }}
        </footer>
    }
}

/// The marks of the list in words: from the keyboard nothing says what they mean, and here one key copies.
fn careful(card: &ItemCard) -> impl IntoView + use<> {
    before_using(card)
        .into_iter()
        .map(|(mood, icon, words)| {
            view! {
                <span class=format!("quick-careful {}", mood.class()) aria-hidden="true">
                    <Glyph icon />
                    {t(words)}
                </span>
            }
        })
        .collect_view()
}

fn hint(keys: &'static str, text: String) -> impl IntoView {
    view! {
        <span class="quick-hint">
            {key(keys)}
            {text}
        </span>
    }
}

/// The signs are for the eyes: aloud they have a name.
fn key(keys: &'static str) -> impl IntoView {
    let aloud = keys.replace('⌘', "Cmd").replace('↵', "Enter");
    view! {
        <kbd aria-hidden="true">{keys}</kbd>
        <span class="only-read">{aloud}</span>
    }
}
