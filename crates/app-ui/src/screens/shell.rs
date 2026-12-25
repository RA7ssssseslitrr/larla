//! The main window: the sidebar, the toolbar and the screen of the place where the person is.

use app_shared::{ListItems, Placed, SidebarBlock, SyncState};
use leptos::html;
use leptos::prelude::*;
use library_core::ItemKind;

use super::Outlet;
use super::home::told::waiting;
use super::libraries::words::closed;
use super::palette::Palette;
use crate::dom;
use crate::i18n::{self, t, tf, tn};
use crate::icons::{Glyph, Icon, of_category, of_kind};
use crate::keys::Shortcut;
use crate::nav::{Browse, Filter, Route, Section};
use crate::parts::{LibraryDot, SyncMark};
use crate::state::{Load, app, ask};
use crate::ui::{Align, Divider, Go, IconButton, Keys, Menu, MenuItem};

const SIDEBAR_MIN: u16 = 196;
const SIDEBAR_MAX: u16 = 360;
const SIDEBAR_FIRST: u16 = 248;

#[component]
pub fn Shell() -> impl IntoView {
    let app = app();
    // When there is little room, the content needs it more. Bigger letters need more.
    let room = window()
        .inner_width()
        .ok()
        .and_then(|w| w.as_f64())
        .unwrap_or(1280.0);
    let needed = app
        .settings
        .with_untracked(|s| 7.6 * f64::from(s.look.text_size));
    let hidden = RwSignal::new(room < needed);
    let width = Memo::new(move |_| {
        app.settings
            .with(|s| s.layout.sidebar_width)
            .clamp(SIDEBAR_MIN, SIDEBAR_MAX)
    });

    let keys = window_event_listener(leptos::ev::keydown, move |event| {
        let pressed = |text: &str| {
            Shortcut::parse(text)
                .is_some_and(|s| s.pressed(&event.key(), dom::held(&event), app.is_mac()))
        };
        let (search, new) = app
            .settings
            .with_untracked(|s| (s.shortcuts.search.clone(), s.shortcuts.new_item.clone()));
        if pressed(&search) {
            event.prevent_default();
            app.palette.update(|open| *open = !*open);
        } else if pressed(&new) && !dialog_open() {
            event.prevent_default();
            app.nav.go(Route::NewItem {
                kind: None,
                library: None,
            });
        }
    });
    on_cleanup(move || keys.remove());

    view! {
        <a class="skip" href="#/" on:click=|event| {
            event.prevent_default();
            event.stop_propagation();
            if let Some(content) = dom::root().and_then(|r| dom::all(&r, "#content").into_iter().next()) {
                let _ = content.focus();
            }
        }>
            {t("common.skip")}
        </a>
        <div class="shell" class:no-sidebar=move || hidden.get() style:--sidebar=move || format!("{}px", width.get())>
            {move || {
                (!hidden.get())
                    .then(|| {
                        view! {
                            <Sidebar />
                            <Divider
                                label=t("common.sidebar_width")
                                value=width
                                min=SIDEBAR_MIN
                                max=SIDEBAR_MAX
                                first=SIDEBAR_FIRST
                                on_change=move |w| app.change_settings(|s| s.layout.sidebar_width = w)
                            />
                        }
                    })
            }}
            <div class="main">
                <Toolbar hidden />
                <main class="content" id="content" tabindex="-1">
                    <Outlet />
                </main>
            </div>
        </div>
        <p class="only-read" role="status">
            {move || Some(elsewhere()).filter(|n| *n > 0).map(|n| tn("home.notices_some", n))}
        </p>
        <Show when=move || app.palette.get()>
            <Palette />
        </Show>
    }
}

/// How many notices wait at home for somebody who is in another place.
fn elsewhere() -> u32 {
    let app = app();
    if app.nav.route() == Route::Home {
        return 0;
    }
    app.notices.with(|all| waiting(all))
}

/// A shortcut of the window does nothing while a dialog waits for an answer.
pub fn dialog_open() -> bool {
    document()
        .query_selector("dialog[open]")
        .is_ok_and(|found| found.is_some())
}

// ── Toolbar ─────────────────────────────────────────────────────────────────────────────────────────────

