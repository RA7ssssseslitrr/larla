//! Ctrl+K: search in everything, and go to any place, without leaving the keyboard.

use app_shared::{ItemsQuery, ListItems};
use leptos::html;
use leptos::prelude::*;

use crate::dom::{self, uid};
use crate::i18n::{self, t};
use crate::icons::{Glyph, Icon, of_kind};
use crate::nav::{Filter, Route, Section};
use crate::screens::library_page::show_deleted;
use crate::screens::settings::search::closeness;
use crate::state::{app, ask};

/// A line of the palette.
#[derive(Clone)]
struct Choice {
    icon: Icon,
    title: String,
    detail: String,
    /// Other words with which somebody could look for it.
    words: String,
    to: Route,
    /// What is left to do once there.
    then: Option<fn()>,
    /// The first of its part carries the title of the part.
    part: Option<String>,
}

/// Every place to go to.
fn places() -> Vec<Choice> {
    let app = app();
    let place = |icon, title: String, to| Choice {
        icon,
        title,
        detail: String::new(),
        words: String::new(),
        to,
        then: None,
        part: None,
    };
    let mut all = vec![
        place(Icon::Home, t("common.home"), Route::Home),
        place(
            Icon::Star,
            t("common.favorites"),
            Route::browse(Filter::favorites()),
        ),
        place(
            Icon::Library,
            t("library.title_all"),
            Route::browse(Filter::default()),
        ),
        place(
            Icon::Plus,
            t("editor.title_new"),
            Route::NewItem {
                kind: None,
                library: None,
            },
        ),
        place(
            Icon::Import,
            t("import.title"),
            Route::Import { library: None },
        ),
        place(
            Icon::Collection,
            t("common.collections"),
            Route::Collections,
        ),
        place(Icon::Share, t("sharing.libraries_title"), Route::Libraries),
        place(Icon::Plus, t("library.new_library"), Route::NewLibrary),
        place(Icon::Ai, t("ai.title"), Route::AiPrograms),
        place(Icon::Person, t("sharing.account_title"), Route::Account),
        Choice {
            words: t("quick.words_settings"),
            ..place(
                Icon::Settings,
                t("settings.title"),
                Route::Settings(Section::default()),
            )
        },
        place(
            Icon::Look,
            t("settings.section_look"),
            Route::Settings(Section::Look),
        ),
        place(
            Icon::Panels,
            t("settings.section_layout"),
            Route::Settings(Section::Layout),
        ),
        place(
            Icon::Language,
            t("settings.section_general"),
            Route::Settings(Section::General),
        ),
        place(
            Icon::Keyboard,
            t("settings.section_shortcuts"),
            Route::Settings(Section::Shortcuts),
        ),
        place(
            Icon::Lock,
            t("settings.section_privacy"),
            Route::Settings(Section::Privacy),
        ),
        place(
            Icon::Backup,
            t("settings.section_backup"),
            Route::Settings(Section::Backup),
        ),
        place(
            Icon::Info,
            t("settings.section_about"),
            Route::Settings(Section::About),
        ),
    ];
    all.extend(app.libraries.get_untracked().iter().map(|library| {
        place(
            Icon::Library,
            i18n::library_name(library),
            Route::browse(Filter::library(&library.id)),
        )
    }));
    all.extend(app.kinds().into_iter().map(|kind| {
        place(
            of_kind(kind),
            i18n::kinds(kind),
            Route::browse(Filter::kind(kind)),
        )
    }));
    // Each library keeps its own.
    all.extend(app.editable().into_iter().map(|library| Choice {
        detail: i18n::library_name(&library),
        words: t("quick.words_deleted"),
        then: Some(show_deleted),
        ..place(
            Icon::Trash,
            t("sharing.deleted_title"),
            Route::Library(library.id),
        )
    }));
    all
}

/// The places that somebody means with what they wrote, the closest first; without words, the first ones.
fn named(places: &[Choice], wanted: &str) -> Vec<Choice> {
    if wanted.trim().is_empty() {
        return places.iter().take(6).cloned().collect();
    }
    let mut found: Vec<(u8, &Choice)> = (places.iter())
        .filter_map(|c| Some((closeness(wanted, &c.title, &c.words)?, c)))
        .collect();
    found.sort_by_key(|(far, _)| *far);
    found.into_iter().take(5).map(|(_, c)| c.clone()).collect()
}

/// What was written is the whole name.
fn is_called(name: &str, written: &str) -> bool {
    closeness(written, name, "") == Some(0) && closeness(name, written.trim(), "") == Some(0)
}

