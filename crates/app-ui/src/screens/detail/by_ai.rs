//! An AI wrote the text of today and nobody has looked at it: what that means, what it changed and the two ways on, that
//! it is fine or going back to how it was.

use app_shared::{
    ApiError, Compare, ErrorCode, ItemDetail, ListVersions, LooksGood, RestoreVersion, VersionInfo,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use web_sys::Element;

use super::Again;
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::parts::Diff;
use crate::screens::versions::{before_the_ai, version_of, who};
use crate::state::{app, ask};
use crate::transport::call;
use crate::ui::{Button, Dialog, DialogActions, DialogBody, Notice, Place, Tone, when_ready};

/// Where the notice is in the page.
pub const PLACE: &str = "#by-ai";

/// Takes the person to it, once the window that was over the page has given the keyboard back.
pub fn show() {
    dom::after(60, || {
        if let Some(root) = dom::root() {
            focus_or_title(&root, PLACE);
        }
    });
}

/// If it is not there, to the start of the text.
pub fn focus_or_title(root: &Element, on: &str) {
    let _ = dom::focus_first(root, on) || dom::focus_first(root, ".detail-head h1");
}

#[component]
pub fn ByAi(detail: ItemDetail, again: Again) -> impl IntoView {
    let (item, lang) = (detail.card.item.clone(), detail.card.lang);
    let versions = ask(move || {
        Some(ListVersions {
            item: item.clone(),
            lang: Some(lang),
        })
    });
    // Its version and the one before it, if there is one: an AI may also have written it from nothing.
    let shown = StoredValue::new(detail);
    let now = Memo::new(move |_| {
        shown.with_value(|d| versions.with(|v| version_of(v.ready()?, d).cloned()))
    });
    let before = Memo::new(move |_| versions.with(|v| before_the_ai(v.ready()?).cloned()));
    let looking = RwSignal::new(false);
    let busy = RwSignal::new(false);

    let fine = Callback::from(move || {
        let order = shown.with_value(|d| LooksGood {
            item: d.card.item.clone(),
            fingerprint: d.fingerprint.clone(),
        });
        busy.set(true);
        again.will_change(true);
        spawn_local(async move {
            let done = call(order).await;
            let _ = busy.try_set(false);
            match done {
                Ok(_) => app().toasts.done(t("item.by_ai_yours")),
                Err(error) => failed(&error, again),
            }
            again.turn.notify();
        });
    });

    view! {
        <section id="by-ai" tabindex="-1" aria-label=t("item.by_ai_title")>
            <Notice
                icon=Icon::Ai
                title=t("item.by_ai_title")
            >
                {move || {
                    now.get()
                        .map(|v| {
                            let names = [("who", &who(&v) as &dyn std::fmt::Display), ("when", &i18n::ago(v.at))];
                            view! { <p class="muted">{tf("item.by_ai_who", &names)}</p> }
                        })
                }}
                <p>{t("item.by_ai_text")}</p>
                <div class="notice-actions">
                    {move || {
                        before
                            .with(Option::is_some)
                            .then(|| {
                                view! {
                                    <Button icon=Icon::Versions on_press=move || looking.set(true)>
                                        {t("item.by_ai_see")}
                                    </Button>
                                }
                            })
                    }}
                    <Button icon=Icon::Check busy on_press=fine>
                        {t("item.by_ai_fine")}
                    </Button>
                </div>
            </Notice>
        </section>
        {move || {
            let (now, before) = (now.get()?, before.get()?);
            let detail = shown.get_value();
            looking.get().then(|| view! { <Changes detail now before again looking busy on_fine=fine /> })
        }}
    }
}

/// Nothing was lost in any of them. What the AI wrote meanwhile is shown now, still without a yes.
fn failed(error: &ApiError, again: Again) {
    if error.code == ErrorCode::ChangedMeanwhile {
        app().toasts.info(t("item.by_ai_changed"));
    } else {
        again.will_change(false);
        app().toasts.error(error);
    }
}

/// What it changed, with the two decisions beside it.
#[component]
fn Changes(
    detail: ItemDetail,
    now: VersionInfo,
    before: VersionInfo,
    again: Again,
    looking: RwSignal<bool>,
    busy: RwSignal<bool>,
    on_fine: Callback<()>,
) -> impl IntoView {
    let close = move || looking.set(false);
    let (item, lang) = (detail.card.item.clone(), detail.card.lang);
    let (of, from, to) = (item.clone(), before.id.clone(), now.id.clone());
    let lines = ask(move || {
        Some(Compare {
            item: of.clone(),
            lang: Some(lang),
            from: from.clone(),
            to: Some(to.clone()),
        })
    });
    let when = i18n::date_time(before.at);
    let title = tf("item.by_ai_changes_text", &[("when", &when)]);
    let go_back = move || {
        busy.set(true);
        again.will_change(true);
        let to = |version: &VersionInfo| RestoreVersion {
            item: item.clone(),
            lang: Some(lang),
            version: version.id.clone(),
        };
        let (order, undo) = (to(&before), to(&now));
        let when = when.clone();
        spawn_local(async move {
            let done = call(order).await;
            let _ = busy.try_set(false);
            match done {
                Ok(_) => app().toasts.done_with(
                    tf("editor.versions.gone_back", &[("when", &when)]),
                    t("common.undo"),
                    move || {
                        again.will_change(true);
                        app().run(undo.clone());
                    },
                ),
                Err(error) => {
                    again.will_change(false);
                    app().toasts.error(&error);
                }
            }
        });
    };
    view! {
        <Dialog title=t("item.by_ai_changes") place=Place::Wide on_close=close>
            <DialogBody>
                <p class="muted" data-first="" tabindex="-1">{title}</p>
                {when_ready(
                    lines,
                    |lines| {
                        view! { <Diff lines before=t("item.by_ai_only_before") after=t("item.by_ai_only_now") /> }
                    },
                )}
            </DialogBody>
            <DialogActions>
                {detail
                    .can_edit
                    .then(|| {
                        view! {
                            <Button icon=Icon::Undo class="btn-start" busy on_press=go_back>
                                {t("item.by_ai_go_back")}
                            </Button>
                        }
                    })}
                <Button tone=Tone::Primary busy on_press=on_fine>
                    {t("item.by_ai_fine")}
                </Button>
            </DialogActions>
        </Dialog>
    }
}
