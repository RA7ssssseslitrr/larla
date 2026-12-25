//! The previous versions of an item: when, who and why; what each one had that today's does not; and going back to one,
//! which can also be undone.

use app_shared::{
    Compare, GetItem, GetVersion, ItemDetail, ItemRef, ListVersions, RestoreVersion, VersionInfo,
};
use leptos::prelude::*;
use library_core::Lang;

use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::nav::Route;
use crate::parts::{Diff, Prose};
use crate::state::{Load, app, ask};
use crate::ui::{
    Badge, Button, EmptyState, ErrorNotice, Go, Menu, MenuItem, Mood, Segment, Segmented, Skeleton,
    Tone, when_ready,
};

/// The version that is the text of today. The program says which one it is; that it is the first one of the list is not
/// enough, because the list and the item can arrive at different moments.
pub fn version_of<'a>(all: &'a [VersionInfo], today: &ItemDetail) -> Option<&'a VersionInfo> {
    let same = |v: &&VersionInfo| v.fingerprint == today.fingerprint;
    all.iter()
        .filter(same)
        .find(|v| v.number == today.version)
        .or_else(|| all.iter().find(same))
}

/// The last version that was not written by an AI: what it changed is measured from there. Who wrote a text is who wrote
/// it the first time, not who went back to it. `all`: the newest first.
pub fn before_the_ai(all: &[VersionInfo]) -> Option<&VersionInfo> {
    let by_ai = |v: &VersionInfo| {
        let first = all.iter().rfind(|o| o.fingerprint == v.fingerprint);
        first.is_some_and(|first| first.reason == "ai")
    };
    all.iter().find(|v| !by_ai(v))
}

#[component]
pub fn Versions(item: ItemRef, #[prop(optional_no_strip)] lang: Option<Lang>) -> impl IntoView {
    let app = app();
    let place = StoredValue::new(item);
    let again = Trigger::new();
    let today = ask(move || {
        app.follow_content();
        again.track();
        Some(GetItem {
            item: place.get_value(),
            lang,
        })
    });
    // The language that is shown: the one that was asked for may not exist.
    let shown = Memo::new(move |_| today.with(|d| d.ready().map(|d| d.card.lang)));
    let versions = ask(move || {
        app.follow_content();
        Some(ListVersions {
            item: place.get_value(),
            lang: Some(shown.get()?),
        })
    });
    let chosen = RwSignal::new(None::<String>);
    // Going back to a version, and undoing it, take away the button that was pressed: the keyboard goes on in the list.
    let went_back = RwSignal::new(false);
    let now = Memo::new(move |_| {
        today.with(|d| versions.with(|v| Some(version_of(v.ready()?, d.ready()?)?.id.clone())))
    });
    // The one before today's is what people come to look at.
    let open = Memo::new(move |_| {
        versions.with(|v| {
            let all = v.ready()?;
            let wanted = chosen.get();
            all.iter()
                .find(|v| Some(&v.id) == wanted.as_ref())
                .or_else(|| {
                    all.iter()
                        .find(|v| now.with(|now| Some(&v.id) != now.as_ref()))
                })
                .or(all.first())
                .cloned()
        })
    });
    let by_ai = Memo::new(move |_| today.with(|d| d.ready().is_some_and(|d| d.written_by_ai)));
    let title = Memo::new(move |_| {
        today.with(|d| d.ready().map(|d| d.card.title.clone()).unwrap_or_default())
    });
    let langs = Memo::new(move |_| {
        today.with(|d| d.ready().map(|d| d.card.langs.clone()).unwrap_or_default())
    });
    let back = move || app.nav.back_or(Route::item(place.get_value()));

    view! {
        <div class="versions">
            <section class="versions-side" aria-labelledby="versions-title">
                <header class="versions-head">
                    <Button tone=Tone::Quiet icon=Icon::Back class="versions-back" on_press=back>
                        {t("editor.versions.back")}
                    </Button>
                    <h1 id="versions-title">{t("item.versions_title")}</h1>
                    <Go to=Route::item(place.get_value()) class="versions-of">
                        {move || title.get()}
                    </Go>
                    {move || {
                        let langs = langs.get();
                        shown
                            .get()
                            .filter(|_| langs.len() > 1)
                            .map(|now| {
                                view! {
                                    <Menu
                                        label=i18n::lang_name(now)
                                        icon=Icon::Language
                                        arrow=true
                                        class="btn-quiet versions-lang"
                                        items=move || {
                                            langs
                                                .iter()
                                                .map(|lang| {
                                                    let lang = *lang;
                                                    MenuItem::option(
                                                        lang == now,
                                                        i18n::lang_name(lang),
                                                        move || {
                                                            app.nav
                                                                .replace(Route::Versions {
                                                                    item: place.get_value(),
                                                                    lang: Some(lang),
                                                                });
                                                        },
                                                    )
                                                })
                                                .collect::<Vec<_>>()
                                        }
                                    />
                                }
                            })
                    }}
                </header>
                {move || match versions.get() {
                    // The failure is told once, where there is room for it.
                    Load::Failed(_) => ().into_any(),
                    Load::Waiting if today.with(|d| matches!(d, Load::Failed(_))) => ().into_any(),
                    Load::Waiting => view! { <Skeleton /> }.into_any(),
                    Load::Ready(all) => view! { <List all now by_ai open chosen went_back /> }.into_any(),
                }}
            </section>
            <div class="versions-main">
                {move || match (today.get(), open.get()) {
                    (Load::Failed(error), _) => {
                        view! { <ErrorNotice error retry=move || again.notify() /> }.into_any()
                    }
                    _ if versions.with(|v| matches!(v, Load::Failed(_))) => {
                        let error = versions.with(|v| if let Load::Failed(error) = v { Some(error.clone()) } else { None });
                        error.map(|error| view! { <ErrorNotice error retry=move || again.notify() /> }).into_any()
                    }
                    (Load::Ready(today), Some(version)) => {
                        let alone = versions.with(|v| v.ready().is_some_and(|v| v.len() < 2));
                        if alone {
                            view! { <Alone today /> }.into_any()
                        } else {
                            view! { <Opened today version last=now.get() chosen went_back /> }.into_any()
                        }
                    }
                    _ => view! { <Skeleton rows=6 /> }.into_any(),
                }}
            </div>
        </div>
    }
}

