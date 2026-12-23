//! Saying yes or no to a proposal, with some words for whoever sent it.

use app_shared::{
    ApiError, DecideProposal, DecideProposalOrder, ErrorCode, GetProposal, Proposal, ProposalState,
};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::Permission;

use super::notices::{DangerList, NameList};
use super::one::Told;
use super::risks::Danger;
use super::trouble::{Synchronize, is_another_now, purpose};
use super::{is_community, name_of};
use crate::dom;
use crate::failure::{Remedy, remedy};
use crate::i18n::{self, t, tf, tn};
use crate::icons::Icon;
use crate::parts::{PermissionList, Problem, SignIn};
use crate::state::app;
use crate::transport::call;
use crate::ui::*;

const MAX_MESSAGE: u32 = 4_000;

/// The three things that can be done with a proposal that waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Accept,
    Decline,
    /// Whoever sent it takes it back.
    Withdraw,
}

/// What was written for the author, kept while the screen is open: closing the question or a failure does not lose it.
#[derive(Clone, Copy)]
pub struct Words {
    accept: RwSignal<String>,
    decline: RwSignal<String>,
    again: RwSignal<String>,
}

impl Words {
    pub fn new(library: &str) -> Words {
        let accept = if is_community(library) {
            "proposals.accept_words_community"
        } else {
            "proposals.accept_words"
        };
        Words {
            accept: RwSignal::new(t(accept)),
            decline: RwSignal::new(t("proposals.decline_words")),
            again: RwSignal::new(t("proposals.again_words")),
        }
    }

    pub fn for_accepting(self) -> String {
        self.accept.get_untracked().trim().to_owned()
    }
}

/// What is said once more just before accepting.
#[derive(Clone)]
pub struct Risks {
    /// Only the serious ones: accepting asks to say that they were read.
    pub dangers: Vec<Danger>,
    /// What an AI could do from now on.
    pub asks: Vec<Permission>,
    pub several: bool,
    /// The files that an AI would obey and nobody has opened here.
    pub not_opened: Vec<String>,
}

#[derive(Clone)]
struct NotDecided {
    why: ApiError,
    /// The program knows that it still waits. Without internet it cannot.
    looked: bool,
}

/// What came out of an order that was answered.
fn told(answer: Answer, decided: &Proposal) -> Told {
    match answer {
        Answer::Withdraw => Told::Withdrawn,
        Answer::Accept if decided.words_lost => Told::WordsLost,
        _ => Told::Decided,
    }
}

/// What came out of an order whose answer did not arrive, looking at how the proposal is now. `None`: nothing changed.
fn told_by(answer: Answer, now: ProposalState, fits: Option<bool>, wrote: bool) -> Option<Told> {
    match (answer, now) {
        // GitHub had not worked it out when it was read.
        (Answer::Accept, ProposalState::InReview) if fits == Some(false) => Some(Told::DoesNotFit),
        (_, ProposalState::InReview) => None,
        // The words go after accepting, so they were left behind.
        (Answer::Accept, ProposalState::Accepted) if wrote => Some(Told::WordsLost),
        (Answer::Accept, ProposalState::Accepted) => Some(Told::Decided),
        (Answer::Decline, ProposalState::Declined) => Some(Told::Decided),
        (Answer::Withdraw, ProposalState::Declined) => Some(Told::Withdrawn),
        // Somebody else decided the opposite meanwhile.
        _ => Some(Told::Changed),
    }
}

