//! The collection that is open: bringing it, and saving what is changed in it a moment after it is seen.
//!
//! The program tells of every change, also of the ones that are made here. So that nothing of ours looks like a change of
//! somebody else, it is saved one time after another, each time over what the program answered to the one before, and
//! what was asked for in the middle of it is asked for again.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use app_shared::{
    ApiError, ApiResult, Collection, ErrorCode, ItemCard, ItemRef, ItemsQuery, ListCollections,
    ListItems,
};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::ItemKind;

use super::join::join_items;
use super::order;
use super::saving::{Saved, save};
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::state::{Load, app};
use crate::transport::call;

/// What each answer brings at most.
const PAGE: u32 = 200;

/// What is saved and what is not. It outlives the page: what was changed just before leaving is saved too.
#[derive(Default)]
struct Keep {
    /// How the program has it.
    base: Option<Collection>,
    /// How the person leaves it, if it is not saved yet.
    mine: Option<Vec<ItemRef>>,
    saving: bool,
    /// Goes up when the person changes something and when it is saved: an answer asked for before does not know it.
    turn: u32,
}

#[derive(Clone, Copy)]
pub struct Open {
    /// `None`: there is none with that address.
    pub collection: RwSignal<Load<Option<Collection>>>,
    /// What it has now, also what is not saved yet.
    pub items: RwSignal<Vec<ItemRef>>,
    /// It could not be saved: what the person did is still on the screen.
    pub failure: RwSignal<Option<ApiError>>,
    cards: RwSignal<HashMap<ItemRef, ItemCard>>,
    keep: StoredValue<Rc<RefCell<Keep>>, LocalStorage>,
    asked: StoredValue<u32>,
    /// Where the list is drawn: the keyboard follows what goes and what comes back.
    pub node: NodeRef<html::Div>,
}

/// The whole collection with what a list shows of its items, however many there are.
async fn bring(id: &str) -> ApiResult<Option<(Collection, Vec<ItemCard>)>> {
    let all = call(ListCollections {}).await?;
    let Some(collection) = all.into_iter().find(|c| c.id == id) else {
        return Ok(None);
    };
    let mut cards = Vec::new();
    loop {
        let query = ItemsQuery {
            collection: Some(id.to_owned()),
            // Also the kinds that the person hid: they are in it, and moving the others must not lose them.
            kinds: ItemKind::ALL.to_vec(),
            lang: Some(i18n::lang()),
            offset: cards.len() as u32,
            limit: PAGE,
            ..ItemsQuery::default()
        };
        let page = call(ListItems { query }).await?;
        let last = page.items.is_empty();
        cards.extend(page.items);
        if last || cards.len() as u32 >= page.total {
            return Ok(Some((collection, cards)));
        }
    }
}

/// Saves until there is nothing new to save.
async fn save_all(keep: Rc<RefCell<Keep>>, open: Open) {
    loop {
        let (base, sent) = {
            let mut keep = keep.borrow_mut();
            let (Some(base), Some(sent)) = (keep.base.clone(), keep.mine.take()) else {
                keep.saving = false;
                break;
            };
            keep.saving = true;
            (base, sent)
        };
        let id = base.id.clone();
        let mine = Collection {
            items: sent.clone(),
            ..base.clone()
        };
        let answer = save(base, mine).await;
        let mut keep = keep.borrow_mut();
        keep.turn += 1;
        match answer {
            Ok(saved) => {
                // What was done while it was being saved was done over what the person saw, not over what is there now.
                if let Some(newer) = &mut keep.mine {
                    *newer = join_items(&sent, newer, &saved.collection.items).0;
                }
                keep.base = Some(saved.collection.clone());
                let now = keep.mine.clone();
                drop(keep);
                let to = saved.collection.id.clone();
                open.saved(saved, now);
                follow_name(&id, &to);
            }
            Err(error) => {
                keep.mine.get_or_insert(sent);
                keep.saving = false;
                drop(keep);
                open.not_saved(error.error());
                break;
            }
        }
    }
}

/// While nobody else has a collection, its address follows its name: the person goes on in it.
fn follow_name(before: &str, now: &str) {
    if before != now {
        app().nav.collection_renamed(before, now);
    }
}

