//! One proposal: what it wants to change, what to be careful with and, for whoever can, yes or no.

use std::collections::BTreeSet;

use app_shared::{ErrorCode, GetProposal, ProposalDetail, ProposalState};
use leptos::html;
use leptos::prelude::*;
use library_core::Lang;

use super::change::{Change, What, joined, title, what};
use super::decide::{Answer, Decide, Risks, Words};
use super::files::{Files, by_skill, is_of_one_item, to_read};
use super::notices::{Dangers, OtherFiles, Outcome, WordsLost};
use super::risks::{At, dangers, new_asks, serious, unread};
use super::trouble::{NoLibrary, TroubleView};
use super::{Aim, LibraryName, StateBadge, title_of};
use crate::dom;
use crate::i18n::{self, t, tf, tn};
use crate::icons::Icon;
use crate::nav::Route;
use crate::parts::PermissionList;
use crate::state::{Load, app, ask};
use crate::ui::{Badge, Button, Go, Mood, Notice, Skeleton, Tone, few_lines};

/// What the screen has to say after bringing the proposal again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    Decided,
    /// It was accepted, but the words for whoever sent it could not be sent.
    WordsLost,
    /// It was not accepted: somebody changed the same in the library.
    DoesNotFit,
    Withdrawn,
    /// It is not what the person had read: its author changed it, or somebody else decided first.
    Changed,
}

/// Its author can send a new version just while it is being read: it is brought again by itself some times.
const TRIES: u32 = 3;

#[component]
pub fn ProposalScreen(library: String, number: u64) -> impl IntoView {
    let app = app();
    let id = StoredValue::new(library);
    let again = RwSignal::new(0u32);
    let told = RwSignal::new(None::<Told>);
    let offline = Memo::new(move |_| app.settings.with(|s| s.privacy.offline));
    let detail = ask(move || {
        again.track();
        app.account.track();
        // Read, and not only tracked: a memo that nobody has read follows nothing yet.
        offline.get();
        Some(GetProposal {
            library: id.get_value(),
            number,
        })
    });
    let bring = move || again.update(|n| *n += 1);
    let tries = StoredValue::new(0u32);
    Effect::new(move |_| {
        let moving =
            detail.with(|d| matches!(d, Load::Failed(e) if e.code == ErrorCode::ChangedMeanwhile));
        if moving && tries.get_value() < TRIES {
            tries.update_value(|n| *n += 1);
            dom::after(800, move || {
                let _ = again.try_update(|n| *n += 1);
            });
        }
    });
    let here = Memo::new(move |_| id.with_value(|id| app.library(id).is_some()));
    let words = id.with_value(|id| Words::new(id));
    let on_told = Callback::new(move |(what,): (Told,)| {
        told.set(Some(what));
        bring();
    });
    move || {
        if !here.get() {
            return view! { <div class="page"><NoLibrary /></div> }.into_any();
        }
        match detail.get() {
            Load::Waiting => view! {
                <div class="page">
                    <div class="page-column page-wide">
                        <Skeleton rows=6 />
                    </div>
                </div>
            }
            .into_any(),
            Load::Failed(error) => view! {
                <div class="page">
                    <div class="page-column">
                        <Back library=id.get_value() />
                        <TroubleView error library=id.get_value() on_retry=bring />
                    </div>
                </div>
            }
            .into_any(),
            Load::Ready(detail) => {
                let told = told.get_untracked();
                view! { <Opened detail told words on_told /> }.into_any()
            }
        }
    }
}

/// To the list it comes from.
#[component]
fn Back(#[prop(into)] library: String) -> impl IntoView {
    view! {
        <Go to=Route::Proposals(library.clone()) class="proposal-library">
            <LibraryName id=library />
        </Go>
    }
}

/// «1 new · 2 changed», when there are several.
fn summary(detail: &ProposalDetail) -> Vec<(&'static str, u32)> {
    [
        (What::New, "proposals.count_new"),
        (What::Changed, "proposals.count_changed"),
        (What::Deleted, "proposals.count_deleted"),
    ]
    .into_iter()
    .map(|(which, key)| {
        let amount = detail.changes.iter().filter(|c| what(c) == which).count();
        (key, amount)
    })
    .chain([("proposals.count_files", detail.files.len())])
    .map(|(key, amount)| (key, amount as u32))
    .filter(|(_, amount)| *amount > 0)
    .collect()
}