/// Why each version was kept, in words of a person. A reason of a newer program is just a change.
fn reason(version: &VersionInfo) -> (Icon, String) {
    let (icon, key) = match version.reason.as_str() {
        "created" => (Icon::Plus, "editor.versions.created"),
        "restored" => (Icon::Undo, "editor.versions.restored"),
        "imported" => (Icon::Import, "editor.versions.imported"),
        "synced" => (Icon::Cloud, "editor.versions.synced"),
        "outside" => (Icon::File, "editor.versions.outside"),
        "ai" => (Icon::Ai, "editor.versions.ai"),
        _ => (Icon::Edit, "editor.versions.edited"),
    };
    (icon, t(key))
}

/// Not «You»: in a shared library it can be another person.
pub fn who(version: &VersionInfo) -> String {
    if version.author.is_empty() {
        t("editor.versions.no_name")
    } else {
        version.author.clone()
    }
}

/// The versions, the newest first. One tab stop: inside, the arrows go from one to another and open it.
#[component]
fn List(
    all: Vec<VersionInfo>,
    /// The one of today.
    now: Memo<Option<String>>,
    /// An AI wrote it and nobody has looked at it.
    #[prop(into)]
    by_ai: Signal<bool>,
    open: Memo<Option<VersionInfo>>,
    chosen: RwSignal<Option<String>>,
    went_back: RwSignal<bool>,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Ol>::new();
    if went_back.get_untracked() {
        went_back.set(false);
        dom::next_frame(move || {
            if let Some(list) = node.try_get_untracked().flatten() {
                dom::focus_first(&list, "[aria-current]");
            }
        });
    }
    let ids = StoredValue::new(all.iter().map(|v| v.id.clone()).collect::<Vec<_>>());
    let step = move |to: &dyn Fn(usize, usize) -> usize| {
        let now = open.with_untracked(|o| {
            let id = o.as_ref().map(|v| v.id.clone());
            ids.with_value(|ids| ids.iter().position(|i| Some(i) == id.as_ref()))
        });
        let next = ids.with_value(|ids| {
            to(now.unwrap_or_default(), ids.len()).min(ids.len().saturating_sub(1))
        });
        chosen.set(ids.with_value(|ids| ids.get(next).cloned()));
        if let Some(list) = node.get_untracked()
            && let Some(button) = dom::all(&list, "button").get(next)
        {
            let _ = button.focus();
        }
    };
    view! {
        <ol
            class="versions-list"
            node_ref=node
            on:keydown=move |event| {
                match event.key().as_str() {
                    "ArrowDown" => step(&|now, _| now + 1),
                    "ArrowUp" => step(&|now, _| now.saturating_sub(1)),
                    "Home" => step(&|_, _| 0),
                    "End" => step(&|_, all| all),
                    _ => return,
                }
                event.prevent_default();
            }
        >
            {all
                .into_iter()
                .map(|version| {
                    let id = version.id.clone();
                    let current = Memo::new(move |_| open.with(|o| o.as_ref().is_some_and(|v| v.id == id)));
                    let id = version.id.clone();
                    let is_now = Memo::new(move |_| now.with(|now| now.as_ref() == Some(&id)));
                    let id = version.id.clone();
                    let (icon, why) = reason(&version);
                    view! {
                        <li>
                            <button
                                type="button"
                                class="version"
                                aria-current=move || current.get().then_some("true")
                                tabindex=move || if current.get() { "0" } else { "-1" }
                                on:click=move |_| chosen.set(Some(id.clone()))
                            >
                                <crate::icons::Glyph icon />
                                <span class="version-text">
                                    <span class="version-when">
                                        {i18n::ago(version.at)}
                                        {move || is_now.get().then(|| view! { <Badge label=t("editor.versions.now") /> })}
                                        {move || {
                                            (is_now.get() && by_ai.get())
                                                .then(|| view! { <Badge label=t("editor.versions.not_looked") icon=Icon::Ai mood=Mood::Info /> })
                                        }}
                                    </span>
                                    <span class="version-why">{why}</span>
                                    <span class="version-who">{who(&version)}</span>
                                </span>
                            </button>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}

/// It has not changed since it was created: there is nothing to go back to.
#[component]
fn Alone(today: ItemDetail) -> impl IntoView {
    let item = today.card.item.clone();
    let lang = Some(today.card.lang);
    let text = t(if today.can_edit {
        "editor.versions.alone_text"
    } else {
        "editor.versions.alone_read"
    });
    view! {
        <EmptyState icon=Icon::Versions title=t("editor.versions.alone") text>
            {today
                .can_edit
                .then(|| {
                    view! {
                        <Button
                            icon=Icon::Edit
                            on_press=move || app().nav.go(Route::EditItem { item: item.clone(), lang, field: None })
                        >
                            {t("common.edit")}
                        </Button>
                    }
                })}
        </EmptyState>
    }
}

#[component]
fn Opened(
    today: ItemDetail,
    version: VersionInfo,
    /// The one of today, to undo.
    last: Option<String>,
    chosen: RwSignal<Option<String>>,
    went_back: RwSignal<bool>,
) -> impl IntoView {
    let app = app();
    let is_today = last.as_ref() == Some(&version.id);
    // How it is read is remembered while the screen is open.
    let whole = use_whole();
    let same = version.fingerprint == today.fingerprint;
    let (item, lang) = (today.card.item.clone(), today.card.lang);
    let busy = RwSignal::new(false);
    let when = i18n::date_time(version.at);

    let go_back = {
        let (item, id, last, when) = (item.clone(), version.id.clone(), last.clone(), when.clone());
        move || {
            busy.set(true);
            let (item, last, when) = (item.clone(), last.clone(), when.clone());
            let order = RestoreVersion {
                item: item.clone(),
                lang: Some(lang),
                version: id.clone(),
            };
            leptos::task::spawn_local(async move {
                let _ = went_back.try_set(true);
                let done = crate::transport::call(order).await;
                let _ = busy.try_set(false);
                if let Err(error) = done {
                    let _ = went_back.try_set(false);
                    return app.toasts.error(&error);
                }
                // What is new is the first one of the list.
                let _ = chosen.try_set(None);
                let said = tf("editor.versions.gone_back", &[("when", &when)]);
                let Some(last) = last else {
                    return app.toasts.done(said);
                };
                app.toasts.done_with(said, t("common.undo"), move || {
                    let _ = went_back.try_set(true);
                    app.run(RestoreVersion {
                        item: item.clone(),
                        lang: Some(lang),
                        version: last.clone(),
                    });
                });
            });
        }
    };

    let (of, id) = (item, version.id.clone());
    let content = move || {
        let (item, version) = (of.clone(), id.clone());
        if is_today || whole.get() {
            let load = ask(move || {
                Some(GetVersion {
                    item: item.clone(),
                    lang: Some(lang),
                    version: version.clone(),
                })
            });
            when_ready(load, |old| view! { <Whole old /> }).into_any()
        } else {
            let load = ask(move || {
                Some(Compare {
                    item: item.clone(),
                    lang: Some(lang),
                    from: version.clone(),
                    to: None,
                })
            });
            when_ready(load, |lines| {
                view! { <Diff lines before=t("editor.versions.only_then") after=t("editor.versions.only_now") /> }
            })
            .into_any()
        }
    };
    let (_, why) = reason(&version);
    view! {
        <article class="version-open">
            <header class="version-open-head">
                <div class="version-open-title">
                    <h2>{if is_today { t("editor.versions.today") } else { when }}</h2>
                    <p class="muted">{tf("editor.versions.why_who", &[("why", &why), ("who", &who(&version))])}</p>
                </div>
                {(!is_today && !same && today.can_edit)
                    .then(|| {
                        view! {
                            <Button tone=Tone::Primary icon=Icon::Undo busy on_press=go_back>
                                {t("editor.versions.go_back")}
                            </Button>
                        }
                    })}
            </header>
            {(!is_today)
                .then(|| {
                    view! {
                        <Segmented
                            label=t("editor.versions.how")
                            value=whole
                            options=vec![
                                Segment::text(false, t("editor.versions.differences")),
                                Segment::text(true, t("editor.versions.whole")),
                            ]
                            on_change=move |on| whole.set(on)
                        />
                    }
                })}
            {content}
        </article>
    }
}

/// The whole text of a version, as it was read then.
#[component]
fn Whole(old: ItemDetail) -> impl IntoView {
    let lang = old.card.lang;
    view! {
        <div class="version-whole" lang=lang.as_str()>
            <h3>{old.meta.title.clone()}</h3>
            {(!old.meta.description.is_empty()).then(|| view! { <p class="muted">{old.meta.description.clone()}</p> })}
            <div class="letter">
                <Prose html=old.text_html lang />
            </div>
            {(!old.help_html.trim().is_empty()).then(|| view! { <div class="help"><Prose html=old.help_html lang /></div> })}
        </div>
    }
}

/// Differences or whole text: the last choice, also in the next version that is opened.
fn use_whole() -> RwSignal<bool> {
    use std::cell::Cell;
    thread_local! {
        static WHOLE: Cell<bool> = const { Cell::new(false) };
    }
    let whole = RwSignal::new(WHOLE.get());
    Effect::new(move |_| WHOLE.set(whole.get()));
    whole
}

#[cfg(test)]
mod tests {
    use app_shared::ItemCard;
    use library_core::{ItemKind, ItemPath, Meta};

    use super::*;

    /// The newest first, as the program gives them: why each one and which text.
    fn history(all: &[(&str, &str)]) -> Vec<VersionInfo> {
        let amount = all.len() as u32;
        all.iter()
            .zip(0..)
            .map(|((reason, text), at)| VersionInfo {
                number: amount - at,
                id: format!("v{}", amount - at),
                at: 0,
                author: "X".into(),
                fingerprint: (*text).into(),
                reason: (*reason).into(),
            })
            .collect()
    }

    fn today(version: u32, text: &str) -> ItemDetail {
        ItemDetail {
            card: ItemCard {
                item: ItemRef {
                    library: "personal".into(),
                    path: ItemPath {
                        kind: ItemKind::Prompt,
                        slug: "a".into(),
                    },
                },
                lang: Lang::Es,
                langs: vec![Lang::Es],
                title: "A".into(),
                description: String::new(),
                category: None,
                tags: vec![],
                level: None,
                author: None,
                country: None,
                ai_generated: false,
                favorite: false,
                used: 0,
                updated_at: 0,
                variables: 0,
                preview: String::new(),
                has_warnings: false,
                written_by_ai: false,
                found_in: None,
            },
            meta: Meta::new(ItemKind::Prompt, "A"),
            body: String::new(),
            text: String::new(),
            text_html: String::new(),
            help_html: String::new(),
            blanks: vec![],
            fingerprint: text.into(),
            version,
            versions: version,
            can_edit: true,
            for_ais: None,
            original: None,
            written_by_ai: false,
            reviewed: false,
            checks: Default::default(),
            files: vec![],
            folder: String::new(),
        }
    }

    #[test]
    fn the_program_says_which_one_is_the_one_of_today() {
        let all = history(&[("restored", "one"), ("edited", "two"), ("created", "one")]);
        let id = |detail: &ItemDetail| version_of(&all, detail).map(|v| v.id.as_str());
        assert_eq!(id(&today(3, "one")), Some("v3"));
        // The list has just arrived with one more than the item knew.
        assert_eq!(id(&today(2, "two")), Some("v2"));
        assert_eq!(id(&today(4, "one")), Some("v3"));
        assert_eq!(id(&today(4, "three")), None);
    }

    #[test]
    fn what_an_ai_changed_is_measured_from_what_a_person_wrote() {
        let from = |all: &[(&str, &str)]| before_the_ai(&history(all)).map(|v| v.id.clone());
        assert_eq!(
            from(&[("ai", "c"), ("ai", "b"), ("edited", "a")]).as_deref(),
            Some("v1")
        );
        assert_eq!(from(&[("ai", "a")]), None);
        // Going back to what an AI wrote does not make it of a person.
        assert_eq!(
            from(&[("restored", "b"), ("edited", "a"), ("ai", "b")]).as_deref(),
            Some("v2")
        );
    }
}