#[component]
fn Toolbar(hidden: RwSignal<bool>) -> impl IntoView {
    let nav = app().nav;
    // Home already asks «What do you want to get done?»: a second field would only make people doubt.
    let asks_at_home = Memo::new(|_| {
        app().nav.route() == Route::Home
            && app().settings.with(|s| {
                s.layout
                    .home
                    .iter()
                    .any(|b| b.shown && b.what == app_shared::HomeBlock::Search)
            })
    });
    // At the end of the road the arrow is switched off: the keyboard goes on in the screen that it opened.
    Effect::new(move |_| {
        let _ = (nav.can_go_back(), nav.can_go_forward());
        let Some(arrow) = document().active_element() else {
            return;
        };
        dom::next_frame(move || {
            if arrow.matches(".toolbar > :disabled").unwrap_or(false)
                && let Some(root) = dom::root()
            {
                dom::focus_first(&root, "#content");
            }
        });
    });
    view! {
        <header class="toolbar">
            // With the panel hidden, its button is the one that says that there is something to read.
            <span class="toolbar-panel" class:with-news=move || hidden.get() && elsewhere() != 0>
                <IconButton
                    icon=Icon::Panels
                    label=move || match (hidden.get(), elsewhere()) {
                        (false, _) => t("common.sidebar_hide"),
                        (true, 0) => t("common.sidebar_show"),
                        (true, n) => tf("home.panel_with_notices", &[("notices", &tn("home.notices_some", n))]),
                    }
                    on_press=move || hidden.update(|h| *h = !*h)
                />
            </span>
            <IconButton icon=Icon::Back label=t("common.back") disabled=move || !nav.can_go_back() on_press=move || nav.back() />
            <IconButton
                icon=Icon::Forward
                label=t("common.forward")
                disabled=move || !nav.can_go_forward()
                on_press=move || nav.forward()
            />
            <span class="toolbar-space"></span>
            <Show when=move || !asks_at_home.get()>
                <SearchField />
            </Show>
            <Menu
                label=t("common.new")
                icon=Icon::Plus
                align=Align::End
                class="btn-new btn-primary"
                items=|| {
                    let app = app();
                    let new = move |kind| app.nav.go(Route::NewItem { kind, library: open_library() });
                    // For whoever does not know the kinds by their names.
                    let mut items = vec![MenuItem::new(Icon::Plus, t("editor.choose_title"), move || new(None))];
                    items.extend(app.kinds().into_iter().enumerate().map(|(n, kind)| {
                        let item = MenuItem::new(of_kind(kind), i18n::kind(kind), move || new(Some(kind)));
                        if n == 0 { item.apart() } else { item }
                    }));
                    items.push(MenuItem::new(Icon::Import, t("common.import"), move || {
                        app.nav.go(Route::Import { library: open_library() })
                    }).apart());
                    items.push(MenuItem::new(Icon::Library, t("library.new_library"), move || app.nav.go(Route::NewLibrary)));
                    items
                }
            />
        </header>
    }
}

/// The library whose list is open, if the person can write in it: what is new goes there.
pub fn open_library() -> Option<String> {
    let Route::Browse(Browse { filter, .. }) = app().nav.route_untracked() else {
        return None;
    };
    match filter.libraries.as_slice() {
        [one] => app().library(one).filter(|l| l.can_edit).map(|l| l.id),
        _ => None,
    }
}

/// Searches in the list that is open while it is written; from any other place, it opens the list.
#[component]
fn SearchField() -> impl IntoView {
    let nav = app().nav;
    let node = NodeRef::<html::Input>::new();
    let text = Memo::new(move |_| match nav.route() {
        Route::Browse(browse) => browse.filter.text,
        _ => String::new(),
    });
    let search = move |text: String| match nav.route_untracked() {
        // Each letter is not a step to go back to.
        Route::Browse(browse) => {
            nav.replace(Route::Browse(Browse {
                filter: Filter {
                    text,
                    ..browse.filter
                },
                item: None,
                sheet: None,
            }));
        }
        _ => nav.go(Route::browse(Filter::search(&text))),
    };
    view! {
        <div class="search-field" role="search">
            <Glyph icon=Icon::Search />
            <input
                type="search"
                node_ref=node
                autocomplete="off"
                aria-label=t("common.search")
                placeholder=t("common.search_placeholder")
                prop:value=move || text.get()
                on:input=move |event| {
                    if !matches!(nav.route_untracked(), Route::Browse(_)) {
                        return;
                    }
                    search(event_target_value(&event));
                }
                on:keydown=move |event| {
                    if event.key() == "Enter" && !dom::composing(&event) {
                        search(event_target_value(&event));
                    }
                }
            />
            <button
                type="button"
                class="search-all"
                data-tip=t("common.search_everything")
                aria-label=t("common.search_everything")
                on:click=|_| app().palette.set(true)
            >
                <Keys shortcut=move || app().settings.with(|s| s.shortcuts.search.clone()) />
            </button>
        </div>
    }
}