#[component]
pub fn Decide(
    answer: Answer,
    proposal: Proposal,
    reviewed_id: String,
    /// It cannot be joined with what the library has now: whoever sent it is asked to do it again.
    must_be_redone: bool,
    risks: Risks,
    words: Words,
    /// To the first file that nobody has opened.
    #[prop(into)]
    on_read: Callback<()>,
    #[prop(into)] on_close: Callback<()>,
    /// What came out of it: the screen is brought again and says it.
    #[prop(into)]
    on_told: Callback<(Told,)>,
) -> impl IntoView {
    let app = app();
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<NotDecided>);
    let read = RwSignal::new(false);
    let library = name_of(&proposal.library);
    let accept = answer == Answer::Accept;
    let serious = accept && !risks.dangers.is_empty();
    let (title, text, button) = match answer {
        Answer::Accept => (
            "proposals.accept_title",
            if is_community(&proposal.library) {
                "proposals.accept_text_community"
            } else {
                "proposals.accept_text"
            },
            "proposals.accept",
        ),
        Answer::Decline => (
            "proposals.decline_title",
            "proposals.decline_text",
            "proposals.decline",
        ),
        Answer::Withdraw => (
            "proposals.withdraw_title",
            "proposals.withdraw_text",
            "proposals.withdraw",
        ),
    };
    // Nobody writes to themselves.
    let message = match answer {
        Answer::Withdraw => None,
        _ if proposal.mine => None,
        Answer::Accept => Some(words.accept),
        Answer::Decline if must_be_redone => Some(words.again),
        Answer::Decline => Some(words.decline),
    };
    // What is wrong in the words is said below them, until they are corrected.
    let wrong_message = RwSignal::new(None::<String>);
    let message_box = NodeRef::<html::Textarea>::new();
    if let Some(message) = message {
        Effect::new(move |_| {
            message.track();
            wrong_message.set(None);
        });
    }
    let order = DecideProposal {
        library: proposal.library.clone(),
        number: proposal.number,
        accept,
        message: String::new(),
        reviewed_id,
    };
    let send = move || {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        wrong_message.set(None);
        let mut decision = order.clone();
        decision.message = message
            .map(|m| m.get_untracked().trim().to_owned())
            .unwrap_or_default();
        spawn_local(async move {
            let wrote = !decision.message.is_empty();
            let ask = GetProposal {
                library: decision.library.clone(),
                number: decision.number,
            };
            let result = match call(DecideProposalOrder { decision }).await {
                Ok(decided) => Ok(told(answer, &decided)),
                Err(e) if e.code == ErrorCode::ChangedMeanwhile => Ok(Told::Changed),
                // It could have been decided although the answer did not arrive, or somebody else did it before.
                Err(why) if may_be_decided(&why) => {
                    let now = call(ask)
                        .await
                        .ok()
                        .map(|now| (now.proposal.state, now.fits));
                    now.and_then(|(now, fits)| told_by(answer, now, fits, wrote))
                        .ok_or(NotDecided {
                            why,
                            looked: now.is_some(),
                        })
                }
                Err(why) => Err(NotDecided { why, looked: true }),
            };
            if busy.try_set(false).is_some() {
                // The screen was left meanwhile: what happened is said anyway.
                return match result {
                    Ok(Told::Changed) => {
                        app.toasts.error(&ErrorCode::ChangedMeanwhile.into());
                    }
                    Ok(Told::DoesNotFit) => app.toasts.careful(t("proposals.not_accepted"), None),
                    Ok(Told::WordsLost) => app.toasts.done(t("proposals.words_lost_title")),
                    Ok(_) => app.toasts.done(t("proposals.decided")),
                    Err(failure) => app.toasts.error(&failure.why),
                };
            }
            match result {
                Ok(told) => on_told.run((told,)),
                Err(e) if e.why.field.as_deref() == Some("message") => {
                    wrong_message.set(Some(i18n::error(&e.why)));
                    dom::next_frame(move || {
                        if let Some(area) = message_box.try_get_untracked().flatten() {
                            let _ = area.focus();
                        }
                    });
                }
                Err(e) => error.set(Some(e)),
            }
        });
    };
    let author = proposal.author.clone();
    let url = StoredValue::new(proposal.url.clone());
    let place = StoredValue::new(proposal.library.clone());
    // Until the library is synchronized the answer would be the same.
    let refused = move || error.with(|e| e.as_ref().is_some_and(|e| is_another_now(&e.why)));
    let blocked = move || refused() || (serious && !read.get());
    let Risks {
        dangers,
        asks,
        several,
        not_opened,
    } = risks;
    view! {
        <Dialog title=t(title) on_close>
            <DialogBody>
                <p>{tf(text, &[("library", &library)])}</p>
                {(answer == Answer::Withdraw).then(|| view! { <p class="muted">{t("proposals.withdraw_page")}</p> })}
                {serious
                    .then(|| {
                        view! {
                            <Notice mood=Mood::Bad title=t("proposals.danger_serious")>
                                <DangerList dangers several />
                                <Checkbox
                                    label=t("proposals.accept_anyway")
                                    on=read
                                    on_change=move |on| read.set(on)
                                />
                            </Notice>
                        }
                    })}
                {(accept && !not_opened.is_empty())
                    .then(|| {
                        let amount = not_opened.len() as u32;
                        view! {
                            <Notice mood=Mood::Warn icon=Icon::File title=tn("proposals.not_opened", amount)>
                                <p>{t("proposals.not_opened_text")}</p>
                                <NameList names=not_opened />
                                <button type="button" class="link-btn" on:click=move |_| on_read.run(())>
                                    {tn("proposals.not_opened_read", amount)}
                                </button>
                            </Notice>
                        }
                    })}
                {(accept && !asks.is_empty())
                    .then(|| view! { <PermissionList permissions=Some(asks) title=t("proposals.asks_new") /> })}
                {message
                    .map(|value| {
                        view! {
                            <TextArea
                                label=tf("proposals.words_label", &[("author", &author)])
                                hint=t("proposals.words_hint")
                                value
                                error=wrong_message
                                rows=2
                                max=MAX_MESSAGE
                                node=message_box
                            />
                        }
                    })}
                {move || {
                    let failure = error.get()?;
                    Some(view! { <Failure failure url=url.get_value() library=place.get_value() error /> })
                }}
            </DialogBody>
            <DialogActions>
                <Button on_press=on_close>{t("common.cancel")}</Button>
                <Button tone=Tone::Primary busy disabled=blocked on_press=send>
                    {t(button)}
                </Button>
            </DialogActions>
        </Dialog>
    }
}

