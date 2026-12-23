//! Beside the writing: the original of a translation, what is worth looking at and how it will look.

use app_shared::{CheckReport, Finding, LibraryInfo, Preview};
use leptos::prelude::*;
use library_core::{skill, text};
use wasm_bindgen::JsCast;

use super::form::{Form, copied_too, has_help};
use super::model::{Pane, Writing, draft_of};
use super::start;
use crate::i18n::{self, t, tf, tn};
use crate::icons::{Glyph, Icon};
use crate::parts::{ByPlace, FindingList, InFiles, Prose};
use crate::screens::libraries::words::{is_public, may_they_read};
use crate::state::{Load, app, ask};
use crate::ui::{Button, ErrorNotice, Mood, Notice};

// ── What is worth looking at ────────────────────────────────────────────────────────────────────────────

/// The heading below which nothing of what was written for the AI is copied.
fn not_copied(writing: Writing) -> Option<String> {
    let settled = writing.settled;
    settled.with(|form| text::help_heading(&form.text).map(str::to_owned))
}

/// What the person would want to know now: what does not let it be saved, what is not safe and what is not copied.
pub fn to_look_at(writing: Writing) -> u32 {
    let safety = writing
        .checks
        .with(|c| c.ready().map_or(0, |r| r.safety.len()));
    let files: usize = in_files(writing).iter().map(|(_, all)| all.len()).sum();
    let not_copied = usize::from(not_copied(writing).is_some());
    (writing.errors().len() + safety + files + not_copied) as u32
}

/// What there is in its files, which cannot be changed here. What they need and the person has declared meanwhile is no
/// longer something to say.
fn in_files(writing: Writing) -> Vec<(String, Vec<Finding>)> {
    let declared: Vec<String> = writing.settled.with(|form| {
        let needs = form.needs.all.iter().filter(|need| need.on);
        needs.map(|need| need.id.to_string()).collect()
    });
    let mut files = writing.beside.with_value(|b| b.in_files.clone());
    for (_, findings) in &mut files {
        findings.retain(|f| {
            f.code != "undeclared_permission" || !f.values.iter().any(|v| declared.contains(v))
        });
    }
    files.retain(|(_, findings)| !findings.is_empty());
    files
}

#[component]
pub fn Checks(writing: Writing) -> impl IntoView {
    // The list is drawn again after every pause: it stays open if it was.
    let open = RwSignal::new(false);
    let place = Memo::new(move |_| app().library(&writing.place()));
    view! {
        <section class="editor-part" data-side="checks" aria-labelledby="editor-checks">
            <h2 id="editor-checks" tabindex="-1">{t("editor.checks")}</h2>
            {move || match writing.checks.get() {
                _ if writing.untouched() => view! { <p class="editor-quiet">{t("editor.checks_empty")}</p> }.into_any(),
                Load::Waiting => view! { <p class="muted">{t("editor.checking")}</p> }.into_any(),
                Load::Failed(error) => view! { <ErrorNotice error /> }.into_any(),
                Load::Ready(report) => {
                    let errors = writing.errors();
                    view! { <Report writing errors report open place=place.get() /> }.into_any()
                }
            }}
        </section>
    }
}

