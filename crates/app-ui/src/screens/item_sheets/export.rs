//! Save the item as a file: as it is, only its text or as a standard skill.

use app_shared::{ApiError, ExportFormat, ExportItem, ItemDetail, LibraryKind, SavedFile};
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::ItemKind;

use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::state::app;
use crate::transport::call;
use crate::ui::{
    Button, Dialog, DialogActions, DialogBody, ErrorNotice, Group, Mood, Notice, Place, RowButton,
    Select, Tone,
};

/// The ways to save an item of this kind, what most people want first.
fn ways(kind: ItemKind) -> &'static [ExportFormat] {
    match kind {
        // Only a skill has the shape that other programs know as a skill.
        ItemKind::Skill => &[
            ExportFormat::SkillZip,
            ExportFormat::PlainText,
            ExportFormat::Markdown,
        ],
        _ => &[ExportFormat::PlainText, ExportFormat::Markdown],
    }
}

fn words(format: ExportFormat) -> (Icon, &'static str, &'static str) {
    match format {
        ExportFormat::PlainText => (
            Icon::Prompt,
            "import.export.text",
            "import.export.text_help",
        ),
        ExportFormat::Markdown => (Icon::File, "import.export.file", "import.export.file_help"),
        ExportFormat::SkillZip => (
            Icon::Skill,
            "import.export.skill",
            "import.export.skill_help",
        ),
    }
}

/// Somebody else wrote it, or can change it.
fn is_of_others(detail: &ItemDetail) -> bool {
    let app = app();
    let library = untrack(|| app.library(&detail.card.item.library));
    let others_write =
        library.is_none_or(|l| matches!(l.kind, LibraryKind::Community | LibraryKind::Shared));
    let author = detail.card.author.as_deref().unwrap_or_default().trim();
    let me = app
        .settings
        .with_untracked(|s| s.author_name.trim().to_owned());
    others_write || detail.written_by_ai || (!author.is_empty() && author != me)
}

#[component]
pub fn Export(detail: ItemDetail, #[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let app = app();
    let acts = matches!(
        detail.card.item.path.kind,
        ItemKind::Skill | ItemKind::Agent
    );
    let read_first = acts && is_of_others(&detail);
    let card = detail.card;
    let lang = RwSignal::new(card.lang);
    let langs: Vec<_> = card
        .langs
        .iter()
        .map(|l| (*l, i18n::lang_name(*l).to_owned()))
        .collect();
    let several = langs.len() > 1;
    let kind = card.item.path.kind;
    let has_files = !detail.files.is_empty();
    let item = StoredValue::new(card.item);
    let saving = RwSignal::new(None::<ExportFormat>);
    let answer = RwSignal::new(None::<Result<SavedFile, ApiError>>);

    let save = move |format| {
        if saving.get_untracked().is_some() {
            return;
        }
        saving.set(Some(format));
        answer.set(None);
        let order = ExportItem {
            item: item.get_value(),
            lang: Some(lang.get_untracked()),
            format,
        };
        spawn_local(async move {
            let done = call(order).await;
            if saving.try_set(None).is_some() {
                // The sheet was closed meanwhile.
                return match done {
                    Ok(Some(file)) => app
                        .toasts
                        .done(tf("import.export.saved_at", &[("path", &file.path)])),
                    Ok(None) => {}
                    Err(error) => app.toasts.error(&error),
                };
            }
            // `None`: they closed the window of the system, so there is nothing to say.
            answer.set(done.transpose());
        });
    };

    view! {
        <Dialog title=t("item.export") place=Place::Side on_close>
            <DialogBody>
                <p class="muted" lang=card.lang.as_str()>{card.title}</p>
                {read_first.then(|| view! { <p>{t("import.export.read_first")}</p> })}
                {several
                    .then(|| {
                        view! {
                            <Select
                                label=t("import.export.lang")
                                value=lang
                                options=langs
                                on_change=move |to| lang.set(to)
                            />
                        }
                    })}
                <Group note=t("import.export.where")>
                    {ways(kind)
                        .iter()
                        .map(|format| {
                            let format = *format;
                            let (icon, title, text) = words(format);
                            let mut text = t(text);
                            if has_files && format != ExportFormat::SkillZip {
                                text = i18n::both(&text, &t("import.export.without_files"));
                            }
                            view! {
                                <RowButton
                                    icon=icon
                                    title=t(title)
                                    text=text
                                    busy=Signal::derive(move || saving.get() == Some(format))
                                    on_press=move || save(format)
                                />
                            }
                        })
                        .collect_view()}
                </Group>
                <div role="status">
                    {move || {
                        answer
                            .get()
                            .map(|answer| match answer {
                                Ok(file) => {
                                    view! {
                                        <Notice mood=Mood::Good title=t("import.export.saved")>
                                            <p class="path">{file.path}</p>
                                        </Notice>
                                    }
                                        .into_any()
                                }
                                Err(error) => view! { <ErrorNotice error /> }.into_any(),
                            })
                    }}
                </div>
            </DialogBody>
            {move || {
                answer
                    .with(|a| matches!(a, Some(Ok(_))))
                    .then(|| {
                        view! {
                            <DialogActions>
                                <Button tone=Tone::Primary on_press=on_close>{t("common.done")}</Button>
                            </DialogActions>
                        }
                    })
            }}
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_skill_is_saved_as_a_skill() {
        for kind in ItemKind::ALL {
            let skill = ways(*kind).contains(&ExportFormat::SkillZip);
            assert_eq!(skill, *kind == ItemKind::Skill, "{kind:?}");
            assert!(ways(*kind).contains(&ExportFormat::PlainText));
            assert!(ways(*kind).contains(&ExportFormat::Markdown));
        }
    }
}
