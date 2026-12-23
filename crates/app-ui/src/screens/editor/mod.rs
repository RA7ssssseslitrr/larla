//! Writing something new and changing something of one's own: a title, what it is for and the text. The rest is folded.
//!
//! `form.rs` is what is on the screen as plain values, `model.rs` what the parts share and `saving.rs` how it is saved.

mod blanks;
mod can_do;
mod choices;
mod details;
mod dialogs;
mod form;
pub(crate) mod half;
pub(crate) mod kept;
mod model;
mod moved;
mod needs;
mod saving;
mod side;
mod start;
mod write;

use app_shared::{ApiError, ErrorCode, GetItem, ItemDetail, ItemRef};
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::{ItemKind, Lang};

use self::model::{After, Base, Beside, Lost, Pane, Writing, draft_of};
use super::libraries::words::{closed, who_will_read};
use super::shell::dialog_open;
use crate::dom;
use crate::i18n::{self, t, tf, tn};
use crate::icons::{Glyph, Icon, of_kind};
use crate::keys::Shortcut;
use crate::nav::{Browse, ItemSheet, Leaving, Route};
use crate::parts::{Page, SupportReader};
use crate::state::{Load, app};
use crate::transport::call;
use crate::ui::{
    Badge, Button, ErrorNotice, Go, Menu, MenuItem, Mood, Notice, Segment, Segmented, Select,
    Skeleton, Tone,
};

// ── Something new ───────────────────────────────────────────────────────────────────────────────────────

#[component]
pub fn NewItem(
    #[prop(optional_no_strip)] kind: Option<ItemKind>,
    #[prop(optional_no_strip)] library: Option<String>,
) -> impl IntoView {
    let Some(kind) = kind else {
        return view! { <ChooseKind library /> }.into_any();
    };
    let editable = untrack(|| app().editable());
    let place = library
        .filter(|id| editable.iter().any(|l| l.id == *id))
        .or_else(|| editable.first().map(|l| l.id.clone()))
        .unwrap_or_default();
    let lang = untrack(|| app().lang());
    let writing = Writing::new(Base::new(kind, lang), place, Beside::default());
    view! { <Editor writing /> }.into_any()
}

