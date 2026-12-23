//! One text that a proposal adds, changes or deletes.

use app_shared::{
    CheckReport, DiffKind, DiffLine, Finding, ItemDraft, Preview, ProposalDetail, ProposedChange,
    Severity,
};
use leptos::html;
use leptos::prelude::*;
use library_core::safety::for_a_list;

use super::details::{Details, claims_a_review, new_permissions};
use super::exact::{Exact, hides_something, seen_letters};
use super::risks::At;
use crate::dom;
use crate::i18n::{self, t, tn};
use crate::icons::{Glyph, of_kind};
use crate::parts::{Diff, FindingList, PermissionList, Prose};
use crate::state::ask;
use crate::ui::{Badge, Mood, Notice, Segment, Segmented, few_lines, when_ready};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    New,
    Changed,
    Deleted,
}

pub fn what(change: &ProposedChange) -> What {
    match (&change.before, &change.after) {
        (None, Some(_)) => What::New,
        (_, None) => What::Deleted,
        _ => What::Changed,
    }
}

/// The title that people know it by: the new one, or the one it had.
pub fn title(change: &ProposedChange) -> String {
    change
        .after
        .as_ref()
        .or(change.before.as_ref())
        .map(|draft| for_a_list(&draft.meta.title))
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| change.path.slug.clone())
}

/// What is missing or could be better, apart from safety, which goes before everything else.
fn to_improve(checks: &CheckReport) -> Vec<Finding> {
    let asked = checks
        .community
        .iter()
        .filter(|f| f.severity > Severity::Info);
    checks.errors.iter().chain(asked).cloned().collect()
}

/// What to say of the texts and the files that the library has changed too.
pub fn joined(detail: &ProposalDetail) -> &'static str {
    let texts = detail.changes.iter().filter(|c| c.changed_since).count();
    let files = detail.files.iter().filter(|f| f.changed_since).count();
    match detail.fits {
        Some(true) => "proposals.joined_with_theirs",
        Some(false) if texts + files == 1 => "proposals.joined_not",
        // GitHub says it of the whole proposal, and not of which of them.
        _ => "proposals.joined_maybe",
    }
}

/// With more lines than these that change, drawing them all would stop the window.
const MOST_LINES: usize = 5_000;

pub fn can_compare(diff: &[DiffLine]) -> bool {
    diff.iter().filter(|l| l.kind != DiffKind::Same).count() <= MOST_LINES
}

/// The ways of looking at a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    /// What changes in it.
    Diff,
    /// As people would read it.
    Read,
    /// Letter by letter, with what the checks found marked.
    Exact,
}

