//! The files that go with a skill: which ones there are and what each one says, as an AI would read it.

use app_shared::{Finding, ItemRef, ReadSupportFile, ShowInFolder, SupportText};
use leptos::prelude::*;

use super::fold::Fold;
use super::safety::{ByPlace, FindingList, in_sight};
use crate::i18n::{t, tf, tn};
use crate::icons::{Glyph, Icon};
use crate::state::{Load, app, ask};
use crate::ui::{
    Button, Dialog, DialogActions, DialogBody, ErrorNotice, Mood, Notice, Place, Skeleton, Tone,
};

/// The ones that are seen without unfolding the rest.
const AT_ONCE: usize = 6;

/// The names of the files, with a mark in those that have something to look at. Pressing one shows it.
#[component]
pub fn SupportFiles(
    files: Vec<String>,
    findings: Vec<Finding>,
    #[prop(into)] on_read: Callback<(String,)>,
) -> impl IntoView {
    let warned = ByPlace::of(&findings).files;
    let (mut first, mut rest): (Vec<String>, Vec<String>) = files
        .into_iter()
        .partition(|file| warned.iter().any(|(name, _)| name == file));
    first.append(&mut rest);
    let rest = if first.len() > AT_ONCE + 1 {
        first.split_off(AT_ONCE)
    } else {
        rest
    };
    let more = rest.len() as u32;
    let lines = move |files: Vec<String>| {
        view! {
            <ul class="support-files">
                {files
                    .into_iter()
                    .map(|file| {
                        let has_findings = warned.iter().any(|(name, _)| *name == file);
                        let read = file.clone();
                        view! {
                            <li>
                                <button type="button" class="support-file" on:click=move |_| on_read.run((read.clone(),))>
                                    <Glyph icon=Icon::File />
                                    <span class="support-name" translate="no">
                                        {file}
                                    </span>
                                    {has_findings
                                        .then(|| {
                                            view! {
                                                <span class="item-mark mood-warn">
                                                    <Glyph icon=Icon::ShieldAlert />
                                                    <span class="only-read">{t("library.has_warnings")}</span>
                                                </span>
                                            }
                                        })}
                                    <Glyph icon=Icon::ChevronRight />
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        }
    };
    view! {
        {lines.clone()(first)}
        {(more > 0).then(|| view! { <Fold title=tn("item.more_files", more)>{lines(rest)}</Fold> })}
    }
}

/// One of the files, over what was open. `reading` says which one.
#[component]
pub fn SupportReader(item: ItemRef, reading: RwSignal<Option<String>>) -> impl IntoView {
    move || {
        reading.get().map(
            |file| view! { <Reader item=item.clone() file on_close=move || reading.set(None) /> },
        )
    }
}

#[component]
fn Reader(item: ItemRef, file: String, #[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let again = Trigger::new();
    let (of, name) = (item.clone(), file.clone());
    let text = ask(move || {
        again.track();
        Some(ReadSupportFile {
            item: of.clone(),
            file: name.clone(),
        })
    });
    let show = move || {
        app().run(ShowInFolder {
            library: item.library.clone(),
            item: Some(item.path.clone()),
        });
    };
    view! {
        <Dialog title=file.clone() place=Place::Wide on_close>
            <DialogBody>
                {move || match text.get() {
                    Load::Waiting => view! { <Skeleton rows=6 /> }.into_any(),
                    Load::Failed(error) => view! { <ErrorNotice error retry=move || again.notify() /> }.into_any(),
                    Load::Ready(text) => view! { <Said text /> }.into_any(),
                }}
            </DialogBody>
            <DialogActions>
                <Button tone=Tone::Quiet icon=Icon::Folder class="btn-start" on_press=show>
                    {t("item.show_in_folder")}
                </Button>
                <Button on_press=on_close>{t("common.close")}</Button>
            </DialogActions>
        </Dialog>
    }
}

/// First what is wrong with it, and then every letter as it is: nothing is drawn like a page.
#[component]
fn Said(text: SupportText) -> impl IntoView {
    let SupportText {
        file,
        text,
        cut,
        findings,
    } = text;
    let serious = ByPlace::of(&findings).is_serious();
    // It came after the window opened: whoever does not use the mouse can move it with the arrows without looking for it.
    let read = NodeRef::<leptos::html::Pre>::new();
    Effect::new(move |_| {
        if let Some(read) = read.get() {
            let still = web_sys::FocusOptions::new();
            still.set_prevent_scroll(true);
            let _ = read.focus_with_options(&still);
        }
    });
    let content = match text {
        None => view! {
            <Notice mood=Mood::Warn icon=Icon::File title=t("item.file_not_text")>
                <p>{t("item.file_not_text_help")}</p>
            </Notice>
        }
        .into_any(),
        Some(text) if text.trim().is_empty() => {
            view! { <p class="muted">{t("item.file_empty")}</p> }.into_any()
        }
        Some(text) => view! {
            <p class="muted">{t("item.file_as_read")}</p>
            <pre node_ref=read class="support-text" tabindex="0" role="region" aria-label=tf("item.file_text_of", &[("file", &file)])>
                {in_sight(&text)}
            </pre>
        }
        .into_any(),
    };
    view! {
        {(!findings.is_empty())
            .then(|| {
                view! {
                    <Notice
                        mood=if serious { Mood::Bad } else { Mood::Warn }
                        icon=Icon::ShieldAlert
                        title=t(if serious { "item.file_serious" } else { "item.file_warning" })
                    >
                        <p>{t(if serious { "item.safety_serious_do" } else { "item.safety_warning_do" })}</p>
                        <FindingList findings places=false />
                    </Notice>
                }
            })}
        {cut
            .then(|| {
                view! {
                    <Notice icon=Icon::Info title=t("item.file_cut")>
                        <p>{t("item.file_cut_help")}</p>
                    </Notice>
                }
            })}
        {content}
    }
}
