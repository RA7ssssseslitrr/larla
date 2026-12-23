//! Settings: a list of sections at the left and the one that is open at the right. One file per section, and a search
//! that finds any option by its name. Every change is seen at once and saved by itself.

pub mod about;
pub mod backup;
pub mod general;
pub mod layout;
pub mod look;
mod passphrase;
pub mod privacy;
mod recording;
pub mod search;
pub mod shortcuts;
pub mod updates;

use std::cell::Cell;

use app_shared::{ApiResult, Shortcuts};
use leptos::html;
use leptos::prelude::*;

use self::search::{Found, find};
use crate::dom;
use crate::i18n::{t, tn};
use crate::icons::{Glyph, Icon};
use crate::nav::{Route, Section};
use crate::saving::{self, Refusal};
use crate::state::app;
use crate::ui::Go;

pub fn name(section: Section) -> String {
    t(match section {
        Section::Look => "settings.section_look",
        Section::Layout => "settings.section_layout",
        Section::General => "settings.section_general",
        Section::Shortcuts => "settings.section_shortcuts",
        Section::Privacy => "settings.section_privacy",
        Section::Backup => "settings.section_backup",
        Section::About => "settings.section_about",
    })
}

fn icon(section: Section) -> Icon {
    match section {
        Section::Look => Icon::Look,
        Section::Layout => Icon::Panels,
        Section::General => Icon::Language,
        Section::Shortcuts => Icon::Keyboard,
        Section::Privacy => Icon::Lock,
        Section::Backup => Icon::Backup,
        Section::About => Icon::Info,
    }
}

#[component]
pub fn SettingsScreen() -> impl IntoView {
    let section = Memo::new(|_| match app().nav.route() {
        Route::Settings(section) => section,
        _ => Section::default(),
    });
    let content = NodeRef::<html::Div>::new();
    // Each section starts at its beginning, not where the one before was left.
    Effect::new(move |_| {
        section.track();
        if let Some(content) = content.get() {
            content.set_scroll_top(0);
        }
    });
    let choose = move |found: Found| {
        app().nav.go(Route::Settings(found.section));
        // Its section has to be drawn first.
        dom::after(60, move || {
            if let Some(content) = content.try_get_untracked().flatten() {
                point_at(&content, found.id);
            }
        });
    };
    view! {
        <div class="settings">
            <div class="settings-frame">
                <Sections section choose />
                <div class="settings-content" node_ref=content>
                    {move || match section.get() {
                        Section::Look => view! { <look::LookSection /> }.into_any(),
                        Section::Layout => view! { <layout::LayoutSection /> }.into_any(),
                        Section::General => view! { <general::GeneralSection /> }.into_any(),
                        Section::Shortcuts => view! { <shortcuts::ShortcutsSection /> }.into_any(),
                        Section::Privacy => view! { <privacy::PrivacySection /> }.into_any(),
                        Section::Backup => view! { <backup::BackupSection /> }.into_any(),
                        Section::About => view! { <about::AboutSection /> }.into_any(),
                    }}
                </div>
            </div>
        </div>
    }
}