/// The first question, when nobody has said it yet: what is going to be written.
#[component]
fn ChooseKind(#[prop(optional_no_strip)] library: Option<String>) -> impl IntoView {
    let import = library.clone();
    let kinds = untrack(|| app().kinds());
    view! {
        <Page title=t("editor.choose_title") text=t("editor.choose_text")>
            <ul class="kind-cards">
                {kinds
                    .into_iter()
                    .map(|kind| {
                        let half_done = kept::read(&kept::key(None, kind, Lang::En)).is_some();
                        let to = Route::NewItem { kind: Some(kind), library: library.clone() };
                        view! {
                            <li>
                                <Go to class="kind-card">
                                    <span class="kind-card-icon">
                                        <Glyph icon=of_kind(kind) />
                                    </span>
                                    <span class="kind-card-text">
                                        <strong>{i18n::kind(kind)}</strong>
                                        <span>{i18n::kind_help(kind)}</span>
                                        <span class="kind-card-example">{t(example(kind))}</span>
                                        {half_done.then(|| view! { <span class="kind-card-kept">{t("editor.half_done")}</span> })}
                                    </span>
                                </Go>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <p class="muted">
                {t("editor.have_it")} {i18n::gap()}
                <Go to=Route::Import { library: import } class="text-link">{t("editor.import_it")}</Go>
            </p>
        </Page>
    }
}

fn example(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Prompt => "editor.example_prompt",
        ItemKind::Skill => "editor.example_skill",
        ItemKind::Agent => "editor.example_agent",
        ItemKind::Process => "editor.example_process",
        ItemKind::Guide => "editor.example_guide",
        ItemKind::Plugin => "editor.example_plugin",
        ItemKind::Flow => "editor.example_flow",
    }
}

// ── Something that exists ───────────────────────────────────────────────────────────────────────────────

/// An item to change and, if it is a translation, the text that it translates.
#[derive(Clone)]
struct Opened {
    detail: ItemDetail,
    original: Option<ItemDetail>,
    /// The language that is going to be added.
    adding: Option<Lang>,
}

async fn open(item: ItemRef, lang: Option<Lang>) -> app_shared::ApiResult<Opened> {
    let get = |lang| GetItem {
        item: item.clone(),
        lang,
    };
    let detail = call(get(lang)).await?;
    let adding = lang.filter(|l| *l != detail.card.lang);
    // A translation of a translation is made from the first one.
    let from = detail
        .meta
        .translated_from
        .as_ref()
        .map(|from| from.lang)
        .filter(|from| detail.card.langs.contains(from) && *from != detail.card.lang);
    let original = match from {
        Some(from) if adding != Some(from) => call(get(Some(from))).await.ok(),
        _ => adding.map(|_| detail.clone()),
    };
    Ok(Opened {
        detail,
        original,
        adding,
    })
}

#[component]
pub fn EditItem(
    item: ItemRef,
    #[prop(optional_no_strip)] lang: Option<Lang>,
    /// Where to begin, if somebody came to correct something.
    #[prop(optional_no_strip)]
    field: Option<String>,
) -> impl IntoView {
    if let Some(writing) = Writing::resume(&item) {
        return view! { <Editor writing /> }.into_any();
    }
    let opened = RwSignal::new(Load::Waiting);
    let of = item.clone();
    let load = Callback::from(move || {
        let item = item.clone();
        opened.set(Load::Waiting);
        spawn_local(async move {
            let found = match open(item, lang).await {
                Ok(found) => Load::Ready(found),
                Err(error) => Load::Failed(error),
            };
            let _ = opened.try_set(found);
        });
    });
    load.run(());
    (move || match opened.get() {
        Load::Waiting => view! { <div class="editor-wait"><Skeleton rows=6 /></div> }.into_any(),
        Load::Failed(error) => {
            if let Some(writing) = go_on_apart(&of, lang, &error) {
                return view! { <Editor writing /> }.into_any();
            }
            view! {
                <Page title=t("common.edit")>
                    <ErrorNotice error retry=load />
                    <p>
                        <Button icon=Icon::Back on_press=|| app().nav.back_or(Route::Home)>{t("common.back")}</Button>
                    </p>
                </Page>
            }
                .into_any()
        }
        Load::Ready(opened) if !opened.detail.can_edit => {
            let detail = opened.detail;
            let Some(half) = kept::of_item(&of, lang) else {
                return view! { <OnlyRead detail /> }.into_any();
            };
            let library = untrack(|| app().library_name(&of.library));
            let writing = Writing::rescue(half, Lost::OnlyRead(library), Base::of(&detail));
            view! { <Editor writing /> }.into_any()
        }
        Load::Ready(Opened { detail, original, adding }) => {
            let base = match (adding, &original) {
                (Some(lang), Some(original)) => {
                    Base {
                        draft: start::translation_of(&draft_of(original), lang),
                        // Nobody has written it in this language. If somebody does meanwhile, the program says it.
                        fingerprint: None,
                        expected: None,
                        adding: true,
                        by_ai: false,
                        ..Base::of(&detail)
                    }
                }
                _ => Base::of(&detail),
            };
            let library = detail.card.item.library.clone();
            let writing = Writing::new(base, library, Beside::of(&detail, original));
            view! { <Editor writing field=field.clone() /> }.into_any()
        }
    })
    .into_any()
}

/// What was half written of an item that is not there any more, or whose library cannot be opened, if that is why it did
/// not open.
fn go_on_apart(item: &ItemRef, lang: Option<Lang>, error: &ApiError) -> Option<Writing> {
    let library = untrack(|| app().library(&item.library));
    let lost = match library.filter(closed) {
        Some(library) => Lost::Closed(i18n::library_name(&library)),
        None if error.code == ErrorCode::NotFound => Lost::Gone,
        None => return None,
    };
    let half = kept::of_item(item, lang)?;
    let base = Base::new(item.path.kind, half.kept.form.lang);
    Some(Writing::rescue(half, lost, base))
}

/// A library that only others can change: here there is nothing to write, but there is a way on.
#[component]
fn OnlyRead(detail: ItemDetail) -> impl IntoView {
    let item = detail.card.item.clone();
    let library = untrack(|| app().library_name(&item.library));
    let make = Route::Browse(Browse {
        item: Some(item),
        sheet: Some(ItemSheet::MyVersion),
        ..Browse::default()
    });
    view! {
        <Page title=detail.card.title.clone()>
            <Notice icon=Icon::Lock title=tf("editor.only_read_title", &[("library", &library)])>
                <p>{t("editor.only_read_text")}</p>
                <div class="notice-actions">
                    <Button tone=Tone::Primary icon=Icon::MyVersion on_press=move || app().nav.replace(make.clone())>
                        {t("item.my_version")}
                    </Button>
                    <Button tone=Tone::Quiet on_press=|| app().nav.back_or(Route::Home)>{t("common.back")}</Button>
                </div>
            </Notice>
        </Page>
    }
}

// ── The editor ──────────────────────────────────────────────────────────────────────────────────────────

const SAVE: &str = "CmdOrCtrl+S";

#[component]
fn Editor(writing: Writing, #[prop(optional_no_strip)] field: Option<String>) -> impl IntoView {
    let keys = window_event_listener(leptos::ev::keydown, move |event| {
        let pressed = Shortcut::parse(SAVE)
            .is_some_and(|s| s.pressed(&event.key(), dom::held(&event), app().is_mac()));
        if pressed && !dom::composing(&event) {
            // Not the one of the webview, that would save the page.
            event.prevent_default();
            if !dialog_open() {
                writing.save(After::Stay);
            }
        }
    });
    on_cleanup(move || keys.remove());
    if let Some(field) = field {
        writing.show_field(&field);
    } else if !writing.came_back {
        dom::next_frame(|| {
            if let Some(root) = dom::root() {
                dom::focus_first(&root, "[data-field=\"title\"] input");
            }
        });
    }

    let translating = writing.beside.with_value(|b| b.original.is_some());
    view! {
        <div class="editor" data-pane=move || writing.pane.get().name()>
            <Head writing />
            <write::Write writing />
            <div class="editor-side">
                {translating.then(|| view! { <side::Original writing /> })}
                <side::Checks writing />
                <side::Look writing />
            </div>
            <Bar writing />
        </div>
        <dialogs::Questions writing />
        {writing
            .base
            .with_untracked(|b| b.item.clone())
            .map(|item| view! { <SupportReader item reading=writing.reading /> })}
    }
}

#[component]
fn Head(writing: Writing) -> impl IntoView {
    let kind = writing.kind;
    let is_new = writing.base.with_untracked(|b| b.item.is_none());
    let translating = writing.beside.with_value(|b| b.original.is_some());
    let now = writing.base.with_untracked(|b| b.draft.lang);
    let mut panes = vec![Segment::text(Pane::Write, t("editor.pane_write"))];
    if translating {
        panes.push(Segment::text(Pane::Original, t("editor.pane_original")));
    }
    panes.push(Segment::text(Pane::Look, t("editor.pane_look")));
    panes.push(Segment::text(Pane::Checks, t("editor.checks")));
    view! {
        <header class="editor-head">
            <h1>
                <Glyph icon=of_kind(kind) />
                {t(if is_new { new_title(kind) } else { edit_title(kind) })}
            </h1>
            {move || {
                writing
                    .base
                    .with(|b| b.by_ai)
                    .then(|| view! { <Badge label=t("library.by_ai") icon=Icon::Ai mood=Mood::Info /> })
            }}
            {(!is_new)
                .then(|| {
                    view! {
                        <Menu
                            label=i18n::lang_name(now)
                            icon=Icon::Language
                            arrow=true
                            class="btn-quiet"
                            items=move || languages(writing)
                        />
                    }
                })}
            <span class="editor-panes">
                <Segmented
                    label=t("editor.panes")
                    value=writing.pane
                    options=panes
                    on_change=move |pane| writing.pane.set(pane)
                />
            </span>
        </header>
    }
}

/// The languages it has and those it could have.
fn languages(writing: Writing) -> Vec<MenuItem> {
    let langs = writing.beside.with_value(|b| b.langs.clone());
    let Some(item) = writing.base.with_untracked(|b| b.item.clone()) else {
        return Vec::new();
    };
    let now = writing.base.with_untracked(|b| b.draft.lang);
    let go = move |lang: Lang| {
        let item = item.clone();
        move || {
            if lang != now {
                writing.leave_for(Leaving::Instead(Route::EditItem {
                    item: item.clone(),
                    lang: Some(lang),
                    field: None,
                }));
            }
        }
    };
    let mut items: Vec<MenuItem> = Lang::ALL
        .iter()
        .filter(|l| langs.contains(l) || **l == now)
        .map(|l| MenuItem::option(*l == now, i18n::lang_name(*l), go(*l)))
        .collect();
    let missing = Lang::ALL
        .iter()
        .filter(|l| !langs.contains(l) && **l != now);
    for (at, lang) in missing.enumerate() {
        let label = tf(
            "editor.add_translation",
            &[("lang", &i18n::lang_name(*lang))],
        );
        let item = MenuItem::new(Icon::Plus, label, go(*lang));
        items.push(if at == 0 { item.apart() } else { item });
    }
    items
}

pub(crate) fn new_title(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Prompt => "editor.new_prompt",
        ItemKind::Skill => "editor.new_skill",
        ItemKind::Agent => "editor.new_agent",
        ItemKind::Process => "editor.new_process",
        ItemKind::Guide => "editor.new_guide",
        ItemKind::Plugin => "editor.new_plugin",
        ItemKind::Flow => "editor.new_flow",
    }
}

fn edit_title(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Prompt => "editor.edit_prompt",
        ItemKind::Skill => "editor.edit_skill",
        ItemKind::Agent => "editor.edit_agent",
        ItemKind::Process => "editor.edit_process",
        ItemKind::Guide => "editor.edit_guide",
        ItemKind::Plugin => "editor.edit_plugin",
        ItemKind::Flow => "editor.edit_flow",
    }
}

/// Always in sight: how it is, where it goes and the button that saves.
#[component]
fn Bar(writing: Writing) -> impl IntoView {
    let is_new = writing.base.with_untracked(|b| b.item.is_none());
    let status = move || {
        if writing.saving.get() {
            t("editor.saving")
        } else if let Some(library) = writing.saved_in.get() {
            tf("editor.saved_in", &[("library", &library)])
        } else if writing.dirty.get() {
            t("editor.unsaved")
        } else if writing.base.with(|b| b.by_ai) {
            t("editor.by_ai_save")
        } else {
            String::new()
        }
    };
    let amount = Memo::new(move |_| side::to_look_at(writing));
    let places = Memo::new(|_| {
        app()
            .editable()
            .iter()
            .map(|l| (l.id.clone(), i18n::library_name(l)))
            .collect::<Vec<_>>()
    });
    // Who will read it is said while writing, and not after sending it.
    let place = Memo::new(move |_| {
        let library = app().library(&writing.place());
        library.map_or_else(Default::default, |l| {
            (i18n::library_name(&l), who_will_read(&l))
        })
    });
    let keys = Shortcut::parse(SAVE)
        .map(|s| {
            s.caps(app().is_mac())
                .join(if app().is_mac() { "" } else { "+" })
        })
        .unwrap_or_default();
    view! {
        <footer class="editor-foot">
            {move || {
                writing
                    .failure
                    .get()
                    .map(|(error, after)| view! { <Failure writing error after /> })
            }}
            <div class="copy-bar editor-bar">
                <p class="copy-status" role="status" class:good=move || writing.saved_in.with(Option::is_some)>
                    {status}
                </p>
                {move || {
                    let n = amount.get();
                    (n > 0)
                        .then(|| {
                            view! {
                                <button type="button" class="link-btn editor-amount" on:click=move |_| side::show_checks(writing)>
                                    <Glyph icon=Icon::Warning />
                                    {tn("editor.to_look_at", n)}
                                </button>
                            }
                        })
                }}
                <div class="editor-place">
                    {move || {
                        // With only one there is nothing to choose, but it is said.
                        if is_new && places.with(|all| all.len() > 1) {
                            view! {
                                <Select
                                    label=t("editor.save_in")
                                    value=writing.library
                                    options=places
                                    on_change=move |id| writing.library.set(id)
                                />
                            }
                                .into_any()
                        } else {
                            view! {
                                <p class="muted">
                                    {t("editor.save_in")} " " <strong>{move || place.with(|(name, _)| name.clone())}</strong>
                                </p>
                            }
                                .into_any()
                        }
                    }} <p class="editor-sees">{move || place.with(|(_, sees)| sees.clone())}</p>
                </div>
                <Button on_press=move || writing.close()>{t("common.close")}</Button>
                <span data-tip=tf("editor.save_tip", &[("keys", &keys)])>
                    <Button
                        tone=Tone::Primary
                        large=true
                        // Pressing it while Ctrl+S is still saving counts: it closes when that ends.
                        busy=move || writing.saving.get() && writing.then.with(|t| t.after != After::Stay)
                        on_press=move || writing.save(After::Close)
                    >
                        {t("editor.save_close")}
                    </Button>
                </span>
            </div>
        </footer>
    }
}

/// It could not be saved. What was written is still there, and is kept in case the program closes.
#[component]
fn Failure(writing: Writing, error: ApiError, after: After) -> impl IntoView {
    let only_read = error.code == ErrorCode::ReadOnlyLibrary;
    view! {
        <div class="editor-failure">
            {if only_read {
                view! {
                    <ErrorNotice error />
                    <Button on_press=move || writing.save_as_new(None, after.clone())>{t("editor.save_mine")}</Button>
                }
                    .into_any()
            } else {
                view! { <ErrorNotice error retry=move || writing.save(after.clone()) /> }.into_any()
            }}
        </div>
    }
}
