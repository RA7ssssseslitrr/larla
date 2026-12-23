//! What is said before the text of a proposal: how it ended, what can be dangerous and what is not shown.

use app_shared::{CopyText, ItemRef, ProposalDetail, ProposalState};
use leptos::prelude::*;

use super::one::Told;
use super::risks::{self, At, Danger, of_a_skill};
use super::{is_community, name_of};
use crate::i18n::{t, tf, tn};
use crate::icons::Icon;
use crate::nav::Route;
use crate::parts::{FindingList, Fold};
use crate::state::app;
use crate::ui::{Button, Go, Mood, Notice, Tone};

/// How it is going or how it ended, in one sentence.
#[component]
pub fn Outcome(detail: ProposalDetail, told: Option<Told>) -> impl IntoView {
    let proposal = &detail.proposal;
    let library = name_of(&proposal.library);
    let say = move |key: &str| tf(key, &[("library", &library)]);
    match proposal.state {
        ProposalState::InReview if detail.can_decide => ().into_any(),
        ProposalState::InReview => {
            let text = say(if proposal.mine {
                "proposals.waiting_mine"
            } else {
                "proposals.waiting_others"
            });
            view! {
                <Notice icon=Icon::Clock>
                    <p>{text}</p>
                </Notice>
            }
            .into_any()
        }
        ProposalState::Accepted => {
            // The first of its texts that is there to be read.
            let texts = detail.changes.iter().filter(|c| c.after.is_some());
            let files = detail.files.iter().filter(|f| f.after.is_some());
            let path = (texts.map(|c| &c.path).chain(files.map(|f| &f.path))).next();
            let waits = path.is_some() && is_community(&proposal.library);
            let item = path.filter(|_| !waits).map(|path| ItemRef {
                library: proposal.library.clone(),
                path: path.clone(),
            });
            let text = say(if waits {
                "proposals.accepted_community"
            } else {
                "proposals.accepted_text"
            });
            view! {
                <Notice mood=Mood::Good>
                    <p>{text}</p>
                    {item
                        .map(|item| {
                            view! {
                                <Go to=Route::item(item) class="text-link">
                                    {t("proposals.accepted_open")}
                                </Go>
                            }
                        })}
                </Notice>
            }
            .into_any()
        }
        ProposalState::Declined => {
            let text = if told == Some(Told::Withdrawn) {
                say("proposals.withdrawn_text")
            } else {
                say("proposals.declined_text")
            };
            view! {
                <Notice>
                    <p>{text}</p>
                </Notice>
            }
            .into_any()
        }
    }
}

/// The most important thing of the screen when there is something: it goes before everything that was written to convince.
#[component]
pub fn Dangers(
    dangers: Vec<Danger>,
    /// The person decides on what somebody else wrote.
    judges: bool,
    /// With several texts or files, each warning says of which one it is.
    several: bool,
    /// To the place of the text where it is.
    #[prop(into)]
    on_look: Callback<(At,)>,
) -> impl IntoView {
    if dangers.is_empty() {
        // Finding nothing does not mean that it is safe, so it says what to do instead.
        return judges
            .then(|| {
                view! {
                    <Notice icon=Icon::Shield>
                        <p>{t("proposals.read_first")}</p>
                    </Notice>
                }
            })
            .into_any();
    }
    let bad = !risks::serious(&dangers).is_empty();
    view! {
        <Notice
            mood=if bad { Mood::Bad } else { Mood::Warn }
            icon=Icon::ShieldAlert
            title=t(if bad { "proposals.danger_serious" } else { "proposals.danger_warning" })
        >
            {judges.then(|| view! { <p>{t("proposals.read_first")}</p> })}
            <DangerList dangers several on_look />
        </Notice>
    }
    .into_any()
}

/// What was found in each text and file, the worst first, with the way to it. After the first ones the rest is folded.
#[component]
pub fn DangerList(
    dangers: Vec<Danger>,
    several: bool,
    #[prop(optional, into)] on_look: Option<Callback<(At,)>>,
) -> impl IntoView {
    let (first, rest) = apart(dangers);
    let more: u32 = rest.iter().map(|d| d.findings.len() as u32).sum();
    view! {
        {each_danger(first, several, on_look)}
        {(more > 0)
            .then(|| view! { <Fold title=tn("item.more_findings", more)>{each_danger(rest, several, on_look)}</Fold> })}
    }
}