/// What the proposal is called. When it is about only one item, it is the title of that item in the language of the
/// person: the one of the proposal is written in English for everybody.
fn called(detail: &ProposalDetail, lang: Lang) -> String {
    let (aim, said) = title_of(&detail.proposal.title);
    let changes = &detail.changes;
    let own = changes.iter().find(|c| c.lang == lang).or(changes.first());
    let of_a_file = || detail.files.first().map(|f| f.title.clone());
    (own.map(title).or_else(of_a_file))
        .filter(|_| aim != Aim::Unknown && is_of_one_item(detail))
        .unwrap_or_else(|| said.to_owned())
}

#[component]
fn Opened(
    detail: ProposalDetail,
    told: Option<Told>,
    words: Words,
    #[prop(into)] on_told: Callback<(Told,)>,
) -> impl IntoView {
    let app = app();
    let proposal = detail.proposal.clone();
    let open = proposal.state == ProposalState::InReview;
    let dangers = dangers(&detail);
    let asks = new_asks(&detail.changes);
    let many = detail.changes.len() + detail.files.len() > 1;
    let risks = Risks {
        dangers: serious(&dangers),
        asks: asks.clone(),
        several: many,
        not_opened: vec![],
    };
    let bad = !risks.dangers.is_empty();
    // A warning takes to its place in the text.
    let look = RwSignal::new(None::<At>);
    // The files that go with the skills are folded: these are the ones that somebody unfolded.
    let opened = RwSignal::new(BTreeSet::new());
    let decides = open && detail.can_decide;
    let must_be_redone = detail.fits == Some(false);
    let asked = RwSignal::new(None::<Answer>);

    // What has just happened is at the top: the keyboard and the eyes go there.
    let heading = NodeRef::<html::H1>::new();
    if told.is_some() {
        dom::after(60, move || {
            if let Some(heading) = heading.try_get_untracked().flatten() {
                let _ = heading.focus();
            }
        });
    }

    let name = called(&detail, untrack(|| app.lang()));
    let alone = detail.changes.len() == 1 && title(&detail.changes[0]) == name;
    let amounts = match detail.changes.first() {
        Some(only) if alone && detail.files.is_empty() => t(match what(only) {
            What::New => "proposals.aim_add",
            What::Changed => "proposals.aim_improve",
            What::Deleted => "proposals.change_deleted",
        }),
        _ => {
            let parts = summary(&detail);
            let parts: Vec<String> = parts.iter().map(|(key, n)| tn(key, *n)).collect();
            parts.join(" · ")
        }
    };
    let by = tf(
        "proposals.by",
        &[
            ("author", &proposal.author),
            ("when", &i18n::ago(proposal.at)),
        ],
    );
    let url = proposal.url.clone();
    let several = detail
        .changes
        .iter()
        .any(|c| c.lang != detail.changes[0].lang);
    let several_texts = detail.changes.len() > 1;
    let unread = unread(&detail);
    let nothing = detail.changes.is_empty() && detail.files.is_empty() && unread.is_empty();
    let question = {
        let (proposal, reviewed_id) = (proposal.clone(), detail.reviewed_id.clone());
        let to_read = to_read(&detail);
        move || {
            asked.get().map(|answer| {
                let mut not_opened = to_read.clone();
                opened.with_untracked(|opened| not_opened.retain(|(at, _)| !opened.contains(at)));
                let first = not_opened.first().map(|(at, _)| At::File(*at));
                let risks = Risks {
                    not_opened: not_opened.into_iter().map(|(_, name)| name).collect(),
                    ..risks.clone()
                };
                view! {
                    <Decide
                        answer
                        proposal=proposal.clone()
                        reviewed_id=reviewed_id.clone()
                        must_be_redone
                        risks
                        words
                        on_read=move || {
                            asked.set(None);
                            look.set(first);
                        }
                        on_close=move || asked.set(None)
                        on_told=move |what: Told| {
                            asked.set(None);
                            on_told.run((what,));
                        }
                    />
                }
            })
        }
    };
    let top = NodeRef::<html::Div>::new();
    let to_the_warnings = move |_| {
        if let Some(top) = top.get_untracked() {
            top.set_scroll_top(0);
            // To the first button that leads to one, for whoever goes with the keyboard.
            dom::focus_first(&top, ".proposal-danger .link-btn");
        }
    };
    let whole = detail.is_whole();
    let joined = joined(&detail);
    let mut files = by_skill(detail.files.clone());
    let last_of: Vec<_> = detail.changes.iter().map(|c| c.path.clone()).collect();
    let changes = detail
        .changes
        .clone()
        .into_iter()
        .enumerate()
        .map(|(at, change)| {
            // After the last language of the skill.
            let is_last = !last_of[at + 1..].contains(&change.path);
            let of_it = (files.iter())
                .position(|(path, _)| is_last && *path == change.path)
                .map(|i| files.remove(i).1);
            view! {
                <Change at change look say_lang=several alone joined />
                {of_it.map(|files| view! { <Files files look opened alone=false titled=false joined /> })}
            }
        })
        .collect_view();
    // The skills whose text does not change.
    let only_one = detail.changes.is_empty() && files.len() == 1;
    let rest = files
        .into_iter()
        .map(|(_, files)| {
            let titled = !only_one || files.first().is_none_or(|(_, f)| f.title != name);
            view! { <Files files look opened alone=true titled joined /> }
        })
        .collect_view();
    view! {
        <div class="proposal">
            <div class="proposal-scroll" node_ref=top>
                <div class="page-column page-wide">
                    <header class="proposal-head">
                        <Back library=proposal.library.clone() />
                        <h1 tabindex="-1" node_ref=heading use:few_lines>
                            {name.clone()}
                        </h1>
                        <p class="proposal-by">
                            <StateBadge state=proposal.state />
                            {proposal.mine.then(|| view! { <Badge label=t("proposals.mine") mood=Mood::Info /> })}
                            <span>{by}</span>
                            {(!amounts.is_empty()).then(|| view! { <span>{amounts}</span> })}
                            <button type="button" class="link-btn" on:click=move |_| app.ask_to_open(url.clone())>
                                {t("proposals.follow")}
                            </button>
                        </p>
                    </header>
                    {(told == Some(Told::Changed))
                        .then(|| {
                            let text = t(if open { "proposals.changed_meanwhile" } else { "proposals.already_decided" });
                            view! {
                                <Notice mood=Mood::Warn>
                                    <p>{text}</p>
                                </Notice>
                            }
                        })}
                    {(told == Some(Told::DoesNotFit))
                        .then(|| {
                            view! {
                                <Notice mood=Mood::Warn>
                                    <p>{t("proposals.not_accepted")}</p>
                                </Notice>
                            }
                        })}
                    {(told == Some(Told::WordsLost))
                        .then(|| {
                            view! {
                                <WordsLost
                                    author=proposal.author.clone()
                                    words=words.for_accepting()
                                    url=proposal.url.clone()
                                />
                            }
                        })}
                    <Outcome detail=detail.clone() told />
                    <Dangers
                        dangers=dangers.clone()
                        judges=decides && !proposal.mine
                        several=many
                        on_look=move |at: At| look.set(Some(at))
                    />
                    <OtherFiles files=unread decides url=proposal.url.clone() />
                    {(several_texts && !asks.is_empty())
                        .then(|| view! { <PermissionList permissions=Some(asks) title=t("proposals.asks_new") /> })}
                    {(!detail.message.trim().is_empty())
                        .then(|| {
                            view! {
                                <blockquote class="proposal-words" use:few_lines>
                                    {detail.message.clone()}
                                </blockquote>
                            }
                        })}
                    {nothing.then(|| view! { <p class="muted">{t("proposals.no_changes")}</p> })}
                    {changes}
                    {rest}
                    {(open && proposal.mine && !decides)
                        .then(|| {
                            view! {
                                <div>
                                    {must_be_redone.then(|| view! { <p>{t("proposals.again_mine")}</p> })}
                                    <Button on_press=move || asked.set(Some(Answer::Withdraw))>
                                        {t("proposals.withdraw")}
                                    </Button>
                                </div>
                            }
                        })}
                </div>
            </div>
            {decides
                .then(|| {
                    view! {
                        <footer class="decision-bar">
                            <div class="decision-words">
                                <p class:decision-bad=bad>
                                    {t(
                                        match (must_be_redone, whole, bad) {
                                            (true, _, _) => "proposals.only_again",
                                            (false, false, _) => "proposals.only_decline",
                                            (false, true, true) => "proposals.danger_bar",
                                            (false, true, false) => "proposals.nobody_yet",
                                        },
                                    )}
                                    {bad
                                        .then(|| {
                                            view! {
                                                {i18n::gap()}
                                                <button type="button" class="link-btn" on:click=to_the_warnings>
                                                    {t("proposals.danger_see")}
                                                </button>
                                            }
                                        })}
                                </p>
                            </div>
                            <Button on_press=move || asked.set(Some(Answer::Decline))>{t("proposals.decline")}</Button>
                            {(whole && !must_be_redone)
                                .then(|| {
                                    view! {
                                        // With something serious in it, the program does not lead to it.
                                        <Button
                                            tone=if bad { Tone::Normal } else { Tone::Primary }
                                            icon=Icon::Check
                                            on_press=move || asked.set(Some(Answer::Accept))
                                        >
                                            {t("proposals.accept")}
                                        </Button>
                                    }
                                })}
                        </footer>
                    }
                })}
        </div>
        {question}
    }
}

