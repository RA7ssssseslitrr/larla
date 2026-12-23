//! A list of items —a library, a kind, the favourites, a search— and, beside it, the one that is open.

use app_shared::{Facets, ItemCard, ItemsPage, ItemsQuery, LibraryInfo, ListItems, ListView, Sort};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::{ItemKind, Level};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use super::detail::ItemView;
use super::libraries::words::closed;
use super::shell::{in_order, list_title, open_library};
use crate::dom;
use crate::i18n::{self, t, tn};
use crate::icons::{Icon, of_category, of_kind};
use crate::nav::{Browse, Filter, Route};
use crate::parts::{ItemLine, ItemTableRow, ItemTile, item_columns};
use crate::state::{Load, app};
use crate::transport::call;
use crate::ui::{
    Align, Button, Divider, EmptyState, ErrorNotice, Go, IconButton, Menu, MenuItem, Popover,
    RemovableChip, Segment, Segmented, Skeleton, Switch, Table, ToggleChip, Tone,
};

const PAGE: u32 = 60;
const LIST_MIN: u16 = 280;
const LIST_MAX: u16 = 560;
const LIST_FIRST: u16 = 380;

#[component]
pub fn BrowseScreen() -> impl IntoView {
    let app = app();
    let browse = Memo::new(move |_| match app.nav.route() {
        Route::Browse(browse) => browse,
        _ => Browse::default(),
    });
    let filter = Memo::new(move |_| browse.with(|b| b.filter.clone()));
    let open = Memo::new(move |_| browse.with(|b| b.item.clone()));
    let sheet = Memo::new(move |_| browse.with(|b| b.sheet));
    let view = Memo::new(move |_| app.settings.with(|s| s.layout.view));
    let width = Memo::new(move |_| {
        app.settings
            .with(|s| s.layout.list_width)
            .clamp(LIST_MIN, LIST_MAX)
    });
    let some_open = Memo::new(move |_| open.with(Option::is_some));
    let pieces = Pieces::new();
    let some_to_choose = Memo::new(move |_| pieces.items.with(|all| !all.is_empty()));

    view! {
        <div
            class="browse"
            class:browse-split=move || view.get() == ListView::List
            class:has-item=move || some_open.get()
            style:--list=move || format!("{}px", width.get())
        >
            <div class="list-pane">
                <ItemList pieces filter open view />
            </div>
            <Divider
                label=t("library.list_width")
                value=width
                min=LIST_MIN
                max=LIST_MAX
                first=LIST_FIRST
                on_change=move |w| app.change_settings(|s| s.layout.list_width = w)
            />
            <div class="detail-pane">
                {move || {
                    if some_open.get() {
                        let item = Signal::derive(move || open.get());
                        view! { <ItemView item sheet /> }.into_any()
                    } else {
                        some_to_choose
                            .get()
                            .then(|| {
                                view! {
                                    <EmptyState
                                        icon=Icon::Prompt
                                        title=t("library.choose_one")
                                        text=t("library.choose_one_text")
                                    />
                                }
                            })
                            .into_any()
                    }
                }}
            </div>
        </div>
    }
}

/// What has arrived of a list that is brought in pieces.
#[derive(Clone, Copy)]
struct Pieces {
    items: RwSignal<Vec<ItemCard>>,
    total: RwSignal<u32>,
    facets: RwSignal<Facets>,
    state: RwSignal<Load<()>>,
    more: RwSignal<bool>,
    turn: StoredValue<u32>,
}

impl Pieces {
    fn new() -> Pieces {
        Pieces {
            items: RwSignal::new(Vec::new()),
            total: RwSignal::new(0),
            facets: RwSignal::new(Facets::default()),
            state: RwSignal::new(Load::Waiting),
            more: RwSignal::new(false),
            turn: StoredValue::new(0),
        }
    }

