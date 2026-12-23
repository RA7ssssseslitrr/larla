//! A collection: what it has, in its order.

use app_shared::{ApiError, Collection, CollectionDraft, ErrorCode, ItemCard, SaveCollection};
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::add::AddTexts;
use super::form::CollectionForm;
use super::open::Open;
use super::saving;
use crate::i18n::{self, t, tf, tn};
use crate::icons::{Glyph, Icon, of_kind};
use crate::nav::{Filter, Route};
use crate::parts::{ItemLine, LibraryDot, Page, careful_id, in_words};
use crate::state::{Load, app};
use crate::ui::{
    Align, Button, EmptyState, ErrorNotice, Go, Group, IconButton, Menu, MenuItem, Mood, Notice,
    Skeleton, SortableList, TechnicalDetails, Tone,
};

/// What makes the page be drawn again. Its items are not here: moving one only moves that one.
#[derive(Clone, PartialEq)]
enum Shown {
    Waiting,
    Failed(ApiError),
    Missing,
    Here(About),
}

#[derive(Clone, PartialEq)]
struct About {
    id: String,
    library: String,
    name: String,
    description: String,
    can_edit: bool,
}

#[component]
pub fn CollectionScreen(id: String) -> impl IntoView {
    let open = Open::new(id);
    let shown = Memo::new(move |_| {
        open.collection.with(|c| match c {
            Load::Waiting => Shown::Waiting,
            Load::Failed(error) => Shown::Failed(error.clone()),
            Load::Ready(None) => Shown::Missing,
            Load::Ready(Some(c)) => Shown::Here(About {
                id: c.id.clone(),
                library: c.library.clone(),
                name: c.name.clone(),
                description: c.description.clone(),
                can_edit: c.can_edit,
            }),
        })
    });
    let elsewhere = |content: AnyView| {
        view! { <Page title=t("collections.one_title")>{content}</Page> }.into_any()
    };
    move || match shown.get() {
        Shown::Waiting => elsewhere(view! { <Skeleton /> }.into_any()),
        Shown::Failed(error) => elsewhere(view! { <ErrorNotice error /> }.into_any()),
        Shown::Missing => elsewhere(view! { <Missing open /> }.into_any()),
        Shown::Here(about) => view! { <Here open about /> }.into_any(),
    }
}

/// Somebody deleted it, here or in another place. If the person had it in front, nothing of it is lost: it can be made
/// again as they saw it.
#[component]
fn Missing(open: Open) -> impl IntoView {
    let app = app();
    let can_edit = |c: &Collection| untrack(|| app.library(&c.library)).is_some_and(|l| l.can_edit);
    let last = open.let_go().filter(can_edit);
    let known = last.is_some();
    let (text, tone) = if known {
        ("collections.gone_here", Tone::Normal)
    } else {
        ("collections.gone_text", Tone::Primary)
    };
    view! {
        <EmptyState icon=Icon::Collection title=t("collections.gone") text=t(text)>
            {last
                .map(|last| {
                    view! {
                        <Button tone=Tone::Primary on_press=move || make_again(last.clone())>
                            {t("collections.make_again")}
                        </Button>
                    }
                })}
            <Button tone on_press=move || app.nav.go(Route::Collections)>
                {t("collections.see")}
            </Button>
        </EmptyState>
    }
}

#[component]
fn Here(open: Open, about: About) -> impl IntoView {
    let app = app();
    let About {
        id,
        library,
        name,
        description,
        can_edit,
    } = about;
    let adding = RwSignal::new(false);
    let changing = RwSignal::new(false);
    let library = StoredValue::new(library);
    let empty = Memo::new(move |_| open.items.with(Vec::is_empty));
    let as_list = Route::browse(Filter::collection(&id));

    let add = move || {
        view! {
            <Button tone=Tone::Primary icon=Icon::Plus on_press=move || adding.set(true)>
                {t("collections.add")}
            </Button>
        }
    };
    let menu = {
        let as_list = as_list.clone();
        move || {
            let as_list = as_list.clone();
            vec![
                MenuItem::new(Icon::Edit, t("collections.change"), move || {
                    changing.set(true)
                }),
                MenuItem::new(Icon::ViewList, t("collections.as_list"), move || {
                    app.nav.go(as_list.clone())
                }),
                MenuItem::new(Icon::Trash, t("collections.delete"), move || delete(open))
                    .danger()
                    .apart(),
            ]
        }
    };
    let actions = move || {
        if can_edit {
            view! {
                {move || (!empty.get()).then(add)}
                <Menu label=t("common.more") icon=Icon::More icon_only=true align=Align::End items=menu />
            }
            .into_any()
        } else {
            view! {
                <Button icon=Icon::ViewList on_press=move || app.nav.go(as_list.clone())>
                    {t("collections.as_list")}
                </Button>
            }
            .into_any()
        }
    };
    let content = move || {
        if empty.get() {
            let text = t(if can_edit {
                "collections.empty_text"
            } else {
                "collections.empty_read_only"
            });
            return view! {
                <EmptyState icon=Icon::Collection title=t("collections.empty") text=text>
                    {can_edit.then(add)}
                </EmptyState>
            }
            .into_any();
        }
        if can_edit {
            view! { <Editable open /> }.into_any()
        } else {
            view! { <ReadOnly open /> }.into_any()
        }
    };
    view! {
        <Page title=name text=description.trim() actions=actions>
            <WhereItIs open library can_edit />
            {move || open.failure.get().map(|error| view! { <NotSaved open error /> })}
            <div class="collection-list" node_ref=open.node>
                {content}
            </div>
        </Page>
        {move || {
            adding
                .get()
                .then(|| view! { <AddTexts open library=library.get_value() on_close=move || adding.set(false) /> })
        }}
        {move || {
            let now = changing.get().then(|| open.as_saved()).flatten()?;
            let renamed = move |(now,): (Collection,)| open.renamed(now);
            Some(view! { <CollectionForm of=now on_saved=renamed on_close=move || changing.set(false) /> })
        }}
    }
}

