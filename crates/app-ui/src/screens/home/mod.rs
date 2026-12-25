//! The first screen: what the person wants to get done and, below, the blocks they chose in the settings.

mod half;
mod notices;
pub mod told;

use app_shared::{HomeBlock, ItemCard, ItemsQuery, ListItems, RecentItems, Sort};
use leptos::html;
use leptos::prelude::*;

use super::shell::in_order;
use crate::dom;
use crate::i18n::{self, t, tf, tn};
use crate::icons::{Glyph, Icon, of_category};
use crate::nav::{Filter, Route};
use crate::parts::{ItemLine, ItemTile};
use crate::state::{app, ask};
use crate::ui::{Button, EmptyState, Go, Tone, when_ready};

#[component]
pub fn Home() -> impl IntoView {
    let text = RwSignal::new(String::new());
    let searching = Memo::new(move |_| !text.with(|t| t.trim().is_empty()));
    let blocks = Memo::new(|_| {
        let all = app().settings.with(|s| s.layout.home.clone());
        all.into_iter()
            .filter(|b| b.shown)
            .map(|b| b.what)
            .collect::<Vec<_>>()
    });
    view! {
        <div class="page home">
            <div class="page-column">
                <notices::Notices />
                {move || {
                    let asks = blocks.with(|b| b.contains(&HomeBlock::Search));
                    if asks {
                        view! { <Question text /> }.into_any()
                    } else {
                        view! { <h1 class="home-title">{t("common.home")}</h1> }.into_any()
                    }
                }}
                {move || {
                    if searching.get() {
                        return view! { <Answers text /> }.into_any();
                    }
                    let mine = blocks
                        .get()
                        .into_iter()
                        .map(|block| match block {
                            HomeBlock::Search => ().into_any(),
                            HomeBlock::Favorites => view! { <Favorites /> }.into_any(),
                            HomeBlock::Recent => view! { <Recent /> }.into_any(),
                            HomeBlock::Categories => view! { <Categories /> }.into_any(),
                            HomeBlock::Collections => view! { <Collections /> }.into_any(),
                            HomeBlock::NewInLibraries => view! { <NewItems /> }.into_any(),
                            HomeBlock::Tips => view! { <Tip /> }.into_any(),
                        })
                        .collect_view();
                    view! {
                        <half::HalfWritten />
                        {mine}
                    }
                        .into_any()
                }}
            </div>
        </div>
    }
}

