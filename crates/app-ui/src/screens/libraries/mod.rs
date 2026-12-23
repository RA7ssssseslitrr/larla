//! Every library of the person, the invitations that wait for an answer and the three ways to have one more.

pub mod cards;
pub mod door;
pub mod form;
mod invitations;
mod join;
pub mod link;
pub mod problem;
mod site;
pub mod words;

use std::cell::RefCell;

use app_shared::{LibraryInfo, SyncState};
use leptos::prelude::*;

use crate::i18n::{self, t};
use crate::icons::{Glyph, Icon};
use crate::nav::Route;
use crate::parts::{LibraryDot, Page, state_text};
use crate::state::app;
use crate::ui::{Go, Group, OfflineNote};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Adding {
    New,
    Link,
}

thread_local! {
    /// An address that waits for this screen to open.
    static WAITING: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// The next time that the libraries open, they begin by bringing the one of this address.
pub fn open_link(url: String) {
    WAITING.set(Some(url));
}

#[component]
pub fn Libraries() -> impl IntoView {
    let waiting = StoredValue::new(WAITING.take());
    let adding = RwSignal::new(waiting.with_value(Option::is_some).then_some(Adding::Link));
    let nav = app().nav;
    // «New library», from anywhere, comes here with its form already open.
    Effect::new(move |before: Option<bool>| {
        let new = nav.route() == Route::NewLibrary;
        if new {
            adding.set(Some(Adding::New));
        } else if before == Some(true) {
            adding.set(None);
        }
        new
    });
    let close = Callback::new(move |()| {
        adding.set(None);
        if nav.route_untracked() == Route::NewLibrary {
            nav.replace(Route::Libraries);
        }
    });
    view! {
        <Page title=t("sharing.libraries_title") text=t("sharing.libraries_text")>
            <OfflineNote text=t("sharing.offline_libraries") />
            <invitations::Invitations />
            <section class="group">
                <header class="group-head">
                    <h2>{t("sharing.add_title")}</h2>
                </header>
                <ul class="ways">
                    <li>
                        <button type="button" class="way" on:click=move |_| adding.set(Some(Adding::New))>
                            <Way icon=Icon::Plus title=t("sharing.add_new") text=t("sharing.add_new_text") />
                        </button>
                    </li>
                    <li>
                        <button type="button" class="way" on:click=move |_| adding.set(Some(Adding::Link))>
                            <Way icon=Icon::Link title=t("sharing.add_link") text=t("sharing.add_link_text") />
                        </button>
                    </li>
                    <li>
                        <Go to=Route::Import { library: None } class="way">
                            <Way icon=Icon::File title=t("sharing.add_file") text=t("sharing.add_file_text") />
                        </Go>
                    </li>
                </ul>
            </section>
            <Group title=t("sharing.yours")>
                {move || {
                    app().libraries.get().into_iter().map(|library| view! { <Line library /> }).collect_view()
                }}
            </Group>
        </Page>
        {move || match adding.get() {
            None => ().into_any(),
            Some(Adding::New) => view! { <form::NewLibrary on_close=close /> }.into_any(),
            Some(Adding::Link) => {
                let begin = waiting.try_update_value(Option::take).flatten();
                view! { <join::WithLink begin on_close=close /> }
            }.into_any(),
        }}
    }
}

#[component]
fn Way(icon: Icon, #[prop(into)] title: String, #[prop(into)] text: String) -> impl IntoView {
    view! {
        <span class="way-icon">
            <Glyph icon />
        </span>
        <span class="way-title">{title}</span>
        <span class="row-sub">{text}</span>
    }
}

#[component]
fn Line(library: LibraryInfo) -> impl IntoView {
    let state = state_text(&library).map(|text| {
        let (icon, look) = words::state_icon(&library.sync);
        // What is in order does not ask for attention.
        let calm = matches!(library.sync, SyncState::UpToDate { .. });
        view! {
            <span class="library-state" class:mood-warn=look class:turning=library.sync == SyncState::Syncing>
                {(!calm).then(|| view! { <Glyph icon /> })} <span>{text}</span>
            </span>
        }
    });
    view! {
        <Go to=Route::Library(library.id.clone()) class="row row-link library-row">
            <LibraryDot color=library.color.clone() />
            <span class="row-text">
                <span class="row-title">{i18n::library_name(&library)}</span>
                <span class="row-sub">{words::in_short(&library)}</span>
            </span>
            <span class="row-end">{state} <Glyph icon=Icon::ChevronRight /></span>
        </Go>
    }
}
