//! Collections: texts that go together, in the order somebody chose. Each one lives in a library and is shared with it.

mod add;
mod form;
mod join;
mod one;
mod open;
mod order;
mod saving;

use app_shared::{Collection, LibraryInfo, ListCollections};
use leptos::prelude::*;

use self::form::CollectionForm;
pub use self::one::CollectionScreen;
pub(super) use self::order::with_or_without;
pub(super) use self::saving::save;
use crate::i18n::{self, t, tn};
use crate::icons::Icon;
use crate::nav::Route;
use crate::parts::Page;
use crate::state::{app, ask};
use crate::ui::{Button, EmptyState, Group, RowLink, Tone, when_ready};

#[component]
pub fn Collections() -> impl IntoView {
    let app = app();
    let collections = ask(move || {
        app.follow_content();
        Some(ListCollections {})
    });
    let making = RwSignal::new(false);
    let some = Memo::new(move |_| collections.with(|c| c.ready().is_some_and(|c| !c.is_empty())));
    let button = move || {
        view! {
            <Button tone=Tone::Primary icon=Icon::Plus on_press=move || making.set(true)>
                {t("collections.new")}
            </Button>
        }
    };
    view! {
        <Page
            title=t("collections.title")
            text=t("collections.text")
            actions=move || view! { {move || some.get().then(button)} }
        >
            {when_ready(
                collections,
                move |all| {
                    if all.is_empty() {
                        return view! {
                            <EmptyState
                                icon=Icon::Collection
                                title=t("collections.none")
                                text=t("collections.none_text")
                            >
                                {button()}
                            </EmptyState>
                        }
                            .into_any();
                    }
                    order::by_library(all, app.libraries.get())
                        .into_iter()
                        .map(|(library, own)| view! { <OfLibrary library own /> })
                        .collect_view()
                        .into_any()
                },
            )}
        </Page>
        {move || {
            making
                .get()
                .then(|| {
                    view! {
                        <CollectionForm
                            on_saved=move |(made,): (Collection,)| app.nav.go(Route::Collection(made.id))
                            on_close=move || making.set(false)
                        />
                    }
                })
        }}
    }
}

#[component]
fn OfLibrary(library: LibraryInfo, own: Vec<Collection>) -> impl IntoView {
    view! {
        <Group title=i18n::library_name(&library)>
            {own
                .into_iter()
                .map(|c| {
                    view! {
                        <RowLink
                            to=Route::Collection(c.id)
                            icon=Icon::Collection
                            title=c.name
                            text=Some(c.description).filter(|d| !d.trim().is_empty()).unwrap_or_default()
                            end=tn("collections.count", c.items.len() as u32)
                        />
                    }
                })
                .collect_view()}
        </Group>
    }
}
