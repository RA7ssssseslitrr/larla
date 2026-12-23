//! Put the item in one or more collections of its library, or in a new one made here. Each tick is done at once.

use std::collections::BTreeSet;

use app_shared::{
    ApiError, Collection, CollectionDraft, ErrorCode, ItemDetail, ItemRef, SaveCollection,
};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::i18n::{self, t, tf, tn};
use crate::icons::Icon;
use crate::nav::{ItemSheet, Route};
use crate::screens::collections::{save, with_or_without};
use crate::state::app;
use crate::transport::call;
use crate::ui::{
    Button, Checkbox, Dialog, DialogActions, DialogBody, ErrorNotice, Go, Group, Notice, Place,
    TextField, Tone,
};

#[component]
pub fn AddToCollection(detail: ItemDetail, #[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let app = app();
    let card = detail.card;
    let item = StoredValue::new(card.item);
    let library = Memo::new(move |_| app.library(&item.with_value(|i| i.library.clone())));
    let can_edit = Memo::new(move |_| library.with(|l| l.as_ref().is_some_and(|l| l.can_edit)));
    let making = Making::new(item);
    // Whoever wrote a name and says that it is done wants that collection too.
    let done = move || {
        if making.name.with_untracked(|n| n.trim().is_empty()) {
            on_close.run(());
        } else {
            making.make(move || on_close.run(()));
        }
    };
    view! {
        <Dialog title=t("item.add_to_collection") place=Place::Side on_close>
            {move || {
                let title = card.title.clone();
                let lang = card.lang;
                let about = view! { <p class="muted" lang=lang.as_str()>{title}</p> };
                if can_edit.get() {
                    let shared = move || library.with(|l| l.as_ref().is_some_and(|l| l.remote.is_some()));
                    view! {
                        <DialogBody>
                            {about} <Existing item />
                            {move || shared().then(|| view! { <p class="hint">{t("collections.shared")}</p> })}
                            <NewOne making />
                        </DialogBody>
                        <DialogActions>
                            <Button tone=Tone::Primary busy=making.busy on_press=done>
                                {t("common.done")}
                            </Button>
                        </DialogActions>
                    }
                        .into_any()
                } else {
                    let name = library.with(|l| l.as_ref().map(i18n::library_name).unwrap_or_default());
                    view! {
                        <DialogBody>
                            {about}
                            <Notice title=tf("collections.cannot_add", &[("library", &name)])>
                                <p>{t("collections.cannot_add_text")}</p>
                            </Notice>
                        </DialogBody>
                        <DialogActions>
                            <Button
                                tone=Tone::Primary
                                icon=Icon::MyVersion
                                on_press=move || app.nav.sheet(Some(ItemSheet::MyVersion))
                            >
                                {t("item.my_version")}
                            </Button>
                        </DialogActions>
                    }
                        .into_any()
                }
            }}
        </Dialog>
    }
}

/// The collections where it can go: those of its library.
fn of_library(item: &ItemRef) -> Vec<Collection> {
    app().collections.with(|all| {
        all.iter()
            .filter(|c| c.can_edit && c.library == item.library)
            .cloned()
            .collect()
    })
}