#[cfg(test)]
pub(super) mod tests {
    use app_shared::{Proposal, ProposedChange};
    use library_core::checks::check;
    use library_core::{ItemKind, ItemPath, ItemText, Lang, Meta};

    use super::super::files::tests::file;
    use super::*;

    pub fn change(title: &str, body: &str) -> ProposedChange {
        let text = ItemText {
            lang: Lang::En,
            meta: Meta::new(ItemKind::Prompt, title),
            body: body.into(),
        };
        ProposedChange {
            path: ItemPath {
                kind: ItemKind::Prompt,
                slug: "a".into(),
            },
            lang: Lang::En,
            checks: check(&text),
            before: None,
            after: Some(app_shared::ItemDraft {
                lang: text.lang,
                meta: text.meta,
                body: text.body,
            }),
            diff: vec![],
            changed_since: false,
        }
    }

    fn proposal() -> Proposal {
        Proposal {
            library: "team".into(),
            number: 1,
            title: "Add: x".into(),
            author: "bea".into(),
            state: ProposalState::InReview,
            at: 0,
            url: String::new(),
            mine: false,
            words_lost: false,
        }
    }

    pub fn detail(changes: Vec<ProposedChange>) -> ProposalDetail {
        ProposalDetail {
            proposal: proposal(),
            message: String::new(),
            changes,
            files: vec![],
            other_files: vec![],
            fits: None,
            can_decide: true,
            reviewed_id: String::new(),
        }
    }

