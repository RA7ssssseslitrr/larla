//! Send an item to a library that the person cannot change: whoever looks after it reads it and decides.

mod before;
mod form;
mod found;
mod logic;

use std::cell::RefCell;
use std::collections::HashMap;

use app_shared::{CopyItem, CopyItemOrder, ItemDetail, ItemRef, Proposal};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use self::before::{Keys, Origins, PersonalData, Unread};
use self::form::Form;
use self::found::{Found, bring};
use self::logic::{Checked, Target, Way, many_readers, targets};
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::nav::Route;
use crate::parts::LibraryDot;
use crate::screens::proposals::name_of;
use crate::state::app;
use crate::transport::call;
use crate::ui::*;

/// What the person wrote and chose. It stays while the program is open: going to complete the item and coming back does
/// not lose it.
#[derive(Clone, Debug, Default, PartialEq)]
struct Written {
    to: Option<String>,
    message: String,
    /// Add it as another one, although it is a version of one of that library.
    apart: bool,
}

thread_local! {
    static WRITTEN: RefCell<HashMap<ItemRef, Written>> = RefCell::new(HashMap::new());
}

fn remember(item: &ItemRef, written: Option<Written>) {
    WRITTEN.with_borrow_mut(|all| match written {
        Some(written) => all.insert(item.clone(), written),
        None => all.remove(item),
    });
}

#[component]
pub fn Propose(detail: ItemDetail, #[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let app = app();
    let item = detail.card.item.clone();
    let written = RwSignal::new(
        WRITTEN
            .with_borrow(|all| all.get(&item).cloned())
            .unwrap_or_default(),
    );
    let sent = RwSignal::new(None::<Proposal>);
    {
        let item = item.clone();
        Effect::new(move |_| {
            let written = written.get();
            remember(&item, sent.with(Option::is_none).then_some(written));
        });
    }
    let places = {
        let (item, original) = (item.clone(), detail.original.clone());
        Memo::new(move |_| {
            let online = app
                .info
                .with(|i| i.as_ref().is_some_and(|i| i.community_online));
            app.libraries
                .with(|all| targets(&item, original.as_ref(), all, online))
        })
    };
    // The one that was chosen, if it is still there, or the first one.
    let target = Memo::new(move |_| {
        let chosen = written.with(|w| w.to.clone());
        places.with(|all| {
            all.iter()
                .find(|p| Some(&p.library.id) == chosen.as_ref())
                .or_else(|| all.first())
                .cloned()
        })
    });
    let texts = checked(&detail);
    let found = {
        let original = detail.original.as_ref().map(|o| o.library.clone());
        let to = Memo::new(move |_| {
            let Target { library, way } = target.get()?;
            let is_there = original.as_ref() == Some(&library.id);
            let improves = way == Way::Propose && is_there && !written.with(|w| w.apart);
            Some((library.id, improves))
        });
        Found::of(&item, to, texts)
    };
    let title = t("item.propose");
    view! {
        <Dialog title place=Place::Side on_close>
            {move || {
                if let Some(proposal) = sent.get() {
                    return view! { <Sent proposal on_close /> }.into_any();
                }
                let detail = detail.clone();
                match target.get() {
                    None => view! { <Nowhere on_close /> }.into_any(),
                    Some(Target { library, way: Way::Copy }) => {
                        view! {
                            <Direct
                                item=detail.card.item
                                can_edit=detail.can_edit
                                library
                                found
                                on_close
                            >
                                <Where places target written />
                            </Direct>
                        }
                            .into_any()
                    }
                    Some(Target { library, way: Way::Propose }) => {
                        view! {
                            <Form detail library texts found written on_sent=move |p| sent.set(Some(p)) on_close>
                                <Where places target written />
                            </Form>
                        }
                            .into_any()
                    }
                }
            }}
        </Dialog>
    }
}

/// The checks of the item in each of its languages: a library receives them all.
fn checked(detail: &ItemDetail) -> RwSignal<Vec<Checked>> {
    let texts = RwSignal::new(vec![Checked::of(detail)]);
    let item = StoredValue::new(detail.card.item.clone());
    let mut others = detail.card.langs.clone();
    others.retain(|lang| *lang != detail.card.lang);
    spawn_local(bring(item, texts, others));
    texts
}

/// Which library. With only one there is nothing to choose.
#[component]
fn Where(
    places: Memo<Vec<Target>>,
    target: Memo<Option<Target>>,
    written: RwSignal<Written>,
) -> impl IntoView {
    move || {
        let all = places.get();
        if all.len() < 2 {
            return all.into_iter().next().map(|only| {
                view! {
                    <div class="propose-to">
                        <span class="field-label">{t("proposals.to_library")}</span>
                        <p class="library-line">
                            <LibraryDot color=only.library.color.clone() />
                            {i18n::library_name(&only.library)}
                        </p>
                    </div>
                }
                .into_any()
            });
        }
        let options: Vec<(String, String)> = all
            .iter()
            .map(|p| (p.library.id.clone(), i18n::library_name(&p.library)))
            .collect();
        let value = Signal::derive(move || {
            target.with(|t| t.as_ref().map(|t| t.library.id.clone()).unwrap_or_default())
        });
        Some(
            view! {
                <Select
                    label=t("proposals.to_library")
                    value
                    options
                    on_change=move |id: String| written.update(|w| w.to = Some(id))
                />
            }
            .into_any(),
        )
    }
}

