//! Choosing the texts of a collection among those of its library. Each tick is done at once: there is nothing to
//! confirm, and taking it off undoes it.

use app_shared::{ItemCard, ItemsQuery, ListItems, Sort};
use leptos::prelude::*;
use library_core::ItemKind;

use super::open::Open;
use super::order::with_or_without;
use crate::i18n::{self, t, tn};
use crate::icons::Icon;
use crate::state::ask;
use crate::ui::{
    Button, Checkbox, Dialog, DialogActions, DialogBody, Group, Place, TextField, Tone, when_ready,
};

/// More than these are found by writing, not by looking.
const SHOWN: u32 = 50;

#[component]
pub fn AddTexts(
    open: Open,
    library: String,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let text = RwSignal::new(String::new());
    // It does not follow the changes of the library: ticking is one, and the list would be drawn again under the finger.
    let found = ask(move || {
        let text = text.get().trim().to_owned();
        Some(ListItems {
            query: ItemsQuery {
                sort: if text.is_empty() {
                    Sort::Title
                } else {
                    Sort::Best
                },
                text,
                libraries: vec![library.clone()],
                kinds: ItemKind::ALL.to_vec(),
                lang: Some(i18n::lang()),
                limit: SHOWN,
                ..ItemsQuery::default()
            },
        })
    });
    view! {
        <Dialog title=t("collections.add") place=Place::Side on_close>
            <DialogBody>
                <TextField
                    label=t("collections.search")
                    hide_label=true
                    placeholder=t("collections.search")
                    icon=Icon::Search
                    value=text
                />
                {when_ready(
                    found,
                    move |page| {
                        if page.items.is_empty() {
                            let nothing = if text.with_untracked(|t| t.trim().is_empty()) { "collections.search_empty" } else { "collections.search_nothing" };
                            return view! { <p class="muted">{t(nothing)}</p> }.into_any();
                        }
                        let more = page.total.saturating_sub(page.items.len() as u32);
                        view! {
                            <Group>
                                <ul>
                                    {page.items.into_iter().map(|card| view! { <Tick open card /> }).collect_view()}
                                </ul>
                            </Group>
                            {(more > 0).then(|| view! { <p class="muted">{tn("collections.search_more", more)}</p> })}
                        }
                            .into_any()
                    },
                )}
            </DialogBody>
            <DialogActions>
                <p class="collection-count muted" role="status">
                    {move || tn("collections.has", open.items.with(Vec::len) as u32)}
                </p>
                <Button tone=Tone::Primary on_press=on_close>
                    {t("common.done")}
                </Button>
            </DialogActions>
        </Dialog>
    }
}

#[component]
fn Tick(open: Open, card: ItemCard) -> impl IntoView {
    let item = card.item.clone();
    let on = Memo::new(move |_| open.items.with(|all| all.contains(&item)));
    let hint = i18n::kind(card.item.path.kind);
    let label = card.title.clone();
    let change = move |on: bool| {
        open.know(card.clone());
        let now = open.items.get_untracked();
        open.change(with_or_without(&now, &card.item, on));
    };
    view! {
        <li class="tick">
            <Checkbox label hint on on_change=change />
        </li>
    }
}