// ── Sidebar ─────────────────────────────────────────────────────────────────────────────────────────────

#[component]
fn Sidebar() -> impl IntoView {
    let app = app();
    let blocks = Memo::new(move |_| {
        let all = app.settings.with(|s| s.layout.sidebar.clone());
        all.into_iter()
            .filter(|b: &Placed<SidebarBlock>| b.shown)
            .map(|b| b.what)
            .collect::<Vec<_>>()
    });
    // One question brings the amounts of every block.
    let page = ask(move || {
        app.follow_content();
        let only = !app.settings.with(|s| s.layout.other_languages);
        Some(ListItems {
            query: app_shared::ItemsQuery {
                limit: 1,
                ..Filter::default().query(app.lang(), only)
            },
        })
    });
    // `None`: nobody knows them yet.
    let facets = Memo::new(move |_| page.with(|p| p.ready().map(|p| p.facets.clone())));

    view! {
        <nav class="sidebar" aria-label=t("common.sidebar")>
            <p class="brand">
                // The mark of the program: a text with a gap to fill in.
                <svg class="brand-mark" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                    <rect class="brand-tile" width="16" height="16" rx="3.6" />
                    <path d="M3.4 4.2h9.2M3.4 8h.6M3.4 11.8h6.2" />
                    <rect class="brand-gap" x="6.3" y="6.5" width="6.2" height="3" rx=".7" />
                </svg>
                "Larla"
            </p>
            <div class="sidebar-scroll">
                {move || {
                    blocks
                        .get()
                        .into_iter()
                        .map(|block| match block {
                            SidebarBlock::Home => {
                                view! { <SideLink to=Route::Home icon=Icon::Home text=t("common.home") /> }.into_any()
                            }
                            SidebarBlock::Favorites => {
                                view! {
                                    <SideLink
                                        to=Route::browse(Filter::favorites())
                                        icon=Icon::Star
                                        text=t("common.favorites")
                                    />
                                }
                                    .into_any()
                            }
                            SidebarBlock::Libraries => view! { <SideLibraries /> }.into_any(),
                            SidebarBlock::Kinds => {
                                view! {
                                    <SideSection title=t("common.kinds_title") open=true>
                                        {move || {
                                            app.kinds()
                                                .into_iter()
                                                .map(|kind| {
                                                    let count = facets
                                                        .with(|f| f.as_ref().map(|f| amount(&f.kinds, kind.as_str())));
                                                    kind_link(kind, count)
                                                })
                                                .collect_view()
                                        }}
                                    </SideSection>
                                }
                                    .into_any()
                            }
                            SidebarBlock::Collections => view! { <SideCollections /> }.into_any(),
                            SidebarBlock::Categories => {
                                view! {
                                    <SideSection title=t("common.categories") open=false>
                                        {move || {
                                            facets
                                                .with(|f| f.as_ref().map(|f| in_order(&f.categories)))
                                                .unwrap_or_default()
                                                .into_iter()
                                                .map(|(id, count)| {
                                                    view! {
                                                        <SideLink
                                                            to=Route::browse(Filter::category(&id))
                                                            icon=of_category(&id)
                                                            text=i18n::category(&id)
                                                            count=count
                                                        />
                                                    }
                                                })
                                                .collect_view()
                                        }}
                                    </SideSection>
                                }
                                    .into_any()
                            }
                            SidebarBlock::Tags => {
                                view! {
                                    <SideSection title=t("common.tags") open=false>
                                        {move || {
                                            facets
                                                .with(|f| f.as_ref().map(|f| f.tags.clone()))
                                                .unwrap_or_default()
                                                .into_iter()
                                                .take(20)
                                                .map(|tag| {
                                                    view! {
                                                        <SideLink
                                                            to=Route::browse(Filter::tag(&tag.value))
                                                            icon=Icon::Tag
                                                            text=tag.value.clone()
                                                            count=tag.count
                                                        />
                                                    }
                                                })
                                                .collect_view()
                                        }}
                                    </SideSection>
                                }
                                    .into_any()
                            }
                        })
                        .collect_view()
                }}
            </div>
            <div class="sidebar-foot">
                {move || {
                    let waiting = elsewhere();
                    (waiting > 0)
                        .then(|| {
                            view! {
                                <Go to=Route::Home class="side-link side-news">
                                    <Glyph icon=Icon::Info />
                                    <span class="side-text">{tn("home.notices_some", waiting)}</span>
                                </Go>
                            }
                        })
                }}
                {move || {
                    app.settings
                        .with(|s| s.privacy.offline)
                        .then(|| {
                            view! {
                                <SideLink to=Route::Settings(Section::Privacy) icon=Icon::Offline text=t("common.offline") />
                            }
                        })
                }}
                {move || {
                    app.update
                        .with(Option::is_some)
                        .then(|| {
                            view! {
                                <SideLink
                                    to=Route::Settings(Section::About)
                                    icon=Icon::Install
                                    text=t("settings.update_ready")
                                />
                            }
                        })
                }} <SideLink to=Route::AiPrograms icon=Icon::Ai text=t("ai.title") /> <AccountLink />
                <SideLink to=Route::Settings(Section::default()) icon=Icon::Settings text=t("settings.title") />
            </div>
        </nav>
    }
}

