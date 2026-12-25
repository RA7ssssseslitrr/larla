//! An item inside a list, in its three shapes: line, card and row of a table.

use app_shared::{CopyText, GetItem, ItemCard as Card, MarkUsed};
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::ItemKind;
use library_core::text::{blank_label, blank_places};

use super::library::LibraryDot;
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon, of_kind};
use crate::nav::{Browse, Route};
use crate::state::app;
use crate::transport::call;
use crate::ui::{FavoriteButton, IconButton, Mood};

/// Where the title leads: the item, beside the list that is open.
fn place(card: &Card) -> Route {
    let filter = match app().nav.route() {
        Route::Browse(browse) => browse.filter,
        _ => crate::nav::Filter::default(),
    };
    Route::Browse(Browse {
        filter,
        item: Some(card.item.clone()),
        sheet: None,
    })
}

/// The link that covers the whole line: pressing anywhere opens the item, and it is still one link for the keyboard.
#[component]
fn CoverLink(
    card: Card,
    #[prop(into)] current: Signal<bool>,
    /// Where it is said what has to be known before using it.
    careful: Option<String>,
) -> impl IntoView {
    let open = card.clone();
    let href = card.clone();
    view! {
        <a
            class="cover-link"
            lang=card.lang.as_str()
            href=move || place(&href).to_hash()
            aria-current=move || current.get().then_some("true")
            aria-describedby=careful
            on:click=move |event| {
                event.prevent_default();
                app().nav.go(place(&open));
            }
        >
            {card.title.clone()}
        </a>
    }
}

fn star(card: &Card) -> impl IntoView + use<> {
    let (item, on) = (card.item.clone(), card.favorite);
    view! { <FavoriteButton on=on on_change=move |on: bool| app().set_favorite(&item, on) /> }
}

/// What has to be known of a text before using it, in the words of its marks.
pub fn before_using(card: &Card) -> Vec<(Mood, Icon, &'static str)> {
    let warnings = (Mood::Warn, Icon::ShieldAlert, "library.has_warnings");
    let by_ai = (Mood::Info, Icon::Ai, "library.by_ai");
    let mut all = Vec::new();
    all.extend(card.has_warnings.then_some(warnings));
    all.extend(card.written_by_ai.then_some(by_ai));
    all
}

/// The same with its words, for a line of small text. With `id`, the link of the item can say it too: whoever goes from
/// one link to the next with the keyboard does not pass by here.
pub fn in_words(card: &Card, id: Option<String>) -> impl IntoView + use<> {
    let all = before_using(card);
    (!all.is_empty()).then(|| {
        let said = all.into_iter().map(|(mood, icon, words)| {
            view! {
                <span class=format!("item-said {}", mood.class())>
                    <Glyph icon />
                    {t(words)}
                </span>
            }
        });
        view! { <span class="item-careful" id=id>{said.collect_view()}</span> }
    })
}

/// Where only a mark fits.
pub fn marks(card: &Card, id: Option<String>) -> impl IntoView + use<> {
    let all = before_using(card);
    (!all.is_empty()).then(|| {
        let marks = all.into_iter().map(|(mood, icon, words)| {
            view! {
                <span class=format!("item-mark {}", mood.class()) data-tip=t(words)>
                    <Glyph icon />
                    <span class="only-read">{t(words)}</span>
                </span>
            }
        });
        view! { <span class="item-marks" id=id>{marks.collect_view()}</span> }
    })
}

/// The name of that place, if there is something to say.
pub fn careful_id(card: &Card) -> Option<String> {
    (!before_using(card).is_empty()).then(|| dom::uid("careful"))
}

/// The library it comes from, when the list mixes several.
fn library_of(card: &Card) -> impl IntoView + use<> {
    let id = card.item.library.clone();
    move || {
        app().library(&id).map(|library| {
            view! {
                <span class="item-library">
                    <LibraryDot color=library.color.clone() />
                    {i18n::library_name(&library)}
                </span>
            }
        })
    }
}

/// What is said under a title: what it is for or, if that is why it is in the list, where it has the words of the search.
pub fn about(card: &Card) -> String {
    match &card.found_in {
        Some(line) => tf("library.found_in", &[("line", line)]),
        None => card.description.clone(),
    }
}

#[component]
pub fn ItemLine(
    card: Card,
    #[prop(optional, into)] current: Signal<bool>,
    /// The list mixes libraries: say which one it is of.
    #[prop(optional, into)]
    show_library: Signal<bool>,
) -> impl IntoView {
    let careful = careful_id(&card);
    view! {
        <div class="item-line" class:current=move || current.get()>
            <span class="item-icon" data-tip=i18n::kind(card.item.path.kind)>
                <Glyph icon=of_kind(card.item.path.kind) />
            </span>
            <span class="item-text">
                <span class="item-title">
                    <CoverLink card=card.clone() current careful=careful.clone() />
                </span>
                {Some(about(&card))
                    .filter(|about| !about.is_empty())
                    .map(|about| view! { <span class="item-description" lang=card.lang.as_str()>{about}</span> })}
                {
                    let card = card.clone();
                    move || {
                        let library = show_library.get();
                        (library || careful.is_some())
                            .then(|| {
                                view! {
                                    <span class="item-meta">
                                        {in_words(&card, careful.clone())}
                                        {library.then(|| library_of(&card))}
                                    </span>
                                }
                            })
                    }
                }
            </span>
            {star(&card)}
        </div>
    }
}

