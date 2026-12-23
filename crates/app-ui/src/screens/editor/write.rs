//! The side where people write: the title, what it is for, the text and, folded, everything else.

use app_shared::Finding;
use leptos::prelude::*;
use library_core::{ItemKind, skill};

use super::blanks::{AddBlank, write_at};
use super::can_do::CanDo;
use super::details::Details;
use super::form::{has_help, has_link};
use super::model::{Lost, Writing, draft_of};
use super::start::{next_step, original_hash};
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::parts::SupportFiles;
use crate::ui::{Button, Mood, Notice, TextArea, TextField, Tone};

/// The text grows with what is written: what moves is the whole side, not a box inside another.
const NO_END: u32 = 100_000;

#[component]
pub fn Write(writing: Writing) -> impl IntoView {
    let kind = writing.kind;
    let fields = writing.fields;
    let lang = move || fields.lang.get().as_str();
    // Nobody is asked to write it: it comes in the skills of other programs. Once there, it does not go away while it is
    // being emptied.
    let of_original = writing
        .beside
        .with_value(|b| {
            b.original
                .as_ref()
                .map(|o| skill::compatibility_of(&o.meta))
        })
        .is_some_and(|said| !said.is_empty());
    let asks_needs = Memo::new(move |before: Option<&bool>| {
        before == Some(&true) || of_original || !fields.compatibility.with(String::is_empty)
    });
    view! {
        <div class="editor-write" data-side="write">
            <div class="editor-form">
                <Restored writing />
                <OriginalChanged writing />
                <div data-field="title" lang=lang>
                    <TextField label=t("editor.title") value=fields.title error=writing.error_of("title") />
                </div>
                <div data-field="description" lang=lang>
                    <TextArea
                        label=t("editor.description")
                        value=fields.description
                        hint=t("editor.description_help")
                        rows=1
                        max_rows=4
                    />
                </div>
                {(kind == ItemKind::Skill)
                    .then(|| {
                        view! {
                            <div data-field="trigger" lang=lang>
                                <TextArea
                                    label=t("editor.trigger")
                                    value=fields.trigger
                                    hint=t("editor.trigger_help")
                                    rows=1
                                    max_rows=6
                                />
                            </div>
                        }
                    })}
                {move || {
                    asks_needs
                        .get()
                        .then(|| {
                            view! {
                                <div data-field="compatibility" lang=lang>
                                    <TextArea
                                        label=t("item.compatibility")
                                        value=fields.compatibility
                                        rows=1
                                        max_rows=6
                                    />
                                </div>
                            }
                        })
                }}
                {(has_link(kind) || !fields.link.with_untracked(String::is_empty))
                    .then(|| {
                        view! {
                            <div data-field="link">
                                <TextField
                                    label=t("editor.link")
                                    value=fields.link
                                    kind="url"
                                    placeholder="https://"
                                    hint=t(if kind == ItemKind::Flow { "editor.link_flow" } else { "editor.link_plugin" })
                                    error=writing.error_of("link")
                                />
                            </div>
                        }
                    })}
                <Text writing />
                {has_help(kind)
                    .then(|| {
                        view! {
                            <div data-field="help" lang=lang>
                                <TextArea
                                    label=t("editor.help")
                                    value=fields.help
                                    hint=t("editor.help_help")
                                    rows=2
                                    max_rows=NO_END
                                />
                            </div>
                        }
                    })}
                {kind.declares_permissions().then(|| view! { <CanDo writing /> })}
                <Files writing />
                <Details writing />
            </div>
        </div>
    }
}