    /// From the start. `limit` is as much as was already there, so that a change does not send the person to the top.
    fn load(self, query: ItemsQuery) {
        self.turn.update_value(|n| *n += 1);
        let mine = self.turn.get_value();
        spawn_local(async move {
            let answer = call(ListItems { query }).await;
            if self.turn.try_get_value() != Some(mine) {
                return;
            }
            match answer {
                Ok(ItemsPage {
                    items,
                    total,
                    facets,
                }) => {
                    self.items.set(items);
                    self.total.set(total);
                    self.facets.set(facets);
                    self.state.set(Load::Ready(()));
                }
                Err(error) => self.state.set(Load::Failed(error)),
            }
            self.more.set(false);
        });
    }

    fn load_more(self, query: ItemsQuery) {
        let have = self.items.with_untracked(Vec::len) as u32;
        if self.more.get_untracked() || have >= self.total.get_untracked() {
            return;
        }
        self.more.set(true);
        let mine = self.turn.get_value();
        spawn_local(async move {
            let answer = call(ListItems {
                query: ItemsQuery {
                    offset: have,
                    limit: PAGE,
                    ..query
                },
            })
            .await;
            if self.turn.try_get_value() != Some(mine) {
                return;
            }
            match answer {
                Ok(page) => self.items.update(|all| {
                    // Something may have been added meanwhile, and an item cannot be twice in the list.
                    all.extend(
                        page.items
                            .into_iter()
                            .filter(|n| !all.iter().any(|a| a.item == n.item))
                            .collect::<Vec<_>>(),
                    );
                }),
                Err(error) => app().toasts.error(&error),
            }
            self.more.set(false);
        });
    }
}