#[component]
fn Existing(item: StoredValue<ItemRef>) -> impl IntoView {
    let app = app();
    let all = Memo::new(move |_| item.with_value(of_library));
    // Those that are being saved: they are already seen as they will be.
    let changing = RwSignal::new(BTreeSet::<String>::new());
    let none = Memo::new(move |_| all.with(Vec::is_empty));
    let change = move |id: String, on: bool| {
        let Some(c) = all.with_untracked(|all| all.iter().find(|c| c.id == id).cloned()) else {
            return;
        };
        let items = item.with_value(|item| with_or_without(&c.items, item, on));
        let mine = Collection { items, ..c.clone() };
        changing.update(|all| {
            all.insert(id.clone());
        });
        spawn_local(async move {
            match save(c, mine).await {
                // The list of the program arrives by itself, but not before this answer in every system.
                Ok(saved) => app.collections.update(|all| {
                    if let Some(old) = all.iter_mut().find(|c| c.id == id) {
                        *old = saved.collection;
                    }
                }),
                Err(error) => app.toasts.error(&error.error()),
            }
            let _ = changing.try_update(|all| all.remove(&id));
        });
    };
    move || {
        if none.get() {
            return view! { <p>{t("collections.none_here")}</p> }.into_any();
        }
        view! {
            <Group>
                <ul>
                    <For each=move || all.get() key=|c| (c.id.clone(), c.name.clone()) let:c>
                        {
                            let id = StoredValue::new(c.id.clone());
                            let has = Memo::new(move |_| {
                                all.with(|all| {
                                    all.iter().any(|c| c.id == id.get_value() && item.with_value(|i| c.items.contains(i)))
                                })
                            });
                            let busy = Memo::new(move |_| changing.with(|all| id.with_value(|id| all.contains(id))));
                            view! {
                                <li class="tick">
                                    <Checkbox
                                        label=c.name.clone()
                                        // While it is saved, what was just chosen; if it fails, back to how it was.
                                        on=Signal::derive(move || has.get() != busy.get())
                                        disabled=busy
                                        on_change=move |on: bool| change(id.get_value(), on)
                                    />
                                    <Go
                                        to=Route::Collection(c.id.clone())
                                        class="text-link"
                                        label=tf("collections.open", &[("name", &c.name)])
                                    >
                                        {move || {
                                            all.with(|all| {
                                                let amount = all.iter().find(|c| c.id == id.get_value());
                                                tn("collections.count", amount.map_or(0, |c| c.items.len() as u32))
                                            })
                                        }}
                                    </Go>
                                </li>
                            }
                        }
                    </For>
                </ul>
            </Group>
        }
        .into_any()
    }
}

/// A new collection with the item already in it: only its name is needed.
#[derive(Clone, Copy)]
struct Making {
    item: StoredValue<ItemRef>,
    name: RwSignal<String>,
    busy: RwSignal<bool>,
    failure: RwSignal<Option<ApiError>>,
}

impl Making {
    fn new(item: StoredValue<ItemRef>) -> Self {
        Making {
            item,
            name: RwSignal::new(String::new()),
            busy: RwSignal::new(false),
            failure: RwSignal::new(None),
        }
    }

    /// `then`: what follows if it could be made and the sheet is still open.
    fn make(self, then: impl FnOnce() + 'static) {
        let Making { name, failure, .. } = self;
        if self.busy.get_untracked() {
            return;
        }
        let called = name.get_untracked().trim().to_owned();
        if called.is_empty() {
            return failure.set(Some(ApiError::new(ErrorCode::Invalid).field("name")));
        }
        self.busy.set(true);
        failure.set(None);
        let item = self.item.get_value();
        let draft = CollectionDraft {
            id: None,
            library: item.library.clone(),
            name: called.clone(),
            description: String::new(),
            items: vec![item],
            expected: None,
        };
        let toasts = app().toasts;
        spawn_local(async move {
            let answer = call(SaveCollection { draft }).await;
            let open = self.busy.try_set(false).is_none();
            match answer {
                Ok(_) => {
                    let _ = name.try_set(String::new());
                    toasts.done(tf("collections.made_with_it", &[("name", &called)]));
                    if open {
                        then();
                    }
                }
                Err(error) => {
                    let _ = failure.try_set(Some(error));
                }
            }
        });
    }
}

#[component]
fn NewOne(making: Making) -> impl IntoView {
    let Making {
        name,
        busy,
        failure,
        ..
    } = making;
    let make = Callback::from(move || making.make(|| {}));
    let about_name = |e: &ApiError| e.field.as_deref() == Some("name");
    view! {
        <div class="new-collection">
            <TextField
                label=t("collections.new")
                value=name
                max=library_core::manifest::MAX_NAME as u32
                error=Signal::derive(move || failure.get().filter(about_name).map(|e| i18n::error(&e)))
                on_enter=make
            />
            <Button busy on_press=make>
                {t("collections.make_with_it")}
            </Button>
        </div>
        {move || failure.get().filter(|e| !about_name(e)).map(|error| view! { <ErrorNotice error /> })}
    }
}