/// More than these at once are a wall.
const AT_ONCE: usize = 6;

/// The first ones and the rest, if it is more than one.
fn apart<T>(mut all: Vec<T>) -> (Vec<T>, Vec<T>) {
    let rest = if all.len() > AT_ONCE + 1 {
        all.split_off(AT_ONCE)
    } else {
        vec![]
    };
    (all, rest)
}

fn each_danger(
    dangers: Vec<Danger>,
    several: bool,
    on_look: Option<Callback<(At,)>>,
) -> impl IntoView {
    dangers
        .into_iter()
        .map(
            |Danger {
                 at,
                 title,
                 findings,
             }| {
                let name = tf("proposals.danger_look_named", &[("title", &title)]);
                view! {
                    <div class="proposal-danger">
                        {several.then(|| view! { <h3>{title}</h3> })}
                        <FindingList findings />
                        {on_look
                            .map(|on_look| {
                                view! {
                                    <button
                                        type="button"
                                        class="link-btn"
                                        aria-label=several.then_some(name)
                                        on:click=move |_| on_look.run((at,))
                                    >
                                        {t("proposals.danger_look")}
                                    </button>
                                }
                            })}
                    </div>
                }
            },
        )
        .collect_view()
}

/// The names of some files, as they are.
#[component]
pub fn NameList(names: Vec<String>) -> impl IntoView {
    let list = |names: Vec<String>| {
        view! {
            <ul class="other-files" translate="no">
                {names.into_iter().map(|name| view! { <li>{name}</li> }).collect_view()}
            </ul>
        }
    };
    let (first, rest) = apart(names);
    let more = rest.len() as u32;
    view! {
        {(!first.is_empty()).then(|| list(first))}
        {(more > 0).then(|| view! { <Fold title=tn("item.more_files", more)>{list(rest)}</Fold> })}
    }
}

/// What the program cannot show, it does not accept: it could be anything. What is in the folder of a skill is said
/// apart, because an AI could use it.
#[component]
pub fn OtherFiles(files: Vec<String>, decides: bool, url: String) -> impl IntoView {
    if files.is_empty() {
        return ().into_any();
    }
    let (skill, rest) = of_a_skill(files);
    let title = t(if skill.is_empty() {
        "proposals.other_files_title"
    } else {
        "proposals.skill_files_title"
    });
    let both = !skill.is_empty() && !rest.is_empty();
    let read = format!("{}/files", url.trim_end_matches('/'));
    view! {
        <Notice mood=Mood::Bad icon=Icon::File title>
            {(!skill.is_empty()).then(|| view! { <p>{t("proposals.skill_files_text")}</p> })}
            <NameList names=skill />
            {both.then(|| view! { <p>{t("proposals.other_files_too")}</p> })}
            {(!both && !rest.is_empty()).then(|| view! { <p>{t("proposals.other_files_text")}</p> })}
            <NameList names=rest />
            {decides.then(|| view! { <p>{t("proposals.other_files_do")}</p> })}
            <Button icon=Icon::External on_press=move || app().ask_to_open(read.clone())>
                {t("proposals.other_files_open")}
            </Button>
        </Notice>
    }
    .into_any()
}

/// It is accepted, but the words for whoever sent it stayed here: they are given back, to send them by hand.
#[component]
pub fn WordsLost(author: String, words: String, url: String) -> impl IntoView {
    let copied = words.clone();
    let copy = move || {
        app().run_then(
            CopyText {
                text: copied.clone(),
            },
            |()| app().toasts.done(t("proposals.words_lost_copied")),
        );
    };
    view! {
        <Notice mood=Mood::Warn urgent=true title=t("proposals.words_lost_title")>
            <p>{tf("proposals.words_lost_text", &[("author", &author)])}</p>
            <blockquote class="proposal-words">{words}</blockquote>
            <div class="notice-actions">
                <Button icon=Icon::Copy on_press=copy>
                    {t("proposals.words_lost_copy")}
                </Button>
                <Button tone=Tone::Quiet icon=Icon::External on_press=move || app().ask_to_open(url.clone())>
                    {t("proposals.follow")}
                </Button>
            </div>
        </Notice>
    }
}
