//! What came in, to go and see it or to undo it.

use std::collections::BTreeSet;

use app_shared::{DeleteItem, ItemRef, ItemsQuery, ListItems, Sort};
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::ItemKind;

use super::{Bringing, Step};
use crate::i18n::{self, t, tf, tn};
use crate::nav::{Filter, Route};
use crate::parts::{ItemLine, Page};
use crate::state::{app, ask};
use crate::transport::call;
use crate::ui::{Button, Group, Tone, when_ready};

/// How many are shown: for the rest there is the library.
const SHOWN: usize = 12;

#[component]
pub fn Done(bringing: Bringing, items: Vec<ItemRef>) -> impl IntoView {
    let app = app();
    let library = bringing.library.get_untracked();
    // The same text in two languages is one item.
    let items: Vec<ItemRef> = BTreeSet::from_iter(items.iter().map(|i| i.path.clone()))
        .into_iter()
        .map(|path| ItemRef {
            library: library.clone(),
            path,
        })
        .collect();
    let amount = items.len();
    let items = StoredValue::new(items);
    let undoing = RwSignal::new(false);
    let name = untrack(|| app.library_name(&library));

    let query = ItemsQuery {
        libraries: vec![library.clone()],
        kinds: ItemKind::ALL.to_vec(),
        lang: Some(i18n::lang()),
        sort: Sort::Newest,
        limit: 200,
        ..ItemsQuery::default()
    };
    let cards = ask(move || {
        app.follow_content();
        Some(ListItems {
            query: query.clone(),
        })
    });

    let see = Filter {
        sort: Sort::Newest,
        ..Filter::library(&library)
    };
    let see = move || match items.with_value(|i| (i.len(), i.first().cloned())) {
        (1, Some(item)) => app.nav.open(item),
        _ => app.nav.go(Route::browse(see.clone())),
    };
    let undo = move || {
        undoing.set(true);
        let library = library.clone();
        spawn_local(async move {
            let mut failure = None;
            for item in items.get_value() {
                if let Err(error) = call(DeleteItem { item }).await {
                    failure = Some(error);
                }
            }
            let _ = undoing.try_set(false);
            match failure {
                Some(error) => app.toasts.error(&error),
                None => {
                    app.toasts.done(tf(
                        "import.undone",
                        &[("library", &untrack(|| app.library_name(&library)))],
                    ));
                    bringing.go(Step::Ask);
                }
            }
        });
    };

    view! {
        <Page title=tn("import.done", amount as u32) text=tf("import.done_text", &[("library", &name)])>
            {when_ready(
                cards,
                move |page| {
                    let cards: Vec<_> = page
                        .items
                        .into_iter()
                        .filter(|card| items.with_value(|i| i.contains(&card.item)))
                        .take(SHOWN)
                        .collect();
                    let left = (amount.saturating_sub(cards.len())) as u32;
                    view! {
                        <Group>
                            <div class="item-lines">
                                {cards.into_iter().map(|card| view! { <ItemLine card /> }).collect_view()}
                            </div>
                        </Group>
                        {(left > 0).then(|| view! { <p class="muted">{tn("import.and_more", left)}</p> })}
                    }
                },
            )} <div class="import-after">
                <Button tone=Tone::Primary on_press=see>
                    {if amount == 1 { t("import.open") } else { tf("import.see", &[("library", &name)]) }}
                </Button>
                <Button
                    on_press=move || {
                        bringing.address.set(String::new());
                        bringing.go(Step::Ask);
                    }
                >
                    {t("import.another")}
                </Button>
                <Button tone=Tone::Quiet busy=undoing on_press=undo>
                    {t("import.undo")}
                </Button>
            </div>
        </Page>
    }
}
