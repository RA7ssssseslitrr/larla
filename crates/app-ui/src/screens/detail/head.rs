//! The title of an item and what can be done with it.

use app_shared::{ItemDetail, LibraryKind, ShowInFolder};
use leptos::prelude::*;
use library_core::{ItemKind, Lang};

use crate::i18n::{self, t, tn};
use crate::icons::{Glyph, Icon, of_kind};
use crate::nav::{Filter, ItemSheet, Route};
use crate::parts::LibraryDot;
use crate::state::app;
use crate::ui::{Button, FavoriteButton, Go, Menu, MenuItem, few_lines};

#[component]
pub fn Head(
    detail: ItemDetail,
    favorite: Memo<bool>,
    #[prop(into)] on_lang: Callback<(Lang,)>,
) -> impl IntoView {
    let app = app();
    let card = detail.card.clone();
    let kind = card.item.path.kind;
    let id = card.item.library.clone();
    let library = Memo::new(move |_| app.library(&id));
    let langs = card.langs.clone();
    let now = card.lang;
    let item = card.item.clone();
    let (edit, mine) = (card.item.clone(), detail.can_edit);
    let menu_of = detail.clone();
    view! {
        <header class="detail-head">
            <p class="detail-kind">
                <span class="detail-kind-name" data-tip=i18n::kind_help(kind)>
                    <Glyph icon=of_kind(kind) />
                    {i18n::kind(kind)}
                </span>
                {move || {
                    library
                        .get()
                        .map(|library| {
                            view! {
                                <Go to=Route::browse(Filter::library(&library.id)) class="detail-library">
                                    <LibraryDot color=library.color.clone() />
                                    {i18n::library_name(&library)}
                                </Go>
                            }
                        })
                }}
                {(langs.len() > 1)
                    .then(|| {
                        view! {
                            <Menu
                                label=i18n::lang_name(now)
                                icon=Icon::Language
                                arrow=true
                                class="btn-quiet detail-lang"
                                items=move || {
                                    langs
                                        .iter()
                                        .map(|lang| {
                                            let lang = *lang;
                                            MenuItem::option(lang == now, i18n::lang_name(lang), move || on_lang.run((lang,)))
                                        })
                                        .collect::<Vec<_>>()
                                }
                            />
                        }
                    })}
            </p>
            <h1 lang=card.lang.as_str() tabindex="-1" use:few_lines>{card.title.clone()}</h1>
            {(!card.description.is_empty())
                .then(|| {
                    view! {
                        <p class="detail-description" lang=card.lang.as_str() use:few_lines>
                            {card.description.clone()}
                        </p>
                    }
                })}
            <div class="detail-actions">
                {if mine {
                    view! {
                        <Button
                            icon=Icon::Edit
                            on_press=move || app.nav.go(Route::EditItem { item: edit.clone(), lang: Some(now), field: None })
                        >
                            {t("common.edit")}
                        </Button>
                    }
                        .into_any()
                } else {
                    view! {
                        <Button icon=Icon::MyVersion on_press=move || app.nav.sheet(Some(ItemSheet::MyVersion))>
                            {t("item.my_version")}
                        </Button>
                    }
                        .into_any()
                }}
                {matches!(kind, ItemKind::Skill | ItemKind::Agent)
                    .then(|| {
                        view! {
                            <Button icon=Icon::Install on_press=move || app.nav.sheet(Some(ItemSheet::Install))>
                                {t("item.install")}
                            </Button>
                        }
                    })}
                <FavoriteButton on=favorite on_change=move |on: bool| app.set_favorite(&item, on) />
                <Menu
                    label=t("common.more")
                    icon=Icon::More
                    icon_only=true
                    items=move || more_actions(&menu_of)
                />
            </div>
        </header>
    }
}

fn more_actions(detail: &ItemDetail) -> Vec<MenuItem> {
    let app = app();
    let open = move |sheet| move || app.nav.sheet(Some(sheet));
    let item = detail.card.item.clone();
    let lang = Some(detail.card.lang);
    let library = app.library(&item.library);
    let personal = library
        .as_ref()
        .is_none_or(|l| l.kind == LibraryKind::Personal);
    let versions = item.clone();
    let folder = item.clone();

    let mut items = Vec::new();
    if detail.can_edit {
        items.push(MenuItem::new(
            Icon::MyVersion,
            t("item.duplicate"),
            open(ItemSheet::MyVersion),
        ));
    }
    items.push(MenuItem::new(
        Icon::Collection,
        t("item.add_to_collection"),
        open(ItemSheet::AddToCollection),
    ));
    items.push(MenuItem::new(
        Icon::Versions,
        tn("item.versions", detail.versions),
        move || {
            app.nav.go(Route::Versions {
                item: versions.clone(),
                lang,
            });
        },
    ));
    items.push(MenuItem::new(Icon::Export, t("item.export"), open(ItemSheet::Export)).apart());
    if personal || detail.can_edit || detail.meta.based_on.is_some() {
        items.push(MenuItem::new(
            Icon::Send,
            t("item.propose"),
            open(ItemSheet::Propose),
        ));
    }
    items.push(MenuItem::new(
        Icon::Folder,
        t("item.show_in_folder"),
        move || {
            app.run(ShowInFolder {
                library: folder.library.clone(),
                item: Some(folder.path.clone()),
            });
        },
    ));
    if detail.can_edit {
        items.push(
            MenuItem::new(Icon::Trash, t("common.delete"), open(ItemSheet::Delete))
                .danger()
                .apart(),
        );
    }
    items
}