#[component]
pub fn Palette() -> impl IntoView {
    let app = app();
    let text = RwSignal::new(String::new());
    let at = RwSignal::new(0usize);
    let id = StoredValue::new(uid("palette"));
    let list = NodeRef::<html::Ul>::new();
    let dialog = NodeRef::<html::Dialog>::new();
    let close = move || app.palette.set(false);
    let before: StoredValue<Option<web_sys::Element>, LocalStorage> =
        StoredValue::new_local(document().active_element());

    // The quick window can take this one to another place.
    Effect::new(move |before: Option<Route>| {
        let now = app.nav.route();
        if before.is_some_and(|before| before != now) {
            close();
        }
        now
    });
    let found = ask(move || {
        let query = Filter::search(&text.get()).query(app.lang(), false);
        Some(ListItems {
            query: ItemsQuery { limit: 8, ..query },
        })
    });
    let all_places = StoredValue::new(untrack(places));
    let choices = Memo::new_with_compare(
        move |_| {
            let titled = |n: usize, title: &str| (n == 0).then(|| t(title));
            let places = all_places.with_value(|all| text.with(|text| named(all, text)));
            // Who writes the whole name of a place goes there: the texts that also have that word come after it.
            let named = text.with(|text| places.first().is_some_and(|c| is_called(&c.title, text)));
            let items = found.with(|f| f.ready().map(|p| p.items.clone()).unwrap_or_default());
            let texts = items.into_iter().enumerate().map(|(n, card)| Choice {
                icon: of_kind(card.item.path.kind),
                title: card.title,
                detail: app.library_name(&card.item.library),
                words: String::new(),
                to: Route::item(card.item),
                then: None,
                part: titled(n, "quick.part_items"),
            });
            let places = places.into_iter().enumerate().map(|(n, c)| Choice {
                part: titled(n, "quick.part_places"),
                ..c
            });
            if named {
                places.chain(texts).collect()
            } else {
                texts.chain(places).collect::<Vec<_>>()
            }
        },
        |_, _| true,
    );
    Effect::new(move |_| {
        text.track();
        at.set(0);
    });

    Effect::new(move |_| {
        if let Some(dialog) = dialog.get()
            && !dialog.open()
        {
            let _ = dialog.show_modal();
        }
    });
    on_cleanup(move || {
        if let Some(Some(element)) = before.try_get_value()
            && let Ok(element) = wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(element)
        {
            dom::next_frame(move || {
                let _ = element.focus();
            });
        }
    });

    let go = move |n: usize| {
        if let Some(choice) = choices.with_untracked(|c| c.get(n).cloned()) {
            close();
            app.nav.go(choice.to);
            if let Some(then) = choice.then {
                then();
            }
        }
    };
    let step = move |by: isize| {
        let amount = choices.with_untracked(Vec::len);
        if amount == 0 {
            return;
        }
        let next = (at.get_untracked() as isize + by).rem_euclid(amount as isize) as usize;
        at.set(next);
        if let Some(row) = list
            .get_untracked()
            .and_then(|l| dom::all(&l, "[role=option]").into_iter().nth(next))
        {
            dom::scroll_to_see(&row);
        }
    };

    view! {
        <dialog
            class="dialog palette"
            node_ref=dialog
            aria-label=t("common.search_everything")
            on:cancel=move |event: web_sys::Event| {
                event.prevent_default();
                close();
            }
            on:mousedown=move |event| {
                if event.target() == event.current_target() {
                    close();
                }
            }
        >
            <div class="dialog-box">
                <div class="palette-field">
                    <Glyph icon=Icon::Search />
                    <input
                        type="text"
                        role="combobox"
                        autocomplete="off"
                        autofocus
                        aria-label=t("common.search_everything")
                        aria-expanded="true"
                        aria-controls=id.get_value()
                        aria-activedescendant=move || format!("{}-{}", id.get_value(), at.get())
                        placeholder=t("quick.palette_placeholder")
                        on:input=move |event| text.set(event_target_value(&event))
                        on:keydown=move |event| {
                            if dom::composing(&event) {
                                return;
                            }
                            match event.key().as_str() {
                                "ArrowDown" => step(1),
                                "ArrowUp" => step(-1),
                                "Enter" => go(at.get_untracked()),
                                _ => return,
                            }
                            event.prevent_default();
                        }
                    />
                </div>
                <ul class="palette-list" id=id.get_value() role="listbox" node_ref=list aria-label=t("quick.results")>
                    {move || {
                        choices
                            .get()
                            .into_iter()
                            .enumerate()
                            .map(|(n, choice)| {
                                view! {
                                    {choice
                                        .part
                                        .map(|part| view! { <li class="palette-part" role="presentation">{part}</li> })}
                                    <li
                                        class="palette-option"
                                        id=format!("{}-{n}", id.get_value())
                                        role="option"
                                        aria-selected=move || (at.get() == n).to_string()
                                        on:click=move |_| go(n)
                                        on:pointermove=move |_| {
                                            if at.get_untracked() != n {
                                                at.set(n);
                                            }
                                        }
                                    >
                                        <Glyph icon=choice.icon />
                                        <span class="palette-title">{choice.title}</span>
                                        <span class="palette-detail">{choice.detail}</span>
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ul>
                <p class="palette-empty" role="status">
                    {move || {
                        choices
                            .with(Vec::is_empty)
                            .then(|| view! { <strong>{t("library.nothing_found")}</strong> <br /> {t("library.nothing_found_text")} })
                    }}
                </p>
            </div>
        </dialog>
    }
}