/// No library of this computer receives proposals.
#[component]
fn Nowhere(#[prop(into)] on_close: Callback<()>) -> impl IntoView {
    view! {
        <DialogBody>
            <EmptyState
                icon=Icon::Library
                title=t("proposals.nowhere_title")
                text=t("proposals.nowhere_text")
            >
                <Button tone=Tone::Primary on_press=|| app().nav.go(Route::Libraries)>
                    {t("proposals.nowhere_open")}
                </Button>
            </EmptyState>
        </DialogBody>
        <DialogActions>
            <Button on_press=on_close>{t("common.cancel")}</Button>
        </DialogActions>
    }
}

/// The person can write there: asking for permission would be asking themselves.
#[component]
fn Direct(
    item: ItemRef,
    can_edit: bool,
    library: app_shared::LibraryInfo,
    found: Found,
    #[prop(into)] on_close: Callback<()>,
    children: Children,
) -> impl IntoView {
    let app = app();
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<app_shared::ApiError>);
    let name = i18n::library_name(&library);
    let text = tf("proposals.direct_text", &[("library", &name)]);
    let readers = many_readers(&library, "proposals.direct_public");
    let personal = view! {
        <PersonalData found library=library.clone() item=item.clone() can_edit />
    };
    let unread = view! { <Unread found item=item.clone() /> };
    let allowed = RwSignal::new(Vec::new());
    // Once there, a key would stop everything else of that library from being sent.
    let waits = Memo::new(move |_| {
        if !found.unread().is_empty() {
            Some("proposals.waits_read")
        } else if found.has_a_key(allowed) {
            Some("proposals.waits_keys")
        } else {
            None
        }
    });
    let copy = move || {
        busy.set(true);
        error.set(None);
        let order = CopyItemOrder {
            copy: CopyItem {
                from: item.clone(),
                to_library: library.id.clone(),
                as_my_version: false,
                remove_original: false,
            },
        };
        let name = name.clone();
        let from = item.clone();
        let known = untrack(move || found.is_known());
        spawn_local(async move {
            // The button was pressed before the first answer: it may say that something is in the way.
            if !known {
                found.look().await;
                if waits.try_get_untracked() != Some(None) {
                    let _ = busy.try_set(false);
                    return;
                }
            }
            let answer = call(order).await;
            let closed = busy.try_set(false).is_some();
            match answer {
                Ok(copied) => {
                    let place = copied.card.item;
                    app.toasts.done_with(
                        tf("proposals.direct_done", &[("library", &name)]),
                        t("proposals.direct_open"),
                        move || app.nav.open(place.clone()),
                    );
                    remember(&from, None);
                    if !closed {
                        on_close.run(());
                    }
                }
                Err(failure) if closed => app.toasts.error(&failure),
                Err(failure) => {
                    // An AI wrote in it after the sheet was opened: it is here now, to be read.
                    if failure.field.as_deref() == Some("by_ai") {
                        found.read_again().await;
                    }
                    if waits.try_get_untracked() == Some(None) {
                        error.set(Some(failure));
                    }
                }
            }
        });
    };
    view! {
        <DialogBody>
            {children()} <Notice icon=Icon::Check>
                <p>{text}</p>
                {readers.map(|readers| view! { <p>{readers}</p> })}
            </Notice>
            {unread}
            <Keys found allowed />
            {personal}
            <Origins found />
            {move || error.get().map(|error| view! { <ErrorNotice error /> })}
        </DialogBody>
        <DialogActions>
            {move || waits.get().map(|key| view! { <p class="propose-waits">{t(key)}</p> })}
            <Button on_press=on_close>{t("common.cancel")}</Button>
            <Button tone=Tone::Primary busy disabled=move || waits.get().is_some() on_press=copy>
                {t("proposals.direct_button")}
            </Button>
        </DialogActions>
    }
}

/// It left. What will happen now, and where to follow it.
#[component]
fn Sent(proposal: Proposal, #[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let app = app();
    let name = name_of(&proposal.library);
    let to = Route::Proposal(proposal.library, proposal.number);
    let title = NodeRef::<html::Div>::new();
    dom::next_frame(move || {
        if let Some(title) = title.try_get_untracked().flatten() {
            let _ = title.focus();
        }
    });
    view! {
        <DialogBody>
            <div class="propose-sent" role="status" tabindex="-1" node_ref=title>
                <EmptyState
                    icon=Icon::Check
                    title=t("proposals.sent_title")
                    text=tf("proposals.sent_text", &[("library", &name)])
                />
            </div>
        </DialogBody>
        <DialogActions>
            <Button on_press=on_close>{t("common.close")}</Button>
            <Button tone=Tone::Primary on_press=move || app.nav.go(to.clone())>
                {t("proposals.sent_open")}
            </Button>
        </DialogActions>
    }
}