/// How the text begins, with its blanks drawn as the gaps that they are. Whoever listens has the title and what it is for.
fn beginning(card: &Card) -> impl IntoView + use<> {
    let text = card.preview.clone();
    let mut pieces = Vec::new();
    let mut done = 0;
    for (place, name) in blank_places(&text) {
        pieces.push(text[done..place.start].to_owned().into_any());
        pieces.push(view! { <mark>{blank_label(name)}</mark> }.into_any());
        done = place.end;
    }
    pieces.push(text[done..].to_owned().into_any());
    view! {
        <p class="item-beginning" lang=card.lang.as_str() aria-hidden="true">
            {pieces}
        </p>
    }
}

/// Copies without opening it. Only what can go as it is: with gaps to fill in, or with something to know before using it,
/// the page of the text is the one that says it.
fn quick_copy(card: &Card) -> impl IntoView + use<> {
    let (item, lang) = (card.item.clone(), card.lang);
    let as_it_is = card.variables == 0
        && before_using(card).is_empty()
        && !matches!(item.path.kind, ItemKind::Plugin | ItemKind::Flow);
    move || {
        let trusted = app().library(&item.library).is_some_and(|l| l.trusted);
        (as_it_is && trusted).then(|| {
            let item = item.clone();
            view! {
                <IconButton
                    icon=Icon::Copy
                    label=t("item.copy")
                    class="tile-copy"
                    on_press=move || {
                        let item = item.clone();
                        spawn_local(async move {
                            let app = app();
                            let detail = match call(GetItem { item: item.clone(), lang: Some(lang) }).await {
                                Ok(detail) => detail,
                                Err(error) => return app.toasts.error(&error),
                            };
                            // It may have changed since the list was drawn.
                            if detail.written_by_ai || !detail.blanks.is_empty() || !detail.checks.safety.is_empty() {
                                return app.nav.go(place(&detail.card));
                            }
                            if let Err(error) = call(CopyText { text: detail.text }).await {
                                return app.toasts.error(&error);
                            }
                            app.toasts.done(t("item.copied_ready"));
                            let _ = call(MarkUsed { item, blanks: Vec::new() }).await;
                        });
                    }
                />
            }
        })
    }
}

#[component]
pub fn ItemTile(card: Card, #[prop(optional, into)] show_library: Signal<bool>) -> impl IntoView {
    let category = card.category.as_deref().map(i18n::category);
    let careful = careful_id(&card);
    let copy = quick_copy(&card);
    view! {
        <div class="item-tile">
            <div class="item-tile-head">
                <span class="item-kind">
                    <Glyph icon=of_kind(card.item.path.kind) />
                    {i18n::kind(card.item.path.kind)}
                </span>
                {star(&card)}
            </div>
            <h3 class="item-title">
                <CoverLink card=card.clone() current=false careful=careful.clone() />
            </h3>
            <p class="item-description" lang=card.lang.as_str()>
                {about(&card)}
            </p>
            {(!card.preview.is_empty()).then(|| beginning(&card))}
            <div class="item-tile-foot">
                <p class="item-meta">
                    {in_words(&card, careful)}
                    {move || show_library.get().then(|| library_of(&card))}
                    {category.map(|c| view! { <span>{c}</span> })}
                </p>
                {copy}
            </div>
        </div>
    }
}

/// The headings that go over [`ItemTableRow`].
pub fn item_columns() -> Vec<String> {
    [
        "library.column_title",
        "library.column_kind",
        "library.column_category",
        "library.column_library",
        "library.column_level",
        "library.column_used",
        "library.column_updated",
        "common.favorite",
    ]
    .map(t)
    .into()
}

#[component]
pub fn ItemTableRow(card: Card) -> impl IntoView {
    let careful = careful_id(&card);
    view! {
        <tr class="item-table-row">
            <td class="cell-title">
                <span class="cell-box">
                    <span class="item-icon">
                        <Glyph icon=of_kind(card.item.path.kind) />
                    </span>
                    // Outside of the title, which is cut when it is long.
                    <span class="item-head">
                        <span class="item-title">
                            <CoverLink card=card.clone() current=false careful=careful.clone() />
                        </span>
                        {marks(&card, careful)}
                    </span>
                </span>
            </td>
            <td>{i18n::kind(card.item.path.kind)}</td>
            <td>{card.category.as_deref().map(i18n::category)}</td>
            <td>{library_of(&card)}</td>
            <td>{card.level.map(i18n::level)}</td>
            <td class="cell-number">{i18n::number(card.used)}</td>
            <td class="cell-date">{i18n::date(card.updated_at)}</td>
            <td>{star(&card)}</td>
        </tr>
    }
}
