//! What has to be answered before going on: leaving with something unsaved, and somebody else having changed or deleted
//! the same item meanwhile. None of the answers loses what was written without saying it.

use app_shared::{ItemDetail, ItemDraft};
use leptos::prelude::*;
use library_core::{diff, skill};

use super::model::{After, Question, Writing, draft_of};
use crate::i18n::{self, t, tf};
use crate::nav::Leaving;
use crate::parts::Diff;
use crate::ui::{Button, Dialog, DialogActions, DialogBody, Place, Tone};

#[component]
pub fn Questions(writing: Writing) -> impl IntoView {
    move || {
        writing.question.get().map(|question| match question {
            Question::Leave(to) => view! { <Leave writing to /> }.into_any(),
            Question::Changed(theirs, after) => {
                view! { <Changed writing theirs=*theirs after /> }.into_any()
            }
            Question::Gone(after) => view! { <Gone writing after /> }.into_any(),
            Question::LangGone(after) => view! { <LangGone writing after /> }.into_any(),
        })
    }
}

#[component]
fn Leave(writing: Writing, to: Leaving) -> impl IntoView {
    let close = move || writing.stay();
    let leave = to.clone();
    view! {
        <Dialog title=t("editor.leave_title") on_close=close>
            <DialogBody>
                <p>{tf("editor.leave_text", &[("library", &untrack(|| writing.library_name()))])}</p>
            </DialogBody>
            <DialogActions>
                <Button
                    tone=Tone::Quiet
                    class="btn-discard"
                    disabled=writing.saving
                    on_press=move || writing.discard_and_leave(leave.clone())
                >
                    {t("editor.leave_discard")}
                </Button>
                <Button on_press=close>{t("editor.leave_stay")}</Button>
                <Button
                    tone=Tone::Primary
                    busy=writing.saving
                    on_press=move || writing.save(After::Go(to.clone()))
                    attr:data-first=""
                >
                    {t("common.save")}
                </Button>
            </DialogActions>
        </Dialog>
    }
}

#[component]
fn Changed(writing: Writing, theirs: ItemDetail, after: After) -> impl IntoView {
    let close = move || writing.question.set(None);
    let mine = untrack(|| writing.fields.form()).draft(&writing.base.get_untracked().draft);
    let (before, now) = side_by_side(&draft_of(&theirs), &mine);
    let lines = diff::compare(&before, &now);
    let other_title = tf("editor.other_title", &[("title", &mine.meta.title)]);
    let theirs = StoredValue::new(theirs);
    let (as_new, over) = (after.clone(), after);
    // It was new when they started to write, and somebody wrote it first.
    let (title, text) = if writing.base.with_untracked(|b| b.expected.is_none()) {
        (t("editor.taken_title"), t("editor.taken_text"))
    } else {
        (t("editor.changed_title"), t("editor.changed_text"))
    };
    view! {
        <Dialog title place=Place::Wide on_close=close>
            <DialogBody>
                // It opens while somebody writes: the next letters must not press any button.
                <p data-first="" tabindex="-1">{text}</p>
                <Diff
                    lines
                    before=t("editor.changed_theirs")
                    after=t("editor.changed_mine")
                />
            </DialogBody>
            <DialogActions>
                <Button on_press=move || theirs.with_value(|d| writing.keep_theirs(d))>
                    {t("editor.changed_keep_theirs")}
                </Button>
                <Button on_press=move || writing.save_as_new(Some(other_title.clone()), as_new.clone())>
                    {t("editor.changed_save_other")}
                </Button>
                <Button
                    tone=Tone::Primary
                    on_press=move || {
                        let theirs = theirs.get_value();
                        writing.keep_mine(&theirs, over.clone());
                    }
                >
                    {t("editor.changed_keep_mine")}
                </Button>
            </DialogActions>
        </Dialog>
    }
}

#[component]
fn Gone(writing: Writing, after: After) -> impl IntoView {
    let close = move || writing.question.set(None);
    view! {
        <Dialog title=t("editor.gone_title") on_close=close>
            <DialogBody>
                <p data-first="" tabindex="-1">{t("editor.gone_text")}</p>
            </DialogBody>
            <DialogActions>
                <Button on_press=close>{t("common.cancel")}</Button>
                <Button tone=Tone::Primary on_press=move || writing.save_as_new(None, after.clone())>
                    {t("editor.save_as_new")}
                </Button>
            </DialogActions>
        </Dialog>
    }
}

