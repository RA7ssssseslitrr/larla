//! The gaps of the text, and the big button that copies it.

use app_shared::{CopyText, ItemDetail, MarkUsed};
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::ItemKind;

use crate::dom;
use crate::i18n::{self, t, tf, tn};
use crate::icons::{Glyph, Icon};
use crate::keys::Shortcut;
use crate::parts::{Gap, UseLast, fill};
use crate::screens::shell::dialog_open;
use crate::state::app;
use crate::transport::call;
use crate::ui::{Button, Keys, Segment, Segmented, Tone};

/// Over the letter: how to fill the gaps in and where.
#[component]
pub fn GapsBar(gaps: Vec<Gap>) -> impl IntoView {
    let app = app();
    let amount = gaps.len() as u32;
    let some = gaps.clone();
    let any = Memo::new(move |_| some.iter().any(|g| !g.is_empty()));
    let all = gaps.clone();
    view! {
        <div class="gaps-bar">
            <p>{tn("item.gaps_help", amount)}</p>
            <UseLast gaps=gaps.clone() />
            <button
                type="button"
                class="link-btn"
                hidden=move || !any.get()
                on:click=move |_| all.iter().for_each(|g| g.value.set(String::new()))
            >
                {t("item.gaps_clear")}
            </button>
            <Segmented
                label=t("item.gaps_where")
                value=app.blanks_in_form
                options=vec![Segment::text(false, t("item.gaps_in_text")), Segment::text(true, t("item.gaps_in_form"))]
                on_change=move |form| app.blanks_in_form.set(form)
            />
        </div>
    }
}

/// Always in sight: how many gaps are left and the button that copies.
#[component]
pub fn CopyBar(detail: ItemDetail, gaps: Vec<Gap>) -> impl IntoView {
    let app = app();
    let kind = detail.card.item.path.kind;
    let link = detail
        .meta
        .link
        .clone()
        .filter(|_| matches!(kind, ItemKind::Plugin | ItemKind::Flow));
    // `Some(missing)`: it has just been copied.
    let copied = RwSignal::new(None::<Vec<String>>);
    let turn = StoredValue::new(0u32);
    let (text, item) = (
        StoredValue::new(detail.text.clone()),
        detail.card.item.clone(),
    );
    let all = StoredValue::new(gaps.clone());
    let total = gaps.len() as u32;
    let filled =
        Memo::new(move |_| all.with_value(|g| g.iter().filter(|g| !g.is_empty()).count()) as u32);

    let copy = Callback::from(move || {
        let (text, missing) =
            untrack(|| text.with_value(|text| all.with_value(|gaps| fill(text, gaps))));
        let blanks = untrack(|| {
            all.with_value(|gaps| {
                gaps.iter()
                    .filter(|g| !g.is_empty())
                    .map(|g| (g.name(), g.value.get()))
                    .collect::<Vec<_>>()
            })
        });
        let item = item.clone();
        spawn_local(async move {
            if let Err(error) = call(CopyText { text }).await {
                return app.toasts.error(&error);
            }
            turn.try_update_value(|n| *n += 1);
            let mine = turn.try_get_value();
            let _ = copied.try_set(Some(missing));
            dom::after(4_000, move || {
                if mine.is_some() && turn.try_get_value() == mine {
                    let _ = copied.try_set(None);
                }
            });
            // Whether it is remembered is up to the settings; not being able to is not a failure of copying.
            let _ = call(MarkUsed { item, blanks }).await;
        });
    });

    let shortcut = Memo::new(move |_| app.settings.with(|s| s.shortcuts.copy.clone()));
    let keys = window_event_listener(leptos::ev::keydown, move |event| {
        let pressed = Shortcut::parse(&shortcut.get_untracked())
            .is_some_and(|s| s.pressed(&event.key(), dom::held(&event), app.is_mac()));
        if pressed && !dialog_open() && !dom::composing(&event) {
            event.prevent_default();
            copy.run(());
        }
    });
    on_cleanup(move || keys.remove());

    let status = move || match copied.get() {
        Some(missing) if missing.is_empty() => t("item.copied_ready"),
        Some(missing) => tf("item.copied_missing", &[("blanks", &i18n::list(&missing))]),
        None if total == 0 => String::new(),
        None if filled.get() == total => t("item.gaps_done"),
        None => tn("item.gaps_left", total - filled.get()),
    };
    view! {
        <footer class="copy-bar">
            <p class="copy-status" role="status" class:good=move || copied.with(|c| c.as_ref().is_some_and(Vec::is_empty))>
                {status}
            </p>
            {link
                .map(|url| {
                    view! {
                        <Button icon=Icon::External large=true on_press=move || app.ask_to_open(url.clone())>
                            {t("item.open_link")}
                        </Button>
                    }
                })}
            <span class="copy-button" class:copied=move || copied.with(Option::is_some)>
                <Button tone=Tone::Primary large=true on_press=copy>
                    {move || {
                        let done = copied.with(Option::is_some);
                        view! {
                            <Glyph icon=if done { Icon::Check } else { Icon::Copy } />
                            {t(if done { "item.copied" } else { "item.copy" })}
                        }
                    }} <Keys shortcut />
                </Button>
            </span>
        </footer>
    }
}