/// «What do you want to get done?»: it is answered in one's own words.
#[component]
fn Question(text: RwSignal<String>) -> impl IntoView {
    let node = NodeRef::<html::Input>::new();
    let id = dom::uid("question");
    let all = move || {
        let text = text.get_untracked();
        if !text.trim().is_empty() {
            app().nav.go(Route::browse(Filter::search(text.trim())));
        }
    };
    view! {
        <div class="wish" role="search">
            <h1>
                <label for=id.clone()>{t("home.question")}</label>
            </h1>
            <div class="wish-field">
                <Glyph icon=Icon::Search />
                <input
                    type="search"
                    id=id
                    node_ref=node
                    autocomplete="off"
                    placeholder=t("home.question_placeholder")
                    prop:value=move || text.get()
                    on:input=move |event| text.set(event_target_value(&event))
                    on:keydown=move |event| {
                        if event.key() == "Enter" && !dom::composing(&event) {
                            all();
                        } else if event.key() == "Escape" {
                            text.set(String::new());
                        }
                    }
                />
            </div>
            <div class="examples" hidden=move || !text.with(|t| t.trim().is_empty())>
                <span>{t("home.examples")}</span>
                {["home.example_1", "home.example_2", "home.example_3"]
                    .map(|key| {
                        let example = t(key);
                        let write = example.clone();
                        view! {
                            <button
                                type="button"
                                class="link-btn"
                                on:click=move |_| {
                                    text.set(write.clone());
                                    if let Some(node) = node.get_untracked() {
                                        let _ = node.focus();
                                    }
                                }
                            >
                                {example}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

/// What the library has for the question, while it is being written.
#[component]
fn Answers(text: RwSignal<String>) -> impl IntoView {
    let found = ask(move || {
        let filter = Filter::search(&text.get());
        let only = !app().settings.with(|s| s.layout.other_languages);
        Some(ListItems {
            query: ItemsQuery {
                limit: 8,
                ..filter.query(app().lang(), only)
            },
        })
    });
    when_ready(found, move |page| {
        if page.items.is_empty() {
            return view! {
                <EmptyState icon=Icon::Search title=t("library.nothing_found") text=t("library.nothing_found_text")>
                    <Button icon=Icon::Plus on_press=|| app().nav.go(Route::NewItem { kind: None, library: None })>
                        {t("library.write_one")}
                    </Button>
                </EmptyState>
            }
            .into_any();
        }
        let total = page.total;
        view! {
            <Lines items=page.items />
            {(total > 8)
                .then(|| {
                    view! {
                        <Button
                            tone=Tone::Quiet
                            on_press=move || app().nav.go(Route::browse(Filter::search(text.get_untracked().trim())))
                        >
                            {tn("home.see_results", total)}
                        </Button>
                    }
                })}
        }
        .into_any()
    })
}

#[component]
fn Lines(items: Vec<ItemCard>) -> impl IntoView {
    view! {
        <div class="group-box item-lines">
            {items.into_iter().map(|card| view! { <ItemLine card show_library=true /> }).collect_view()}
        </div>
    }
}

#[component]
fn Tiles(items: Vec<ItemCard>) -> impl IntoView {
    view! {
        <div class="item-tiles">
            {items.into_iter().map(|card| view! { <ItemTile card show_library=true /> }).collect_view()}
        </div>
    }
}

/// A block of home. With nothing to show it does not take room.
#[component]
fn Block(
    #[prop(into)] title: String,
    #[prop(optional)] see_all: Option<Route>,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="home-block">
            <header class="group-head">
                <h2>{title}</h2>
                {see_all.map(|to| view! { <Go to class="see-all">{t("common.see_all")}</Go> })}
            </header>
            {children()}
        </section>
    }
}

#[component]
fn Favorites() -> impl IntoView {
    let found = ask(move || {
        app().follow_content();
        let query = Filter {
            sort: Sort::MostUsed,
            ..Filter::favorites()
        }
        .query(app().lang(), false);
        Some(ListItems {
            query: ItemsQuery { limit: 6, ..query },
        })
    });
    move || {
        let items = found.with(|f| f.ready().map(|p| p.items.clone()).unwrap_or_default());
        (!items.is_empty()).then(|| {
            view! {
                <Block title=t("common.favorites") see_all=Route::browse(Filter::favorites())>
                    <Tiles items />
                </Block>
            }
        })
    }
}

#[component]
fn Recent() -> impl IntoView {
    let found = ask(move || {
        app().follow_content();
        app()
            .settings
            .with(|s| s.privacy.remember_recent)
            .then_some(RecentItems { limit: 6 })
    });
    move || {
        let items = found.with(|f| f.ready().cloned().unwrap_or_default());
        (!items.is_empty()).then(|| {
            view! {
                <Block title=t("home.recent")>
                    <Lines items />
                </Block>
            }
        })
    }
}

#[component]
fn Categories() -> impl IntoView {
    let found = ask(move || {
        app().follow_content();
        let only = !app().settings.with(|s| s.layout.other_languages);
        Some(ListItems {
            query: ItemsQuery {
                limit: 1,
                ..Filter::default().query(app().lang(), only)
            },
        })
    });
    move || {
        let all = found.with(|f| {
            f.ready()
                .map(|p| in_order(&p.facets.categories))
                .unwrap_or_default()
        });
        (!all.is_empty()).then(|| {
            view! {
                <Block title=t("home.categories") see_all=Route::browse(Filter::default())>
                    <ul class="category-grid">
                        {all
                            .into_iter()
                            .map(|(id, count)| {
                                view! {
                                    <li>
                                        <Go to=Route::browse(Filter::category(&id)) class="category">
                                            <Glyph icon=of_category(&id) />
                                            <span class="category-name">{i18n::category(&id)}</span>
                                            <span class="count">{i18n::number(count)}</span>
                                        </Go>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </Block>
            }
        })
    }
}

#[component]
fn Collections() -> impl IntoView {
    move || {
        let all = app().collections.get();
        (!all.is_empty()).then(|| {
            view! {
                <Block title=t("common.collections") see_all=Route::Collections>
                    <ul class="category-grid">
                        {all
                            .into_iter()
                            .take(9)
                            .map(|c| {
                                view! {
                                    <li>
                                        <Go to=Route::browse(Filter::collection(&c.id)) class="category">
                                            <Glyph icon=Icon::Collection />
                                            <span class="category-name">{c.name}</span>
                                            <span class="count">{i18n::number(c.items.len() as u32)}</span>
                                        </Go>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </Block>
            }
        })
    }
}

#[component]
fn NewItems() -> impl IntoView {
    let newest = || Filter {
        sort: Sort::Newest,
        ..Filter::default()
    };
    let found = ask(move || {
        app().follow_content();
        let only = !app().settings.with(|s| s.layout.other_languages);
        Some(ListItems {
            query: ItemsQuery {
                limit: 6,
                ..newest().query(app().lang(), only)
            },
        })
    });
    move || {
        let items = found.with(|f| f.ready().map(|p| p.items.clone()).unwrap_or_default());
        (!items.is_empty()).then(|| {
            view! {
                <Block title=t("home.new_items") see_all=Route::browse(newest())>
                    <Tiles items />
                </Block>
            }
        })
    }
}

/// One thing that the program does and that may not be known. It changes with the day.
#[component]
fn Tip() -> impl IntoView {
    let app = app();
    let day = (js_sys::Date::now() / 86_400_000.0) as usize;
    // Without keys for the quick window, or with keys that do not work, that tip would be a lie.
    let quick = move || {
        if let Some(command) = app.quick_command() {
            return Some(tf("home.tip_quick_by_hand", &[("command", &command)]));
        }
        let keys = app.settings.with(|s| s.shortcuts.quick_window.clone());
        crate::keys::Shortcut::parse(&keys)
            .filter(|_| app.quick_keys_work())
            .map(|s| {
                tf(
                    "home.tip_quick",
                    &[("keys", &s.caps(app.is_mac()).join("+"))],
                )
            })
    };
    let tip = move || {
        let mut tips: Vec<String> = quick().into_iter().collect();
        tips.extend(
            [
                "home.tip_blanks",
                "home.tip_version",
                "home.tip_look",
                "home.tip_private",
            ]
            .map(t),
        );
        tips.swap_remove(day % tips.len())
    };
    view! {
        <aside class="tip">
            <Glyph icon=Icon::Creativity />
            <p>{tip}</p>
        </aside>
    }
}
