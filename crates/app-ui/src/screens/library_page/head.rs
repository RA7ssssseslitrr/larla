//! The name, the description and the colour of the library, and changing them in their place.

use app_shared::*;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::super::libraries::form::{Fields, Form};
use super::super::libraries::words;
use super::Here;
use crate::dom;
use crate::i18n::{self, t};
use crate::icons::{Glyph, Icon};
use crate::nav::{Filter, Route};
use crate::state::app;
use crate::theme::safe_color;
use crate::transport::call;
use crate::ui::*;

#[component]
pub fn Head(here: Here) -> impl IntoView {
    let editing = RwSignal::new(false);
    let node = NodeRef::<html::Div>::new();
    let focus = move |what: &'static str| {
        dom::next_frame(move || {
            if let Some(node) = node.try_get_untracked().flatten() {
                dom::focus_first(&node, what);
            }
        })
    };
    let open = Callback::new(move |()| {
        editing.set(true);
        focus("input, button");
    });
    let close = Callback::new(move |()| {
        editing.set(false);
        focus(".library-edit");
    });
    view! {
        <div node_ref=node>
            {move || {
                if editing.get() {
                    view! { <Editing here on_close=close /> }.into_any()
                } else {
                    view! { <Shown here on_edit=open /> }.into_any()
                }
            }}
        </div>
    }
}

/// Who sees it and how much there is, and also that it can only be read, which nothing else in the page says.
fn facts(library: &LibraryInfo) -> String {
    let only_read = library.kind == LibraryKind::Shared && !library.can_edit;
    let only_read = only_read.then(|| t("sharing.facts_only_read"));
    let all = [words::in_short(library)].into_iter().chain(only_read);
    let said: Vec<String> = all.filter(|fact| !fact.is_empty()).collect();
    said.join(" · ")
}

#[component]
fn Shown(here: Here, on_edit: Callback<()>) -> impl IntoView {
    let (id, empty) = (here.id(), here.follow(|l| l.items == 0 && l.can_edit));
    let list = Route::browse(Filter::library(&id));
    let first = Route::NewItem {
        kind: None,
        library: Some(id),
    };
    let description = here.follow(i18n::library_description);
    let broken = here.follow(words::closed);
    // There is one main button: when something has to be chosen or answered, it is that one.
    let decide = here.follow(|l| {
        matches!(
            l.sync,
            SyncState::NeedsDecision { .. } | SyncState::Asks { .. }
        ) || words::cut(l).is_some()
    });
    view! {
        <header class="page-head library-head">
            <span
                class="library-badge"
                aria-hidden="true"
                style:--dot=move || here.get(|l| safe_color(&l.color)).unwrap_or_else(|| "#888888".into())
            >
                <Glyph icon=Icon::Library />
            </span>
            <div class="page-title">
                <h1 tabindex="-1" use:few_lines>{move || here.get(i18n::library_name)}</h1>
                {move || {
                    let text = description.get();
                    (!text.is_empty()).then(|| view! { <p use:few_lines>{text}</p> })
                }} <p class="library-facts">{move || here.get(facts)}</p>
            </div>
            <div class="page-actions">
                {move || {
                    here.get(|l| l.can_edit && !words::closed(l))
                        .then(|| {
                            view! {
                                <IconButton
                                    icon=Icon::Edit
                                    label=t("sharing.edit")
                                    class="library-edit"
                                    on_press=on_edit
                                />
                            }
                        })
                }}
                {move || {
                    let (list, first) = (list.clone(), first.clone());
                    if broken.get() {
                        return None;
                    }
                    Some(if empty.get() {
                        view! {
                            <Button tone=Tone::Primary icon=Icon::Plus on_press=move || app().nav.go(first.clone())>
                                {t("library.write_first")}
                            </Button>
                        }
                    } else {
                        view! {
                            <Button
                                tone=if decide.get() { Tone::Normal } else { Tone::Primary }
                                on_press=move || app().nav.go(list.clone())
                            >
                                {t("sharing.see_items")}
                            </Button>
                        }
                    })
                }}
            </div>
        </header>
    }
}

fn draft_of(library: &LibraryInfo) -> Option<LibraryDraft> {
    Some(LibraryDraft {
        name: library.name.clone(),
        description: library.description.clone(),
        color: library.color.clone(),
    })
}

#[component]
fn Editing(here: Here, on_close: Callback<()>) -> impl IntoView {
    let Some(before) = here.now(draft_of) else {
        return ().into_any();
    };
    let form = Form::new(before.clone());
    let was = before.clone();
    let says_another = Memo::new(move |_| form.says_another(&was));
    let busy = RwSignal::new(false);
    let shared = here.now(|l| l.kind == LibraryKind::Shared);
    let personal = here.now(|l| l.kind == LibraryKind::Personal);
    let save = move || {
        if busy.get_untracked() {
            return;
        }
        let (draft, before) = (form.draft(), before.clone());
        if draft == before {
            return on_close.run(());
        }
        busy.set(true);
        form.error.set(None);
        let library = here.id();
        spawn_local(async move {
            let answer = call(UpdateLibrary {
                library: library.clone(),
                draft,
            })
            .await;
            if busy.try_set(false).is_some() {
                return app().toasts.if_failed(&answer);
            }
            match answer {
                Ok(_) => {
                    app()
                        .toasts
                        .done_with(t("sharing.edited"), t("common.undo"), move || {
                            app().run(UpdateLibrary {
                                library: library.clone(),
                                draft: before.clone(),
                            })
                        });
                    on_close.run(());
                }
                Err(error) => form.error.set(Some(error)),
            }
        });
    };
    let save = Callback::new(move |()| save());
    view! {
        <section
            class="card library-form"
            aria-label=t("sharing.edit")
            on:keydown=move |event| {
                if event.key() == "Escape" && !dom::composing(&event) {
                    on_close.run(());
                }
            }
        >
            <Fields form on_enter=save only_color=personal />
            {shared
                .then(|| {
                    let said = move || {
                        let shared = t("sharing.edit_shared");
                        if says_another.get() {
                            i18n::both(&shared, &t("sharing.edit_already_sent"))
                        } else {
                            shared
                        }
                    };
                    view! { <p class="muted" role="status">{said}</p> }
                })}
            <div class="form-actions">
                <Button on_press=on_close>{t("common.cancel")}</Button>
                <SaveButton busy on_press=save>
                    {t("common.save")}
                </SaveButton>
            </div>
        </section>
    }
    .into_any()
}