#[component]
fn Report(
    writing: Writing,
    errors: Vec<Finding>,
    report: CheckReport,
    open: RwSignal<bool>,
    #[prop(optional_no_strip)] place: Option<LibraryInfo>,
) -> impl IntoView {
    let CheckReport {
        safety, community, ..
    } = report;
    // It is drawn again with each new report, which comes after each change.
    let safety = ByPlace {
        files: untrack(|| in_files(writing)),
        ..ByPlace::of(&safety)
    };
    let nothing = safety.text.is_empty() && safety.files.is_empty();
    let not_copied = untrack(|| not_copied(writing));
    let quiet = errors.is_empty() && nothing && not_copied.is_none();
    let serious = safety.is_serious();
    let in_text = safety.text.iter().any(|f| f.blocks_sharing);
    let blocks =
        in_text || (safety.files.iter()).any(|(_, all)| all.iter().any(|f| f.blocks_sharing));
    // Of somebody's data, what matters is who will read it, also if the library does not open now: it can open again.
    let is_personal = |f: &Finding| f.code == "personal_data";
    let personal = safety.text.iter().any(is_personal);
    let place = place.filter(|_| personal);
    // With something else in the list, the question would be of only a part of it.
    let only_that = safety.files.is_empty() && safety.text.iter().all(is_personal);
    let title = place.as_ref().filter(|_| only_that).and_then(may_they_read);
    let what_then = match place {
        _ if blocks => "editor.safety_blocks",
        Some(library) if is_public(&library) => "editor.safety_public",
        _ => "editor.safety_text",
    };
    let asks = community.len() as u32;
    view! {
        {(!errors.is_empty())
            .then(|| {
                view! {
                    <Notice mood=Mood::Bad icon=Icon::Warning title=t("editor.errors_title")>
                        <Places writing findings=errors />
                    </Notice>
                }
            })}
        {(!nothing)
            .then(|| {
                view! {
                    <Notice
                        mood=if serious { Mood::Bad } else { Mood::Warn }
                        icon=Icon::ShieldAlert
                        title=title.unwrap_or_else(|| t("editor.safety_title"))
                    >
                        {(!safety.text.is_empty())
                            .then(|| {
                                view! {
                                    <FindingList findings=safety.text on_place=move |field: String| writing.show_field(&field) />
                                }
                            })}
                        <InFiles
                            files=safety.files
                            on_read=Some(Callback::from(move |file: String| writing.reading.set(Some(file))))
                        />
                        <p class="hint">{t(what_then)}</p>
                    </Notice>
                }
            })}
        {not_copied
            .map(|heading| {
                view! {
                    <Notice title=tf("editor.not_copied", &[("heading", &heading)])>
                        <button
                            type="button"
                            class="link-btn"
                            on:click=move |_| writing.fields.text.update(|text| *text = copied_too(text))
                        >
                            {t("editor.copy_too")}
                        </button>
                    </Notice>
                }
            })}
        {quiet
            .then(|| {
                view! {
                    <p class="editor-quiet">
                        <Glyph icon=Icon::Check />
                        <span>{t("editor.nothing_found")}</span>
                    </p>
                }
            })}
        {(asks > 0)
            .then(|| {
                view! {
                    <details
                        class="editor-community"
                        open=open.get_untracked()
                        on:toggle=move |event| {
                            let details = event.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
                            open.set(details.is_some_and(|d| d.has_attribute("open")));
                        }
                    >
                        <summary>{tn("editor.community", asks)}</summary>
                        <p class="hint">{t("editor.community_help")}</p>
                        <Places writing findings=community />
                    </details>
                }
            })}
    }
}