#[component]
fn ItemList(
    pieces: Pieces,
    filter: Memo<Filter>,
    open: Memo<Option<app_shared::ItemRef>>,
    view: Memo<ListView>,
) -> impl IntoView {
    let app = app();
    let scroll = NodeRef::<html::Div>::new();
    let query = move || {
        filter.with(|f| f.query(app.lang(), !app.settings.with(|s| s.layout.other_languages)))
    };

    let before = StoredValue::new(None::<ItemsQuery>);
    Effect::new(move |_| {
        app.follow_content();
        let query = query();
        let same = before.with_value(|b| b.as_ref() == Some(&query));
        before.set_value(Some(query.clone()));
        let have = pieces.items.with_untracked(Vec::len) as u32;
        let limit = if same { have.clamp(PAGE, 200) } else { PAGE };
        if !same && let Some(scroll) = scroll.get_untracked() {
            scroll.set_scroll_top(0);
        }
        pieces.load(ItemsQuery { limit, ..query });
    });
    let more = move || pieces.load_more(untrack(query));
    let mixed = Memo::new(move |_| {
        filter.with(|f| f.libraries.len() != 1) && app.libraries.with(|l| l.len() > 1)
    });

    // The arrows go from one item to the next and open it, like in a mail program.
    let arrows = move |event: web_sys::KeyboardEvent| {
        let step: isize = match event.key().as_str() {
            "ArrowDown" => 1,
            "ArrowUp" => -1,
            _ => return,
        };
        let Some(root) = scroll.get_untracked() else {
            return;
        };
        let links = dom::all(&root, ".cover-link");
        let active = document().active_element();
        let Some(now) = links
            .iter()
            .position(|l| active.as_ref().is_some_and(|a| l.is_same_node(Some(a))))
        else {
            return;
        };
        let Some(next) = now.checked_add_signed(step).and_then(|to| links.get(to)) else {
            return;
        };
        event.prevent_default();
        let _ = next.focus();
        dom::scroll_to_see(next);
        if view.get_untracked() == ListView::List
            && let Some(href) = next.get_attribute("href")
        {
            app.nav.replace(Route::from_hash(&href));
        }
    };

    view! {
        <ListHead filter pieces view />
        <div class="list-scroll" node_ref=scroll on:keydown=arrows>
            {move || match pieces.state.get() {
                Load::Waiting => view! { <Skeleton rows=8 /> }.into_any(),
                Load::Failed(error) => {
                    view! { <ErrorNotice error retry=move || pieces.load(ItemsQuery { limit: PAGE, ..untrack(query) }) /> }
                        .into_any()
                }
                Load::Ready(()) if pieces.items.with(Vec::is_empty) => view! { <NothingHere filter /> }.into_any(),
                Load::Ready(()) => {
                    let key = |card: &ItemCard| {
                        // Drawn again when something that is seen of it changes. Saying that a text of an AI is fine
                        // changes only its mark.
                        let marks = (card.has_warnings, card.written_by_ai);
                        (card.item.clone(), card.lang, card.updated_at, card.favorite, card.used, card.title.clone(), marks)
                    };
                    let items = pieces.items;
                    let list = match view.get() {
                        ListView::List => {
                            view! {
                                <div class="item-lines">
                                    <For each=move || items.get() key=key let:card>
                                        {
                                            let item = card.item.clone();
                                            let current = Memo::new(move |_| open.with(|o| o.as_ref() == Some(&item)));
                                            view! { <ItemLine card current show_library=mixed /> }
                                        }
                                    </For>
                                </div>
                            }
                                .into_any()
                        }
                        ListView::Cards => {
                            view! {
                                <div class="item-tiles">
                                    <For each=move || items.get() key=key let:card>
                                        <ItemTile card show_library=mixed />
                                    </For>
                                </div>
                            }
                                .into_any()
                        }
                        ListView::Table => {
                            view! {
                                <Table label=list_title(&filter.get_untracked()) columns=item_columns()>
                                    <For each=move || items.get() key=key let:card>
                                        <ItemTableRow card />
                                    </For>
                                </Table>
                            }
                                .into_any()
                        }
                    };
                    view! {
                        {list}
                        {move || {
                            (pieces.items.with(Vec::len) < pieces.total.get() as usize)
                                .then(|| view! { <More on_near=more busy=pieces.more /> })
                        }}
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

/// The end of what has arrived: getting near brings more, and so does pressing it.
#[component]
fn More(#[prop(into)] on_near: Callback<()>, #[prop(into)] busy: Signal<bool>) -> impl IntoView {
    let node = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        let Some(node) = node.get() else { return };
        let near = Closure::<dyn Fn(js_sys::Array)>::new(move |entries: js_sys::Array| {
            let seen = entries.iter().any(|e| {
                e.unchecked_into::<web_sys::IntersectionObserverEntry>()
                    .is_intersecting()
            });
            if seen {
                on_near.try_run(());
            }
        });
        let options = web_sys::IntersectionObserverInit::new();
        options.set_root_margin("800px");
        let made = web_sys::IntersectionObserver::new_with_options(
            near.as_ref().unchecked_ref(),
            &options,
        );
        if let Ok(observer) = made {
            observer.observe(&node);
            let kept = StoredValue::new_local((observer, near));
            on_cleanup(move || {
                kept.try_update_value(|(observer, _)| observer.disconnect());
            });
        }
    });
    view! {
        <div class="more" node_ref=node>
            <Button tone=Tone::Quiet busy on_press=on_near>
                {t("library.more")}
            </Button>
        </div>
    }
}

#[component]
fn NothingHere(filter: Memo<Filter>) -> impl IntoView {
    let now = filter.get_untracked();
    let new = || {
        app().nav.go(Route::NewItem {
            kind: None,
            library: None,
        })
    };
    // Its texts may be there: what fails is opening it.
    if let [only] = now.libraries.as_slice()
        && untrack(|| app().library(only)).is_some_and(|l| closed(&l))
    {
        let to = Route::Library(only.clone());
        return view! {
            <EmptyState icon=Icon::Warning title=t("sharing.closed_title") text=t("errors.folder")>
                <Go to class="btn btn-primary">
                    {t("proposals.see_library")}
                </Go>
            </EmptyState>
        }
        .into_any();
    }
    if now.favorites && now == Filter::favorites() {
        return view! { <EmptyState icon=Icon::Star title=t("library.no_favorites") text=t("library.no_favorites_text") /> }
            .into_any();
    }
    // Nobody searched for anything: that kind is only a place where there is nothing yet.
    if let [kind] = now.kinds[..]
        && now
            == (Filter {
                libraries: now.libraries.clone(),
                sort: now.sort,
                ..Filter::kind(kind)
            })
    {
        return view! { <NoneOfKind kind libraries=now.libraries /> }.into_any();
    }
    let narrowed = !now.text.trim().is_empty()
        || Filter {
            libraries: vec![],
            ..now.clone()
        } != Filter::default();
    if narrowed {
        // Only who wrote words can write others.
        let other_words = (!now.text.trim().is_empty()).then(|| t("library.nothing_found_text"));
        return view! {
            <EmptyState icon=Icon::Search title=t("library.nothing_found") nostrip:text=other_words>
                <Button on_press=move || {
                    let libraries = now.libraries.clone();
                    app().nav.go(Route::browse(Filter { libraries, ..Filter::default() }))
                }>{t("library.clear_filters")}</Button>
            </EmptyState>
        }
        .into_any();
    }
    view! {
        <EmptyState icon=Icon::Library title=t("library.empty") text=t("library.empty_text")>
            <Button tone=Tone::Primary icon=Icon::Plus on_press=new>
                {t("library.write_first")}
            </Button>
            <Button icon=Icon::Import on_press=|| app().nav.go(Route::Import { library: None })>
                {t("common.import")}
            </Button>
        </EmptyState>
    }
    .into_any()
}

/// What that kind is, and how to have the first one.
#[component]
fn NoneOfKind(
    kind: ItemKind,
    /// Where it was looked for; in none, everywhere.
    libraries: Vec<String>,
) -> impl IntoView {
    let library = untrack(open_library);
    let can_write = libraries.is_empty() || library.is_some();
    view! {
        <EmptyState icon=of_kind(kind) title=t("library.empty") text=i18n::kind_help(kind)>
            {if can_write {
                view! {
                    <Button
                        tone=Tone::Primary
                        icon=Icon::Plus
                        on_press=move || {
                            app().nav.go(Route::NewItem { kind: Some(kind), library: library.clone() })
                        }
                    >
                        {t("library.write_first")}
                    </Button>
                }
                    .into_any()
            } else {
                view! {
                    <Button on_press=move || {
                        let libraries = libraries.clone();
                        app().nav.go(Route::browse(Filter { libraries, ..Filter::default() }))
                    }>{t("library.clear_filters")}</Button>
                }
                    .into_any()
            }}
        </EmptyState>
    }
}

// ── Title, order and filters ────────────────────────────────────────────────────────────────────────────

#[component]
fn ListHead(filter: Memo<Filter>, pieces: Pieces, view: Memo<ListView>) -> impl IntoView {
    let app = app();
    let nav = app.nav;
    let only_library = Memo::new(move |_| {
        let one = filter.with(|f| {
            if let [one] = f.libraries.as_slice() {
                Some(one.clone())
            } else {
                None
            }
        });
        one.and_then(|id| app.library(&id))
    });
    view! {
        <header class="list-head">
            <div class="list-title">
                <h1>{move || filter.with(list_title)}</h1>
                {move || {
                    only_library
                        .get()
                        .map(|library| {
                            view! {
                                <IconButton
                                    icon=Icon::Info
                                    label=t("library.about_library")
                                    on_press=move || nav.go(Route::Library(library.id.clone()))
                                />
                            }
                        })
                }}
                {move || {
                    filter
                        .with(|f| f.collection.clone())
                        .map(|id| {
                            view! {
                                <IconButton
                                    icon=Icon::Edit
                                    label=t("collections.manage")
                                    on_press=move || nav.go(Route::Collection(id.clone()))
                                />
                            }
                        })
                }}
            </div>
            <div class="list-tools">
                <span class="list-count" role="status">
                    {move || {
                        // Of one that does not open, nobody has counted them.
                        let is_closed = only_library.with(|l| l.as_ref().is_some_and(closed));
                        pieces
                            .state
                            .with(|s| s.ready().filter(|()| !is_closed).map(|()| tn("library.items", pieces.total.get())))
                    }}
                </span>
                <Segmented
                    label=t("library.view")
                    value=view
                    options=vec![
                        Segment::icon(ListView::List, Icon::ViewList, t("library.view_list")),
                        Segment::icon(ListView::Cards, Icon::ViewCards, t("library.view_cards")),
                        Segment::icon(ListView::Table, Icon::ViewTable, t("library.view_table")),
                    ]
                    on_change=move |view| app.change_settings(|s| s.layout.view = view)
                />
                <Menu
                    label=t("library.sort")
                    icon=Icon::Sort
                    icon_only=true
                    align=Align::End
                    items=move || {
                        let now = filter.with_untracked(|f| f.sort);
                        [
                            (Sort::Best, "library.sort_best"),
                            (Sort::Title, "library.sort_title"),
                            (Sort::Newest, "library.sort_newest"),
                            (Sort::MostUsed, "library.sort_used"),
                        ]
                            .into_iter()
                            .map(|(sort, name)| MenuItem::option(sort == now, t(name), move || nav.filter(|f| f.sort = sort)))
                            .collect::<Vec<_>>()
                    }
                />
                <Popover
                    label=t("library.filters")
                    icon=Icon::Filter
                    icon_only=true
                    content=move || view! { <Filters filter facets=pieces.facets /> }
                />
            </div>
            <ActiveFilters filter />
        </header>
    }
}

fn toggle<T: PartialEq>(list: &mut Vec<T>, value: T, on: bool) {
    list.retain(|v| *v != value);
    if on {
        list.push(value);
    }
}

/// Everything a list can be narrowed by, with how many would be left.
/// One thing to filter by: how it is kept in the filter, how it is called and how many items it would leave.
#[derive(Clone, PartialEq)]
struct Choice {
    id: String,
    name: String,
    icon: Option<Icon>,
    count: u32,
}

#[component]
fn Filters(filter: Memo<Filter>, facets: RwSignal<Facets>) -> impl IntoView {
    let nav = app().nav;
    let count = |list: &[app_shared::Facet], value: &str| {
        list.iter()
            .find(|x| x.value == value)
            .map_or(0, |x| x.count)
    };
    let kinds = Signal::derive(move || {
        let list = facets.with(|f| f.kinds.clone());
        let name = |k: ItemKind| Choice {
            id: k.to_string(),
            name: i18n::kinds(k),
            icon: Some(of_kind(k)),
            count: count(&list, k.as_str()),
        };
        app().kinds().into_iter().map(name).collect()
    });
    let libraries = Signal::derive(move || {
        let list = facets.with(|f| f.libraries.clone());
        app().libraries.with(|all| {
            let name = |l: &LibraryInfo| Choice {
                id: l.id.clone(),
                name: i18n::library_name(l),
                icon: None,
                count: count(&list, &l.id),
            };
            all.iter().map(name).collect()
        })
    });
    let categories = Signal::derive(move || {
        let name = |(id, count): (String, u32)| Choice {
            name: i18n::category(&id),
            icon: Some(of_category(&id)),
            count,
            id,
        };
        facets
            .with(|f| in_order(&f.categories))
            .into_iter()
            .map(name)
            .collect()
    });
    let levels = Signal::derive(move || {
        let list = facets.with(|f| f.levels.clone());
        let name = |l: &Level| Choice {
            id: l.to_string(),
            name: i18n::level(*l),
            icon: None,
            count: count(&list, l.as_str()),
        };
        Level::ALL.iter().map(name).collect()
    });
    let tags = Signal::derive(move || {
        let name = |f: &app_shared::Facet| Choice {
            id: f.value.clone(),
            name: f.value.clone(),
            icon: None,
            count: f.count,
        };
        facets.with(|f| f.tags.iter().take(16).map(name).collect())
    });
    view! {
        <div class="filters">
            <FilterGroup
                filter
                title=t("common.kinds_title")
                choices=kinds
                on=|f, id| f.kinds.iter().any(|k| k.as_str() == id)
                change=|f, id, on| {
                    if let Ok(kind) = id.parse() {
                        toggle(&mut f.kinds, kind, on);
                    }
                }
            />
            <FilterGroup
                filter
                title=t("common.libraries")
                choices=libraries
                on=|f, id| f.libraries.iter().any(|l| l == id)
                change=|f, id, on| toggle(&mut f.libraries, id.to_owned(), on)
            />
            <FilterGroup
                filter
                title=t("common.categories")
                choices=categories
                on=|f, id| f.categories.iter().any(|c| c == id)
                change=|f, id, on| toggle(&mut f.categories, id.to_owned(), on)
            />
            <FilterGroup
                filter
                title=t("common.level_title")
                choices=levels
                on=|f, id| f.levels.iter().any(|l| l.as_str() == id)
                change=|f, id, on| {
                    if let Ok(level) = id.parse() {
                        toggle(&mut f.levels, level, on);
                    }
                }
            />
            <FilterGroup
                filter
                title=t("common.tags")
                choices=tags
                on=|f, id| f.tags.iter().any(|t| t == id)
                change=|f, id, on| toggle(&mut f.tags, id.to_owned(), on)
            />
            <Switch
                label=t("library.only_favorites")
                on=Signal::derive(move || filter.with(|f| f.favorites))
                on_change=move |on: bool| nav.filter(|f| f.favorites = on)
            />
        </div>
    }
}

/// The chips stay in their place while the amounts change, so that the keyboard does not lose the one it is on.
#[component]
fn FilterGroup(
    filter: Memo<Filter>,
    title: String,
    choices: Signal<Vec<Choice>>,
    on: fn(&Filter, &str) -> bool,
    change: fn(&mut Filter, &str, bool),
) -> impl IntoView {
    // What would leave nothing is not offered, unless it is already chosen: it has to be possible to take it off.
    let shown = Memo::new(move |_| {
        let mut all = choices.get();
        filter.with(|f| all.retain(|c| c.count > 0 || on(f, &c.id)));
        all
    });
    view! {
        <fieldset class="filter-group" hidden=move || shown.with(Vec::is_empty)>
            <legend>{title}</legend>
            <div class="chips">
                <For each=move || shown.get() key=|c| c.id.clone() let:choice>
                    {
                        let Choice { id, name, icon, .. } = choice;
                        let (counted, same) = (id.clone(), id.clone());
                        let count = Memo::new(move |_| {
                            shown.with(|all| all.iter().find(|c| c.id == counted).map_or(0, |c| c.count))
                        });
                        let chosen = Memo::new(move |_| filter.with(|f| on(f, &same)));
                        view! {
                            <ToggleChip
                                label=name
                                icon
                                count
                                on=chosen
                                on_change=move |now: bool| app().nav.filter(|f| change(f, &id, now))
                            />
                        }
                    }
                </For>
            </div>
        </fieldset>
    }
}

/// The filters that are on besides the one that gives the title, to take them off one by one.
#[component]
fn ActiveFilters(filter: Memo<Filter>) -> impl IntoView {
    let nav = app().nav;
    move || {
        let f = filter.get();
        let chip = |label: String, off: Box<dyn Fn(&mut Filter) + Send + Sync>| {
            view! { <RemovableChip label on_remove=move || nav.filter(|f| off(f)) /> }
        };
        let mut chips = Vec::new();
        for id in f.libraries.clone() {
            chips.push(chip(
                app().library_name(&id),
                Box::new(move |f| f.libraries.retain(|x| *x != id)),
            ));
        }
        for kind in f.kinds.clone() {
            chips.push(chip(
                i18n::kinds(kind),
                Box::new(move |f| f.kinds.retain(|x| *x != kind)),
            ));
        }
        for id in f.categories.clone() {
            chips.push(chip(
                i18n::category(&id),
                Box::new(move |f| f.categories.retain(|x| *x != id)),
            ));
        }
        for level in f.levels.clone() {
            chips.push(chip(
                i18n::level(level),
                Box::new(move |f| f.levels.retain(|x| *x != level)),
            ));
        }
        for tag in f.tags.clone() {
            chips.push(chip(
                tag.clone(),
                Box::new(move |f| f.tags.retain(|x| *x != tag)),
            ));
        }
        if f.favorites {
            chips.push(chip(
                t("common.favorites"),
                Box::new(|f| f.favorites = false),
            ));
        }
        if let Some(id) = f.collection.clone() {
            let name = app()
                .collections
                .with(|all| all.iter().find(|c| c.id == id).map(|c| c.name.clone()));
            chips.push(chip(
                name.unwrap_or_default(),
                Box::new(|f| f.collection = None),
            ));
        }
        // With one filter, the title already says it.
        (chips.len() > 1 || (!f.levels.is_empty() && !chips.is_empty()))
            .then(|| view! { <div class="chips active-filters">{chips}</div> })
    }
}