/// The sections or, while something is written in the search, the options that are called like that.
#[component]
fn Sections(section: Memo<Section>, #[prop(into)] choose: Callback<(Found,)>) -> impl IntoView {
    let wanted = RwSignal::new(String::new());
    let searching = Memo::new(move |_| !wanted.with(|w| w.trim().is_empty()));
    let found = Memo::new(move |_| find(&wanted.get()));
    let list = NodeRef::<html::Ul>::new();
    // In a narrow window the sections are one line that does not fit whole: the one that is open is always seen.
    let sections = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        section.track();
        let Some(sections) = sections.get() else {
            return;
        };
        dom::next_frame(move || {
            if let Some(open) = dom::all(&sections, "[aria-current]").first() {
                dom::scroll_to_see(open);
            }
        });
    });
    let take = move |one: Found| {
        wanted.set(String::new());
        choose.run((one,));
    };
    let step = move |by: isize| {
        let Some(rows) = list
            .get_untracked()
            .map(|l| dom::all(&l, "button"))
            .filter(|r| !r.is_empty())
        else {
            return;
        };
        let active = document().active_element();
        let now = rows
            .iter()
            .position(|r| active.as_ref().is_some_and(|a| r.is_same_node(Some(a))));
        let next = now.map_or(0, |n| {
            (n as isize + by).rem_euclid(rows.len() as isize) as usize
        });
        let _ = rows[next].focus();
    };
    view! {
        <nav class="settings-sections" aria-label=t("settings.title")>
            <h1>{t("settings.title")}</h1>
            <div class="settings-search" role="search">
                <span class="input-box">
                    <Glyph icon=Icon::Search />
                    <input
                        class="input"
                        type="search"
                        autocomplete="off"
                        spellcheck="false"
                        aria-label=t("settings.search")
                        placeholder=t("settings.search")
                        prop:value=move || wanted.get()
                        on:input=move |event| wanted.set(event_target_value(&event))
                        on:keydown=move |event| {
                            if dom::composing(&event) {
                                return;
                            }
                            match event.key().as_str() {
                                "ArrowDown" => step(1),
                                "Escape" => wanted.set(String::new()),
                                "Enter" => {
                                    if let Some(first) = found.with_untracked(|f| f.first().copied()) {
                                        take(first);
                                    }
                                }
                                _ => return,
                            }
                            event.prevent_default();
                        }
                    />
                </span>
            </div>
            <p class="only-read" role="status">
                {move || searching.get().then(|| tn("settings.search_found", found.with(Vec::len) as u32))}
            </p>
            {move || {
                if !searching.get() {
                    return view! {
                        <div class="settings-list" node_ref=sections>
                            {Section::ALL
                                .iter()
                                .map(|one| {
                                    let one = *one;
                                    view! {
                                        <Go to=Route::Settings(one) class="side-link" current=move || section.get() == one>
                                            <Glyph icon=icon(one) />
                                            <span class="side-text">{name(one)}</span>
                                        </Go>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                        .into_any();
                }
                if found.with(Vec::is_empty) {
                    return view! { <p class="settings-nothing muted">{t("settings.search_nothing")}</p> }.into_any();
                }
                view! {
                    <ul
                        class="settings-found"
                        node_ref=list
                        on:keydown=move |event| {
                            match event.key().as_str() {
                                "ArrowDown" => step(1),
                                "ArrowUp" => step(-1),
                                _ => return,
                            }
                            event.prevent_default();
                        }
                    >
                        {found
                            .get()
                            .into_iter()
                            .map(|one| {
                                view! {
                                    <li>
                                        <button type="button" class="side-link" on:click=move |_| take(one)>
                                            <Glyph icon=icon(one.section) />
                                            <span class="found-text">
                                                <span>{t(one.label)}</span>
                                                <span class="hint">{name(one.section)}</span>
                                            </span>
                                        </button>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                }
                    .into_any()
            }}
        </nav>
    }
}

/// Takes the person to an option: it is scrolled to, it lights up for a moment and it gets the keyboard.
fn point_at(content: &web_sys::Element, id: &str) {
    let Some(option) = dom::all(content, &format!("[data-setting=\"{id}\"]"))
        .into_iter()
        .next()
    else {
        return;
    };
    let how = web_sys::ScrollIntoViewOptions::new();
    how.set_block(web_sys::ScrollLogicalPosition::Center);
    option.scroll_into_view_with_scroll_into_view_options(&how);
    let _ = option.class_list().add_1("setting-found");
    let _ = dom::focus_first(
        &option,
        ":is(button, input, select, a[href]):not(:disabled)",
    );
    dom::after(1_600, move || {
        let _ = option.class_list().remove_1("setting-found");
    });
}

/// The title of a section, with something at its right that appears when it is of use.
#[component]
fn SectionHead(
    #[prop(into)] title: String,
    #[prop(optional, into)] aside: Option<ViewFnOnce>,
) -> impl IntoView {
    view! {
        <header class="settings-head">
            <h2 class="settings-title" tabindex="-1">
                {title}
            </h2>
            {aside.map(|aside| aside.run())}
        </header>
    }
}

/// What had the keyboard has gone away: the title of the section takes it, so that nobody is left nowhere.
fn focus_title() {
    dom::next_frame(|| {
        if let Some(root) = dom::root() {
            let _ = dom::focus_first(&root, ".settings-title");
        }
    });
}

thread_local! {
    static FOCUS_AFTER: Cell<Option<&'static str>> = const { Cell::new(None) };
}

/// Changing the language draws the whole window again, and with it goes the control that had the keyboard. It is written
/// down before, and whoever draws it again calls [`give_focus_back`].
pub fn keep_focus(selector: &'static str) {
    FOCUS_AFTER.set(Some(selector));
}

pub fn give_focus_back() {
    if let Some(selector) = FOCUS_AFTER.take() {
        dom::next_frame(move || {
            if let Some(root) = dom::root() {
                let _ = dom::focus_first(&root, selector);
            }
        });
    }
}

/// Saves the shortcuts at once and shows them only when the program has accepted them: one can belong to another
/// program. `App::change_settings` is for everything else.
async fn try_shortcuts(change: impl Fn(&mut Shortcuts)) -> ApiResult<()> {
    let app = app();
    let mut settings = app.settings.get_untracked();
    change(&mut settings.shortcuts);
    let saved = saving::save(settings).await?;
    let refused = saved.refused.iter().any(|r| r.what == Refusal::QuickKeys);
    let before = app
        .settings
        .with_untracked(|s| s.shortcuts.quick_window.clone());
    if !refused {
        app.keys_refused.set(None);
        if saved.settings.shortcuts.quick_window != before {
            app.idle_keys.set(None);
        }
    }
    app.say_refused(&saved);
    // Something else may have changed meanwhile: only this change is put.
    app.settings
        .update(|s| s.shortcuts = saved.settings.shortcuts);
    Ok(())
}

/// «20 %» in Spanish, «20%» in the others.
fn percent() -> String {
    match crate::i18n::lang() {
        library_core::Lang::Es => "\u{a0}%".into(),
        _ => "%".into(),
    }
}