#[component]
fn LangGone(writing: Writing, after: After) -> impl IntoView {
    let close = move || writing.question.set(None);
    view! {
        <Dialog title=t("editor.lang_gone_title") on_close=close>
            <DialogBody>
                <p data-first="" tabindex="-1">{t("editor.lang_gone_text")}</p>
            </DialogBody>
            <DialogActions>
                <Button on_press=close>{t("common.cancel")}</Button>
                <Button tone=Tone::Primary on_press=move || writing.put_back(after.clone())>
                    {t("editor.lang_gone_save")}
                </Button>
            </DialogActions>
        </Dialog>
    }
}

/// Two items as texts to compare: what is always read and, of the rest, only what is not the same.
fn side_by_side(a: &ItemDraft, b: &ItemDraft) -> (String, String) {
    let list = |items: &[String]| i18n::list(items);
    let needs = |d: &ItemDraft| match &d.meta.permissions {
        None => String::new(),
        Some(all) if all.is_empty() => t("editor.can_do_nothing"),
        Some(all) => all
            .iter()
            .map(|p| {
                let sites = list(&p.sites);
                let text = [i18n::permission(p.id), p.purpose.clone(), sites];
                let text: Vec<String> = text.into_iter().filter(|t| !t.is_empty()).collect();
                text.join(" · ")
            })
            .collect::<Vec<_>>()
            .join("\n"),
    };
    type Read<'a> = &'a dyn Fn(&ItemDraft) -> String;
    let extra: [(&str, Read); 10] = [
        ("item.link", &|d| d.meta.link.clone().unwrap_or_default()),
        ("item.compatibility", &|d| skill::compatibility_of(&d.meta)),
        ("editor.can_do", &needs),
        ("item.category", &|d| {
            d.meta
                .category
                .as_deref()
                .map(i18n::category)
                .unwrap_or_default()
        }),
        ("item.level", &|d| {
            d.meta.level.map(i18n::level).unwrap_or_default()
        }),
        ("item.country", &|d| {
            d.meta
                .country
                .as_deref()
                .map(i18n::country)
                .unwrap_or_default()
        }),
        ("common.tags", &|d| list(&d.meta.tags)),
        ("editor.searches", &|d| d.meta.searches.join("\n")),
        ("item.author", &|d| {
            d.meta.author.clone().unwrap_or_default()
        }),
        ("item.license", &|d| {
            d.meta.said_license().unwrap_or_default()
        }),
    ];
    let differ: Vec<(&str, Read)> = extra
        .into_iter()
        .filter(|(_, read)| read(a) != read(b))
        .collect();
    let write = |d: &ItemDraft| {
        let trigger = d.meta.trigger.clone().unwrap_or_default();
        let mut parts = vec![d.meta.title.clone(), d.meta.description.clone(), trigger];
        parts.extend(
            differ
                .iter()
                .map(|(name, read)| i18n::pair(&t(name), &read(d))),
        );
        parts.retain(|p| !p.is_empty());
        format!("{}\n\n{}", parts.join("\n"), d.body)
    };
    (write(a), write(b))
}

#[cfg(test)]
mod tests {
    use library_core::{ItemKind, Lang, Meta};

    use super::*;

    #[test]
    fn only_the_details_that_are_not_the_same_are_shown() {
        i18n::use_lang(Lang::Es);
        let mut a = ItemDraft {
            lang: Lang::Es,
            meta: Meta::new(ItemKind::Prompt, "Uno"),
            body: "Haz esto.".into(),
        };
        a.meta.category = Some("work".into());
        a.meta.tags = vec!["correo".into()];
        let mut b = a.clone();
        assert_eq!(side_by_side(&a, &b).0, "Uno\n\nHaz esto.");
        b.meta.tags.push("clientes".into());
        b.body = "Haz lo otro.".into();
        let (before, after) = side_by_side(&a, &b);
        assert_eq!(before, "Uno\nEtiquetas: correo\n\nHaz esto.");
        assert_eq!(after, "Uno\nEtiquetas: correo y clientes\n\nHaz lo otro.");
    }
}