#[component]
pub fn Change(
    /// Which one of the proposal it is.
    at: usize,
    change: ProposedChange,
    /// The one that somebody asked to see from a warning.
    #[prop(into)]
    look: Signal<Option<At>>,
    /// The proposal has texts in several languages: say which one this is.
    say_lang: bool,
    /// It is the only one, and the title of the screen already says which.
    alone: bool,
    /// See [`joined`].
    joined: &'static str,
) -> impl IntoView {
    let what = what(&change);
    let (label, mood) = match what {
        What::New => ("proposals.change_new", Mood::Good),
        What::Changed => ("proposals.change_edited", Mood::Info),
        What::Deleted => ("proposals.change_deleted", Mood::Bad),
    };
    let title = title(&change);
    let improve = to_improve(&change.checks);
    let ProposedChange {
        path,
        lang,
        before,
        after,
        diff,
        checks,
        changed_since,
    } = change;
    let old = before.as_ref().map(|b| b.meta.clone());
    let claims = after
        .as_ref()
        .is_some_and(|a| claims_a_review(old.as_ref(), &a.meta));
    let permissions = after
        .as_ref()
        .filter(|a| {
            path.kind.declares_permissions()
                || a.meta.permissions.as_ref().is_some_and(|p| !p.is_empty())
        })
        .map(|a| {
            let fresh = old
                .as_ref()
                .map(|old| new_permissions(old, &a.meta))
                .unwrap_or_default();
            (a.meta.permissions.clone(), fresh)
        });
    let safety = checks.safety;
    let view = RwSignal::new(if hides_something(&safety) {
        View::Exact
    } else if before.is_some() && after.is_some() && can_compare(&diff) {
        View::Diff
    } else {
        View::Read
    });
    let text = match (before, after.clone()) {
        (before, Some(after)) => {
            let diff = before.map(|_| seen_letters(diff));
            view! { <Text diff after safety view /> }.into_any()
        }
        (Some(before), None) => view! {
            <p>{t("proposals.deleted_text")}</p>
            <Reading draft=before titled=false />
        }
        .into_any(),
        (None, None) => ().into_any(),
    };
    let section = NodeRef::<html::Section>::new();
    Effect::new(move |_| {
        if look.get() == Some(At::Text(at)) {
            view.set(View::Exact);
            // When its text is drawn.
            dom::after(60, move || {
                if let Some(section) = section.try_get_untracked().flatten() {
                    go_to_the_place(&section);
                }
            });
        }
    });
    view! {
        <section class="change" tabindex="-1" node_ref=section>
            {(!alone)
                .then(|| {
                    view! {
                        <header class="change-head">
                            <span class="change-icon" data-tip=i18n::kind(path.kind)>
                                <Glyph icon=of_kind(path.kind) />
                            </span>
                            <div>
                                <h2 lang=lang.as_str() use:few_lines>{title}</h2>
                                <Badge label=t(label) mood />
                                {say_lang.then(|| view! { <span class="muted">{i18n::lang_name(lang)}</span> })}
                            </div>
                        </header>
                    }
                })}
            {claims
                .then(|| {
                    view! {
                        <Notice mood=Mood::Warn>
                            <p>{t("proposals.claims")}</p>
                        </Notice>
                    }
                })}
            {changed_since
                .then(|| {
                    view! {
                        <Notice mood=Mood::Warn>
                            <p>{t(joined)}</p>
                        </Notice>
                    }
                })}
            {permissions.map(|(permissions, fresh)| view! { <PermissionList permissions fresh /> })}
            {text}
            {after.map(|after| view! { <Details before=old after=after.meta /> })}
            {(!improve.is_empty())
                .then(|| {
                    let amount = improve.len() as u32;
                    view! {
                        <details class="change-more">
                            <summary>{tn("proposals.to_improve", amount)}</summary>
                            <FindingList findings=improve />
                        </details>
                    }
                })}
        </section>
    }
}

/// To the first thing that is marked in it or, if nothing is, to its title.
pub fn go_to_the_place(section: &web_sys::HtmlElement) {
    // The line that unfolds a file says which one it is, and that it is open now.
    let _ =
        dom::focus_first(section, ".proposed-file-line[data-unfolds]") || section.focus().is_ok();
    if let Some(found) = dom::all(section, ".quoted, .exact .hidden-letter").first() {
        dom::scroll_to_see(found);
    }
}

/// The text that would be in the library: what changes in it, the whole of it or letter by letter.
#[component]
fn Text(
    /// `None`: it is a new one.
    #[prop(optional_no_strip)]
    diff: Option<Vec<DiffLine>>,
    after: ItemDraft,
    safety: Vec<Finding>,
    view: RwSignal<View>,
) -> impl IntoView {
    let is_new = diff.is_none();
    let diff = diff.unwrap_or_default();
    let too_long = !can_compare(&diff);
    let read = Segment::text(
        View::Read,
        t(if is_new {
            "proposals.view_read"
        } else {
            "proposals.view_whole"
        }),
    );
    let exact = Segment::text(View::Exact, t("proposals.view_exact"));
    let options = if is_new || too_long {
        vec![read, exact]
    } else {
        vec![
            Segment::text(View::Diff, t("proposals.view_diff")),
            read,
            exact,
        ]
    };
    // The title, the description and the text are equal: what changes is in the details, below.
    let same = diff.iter().all(|line| line.kind == DiffKind::Same);
    view! {
        <div class="change-view">
            <Segmented label=t("proposals.view") value=view options on_change=move |to| view.set(to) />
        </div>
        {too_long.then(|| view! { <p class="muted">{t("proposals.too_long")}</p> })}
        {move || match view.get() {
            View::Diff if same => view! { <p class="muted">{t("proposals.same_text")}</p> }.into_any(),
            View::Diff => view! { <Diff lines=diff.clone() /> }.into_any(),
            View::Read => view! { <Reading draft=after.clone() titled=!is_new /> }.into_any(),
            View::Exact => view! { <Exact draft=after.clone() safety=safety.clone() /> }.into_any(),
        }}
    }
}

