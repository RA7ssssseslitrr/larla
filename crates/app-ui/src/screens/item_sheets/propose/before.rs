//! What is worth knowing before sending an item: what it lacks, what others will read in it and what stays here.

use app_shared::{
    ApiError, ErrorCode, Finding, ItemDetail, ItemRef, LibraryInfo, ListProposals, LooksGood,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::{ItemKind, Lang};

use super::found::Found;
use super::logic::{Checked, dangers, sent_before};
use crate::i18n::{self, t, tf, tn};
use crate::icons::{Glyph, Icon};
use crate::nav::{ItemSheet, Route};
use crate::parts::{BlockedList, FindingList, Prose};
use crate::screens::libraries::words::may_they_read;
use crate::state::{app, ask};
use crate::transport::call;
use crate::ui::*;

/// To where it can be corrected: its editor or, if it belongs to somebody else, a version of one's own.
pub fn correct(item: &ItemRef, what: Option<&(Lang, Finding)>, can_edit: bool) {
    let nav = app().nav;
    if can_edit {
        nav.go(Route::EditItem {
            item: item.clone(),
            lang: what.map(|(lang, _)| *lang),
            field: what.and_then(|(_, finding)| finding.field.clone()),
        });
    } else {
        nav.sheet(Some(ItemSheet::MyVersion));
    }
}

/// What the library asks for and the item does not have, each thing with the way to correct it.
#[component]
pub fn Asks(
    lacks: Vec<(Lang, Finding)>,
    item: ItemRef,
    library: String,
    community: bool,
    can_edit: bool,
) -> impl IntoView {
    let several = lacks.iter().any(|(lang, _)| *lang != lacks[0].0);
    let title = if community {
        tn("proposals.asks_title", lacks.len() as u32)
    } else {
        t("proposals.advice_title")
    };
    let note = if community {
        t(if can_edit {
            "proposals.asks_note"
        } else {
            "proposals.asks_not_yours"
        })
    } else {
        tf("proposals.advice_note", &[("library", &library)])
    };
    view! {
        <section class="propose-asks">
            <h2>{title}</h2>
            <p class="muted">{note}</p>
            <ul>
                {lacks
                    .into_iter()
                    .map(|(lang, finding)| {
                        let text = i18n::finding(&finding);
                        let text = if several { i18n::pair(i18n::lang_name(lang), &text) } else { text };
                        let to = Route::EditItem {
                            item: item.clone(),
                            lang: Some(lang),
                            field: finding.field,
                        };
                        view! {
                            <li>
                                {if can_edit {
                                    view! {
                                        <Go to>
                                            <span>{text}</span>
                                            <Glyph icon=Icon::ChevronRight />
                                        </Go>
                                    }
                                        .into_any()
                                } else {
                                    text.into_any()
                                }}
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>
    }
}

/// The same warnings that whoever decides will see.
#[component]
pub fn Warnings(texts: RwSignal<Vec<Checked>>) -> impl IntoView {
    move || {
        let found = texts.with(|t| dangers(t));
        (!found.is_empty()).then(|| {
            view! {
                <Notice mood=Mood::Warn icon=Icon::ShieldAlert title=t("proposals.they_will_see")>
                    <FindingList findings=found />
                </Notice>
            }
        })
    }
}

/// The keys in the texts and in the names of their files, each one with the way to take it out.
#[component]
pub fn Keys(found: Found, allowed: RwSignal<Vec<String>>) -> impl IntoView {
    let keys = Memo::new(move |_| found.keys());
    move || view! { <BlockedList blocked=keys.get() allowed in_a_name=t("proposals.blocked_name") /> }
}

/// Mailboxes, telephones… that others are about to read. They may be there on purpose, so it only asks.
#[component]
pub fn PersonalData(
    found: Found,
    library: LibraryInfo,
    item: ItemRef,
    can_edit: bool,
) -> impl IntoView {
    let title = may_they_read(&library);
    move || {
        let found = found.personal();
        (!found.is_empty()).then(|| {
            let item = item.clone();
            let button = t(if can_edit {
                "proposals.personal_edit"
            } else {
                "proposals.make_mine"
            });
            view! {
                <Notice mood=Mood::Warn icon=Icon::Person title=title.clone().unwrap_or_default()>
                    <FindingList findings=found />
                    <button
                        type="button"
                        class="link-btn"
                        on:click=move |_| correct(&item, None, can_edit)
                    >
                        {button}
                    </button>
                </Notice>
            }
        })
    }
}

/// Where it comes from, when it would not say it there or would say something that is no longer so. It stops nothing.
#[component]
pub fn Origins(found: Found) -> impl IntoView {
    move || {
        let origins = found.origins();
        (!origins.is_empty()).then(|| {
            view! {
                <div class="propose-note">
                    <Glyph icon=Icon::Info />
                    <div>
                        {origins.iter().map(|f| view! { <p>{i18n::finding(f)}</p> }).collect_view()}
                    </div>
                </div>
            }
        })
    }
}

/// What an AI wrote and nobody has read is not sent in the name of the person: they read it here, and say that it is
/// fine at the end of it.
#[component]
pub fn Unread(found: Found, item: ItemRef) -> impl IntoView {
    let error = RwSignal::new(None::<ApiError>);
    let busy = RwSignal::new(false);
    let item = StoredValue::new(item);
    let unread = Memo::new(move |_| found.unread());
    let first = Memo::new(move |_| unread.with(|all| all.first().cloned()));
    move || {
        first.get().map(|text| {
            let Checked {
                lang,
                title,
                fingerprint,
                about,
                html,
                ..
            } = text;
            let fine = move || {
                busy.set(true);
                error.set(None);
                let order = LooksGood {
                    item: item.get_value(),
                    fingerprint: fingerprint.clone(),
                };
                spawn_local(async move {
                    match call(order).await {
                        Ok(_) => found.was_read(lang),
                        Err(failure) => {
                            // It is not the one that was read: the new one takes its place.
                            if failure.code == ErrorCode::ChangedMeanwhile {
                                found.read_again().await;
                            }
                            let _ = error.try_set(Some(failure));
                        }
                    }
                    let _ = busy.try_set(false);
                });
            };
            let name = title.clone();
            let several = unread.with_untracked(|all| all.len() > 1);
            view! {
                <Notice mood=Mood::Warn icon=Icon::Ai title=t("proposals.unread_title")>
                    <p>{t("proposals.unread_text")}</p>
                    <div class="propose-reading" tabindex="0" role="group" aria-label=name>
                        <h3 lang=lang.as_str()>{title}</h3>
                        {several.then(|| view! { <p class="muted">{i18n::lang_name(lang)}</p> })}
                        {about
                            .into_iter()
                            .map(|text| view! { <p lang=lang.as_str()>{text}</p> })
                            .collect_view()}
                        <Prose html lang />
                    </div>
                    <Button icon=Icon::Check busy on_press=fine>
                        {t("proposals.unread_fine")}
                    </Button>
                    {move || error.get().map(|error| view! { <ErrorNotice error /> })}
                </Notice>
            }
        })
    }
}

/// The same text already waits for an answer there: another one would only be more work for whoever decides.
#[component]
pub fn SentBefore(library: String, texts: RwSignal<Vec<Checked>>) -> impl IntoView {
    let id = library.clone();
    let list = ask(move || {
        Some(ListProposals {
            library: id.clone(),
        })
    });
    move || {
        // If they cannot be brought, sending says why.
        let number = list.with(|l| texts.with(|texts| sent_before(l.ready()?, texts)))?;
        let to = Route::Proposal(library.clone(), number);
        Some(view! {
            <Notice icon=Icon::Clock title=t("proposals.before_title")>
                <p>{t("proposals.before_text")}</p>
                <Go to class="text-link">
                    {t("proposals.sent_open")}
                </Go>
            </Notice>
        })
    }
}

/// A skill is a folder: which of its files go with it.
#[component]
pub fn Files(detail: ItemDetail) -> impl IntoView {
    if detail.card.item.path.kind != ItemKind::Skill {
        return ().into_any();
    }
    let files = detail.files;
    let amount = files.len() as u32;
    view! {
        <div class="propose-note">
            <Glyph icon=Icon::File />
            <div>
                {(amount > 0)
                    .then(|| {
                        view! {
                            <p>{tn("proposals.files_go", amount)}</p>
                            <ul class="other-files" translate="no">
                                {files.into_iter().map(|file| view! { <li>{file}</li> }).collect_view()}
                            </ul>
                        }
                    })}
                <p>{t("proposals.files_stay")}</p>
            </div>
        </div>
    }
    .into_any()
}