fn amount(facets: &[app_shared::Facet], value: &str) -> u32 {
    facets
        .iter()
        .find(|f| f.value == value)
        .map_or(0, |f| f.count)
}

/// The known categories in their order, and then those that only some library uses.
pub fn in_order(facets: &[app_shared::Facet]) -> Vec<(String, u32)> {
    let known = library_core::categories::CATEGORIES;
    let mut all: Vec<(String, u32)> = facets
        .iter()
        .filter(|f| f.count > 0)
        .map(|f| (f.value.clone(), f.count))
        .collect();
    all.sort_by_key(|(id, _)| known.iter().position(|k| k == id).unwrap_or(known.len()));
    all
}

fn kind_link(kind: ItemKind, count: Option<u32>) -> impl IntoView {
    view! { <SideLink to=Route::browse(Filter::kind(kind)) icon=of_kind(kind) text=i18n::kinds(kind) count=count /> }
}

/// The place is this one, or this one with an item open.
fn is_here(to: &Route) -> bool {
    match (app().nav.route(), to) {
        (Route::Browse(now), Route::Browse(to)) => {
            Filter {
                text: String::new(),
                sort: to.filter.sort,
                ..now.filter
            } == to.filter
        }
        // «Settings» is lit in every section; what leads to one of them is only a way there.
        (Route::Settings(_), Route::Settings(to)) => *to == Section::default(),
        (now, to) => now == *to,
    }
}

#[component]
fn SideLink(
    to: Route,
    #[prop(into)] icon: Icon,
    #[prop(into)] text: String,
    #[prop(optional_no_strip, into)] count: Option<u32>,
) -> impl IntoView {
    let here = {
        let to = to.clone();
        Memo::new(move |_| is_here(&to))
    };
    view! {
        <Go to class="side-link" current=here>
            <Glyph icon />
            <span class="side-text">{text}</span>
            {count.map(|n| view! { <span class="count">{i18n::number(n)}</span> })}
        </Go>
    }
}

/// A part of the sidebar that can be folded.
#[component]
fn SideSection(
    #[prop(into)] title: String,
    open: bool,
    #[prop(optional, into)] action: Option<ViewFnOnce>,
    children: Children,
) -> impl IntoView {
    let open = RwSignal::new(open);
    let id = dom::uid("side");
    view! {
        <section class="side-section">
            <header class="side-head">
                <h2>
                    <button
                        type="button"
                        class="side-fold"
                        aria-expanded=move || open.get().to_string()
                        aria-controls=id.clone()
                        on:click=move |_| open.update(|o| *o = !*o)
                    >
                        <span>{title}</span>
                        <Glyph icon=Icon::ChevronRight />
                    </button>
                </h2>
                {action.map(|a| a.run())}
            </header>
            <div class="side-body" id=id hidden=move || !open.get()>
                {children()}
            </div>
        </section>
    }
}