/// The text itself, with what helps to write it.
#[component]
fn Text(writing: Writing) -> impl IntoView {
    let kind = writing.kind;
    let fields = writing.fields;
    let label = t(match kind {
        ItemKind::Prompt => "item.text_prompt",
        ItemKind::Skill | ItemKind::Agent => "item.text_instructions",
        ItemKind::Process => "item.text_steps",
        ItemKind::Guide | ItemKind::Plugin | ItemKind::Flow => "editor.text_guide",
    });
    let hint = t(match kind {
        ItemKind::Prompt => "editor.text_prompt_help",
        ItemKind::Skill => "editor.text_skill_help",
        ItemKind::Agent => "editor.text_agent_help",
        ItemKind::Process => "editor.text_process_help",
        ItemKind::Guide => "editor.text_guide_help",
        ItemKind::Plugin => "editor.text_plugin_help",
        ItemKind::Flow => "editor.text_flow_help",
    });
    let add_step = move || {
        let lang = fields.lang.get_untracked();
        let (at, step) = fields.text.with_untracked(|body| next_step(body, lang));
        write_at(writing, at, at, &step);
        // Below its heading, where the help says to write.
        if let Some(area) = writing.area.get_untracked() {
            let below = at + step.trim_end().encode_utf16().count() as u32 + 1;
            let _ = area.set_selection_range(below, below);
        }
    };
    view! {
        <div class="editor-text">
            <div class="editor-text-head">
                <h2 aria-hidden="true">{label.clone()}</h2>
                <div class="editor-tools">
                    {(kind == ItemKind::Process)
                        .then(|| view! { <Button icon=Icon::Plus on_press=add_step>{t("editor.add_step")}</Button> })}
                    <AddBlank writing />
                </div>
            </div>
            <div data-field="body" lang=move || fields.lang.get().as_str()>
                <TextArea
                    label
                    hide_label=true
                    value=fields.text
                    hint
                    error=writing.error_of("body")
                    rows=12
                    max_rows=NO_END
                    node=writing.area
                />
            </div>
        </div>
    }
}

/// The support files of a skill. They are read, not written: the program that uses them needs them as they are.
#[component]
fn Files(writing: Writing) -> impl IntoView {
    let (files, found) = writing
        .beside
        .with_value(|b| (b.files.clone(), b.in_files.clone()));
    (!files.is_empty()).then(|| {
        let findings: Vec<Finding> = found.into_iter().flat_map(|(_, all)| all).collect();
        view! {
            <section class="editor-files">
                <h2>{t("item.files")}</h2>
                <SupportFiles files findings on_read=move |file: String| writing.reading.set(Some(file)) />
                <p class="hint">{t("editor.files_help")}</p>
            </section>
        }
    })
}

/// What was being written another day is already in its place: this says it, and lets it be thrown away.
#[component]
fn Restored(writing: Writing) -> impl IntoView {
    move || {
        writing.restored.get().map(|at| {
            let when = i18n::ago(at);
            let (title, text) = match writing.lost.get_value() {
                None => (t("editor.restored"), "editor.restored_text"),
                Some(Lost::Gone) => (t("editor.lost_title"), "editor.lost_text"),
                Some(Lost::Closed(library)) => {
                    (tf("home.notice.closed", &[("library", &library)]), "editor.lost_text")
                }
                Some(Lost::OnlyRead(library)) => {
                    (tf("editor.only_read_title", &[("library", &library)]), "editor.lost_text")
                }
            };
            view! {
                <Notice icon=Icon::Clock title>
                    <p>{tf(text, &[("when", &when)])}</p>
                    <div class="notice-actions">
                        <Button on_press=move || writing.restored.set(None)>{t("editor.keep")}</Button>
                        <Button tone=Tone::Quiet on_press=move || writing.discard()>{t("editor.discard")}</Button>
                    </div>
                </Notice>
            }
        })
    }
}

/// A translation whose original is no longer the text that was translated.
#[component]
fn OriginalChanged(writing: Writing) -> impl IntoView {
    let now = move || {
        writing
            .beside
            .with_value(|b| b.original.as_ref().map(|o| original_hash(&draft_of(o))))
    };
    let old = now().is_some_and(|hash| {
        writing.base.with_untracked(|b| {
            let from = b.draft.meta.translated_from.as_ref();
            from.is_some_and(|from| from.hash != hash)
        })
    });
    let follows = writing.fields.follows;
    old.then(|| {
        view! {
            <Notice mood=Mood::Warn icon=Icon::Language title=t("editor.original_changed")>
                <p>{t("editor.original_changed_text")}</p>
                <crate::ui::Checkbox
                    label=t("editor.original_followed")
                    on=Signal::derive(move || follows.with(Option::is_some))
                    on_change=move |on: bool| follows.set(on.then(now).flatten())
                />
            </Notice>
        }
    })
}
