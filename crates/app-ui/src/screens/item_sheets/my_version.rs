//! «Make my version»: a copy to change, that remembers the original and its author. For what is already one's own, the
//! same sheet copies it or moves it to another library.

use app_shared::{
    CopyItem, CopyItemOrder, DeleteItem, GetItem, ItemDetail, LibraryInfo, LibraryKind,
    RestoreDeleted,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::Lang;

use super::super::libraries::words;
use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon};
use crate::nav::{Browse, Route};
use crate::parts::LibraryDot;
use crate::state::app;
use crate::transport::call;
use crate::ui::{
    Button, Dialog, DialogActions, DialogBody, ErrorNotice, Mood, Notice, Place, Segment,
    Segmented, Tone,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum What {
    /// From a library of others, or of somebody else.
    MyVersion,
    Copy,
    Move,
}

#[component]
pub fn MyVersion(
    detail: ItemDetail,
    /// Closes the sheet and takes the person to what they have to look at.
    on_look: Callback<(Lang,)>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let app = app();
    let from = detail.card.item.library.clone();
    let mine = detail.can_edit;
    let what = RwSignal::new(if mine { What::Copy } else { What::MyVersion });
    let places = untrack(|| app.editable());
    let elsewhere = places.iter().any(|l| l.id != from);
    let library = RwSignal::new(places.first().map(|l| l.id.clone()).unwrap_or_default());
    // Moving something to where it is does nothing.
    let offered = {
        let (places, from) = (places.clone(), from.clone());
        Memo::new(move |_| {
            let mut places = places.clone();
            if what.get() == What::Move {
                places.retain(|l| l.id != from);
            }
            places
        })
    };
    Effect::new(move |_| {
        offered.with(|places| {
            if !places.iter().any(|l| l.id == library.get_untracked()) {
                library.set(places.first().map(|l| l.id.clone()).unwrap_or_default());
            }
        });
    });
    let shared = Memo::new(move |_| {
        app.library(&library.get())
            .filter(|l| l.kind == LibraryKind::Shared)
            .map(|l| i18n::library_name(&l))
    });
    // The language in which an AI wrote the text and nobody has looked at it: it does not go to where others see it. If
    // it is not the one of the page, it is known when the program refuses.
    let unseen = RwSignal::new(detail.written_by_ai.then_some(detail.card.lang));
    // The program also refuses in a library whose sharing was cut halfway. It says so itself, unless nobody has noticed
    // yet: then it looks like one that is not shared until the program refuses.
    let refused = RwSignal::new(None::<String>);
    let waits = Memo::new(move |_| {
        unseen.get()?;
        let library = app.library(&library.get())?;
        let sentence = if library.remote.is_some() {
            "editor.mine.by_ai"
        } else if words::cut(&library).is_some()
            || refused.with(|r| r.as_ref() == Some(&library.id))
        {
            "editor.mine.by_ai_halfway"
        } else {
            return None;
        };
        Some(tf(sentence, &[("library", &i18n::library_name(&library))]))
    });
    let is_waiting = Memo::new(move |_| waits.with(Option::is_some));
    let look = move || {
        if let Some(lang) = unseen.get_untracked() {
            on_close.run(());
            on_look.run((lang,));
        }
    };

    let busy = RwSignal::new(false);
    let failure = RwSignal::new(None);
    let author = detail.card.author.clone().filter(|a| !a.trim().is_empty());

    // Of strangers neither is shown, so that they do not come with the copy is not news.
    let judged = (detail.meta.score.is_some() || detail.meta.reviewed)
        && untrack(|| app.library(&detail.card.item.library)).is_some_and(|l| l.trusted);

    let detail = StoredValue::new(detail);
    let go = move || {
        busy.set(true);
        failure.set(None);
        // Taken now: the sheet can be closed while it waits, and nothing of it is left then.
        let (original, what) = (detail.get_value(), what.get_untracked());
        let order = order_of(&original, what, library.get_untracked());
        spawn_local(async move {
            let done = call(CopyItemOrder {
                copy: order.clone(),
            })
            .await;
            if busy.try_set(false).is_some() {
                // They closed the sheet and went on with something else: only a notice says it.
                return match done {
                    Ok(copy) => tell(&order, &original, &copy, what),
                    Err(error) => app.toasts.error(&error),
                };
            }
            let done = match done {
                Err(error) if error.field.as_deref() == Some("by_ai") => {
                    let _ = busy.try_set(true);
                    let lang = unseen_lang(&original).await;
                    let _ = busy.try_set(false);
                    let _ = refused.try_set(Some(order.to_library.clone()));
                    let _ = unseen.try_set(lang);
                    // If somebody says that it is fine meanwhile, trying again is enough.
                    lang.map_or(Err(error), |_| Ok(None))
                }
                done => done.map(Some),
            };
            match done {
                Ok(Some(copy)) => {
                    show(&original, &copy, what);
                    tell(&order, &original, &copy, what);
                }
                Ok(None) => {}
                Err(error) => {
                    let _ = failure.try_set(Some(error));
                }
            }
        });
    };

    let title = t(if mine {
        "editor.mine.title_mine"
    } else {
        "item.my_version"
    });
    view! {
        <Dialog title place=Place::Side on_close>
            <DialogBody>
                <p class="my-version-of">{detail.with_value(|d| d.card.title.clone())}</p>
                {(mine && elsewhere)
                    .then(|| {
                        view! {
                            <Segmented
                                label=t("editor.mine.what")
                                value=what
                                options=vec![
                                    Segment::text(What::Copy, t("editor.mine.copy")),
                                    Segment::text(What::Move, t("editor.mine.move")),
                                ]
                                on_change=move |w| what.set(w)
                            />
                        }
                    })}
                {move || match what.get() {
                    What::MyVersion => {
                        view! {
                            <p>{t("editor.mine.explain")}</p>
                            <ul class="my-version-facts">
                                <li>
                                    <Glyph icon=Icon::Edit />
                                    {t("editor.mine.fact_change")}
                                </li>
                                <li>
                                    <Glyph icon=Icon::Person />
                                    {match &author {
                                        Some(author) => tf("editor.mine.fact_author", &[("author", author)]),
                                        None => t("editor.mine.fact_original"),
                                    }}
                                </li>
                                {judged
                                    .then(|| {
                                        view! {
                                            <li>
                                                <Glyph icon=Icon::Info />
                                                {t("editor.mine.fact_review")}
                                            </li>
                                        }
                                    })}
                            </ul>
                        }
                            .into_any()
                    }
                    What::Copy => view! { <p>{t("editor.mine.explain_copy")}</p> }.into_any(),
                    What::Move => view! { <p>{t("editor.mine.explain_move")}</p> }.into_any(),
                }}
                <Libraries offered library />
                {move || {
                    waits
                        .get()
                        .map(|why| {
                            view! {
                                <Notice icon=Icon::Ai title=t("item.by_ai_title") urgent=true>
                                    <p>{why}</p>
                                </Notice>
                            }
                        })
                }}
                {move || {
                    shared
                        .get()
                        .filter(|_| !is_waiting.get())
                        .map(|name| {
                            view! {
                                <Notice mood=Mood::Info icon=Icon::People>
                                    <p>{tf("editor.mine.shared", &[("library", &name)])}</p>
                                </Notice>
                            }
                        })
                }}
                {move || failure.get().map(|error| view! { <ErrorNotice error /> })}
            </DialogBody>
            <DialogActions>
                <Button on_press=on_close>{t("common.cancel")}</Button>
                <Button tone=Tone::Primary busy on_press=move || if is_waiting.get_untracked() { look() } else { go() }>
                    {move || {
                        t(match what.get() {
                            _ if is_waiting.get() => "ai.go_read",
                            What::MyVersion => "editor.mine.do_version",
                            What::Copy => "editor.mine.do_copy",
                            What::Move => "editor.mine.do_move",
                        })
                    }}
                </Button>
            </DialogActions>
        </Dialog>
    }
}

/// In which language there is a text of an AI that nobody has looked at.
async fn unseen_lang(detail: &ItemDetail) -> Option<Lang> {
    for lang in &detail.card.langs {
        let order = GetItem {
            item: detail.card.item.clone(),
            lang: Some(*lang),
        };
        if call(order).await.is_ok_and(|text| text.written_by_ai) {
            return Some(*lang);
        }
    }
    None
}

/// Where it goes. With only one library there is nothing to choose, but it is said.
#[component]
fn Libraries(offered: Memo<Vec<LibraryInfo>>, library: RwSignal<String>) -> impl IntoView {
    let name = crate::dom::uid("place");
    view! {
        <fieldset class="places">
            <legend>{t("editor.mine.where")}</legend>
            {move || {
                offered
                    .get()
                    .into_iter()
                    .map(|place| {
                        let (id, chosen) = (place.id.clone(), place.id.clone());
                        view! {
                            <label class="place">
                                <input
                                    type="radio"
                                    name=name.clone()
                                    prop:checked=move || library.with(|l| *l == id)
                                    on:change=move |_| library.set(chosen.clone())
                                />
                                <LibraryDot color=place.color.clone() />
                                <span class="place-text">
                                    <span>{i18n::library_name(&place)}</span>
                                    <span class="hint">{i18n::library_kind(place.kind)}</span>
                                </span>
                                <span class="place-mark" aria-hidden="true">
                                    <Glyph icon=Icon::Check />
                                </span>
                            </label>
                        }
                    })
                    .collect_view()
            }}
        </fieldset>
    }
}

/// A copy keeps its author: what somebody else wrote is still theirs. Only a version changes hands.
fn order_of(detail: &ItemDetail, what: What, to_library: String) -> CopyItem {
    CopyItem {
        from: detail.card.item.clone(),
        to_library,
        as_my_version: what == What::MyVersion,
        remove_original: what == What::Move,
    }
}

/// The copy does not say where the text of somebody else comes from: what is not public is not named where others read.
fn has_lost_credit(original: &ItemDetail, copy: &ItemDetail) -> bool {
    if copy.meta.based_on.is_some() {
        return false;
    }
    // The sheet has just said that it would remember the original.
    if !original.can_edit {
        return true;
    }
    let me = app().settings.with_untracked(|s| s.author_name.clone());
    let before = original.meta.based_on.as_ref();
    let author = before.map(|b| b.author.trim()).unwrap_or_default();
    copy.card.lang == original.card.lang
        && !author.is_empty()
        && !author.eq_ignore_ascii_case(me.trim())
}

/// It is there: a version opens to be changed; a copy or something moved opens to be read.
fn show(original: &ItemDetail, copy: &ItemDetail, what: What) {
    let nav = app().nav;
    let item = copy.card.item.clone();
    let filter = match nav.route_untracked() {
        Route::Browse(browse) => browse.filter,
        _ => Default::default(),
    };
    nav.replace(Route::Browse(Browse {
        filter,
        item: Some(item.clone()),
        sheet: None,
    }));
    if what == What::MyVersion {
        nav.go(Route::EditItem {
            item,
            // The one that they were reading: it has them all.
            lang: Some(original.card.lang),
            field: None,
        });
    }
}

/// Says where it is, how to undo it and what could not go with it.
fn tell(order: &CopyItem, original: &ItemDetail, copy: &ItemDetail, what: What) {
    let app = app();
    let no_credit = has_lost_credit(original, copy);
    let item = copy.card.item.clone();
    let library = untrack(|| app.library_name(&item.library));
    let place: [(&str, &dyn std::fmt::Display); 1] = [("library", &library)];
    match what {
        // One notice is enough over the page where they are going to write.
        What::MyVersion if no_credit => {}
        What::MyVersion => app.toasts.done(tf("editor.mine.done_version", &place)),
        What::Copy => {
            let from = order.from.clone();
            app.toasts.done_with(
                tf("editor.mine.done_copy", &place),
                t("common.undo"),
                move || {
                    let (item, from) = (item.clone(), from.clone());
                    app.run_then(DeleteItem { item: item.clone() }, move |()| {
                        back_to(&item, from)
                    });
                },
            );
        }
        What::Move => {
            let from = order.from.clone();
            app.toasts.done_with(
                tf("editor.mine.done_move", &place),
                t("common.undo"),
                move || {
                    let (item, from) = (item.clone(), from.clone());
                    // First the original comes back: if it cannot, nothing is lost.
                    app.run_then(RestoreDeleted { item: from.clone() }, move |_| {
                        app.run_then(DeleteItem { item: item.clone() }, move |()| {
                            back_to(&item, from)
                        });
                    });
                },
            );
        }
    }
    if no_credit {
        app.toasts.careful(t("editor.mine.no_credit"), None);
    }
}

/// If what has just been undone is on the screen, its place is that of the original.
fn back_to(gone: &app_shared::ItemRef, original: app_shared::ItemRef) {
    let nav = app().nav;
    if let Route::Browse(browse) = nav.route_untracked()
        && browse.item.as_ref() == Some(gone)
    {
        nav.replace(Route::Browse(Browse {
            item: Some(original),
            sheet: None,
            ..browse
        }));
    }
}