/// After these, only looking at the proposal says whether it was decided.
fn may_be_decided(error: &ApiError) -> bool {
    !is_another_now(error)
        && matches!(
            error.code,
            ErrorCode::NoConnection
                | ErrorCode::RemoteFailed
                | ErrorCode::NotAllowed
                | ErrorCode::NotFound
                | ErrorCode::Internal
        )
}

/// Why it could not be decided, with what can be done.
#[component]
fn Failure(
    failure: NotDecided,
    url: String,
    library: String,
    error: RwSignal<Option<NotDecided>>,
) -> impl IntoView {
    let NotDecided {
        why: failure,
        looked,
    } = failure;
    if remedy(&failure) == Remedy::SignIn {
        // Here, without leaving: what was written for the author stays.
        let library = untrack(|| app().library(&library));
        return view! { <SignIn purpose=purpose(library.as_ref()) on_done=move || error.set(None) /> }
            .into_any();
    }
    if is_another_now(&failure) {
        return view! { <Synchronize error=failure library /> }.into_any();
    }
    match failure.code {
        ErrorCode::NoConnection => {
            let key = if looked {
                "proposals.cut_deciding"
            } else {
                "proposals.cut_unknown"
            };
            view! { <Problem text=t(key) error=failure /> }.into_any()
        }
        // GitHub does not let it be joined from here. There it says what is missing.
        ErrorCode::NotAllowed => view! {
            <Problem text=i18n::error(&failure) error=failure>
                <Button icon=Icon::External on_press=move || app().ask_to_open(url.clone())>
                    {t("proposals.follow")}
                </Button>
            </Problem>
        }
        .into_any(),
        _ => view! { <ErrorNotice error=failure /> }.into_any(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_that_does_not_arrive_is_not_a_failure_if_it_was_decided() {
        use ProposalState::*;
        let cases = [
            (Answer::Accept, InReview, true, None),
            (Answer::Accept, Accepted, false, Some(Told::Decided)),
            (Answer::Accept, Accepted, true, Some(Told::WordsLost)),
            (Answer::Accept, Declined, true, Some(Told::Changed)),
            (Answer::Decline, Declined, true, Some(Told::Decided)),
            (Answer::Decline, Accepted, true, Some(Told::Changed)),
            (Answer::Withdraw, Declined, false, Some(Told::Withdrawn)),
        ];
        for (answer, now, wrote, told) in cases {
            let fits = Some(true);
            assert_eq!(
                told_by(answer, now, fits, wrote),
                told,
                "{answer:?} {now:?}"
            );
        }
        let does_not_fit = |answer| told_by(answer, InReview, Some(false), true);
        assert_eq!(does_not_fit(Answer::Accept), Some(Told::DoesNotFit));
        assert_eq!(does_not_fit(Answer::Decline), None);
    }
}