#[component]
fn SideLibraries() -> impl IntoView {
    let app = app();
    view! {
        <SideSection
            title=t("common.libraries")
            open=true
            action=move || {
                view! {
                    <IconButton icon=Icon::Plus label=t("library.new_library") on_press=move || app.nav.go(Route::NewLibrary) />
                    <IconButton
                        icon=Icon::ChevronRight
                        label=t("sharing.libraries_title")
                        on_press=move || app.nav.go(Route::Libraries)
                    />
                }
            }
        >
            {move || {
                app.libraries
                    .get()
                    .into_iter()
                    .map(|library| {
                        let to = Route::browse(Filter::library(&library.id));
                        let decide = matches!(library.sync, SyncState::NeedsDecision { .. });
                        let to = if decide { Route::Conflicts(library.id.clone()) } else { to };
                        let here = {
                            let to = to.clone();
                            Memo::new(move |_| is_here(&to))
                        };
                        view! {
                            <Go to class="side-link" current=here>
                                <LibraryDot color=library.color.clone() />
                                <span class="side-text">{i18n::library_name(&library)}</span>
                                <SyncMark library=library.clone() />
                                {(!closed(&library))
                                    .then(|| view! { <span class="count">{i18n::number(library.items)}</span> })}
                            </Go>
                        }
                    })
                    .collect_view()
            }}
        </SideSection>
    }
}

#[component]
fn SideCollections() -> impl IntoView {
    let app = app();
    view! {
        <SideSection
            title=t("common.collections")
            open=true
            action=move || {
                view! { <IconButton icon=Icon::ChevronRight label=t("collections.see") on_press=move || app.nav.go(Route::Collections) /> }
            }
        >
            {move || {
                let all = app.collections.get();
                if all.is_empty() {
                    return match app.collections_load.get() {
                        Load::Waiting => ().into_any(),
                        Load::Ready(()) => {
                            view! { <SideLink to=Route::Collections icon=Icon::Plus text=t("collections.first") /> }
                                .into_any()
                        }
                        Load::Failed(_) => {
                            view! {
                                <button type="button" class="side-link" on:click=move |_| app.retry_collections()>
                                    <Glyph icon=Icon::Sync />
                                    <span class="side-text">{t("home.collections_failed")}</span>
                                </button>
                            }
                                .into_any()
                        }
                    };
                }
                let more = all.len() > 6;
                let shown: Vec<_> = all.into_iter().take(6).collect();
                view! {
                    {shown
                        .into_iter()
                        .map(|c| {
                            let count = c.items.len() as u32;
                            view! {
                                <SideLink
                                    to=Route::browse(Filter::collection(&c.id))
                                    icon=Icon::Collection
                                    text=c.name
                                    count=count
                                />
                            }
                        })
                        .collect_view()}
                    {more
                        .then(|| view! { <SideLink to=Route::Collections icon=Icon::More text=t("common.see_all") /> })}
                }
                    .into_any()
            }}
        </SideSection>
    }
}

#[component]
fn AccountLink() -> impl IntoView {
    move || {
        let text = app().account.with(|a| {
            a.as_ref()
                .map(|a| a.name.clone().unwrap_or_else(|| a.login.clone()))
        });
        view! { <SideLink to=Route::Account icon=Icon::Person text=text.unwrap_or_else(|| t("sharing.account_title")) /> }
    }
}

/// Names for the title of a list: what the filter leaves, in few words.
pub fn list_title(filter: &Filter) -> String {
    let app = app();
    let only = [
        filter.libraries.len(),
        filter.kinds.len(),
        filter.categories.len(),
        filter.tags.len(),
    ]
    .iter()
    .sum::<usize>()
        + usize::from(filter.favorites)
        + usize::from(filter.collection.is_some());
    if only > 1 {
        return t("library.title_filtered");
    }
    if filter.favorites {
        return t("common.favorites");
    }
    if let Some(id) = &filter.collection {
        return app
            .collections
            .with(|all| all.iter().find(|c| c.id == *id).map(|c| c.name.clone()))
            .unwrap_or_default();
    }
    if let Some(id) = filter.libraries.first() {
        return app.library_name(id);
    }
    if let Some(kind) = filter.kinds.first() {
        return i18n::kinds(*kind);
    }
    if let Some(category) = filter.categories.first() {
        return i18n::category(category);
    }
    if let Some(tag) = filter.tags.first() {
        return tf("library.title_tag", &[("tag", tag)]);
    }
    if !filter.text.trim().is_empty() {
        return t("library.title_results");
    }
    t("library.title_all")
}