/// Each thing takes the person to where it is put right.
#[component]
fn Places(writing: Writing, findings: Vec<Finding>) -> impl IntoView {
    view! {
        <ul class="editor-places">
            {findings
                .into_iter()
                .map(|finding| {
                    let field = finding.field.clone().unwrap_or_default();
                    view! {
                        <li>
                            <button type="button" class="link-btn" on:click=move |_| writing.show_field(&field)>
                                {i18n::finding(&finding)}
                            </button>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

// ── How it will look ────────────────────────────────────────────────────────────────────────────────────

/// The page as whoever opens it will read it.
#[component]
pub fn Look(writing: Writing) -> impl IntoView {
    let settled = writing.settled;
    let part =
        move |read: fn(&Form) -> &String| Memo::new(move |_| settled.with(|f| read(f).clone()));
    let (title, description) = (part(|f| &f.title), part(|f| &f.description));
    let (text, help) = (part(|f| &f.text), part(|f| &f.help));
    let draw = move |from: Memo<String>| {
        ask(move || {
            Some(Preview {
                markdown: from.get(),
            })
        })
    };
    let (text_html, help_html) = (draw(text), draw(help));
    let lang = Memo::new(move |_| settled.with(|f| f.lang));
    let nothing = Memo::new(move |_| {
        [title, description, text, help]
            .iter()
            .all(|part| part.with(|p| p.trim().is_empty()))
    });
    let failed = move |load: RwSignal<Load<String>>| {
        load.with(|l| match l {
            Load::Failed(error) => Some(error.clone()),
            _ => None,
        })
    };
    let html = |load: RwSignal<Load<String>>| load.with(|l| l.ready().cloned().unwrap_or_default());
    let shows_help = has_help(writing.kind);
    view! {
        <section class="editor-part" data-side="look" aria-labelledby="editor-look">
            <h2 id="editor-look">{t("editor.look")}</h2>
            {move || {
                if nothing.get() {
                    return view! { <p class="editor-look-empty">{t("editor.look_empty")}</p> }.into_any();
                }
                if let Some(error) = failed(text_html).or_else(|| failed(help_html)) {
                    return view! { <ErrorNotice error /> }.into_any();
                }
                view! {
                    <div class="editor-look" lang=move || lang.get().as_str()>
                        <h3>{move || Some(title.get()).filter(|t| !t.trim().is_empty()).unwrap_or_else(|| t("editor.no_title"))}</h3>
                        {move || {
                            Some(description.get())
                                .filter(|d| !d.trim().is_empty())
                                .map(|d| view! { <p class="editor-look-for">{d}</p> })
                        }}
                        <div class="letter">
                            {move || {
                                if text.with(|t| t.trim().is_empty()) {
                                    view! { <p class="muted">{t("editor.look_no_text")}</p> }.into_any()
                                } else {
                                    view! { <Prose html=html(text_html) lang=lang.get() /> }.into_any()
                                }
                            }}
                        </div>
                        {move || {
                            (shows_help && !help.with(|h| h.trim().is_empty()))
                                .then(|| {
                                    view! {
                                        <div class="help">
                                            <h4>{t("editor.help")}</h4>
                                            <Prose html=html(help_html) lang=lang.get() />
                                        </div>
                                    }
                                })
                        }}
                    </div>
                }
                    .into_any()
            }}
        </section>
    }
}

// ── The original of a translation ───────────────────────────────────────────────────────────────────────

#[component]
pub fn Original(writing: Writing) -> impl IntoView {
    let original = writing.beside.with_value(|b| b.original.clone());
    original.map(|original| {
        let (lang, title) = (original.card.lang, original.card.title.clone());
        let mine = writing.fields;
        let words = Form::of(&draft_of(&original));
        let empty = Memo::new(move |_| {
            [mine.title, mine.description, mine.text, mine.help]
                .iter()
                .all(|field| field.with(|f| f.trim().is_empty()))
        });
        let copy = move || {
            let mut form = untrack(|| mine.form());
            start::copy_words(&mut form, &words);
            mine.write(form);
            writing.show_field("title");
        };
        let compatibility = skill::compatibility_of(&original.meta);
        let permissions: Vec<String> = original
            .meta
            .permissions
            .iter()
            .flatten()
            .filter(|p| !p.purpose.trim().is_empty())
            .map(|p| i18n::pair(&i18n::permission(p.id), &p.purpose))
            .collect();
        view! {
            <section class="editor-part" data-side="original" aria-labelledby="editor-original">
                <h2 id="editor-original">{tf("editor.original", &[("lang", &i18n::lang_name(lang))])}</h2>
                {move || {
                    empty
                        .get()
                        .then(|| {
                            let copy = copy.clone();
                            view! {
                                <div class="editor-copy-original">
                                    <Button icon=Icon::Copy on_press=copy>{t("editor.original_copy")}</Button>
                                    <p class="hint">{t("editor.original_copy_help")}</p>
                                </div>
                            }
                        })
                }}
                <div class="editor-look" lang=lang.as_str()>
                    <h3>{title}</h3>
                    {(!original.card.description.is_empty())
                        .then(|| view! { <p class="editor-look-for">{original.card.description.clone()}</p> })}
                    {original.meta.trigger.clone().map(|trigger| view! { <p class="editor-look-for">{trigger}</p> })}
                    {(!compatibility.is_empty()).then(|| view! { <p class="editor-look-for">{compatibility}</p> })}
                    <div class="letter">
                        <Prose html=original.text_html.clone() lang />
                    </div>
                    {(!original.help_html.trim().is_empty())
                        .then(|| view! { <div class="help"><Prose html=original.help_html.clone() lang /></div> })}
                    {(!permissions.is_empty())
                        .then(|| {
                            view! {
                                <ul class="editor-original-needs">
                                    {permissions.into_iter().map(|p| view! { <li>{p}</li> }).collect_view()}
                                </ul>
                            }
                        })}
                </div>
            </section>
        }
    })
}

/// Takes the person to the checks, also when they are out of sight.
pub fn show_checks(writing: Writing) {
    writing.pane.set(Pane::Checks);
    crate::dom::next_frame(|| {
        if let Some(root) = crate::dom::root()
            && let Some(title) = crate::dom::all(&root, "#editor-checks").first()
        {
            let _ = title.focus();
            crate::dom::scroll_to_see(title);
        }
    });
}