/// An item as people would read it. It is only to look at: its blanks are not filled in here.
#[component]
pub fn Reading(
    draft: ItemDraft,
    /// `false`: its title is already just above.
    #[prop(default = true)]
    titled: bool,
) -> impl IntoView {
    let ItemDraft { lang, meta, body } = draft;
    let html = ask(move || {
        Some(Preview {
            markdown: body.clone(),
        })
    });
    let about: Vec<String> = [Some(meta.description), meta.trigger]
        .into_iter()
        .flatten()
        .filter(|text| !text.trim().is_empty())
        .collect();
    view! {
        <div class="reading-sheet">
            {(titled || !about.is_empty())
                .then(|| {
                    view! {
                        <header>
                            {titled.then(|| view! { <h3 lang=lang.as_str() use:few_lines>{for_a_list(&meta.title)}</h3> })}
                            {about
                                .into_iter()
                                .map(|text| view! { <p class="muted" lang=lang.as_str() use:few_lines>{text}</p> })
                                .collect_view()}
                        </header>
                    }
                })}
            {when_ready(html, move |html| view! { <Prose html lang /> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use library_core::checks::check;
    use library_core::{ItemKind, ItemPath, ItemText, Lang, Meta};

    use super::*;

    fn draft(title: &str) -> ItemDraft {
        ItemDraft {
            lang: Lang::En,
            meta: Meta::new(ItemKind::Prompt, title),
            body: "Say hello".into(),
        }
    }

    #[test]
    fn two_changes_are_said_to_be_joined_only_when_github_can() {
        use super::super::one::tests::{change, detail};
        let since = || ProposedChange {
            changed_since: true,
            ..change("One", "")
        };
        let says = |fits, changes: Vec<ProposedChange>| {
            joined(&ProposalDetail {
                fits,
                ..detail(changes)
            })
        };
        let one = || vec![since(), change("Two", "")];
        assert_eq!(says(Some(true), one()), "proposals.joined_with_theirs");
        assert_eq!(says(Some(false), one()), "proposals.joined_not");
        assert_eq!(says(None, one()), "proposals.joined_maybe");
        // It can be only one of them.
        let two = vec![since(), since()];
        assert_eq!(says(Some(false), two), "proposals.joined_maybe");
    }

    #[test]
    fn a_change_says_what_it_does_and_to_what() {
        let of = |before: Option<&str>, after: Option<&str>| ProposedChange {
            path: ItemPath {
                kind: ItemKind::Prompt,
                slug: "hello".into(),
            },
            lang: Lang::En,
            before: before.map(draft),
            after: after.map(draft),
            diff: vec![],
            checks: CheckReport::default(),
            changed_since: false,
        };
        for (change, does, called) in [
            (of(None, Some("New")), What::New, "New"),
            (of(Some("Old"), Some("New")), What::Changed, "New"),
            (of(Some("Old"), None), What::Deleted, "Old"),
            // Two languages of an item without a title, or a file that says nothing.
            (of(None, Some(" ")), What::New, "hello"),
        ] {
            assert_eq!(what(&change), does);
            assert_eq!(title(&change), called);
        }
    }

    #[test]
    fn a_text_with_too_many_changes_is_not_compared_line_by_line() {
        let long = "one\n".repeat(MOST_LINES + 1);
        assert!(!can_compare(&library_core::diff::compare("", &long)));
        // The equal lines are folded: they do not count.
        let more = format!("{long}two");
        assert!(can_compare(&library_core::diff::compare(&long, &more)));
    }

    #[test]
    fn advice_is_not_something_to_correct() {
        let text = draft("Hello");
        let report = check(&ItemText {
            lang: text.lang,
            meta: text.meta,
            body: text.body,
        });
        let improve = to_improve(&report);
        assert!(improve.iter().any(|f| f.code == "description_missing"));
        assert!(improve.iter().all(|f| f.code != "body_short"));
    }
}