    #[test]
    fn it_is_called_like_the_item_in_the_language_of_the_person() {
        let spanish = ProposedChange {
            lang: Lang::Es,
            ..change("Acta", "")
        };
        let mut detail = ProposalDetail {
            proposal: Proposal {
                title: "Add: Minutes".into(),
                ..proposal()
            },
            changes: vec![change("Minutes", ""), spanish],
            ..detail(vec![])
        };
        assert_eq!(called(&detail, Lang::Es), "Acta");
        assert_eq!(called(&detail, Lang::Ja), "Minutes");
        // Somebody wrote the title by hand, or it is about several items.
        detail.proposal.title = "Several things".into();
        assert_eq!(called(&detail, Lang::Es), "Several things");
        detail.proposal.title = "Add: Minutes".into();
        detail.changes[1].path.slug = "b".into();
        assert_eq!(called(&detail, Lang::Es), "Minutes");
        // Only the files of a skill change.
        detail.changes.clear();
        assert_eq!(called(&detail, Lang::Es), "Minutes");
        detail.files = vec![file("a.md", "")];
        assert_eq!(called(&detail, Lang::Es), "Skill");
    }

    #[test]
    fn it_says_how_many_of_each() {
        let deleted = ProposedChange {
            before: change("Gone", "").after,
            after: None,
            ..change("Gone", "")
        };
        let detail = detail(vec![change("One", ""), change("Two", ""), deleted]);
        assert_eq!(
            summary(&detail),
            [("proposals.count_new", 2), ("proposals.count_deleted", 1)]
        );
        let with_files = ProposalDetail {
            files: vec![file("a.md", "")],
            ..detail
        };
        assert_eq!(
            summary(&with_files).last(),
            Some(&("proposals.count_files", 1))
        );
    }
}