/// What the person sees is what they did, and it is not saved yet.
#[component]
fn NotSaved(open: Open, error: ApiError) -> impl IntoView {
    view! {
        <Notice mood=Mood::Bad icon=Icon::Warning title=t("collections.not_saved")>
            <p>{i18n::error(&error)}</p>
            {error.detail.map(|detail| view! { <TechnicalDetails>{detail}</TechnicalDetails> })}
            <Button on_press=move || open.save()>{t("common.retry")}</Button>
        </Notice>
    }
}

/// «My library · 3 items», and who else sees it.
#[component]
fn WhereItIs(open: Open, library: StoredValue<String>, can_edit: bool) -> impl IntoView {
    let app = app();
    view! {
        <p class="collection-where">
            {move || {
                app.library(&library.get_value())
                    .map(|l| {
                        let shared = l.remote.is_some() && can_edit;
                        view! {
                            <Go to=Route::browse(Filter::library(&l.id)) class="collection-library">
                                <LibraryDot color=l.color.clone() />
                                {i18n::library_name(&l)}
                            </Go>
                            {shared.then(|| view! { <span>{t("collections.shared")}</span> })}
                        }
                    })
            }} <span role="status">{move || tn("collections.count", open.items.with(Vec::len) as u32)}</span>
            {(!can_edit).then(|| view! { <span>{t("collections.read_only")}</span> })}
        </p>
    }
}

fn key(card: &ItemCard) -> String {
    // Also what is seen of it: a text that changed its name, or that has been looked at, is drawn again.
    format!(
        "{}/{}/{}/{}/{}",
        card.item.path.kind.as_str(),
        card.item.path.slug,
        card.has_warnings,
        card.written_by_ai,
        card.title
    )
}

#[component]
fn Editable(open: Open) -> impl IntoView {
    let items = Signal::derive(move || open.list());
    let moved = Callback::new(move |(cards,): (Vec<ItemCard>,)| {
        open.change(cards.into_iter().map(|c| c.item).collect());
    });
    let row = Callback::new(move |(card,): (ItemCard,)| {
        let title = card.title.clone();
        let remove = tf("common.remove_named", &[("name", &title)]);
        let careful = careful_id(&card);
        view! {
            <span class="collection-row">
                <span class="row-icon" data-tip=i18n::kind(card.item.path.kind)>
                    <Glyph icon=of_kind(card.item.path.kind) />
                </span>
                <span class="row-text">
                    <Go to=Route::item(card.item.clone()) class="collection-link" attr:aria-describedby=careful.clone()>
                        <span lang=card.lang.as_str()>{title}</span>
                    </Go>
                    {(!card.description.is_empty())
                        .then(|| view! { <span class="item-description" lang=card.lang.as_str()>{card.description.clone()}</span> })}
                    {in_words(&card, careful)}
                </span>
                <IconButton icon=Icon::Close label=remove on_press=move || open.remove(&card) />
            </span>
        }
        .into_any()
    });
    view! {
        <Group note=t("collections.order_help")>
            <SortableList
                label=t("collections.order")
                items=items
                key=key
                name=|card: &ItemCard| card.title.clone()
                on_change=moved
                row
            />
        </Group>
    }
}

#[component]
fn ReadOnly(open: Open) -> impl IntoView {
    view! {
        <Group>
            <div class="item-lines">
                <For each=move || open.list() key=|card| (key(card), card.favorite) let:card>
                    <ItemLine card />
                </For>
            </div>
        </Group>
    }
}

/// It can be undone, so it is not asked. The texts stay in their library, and the notice says so.
fn delete(open: Open) {
    let app = app();
    let Some(last) = open.let_go() else { return };
    app.nav.replace(Route::Collections);
    spawn_local(async move {
        let name = [("name", &last.name as &dyn std::fmt::Display)];
        match saving::delete(&last).await {
            Ok(()) => {
                let text = tf("collections.deleted", &name);
                app.toasts
                    .done_with(text, t("common.undo"), move || make_again(last.clone()));
            }
            Err(error) if error.code == ErrorCode::ChangedMeanwhile => {
                let text = tf("collections.changed_first", &name);
                app.toasts
                    .info_with(text, t("collections.look_again"), move || {
                        app.nav.go(Route::Collection(last.id.clone()))
                    });
            }
            Err(error) => app.toasts.error(&error),
        }
    });
}

/// With the same texts, in the same order. Its address is another one.
fn make_again(last: Collection) {
    let app = app();
    let draft = CollectionDraft {
        id: None,
        library: last.library,
        name: last.name,
        description: last.description,
        items: last.items,
        expected: None,
    };
    app.run_then(SaveCollection { draft }, move |made| {
        app.nav.go(Route::Collection(made.id))
    });
}