impl Open {
    pub fn new(id: String) -> Open {
        let open = Open {
            collection: RwSignal::new(Load::Waiting),
            items: RwSignal::new(Vec::new()),
            failure: RwSignal::new(None),
            cards: RwSignal::new(HashMap::new()),
            keep: StoredValue::new_local(Rc::default()),
            asked: StoredValue::new(0),
            node: NodeRef::new(),
        };
        Effect::new(move |_| {
            app().follow_content();
            open.load(id.clone());
        });
        // What was changed in the last moment. If it is being saved now, that goes on by itself.
        on_cleanup(move || open.save());
        open
    }

    fn load(self, id: String) {
        self.asked.update_value(|n| *n += 1);
        let mine = self.asked.get_value();
        let Some(keep) = self.keep.try_get_value() else {
            return;
        };
        spawn_local(async move {
            loop {
                let turn = keep.borrow().turn;
                let answer = bring(&id).await;
                if self.asked.try_get_value() != Some(mine) {
                    return;
                }
                let pending = {
                    let keep = keep.borrow();
                    keep.saving || keep.mine.is_some()
                };
                if let Ok(Some((_, cards))) = &answer {
                    // Those that are gone stay known: taking one out can be undone.
                    let cards = cards.iter().map(|c| (c.item.clone(), c.clone()));
                    self.cards.update(|all| all.extend(cards));
                }
                if pending {
                    // Saving will find what others did, and the program tells of it when it ends.
                    return;
                }
                if keep.borrow().turn != turn {
                    continue;
                }
                return self.brought(answer.map(|a| a.map(|(collection, _)| collection)));
            }
        });
    }

    fn brought(self, answer: ApiResult<Option<Collection>>) {
        match answer {
            Ok(Some(collection)) => {
                self.keep
                    .with_value(|keep| keep.borrow_mut().base = Some(collection.clone()));
                self.items.set(collection.items.clone());
                self.failure.set(None);
                self.collection.set(Load::Ready(Some(collection)));
            }
            Ok(None) => self.collection.set(Load::Ready(None)),
            // What was already there stays: it can still be read and changed.
            Err(error) if self.as_saved().is_some() => app().toasts.error(&error),
            Err(error) => self.collection.set(Load::Failed(error)),
        }
    }

    /// `now`: what the person did while it was being saved, already with what the others did.
    fn saved(self, saved: Saved, now: Option<Vec<ItemRef>>) {
        let Saved {
            collection,
            joined,
            other_order,
        } = saved;
        let named = |key| tf(key, &[("name", &collection.name)]);
        if let Some(theirs) = other_order {
            let (id, mine) = (collection.id.clone(), collection.items.clone());
            let text = named("collections.both_ordered");
            app()
                .toasts
                .done_with(text, t("collections.use_theirs"), move || {
                    // Only the order: what was put in or taken out since then stays.
                    self.change_later(&id, |now| join_items(&mine, &theirs, now).0);
                });
        } else if joined {
            app().toasts.info(named("collections.joined"));
        }
        if self.items.try_get_untracked().is_none() {
            return;
        }
        self.items
            .set(now.unwrap_or_else(|| collection.items.clone()));
        self.failure.set(None);
        self.collection.set(Load::Ready(Some(collection)));
    }

    /// Somebody deleted it: with what the page has it can be made again. Anything else is tried again.
    fn not_saved(self, error: ApiError) {
        let gone = error.code == ErrorCode::NotFound;
        if self.failure.try_get_untracked().is_none() {
            // The person is in another screen by now.
            app().toasts.error(&error);
        } else if gone {
            self.collection.set(Load::Ready(None));
        } else {
            self.failure.set(Some(error));
        }
    }

    /// What it has, in order, as a list shows it.
    pub fn list(self) -> Vec<ItemCard> {
        self.items.with(|items| {
            self.cards
                .with(|cards| items.iter().filter_map(|i| cards.get(i).cloned()).collect())
        })
    }

    /// A text that has just been added: it is seen without waiting for the program.
    pub fn know(self, card: ItemCard) {
        self.cards.update(|all| {
            all.insert(card.item.clone(), card);
        });
    }

