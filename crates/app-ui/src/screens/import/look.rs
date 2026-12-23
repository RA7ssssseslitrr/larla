//! The whole text of one of the found, to read it before bringing it. What is dangerous goes before the text.

use app_shared::{ImportEntry, Preview};
use leptos::prelude::*;

use super::choice;
use super::found::{its_license, origin_line};
use crate::i18n::{t, tf};
use crate::parts::{FindingList, PermissionList, Prose, SafetyFindings};
use crate::state::ask;
use crate::ui::{
    Button, Dialog, DialogActions, DialogBody, Mood, Notice, Place, Tone, few_lines, when_ready,
};

#[component]
pub fn Look(
    entry: ImportEntry,
    #[prop(into)] chosen: Signal<bool>,
    #[prop(into)] on_choose: Callback<(bool,)>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let line = origin_line(&entry);
    let title = choice::title(&entry);
    let refusals = choice::refusals(&entry);
    let blocked = !refusals.is_empty();
    let meta = entry.draft.meta;
    let lang = entry.draft.lang;
    let acts = meta.kind.declares_permissions();
    let license = meta
        .said_license()
        .map_or_else(|| t("import.its_license_unknown"), |l| its_license(&l));
    let by = meta
        .author
        .map(|author| tf("import.by", &[("author", &author)]));
    let markdown = entry.draft.body;
    // What is already as it should needs nothing else.
    let tone = if chosen.get_untracked() {
        Tone::Normal
    } else {
        Tone::Primary
    };
    let html = ask(move || {
        Some(Preview {
            markdown: markdown.clone(),
        })
    });
    view! {
        <Dialog title=title place=Place::Wide on_close>
            <DialogBody>
                <div class="look-about">
                    <p>{line}</p>
                    {by.map(|line| view! { <p>{line}</p> })}
                    <p>{license}</p>
                </div>
                <SafetyFindings findings=entry.checks.safety />
                {blocked
                    .then(|| {
                        view! {
                            <Notice mood=Mood::Warn title=t("import.cannot")>
                                <FindingList findings=refusals />
                            </Notice>
                        }
                    })}
                {(!meta.description.trim().is_empty())
                    .then(|| view! { <p lang=lang.as_str() use:few_lines>{meta.description.clone()}</p> })}
                {acts.then(|| view! { <PermissionList permissions=meta.permissions /> })}
                // It scrolls with the arrows, also for whoever does not use the mouse.
                <section class="look-text" tabindex="0" aria-label=t("import.its_text")>
                    {when_ready(html, move |html| view! { <Prose html lang /> })}
                </section>
            </DialogBody>
            <DialogActions>
                <Button on_press=on_close>{t("common.close")}</Button>
                {(!blocked)
                    .then(|| {
                        view! {
                            <Button
                                tone=tone
                                on_press=move || {
                                    on_choose.run((!chosen.get_untracked(),));
                                    on_close.run(());
                                }
                            >
                                {move || t(if chosen.get() { "import.untick" } else { "import.tick" })}
                            </Button>
                        }
                    })}
            </DialogActions>
        </Dialog>
    }
}