    /// The collection as the program has it.
    pub fn as_saved(self) -> Option<Collection> {
        self.keep
            .try_with_value(|keep| keep.borrow().base.clone())
            .flatten()
    }

    /// Moving something across ten places is one change, not ten.
    pub fn change(self, items: Vec<ItemRef>) {
        let turn = self.keep.try_with_value(|keep| {
            let mut keep = keep.borrow_mut();
            keep.mine = Some(items.clone());
            keep.turn += 1;
            keep.turn
        });
        let Some(turn) = turn else { return };
        self.items.set(items);
        dom::after(500, move || {
            let still = |keep: &Rc<RefCell<Keep>>| keep.borrow().turn == turn;
            if self.keep.try_with_value(still) == Some(true) {
                self.save();
            }
        });
    }

    /// From a notice, which stays when the person goes to another screen.
    fn change_later(self, id: &str, change: impl Fn(&[ItemRef]) -> Vec<ItemRef>) {
        if let Some(now) = self.items.try_get_untracked() {
            return self.change(change(&now));
        }
        let id = app().nav.collection_now(id);
        let now = app()
            .collections
            .with_untracked(|all| all.iter().find(|c| c.id == id).cloned());
        let Some(now) = now else {
            return app().toasts.error(&ErrorCode::NotFound.into());
        };
        let mine = Collection {
            items: change(&now.items),
            ..now.clone()
        };
        spawn_local(async move {
            if let Err(error) = save(now, mine).await {
                app().toasts.error(&error.error());
            }
        });
    }

    /// If it is already being saved, what is new goes after it.
    pub fn save(self) {
        let Some(keep) = self.keep.try_get_value() else {
            return;
        };
        let idle = {
            let keep = keep.borrow();
            keep.mine.is_some() && !keep.saving
        };
        if idle {
            spawn_local(save_all(keep, self));
        }
    }

    /// What had the keyboard is gone from the page. If the list is empty now, it goes to the button that fills it.
    fn focus_row(self, at: usize, what: &str) {
        let selector = format!(".sortable-row:nth-child({}) {what}, .empty .btn", at + 1);
        dom::next_frame(move || {
            if let Some(node) = self.node.try_get_untracked().flatten() {
                dom::focus_first(&node, &selector);
            }
        });
    }

    pub fn remove(self, card: &ItemCard) {
        let item = card.item.clone();
        let before = self.items.get_untracked();
        let (Some(at), Some(collection)) =
            (before.iter().position(|i| *i == item), self.as_saved())
        else {
            return;
        };
        self.change(order::with_or_without(&before, &item, false));
        // To the next one, so that several are taken out in a row.
        self.focus_row(
            at.min(before.len().saturating_sub(2)),
            ".collection-row .icon-btn",
        );
        let text = tf(
            "collections.removed",
            &[("title", &card.title), ("name", &collection.name)],
        );
        app().toasts.done_with(text, t("common.undo"), move || {
            self.change_later(&collection.id, |now| order::put_back(now, &item, at));
            if self.items.try_get_untracked().is_some() {
                self.focus_row(at, ".collection-link");
            }
        });
    }

    /// Its name was changed in its window. What was moved and is not saved yet goes on over how it is now.
    pub fn renamed(self, collection: Collection) {
        let (before, now) = self.keep.with_value(|keep| {
            let mut keep = keep.borrow_mut();
            keep.turn += 1;
            let before = keep.base.replace(collection.clone());
            let (id, items) = before.map(|c| (c.id, c.items)).unwrap_or_default();
            if let Some(mine) = &mut keep.mine {
                *mine = join_items(&items, mine, &collection.items).0;
            }
            (id, keep.mine.clone())
        });
        let id = collection.id.clone();
        self.items
            .set(now.unwrap_or_else(|| collection.items.clone()));
        self.collection.set(Load::Ready(Some(collection)));
        self.save();
        follow_name(&before, &id);
    }

    /// The collection as it is seen, which from now on is not saved again: it is about to be deleted, or it already was.
    pub fn let_go(self) -> Option<Collection> {
        let mut last = self.as_saved()?;
        last.items = self.items.get_untracked();
        self.keep.with_value(|keep| {
            let mut keep = keep.borrow_mut();
            keep.mine = None;
            keep.turn += 1;
        });
        Some(last)
    }
}
