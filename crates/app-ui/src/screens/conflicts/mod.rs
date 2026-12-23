//! What two people changed at the same time: mine, theirs or both. Nothing is applied until the last step.

mod choose;
mod logic;

use std::cell::RefCell;
use std::collections::HashMap;

use app_shared::{ApiError, Blocked, ErrorCode, SyncLibrary, SyncReport, SyncState};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use self::choose::{Choose, Review};
use self::logic::Round;
use super::libraries::problem::Problem;
use super::libraries::words::while_updating;
use super::proposals::name_of;
use super::proposals::trouble::{NoLibrary, TroubleView};
use crate::dom;
use crate::i18n::{t, tf};
use crate::icons::Icon;
use crate::nav::{Filter, Route};
use crate::parts::BlockedList;
use crate::state::app;
use crate::transport::call;
use crate::ui::offline::{OfflineNote, is_offline};
use crate::ui::*;

#[derive(Clone, Debug, PartialEq)]
enum Phase {
    /// Looking for what there is to choose.
    Asking,
    Failed(ApiError),
    Choosing(usize),
    Review,
    /// Everything was chosen, but there are keys that must not leave.
    Blocked(Vec<Blocked>),
    /// The library has a question, and until it is answered nothing is brought or sent.
    Asks,
    Finished,
    /// There never was anything to choose.
    Nothing,
    /// There was, and it is no longer there: somebody was faster.
    Solved,
}

thread_local! {
    /// What was chosen in each library and not applied yet: leaving in the middle loses nothing.
    static ROUNDS: RefCell<HashMap<String, Round>> = RefCell::new(HashMap::new());
}

/// What the steps need. It is a handful of signals: copy it freely.
#[derive(Clone, Copy)]
struct Work {
    library: StoredValue<String>,
    phase: RwSignal<Phase>,
    round: RwSignal<Round>,
    busy: RwSignal<bool>,
    /// It could not be applied. The choices are still there.
    error: RwSignal<Option<ApiError>>,
    /// The choices were already applied, and what is left is what changed meanwhile.
    applied: RwSignal<bool>,
    /// Some of them are done: they are not in the list any more.
    some_done: RwSignal<bool>,
    /// The library said that there were texts to choose.
    expected: StoredValue<bool>,
    allowed: RwSignal<Vec<String>>,
}

/// The program synchronizes by itself from time to time: it is waited for, not told as a failure.
const WAITS: u32 = 40;
const WAIT: i32 = 750;
/// The settings are written a moment after they change.
const SAVED: u64 = 500;

async fn sync(library: &str, round: &Round, allow: Vec<String>) -> Result<SyncReport, ApiError> {
    let mut waits = 0;
    loop {
        let answer = call(SyncLibrary {
            library: library.to_owned(),
            decisions: round.decisions(),
            allow: allow.clone(),
            accept: None,
        })
        .await;
        match answer {
            Err(error) if error.code == ErrorCode::ChangedMeanwhile && waits < WAITS => {
                waits += 1;
                dom::sleep(WAIT).await;
            }
            answer => return answer,
        }
    }
}

impl Work {
    /// Brings what there is to choose, without deciding anything.
    fn ask(self) {
        self.phase.set(Phase::Asking);
        if untrack(is_offline) {
            return self.phase.set(Phase::Failed(ErrorCode::Offline.into()));
        }
        self.run(Round::default());
    }

    fn apply(self) {
        self.run(self.round.get_untracked());
    }

    fn run(self, decided: Round) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.error.set(None);
        let library = self.library.get_value();
        let allow = self.allowed.get_untracked();
        let applying = decided.len() > 0;
        spawn_local(async move {
            let answer = sync(&library, &decided, allow)
                .await
                .map_err(while_updating);
            if self.busy.try_set(false).is_some() {
                // The screen was closed: what was chosen is applied anyway, and a failure has to be known.
                if let (true, Err(error)) = (applying, answer) {
                    app().toasts.error(&error);
                }
                return;
            }
            match answer {
                Ok(report) => self.received(report, applying),
                Err(error) if self.phase.get_untracked() == Phase::Asking => {
                    self.phase.set(Phase::Failed(error))
                }
                Err(error) => self.error.set(Some(error)),
            }
        });
    }

    fn received(self, report: SyncReport, applying: bool) {
        if report.question.is_some() {
            // The choices wait too.
            self.phase.set(Phase::Asks);
        } else if !report.conflicts.is_empty() {
            let before = self.round.get_untracked();
            let round = before.with(report.conflicts);
            self.applied.set(applying);
            self.some_done
                .set(applying && round.len() - round.added() < before.len());
            let next = match round.open() {
                Some(at) => Phase::Choosing(at),
                None if round.len() == 1 => Phase::Choosing(0),
                None => Phase::Review,
            };
            self.round.set(round);
            self.phase.set(next);
        } else if !report.blocked.is_empty() {
            // The choices are already in this computer: only sending them is missing.
            self.round.set(Round::default());
            self.phase.set(Phase::Blocked(report.blocked));
        } else {
            let sent = applying || self.phase.get_untracked() != Phase::Asking;
            let before = self.expected.get_value() || self.round.with_untracked(Round::begun);
            self.round.set(Round::default());
            self.phase.set(match (sent, before) {
                (true, _) => Phase::Finished,
                (false, true) => Phase::Solved,
                (false, false) => Phase::Nothing,
            });
        }
    }

    /// What was chosen here reaches the others.
    fn sends(self) -> bool {
        let library = untrack(|| self.library.with_value(|id| app().library(id)));
        library.is_some_and(|l| l.can_edit)
    }
}

#[component]
pub fn Conflicts(library: String) -> impl IntoView {
    let app = app();
    let before = ROUNDS.with_borrow_mut(|rounds| rounds.remove(&library));
    let expected = untrack(|| app.library(&library))
        .is_some_and(|l| matches!(l.sync, SyncState::NeedsDecision { .. }));
    let work = Work {
        library: StoredValue::new(library),
        phase: RwSignal::new(Phase::Asking),
        round: RwSignal::new(before.unwrap_or_default()),
        busy: RwSignal::new(false),
        error: RwSignal::new(None),
        applied: RwSignal::new(false),
        some_done: RwSignal::new(false),
        expected: StoredValue::new(expected),
        allowed: RwSignal::new(Vec::new()),
    };
    on_cleanup(move || {
        let round = work.round.try_get_untracked().filter(Round::begun);
        if let (Some(round), Some(library)) = (round, work.library.try_get_value()) {
            ROUNDS.with_borrow_mut(|rounds| rounds.insert(library, round));
        }
    });
    // Going back online here asks by itself, when the setting is already written.
    let offline = Memo::new(|_| is_offline());
    Effect::new(move |before: Option<bool>| {
        let now = offline.get();
        let stuck =
            matches!(work.phase.get_untracked(), Phase::Failed(e) if e.code == ErrorCode::Offline);
        if before == Some(true) && !now && stuck {
            dom::after(SAVED, move || {
                if work.phase.try_get_untracked().is_some() {
                    work.ask();
                }
            });
        }
        now
    });
    let here = Memo::new(move |_| work.library.with_value(|id| app.library(id).is_some()));
    if here.get_untracked() {
        work.ask();
    }
    // Each step starts at its title: for the keyboard, for a screen reader and for the eyes.
    let heading = NodeRef::<html::H1>::new();
    Effect::new(move |before: Option<Phase>| {
        let now = work.phase.get();
        if before.is_some_and(|before| before != now) {
            dom::next_frame(move || {
                if let Some(heading) = heading.try_get_untracked().flatten() {
                    let _ = heading.focus();
                }
            });
        }
        now
    });
    move || {
        if !here.get() {
            return view! { <div class="page"><NoLibrary /></div> }.into_any();
        }
        match work.phase.get() {
            Phase::Choosing(at) => view! { <Choose work at heading /> }.into_any(),
            Phase::Review => view! { <Review work heading /> }.into_any(),
            Phase::Asking => view! {
                <Frame>
                    <Asking work />
                </Frame>
            }
            .into_any(),
            Phase::Failed(error) if error.code == ErrorCode::Offline && offline.get() => view! {
                <Frame>
                    <OfflineNote text=t("sharing.offline_choose") />
                </Frame>
            }
            .into_any(),
            Phase::Asks => view! { <Question work heading /> }.into_any(),
            Phase::Failed(error) => view! {
                <Frame>
                    <TroubleView error library=work.library.get_value() on_retry=move || work.ask() />
                </Frame>
            }
            .into_any(),
            Phase::Blocked(blocked) => view! { <Keys work blocked heading /> }.into_any(),
            Phase::Finished => {
                let text = if work.sends() { "proposals.finished_text" } else { "proposals.finished_here" };
                view! { <Done work title=t("proposals.finished_title") text heading /> }.into_any()
            }
            Phase::Solved => {
                view! { <Done work title=t("proposals.nothing_title") text="proposals.solved_text" heading /> }
                    .into_any()
            }
            Phase::Nothing => {
                view! { <Done work title=t("proposals.nothing_title") text="proposals.nothing_text" heading /> }
                    .into_any()
            }
        }
    }
}

#[component]
fn Frame(children: Children) -> impl IntoView {
    view! {
        <div class="page">
            <div class="page-column">
                <header class="proposal-head">
                    <h1>{t("proposals.choose_title")}</h1>
                </header>
                {children()}
            </div>
        </div>
    }
}

/// Bringing the changes can take a while with a slow connection: it says what it is doing.
#[component]
fn Asking(work: Work) -> impl IntoView {
    let app = app();
    let waiting = move || {
        work.library.with_value(|id| {
            app.library(id)
                .is_some_and(|l| l.sync == SyncState::Syncing)
        })
    };
    view! {
        <p class="muted" role="status">
            {move || {
                let name = work.library.with_value(|id| app.library_name(id));
                waiting().then(|| tf("proposals.asking", &[("library", &name)]))
            }}
        </p>
        <Skeleton rows=6 />
    }
}

/// The last step went well except for one thing: there is a key in what was going to be sent.
#[component]
fn Keys(work: Work, blocked: Vec<Blocked>, heading: NodeRef<html::H1>) -> impl IntoView {
    let ids: Vec<String> = blocked.iter().map(|b| b.allow_id.clone()).collect();
    let all_allowed = move || work.allowed.with(|a| ids.iter().all(|id| a.contains(id)));
    view! {
        <div class="page">
            <div class="page-column">
                <header class="page-head">
                    <div class="page-title">
                        <h1 tabindex="-1" node_ref=heading>
                            {t("proposals.keys_title")}
                        </h1>
                        <p>{t("proposals.keys_text")}</p>
                    </div>
                </header>
                <BlockedList blocked allowed=work.allowed />
                <OfflineNote text=t("sharing.offline_apply") />
                {move || work.error.get().map(|error| view! { <Problem error /> })}
                <div class="page-buttons">
                    <Button
                        tone=Tone::Primary
                        busy=work.busy
                        disabled=move || is_offline()
                        on_press=move || work.apply()
                    >
                        {move || t(if all_allowed() { "proposals.keys_send" } else { "proposals.keys_again" })}
                    </Button>
                </div>
            </div>
        </div>
    }
}

#[component]
fn Done(
    work: Work,
    #[prop(into)] title: String,
    text: &'static str,
    heading: NodeRef<html::H1>,
) -> impl IntoView {
    let app = app();
    let id = work.library.get_value();
    let text = tf(text, &[("library", &name_of(&id))]);
    view! {
        <div class="page">
            <h1 class="only-read" tabindex="-1" node_ref=heading>
                {title.clone()}
            </h1>
            <EmptyState icon=Icon::Check title text>
                <Button tone=Tone::Primary on_press=move || app.nav.go(Route::browse(Filter::library(&id)))>
                    {t("proposals.see_library")}
                </Button>
            </EmptyState>
        </div>
    }
}

/// Before choosing there is something more important to answer, in the page of the library.
#[component]
fn Question(work: Work, heading: NodeRef<html::H1>) -> impl IntoView {
    let app = app();
    let id = work.library.get_value();
    let title = tf("proposals.question_title", &[("library", &name_of(&id))]);
    view! {
        <div class="page">
            <h1 class="only-read" tabindex="-1" node_ref=heading>
                {title.clone()}
            </h1>
            <EmptyState icon=Icon::Decide title text=t("proposals.question_text")>
                <Button tone=Tone::Primary on_press=move || app.nav.go(Route::Library(id.clone()))>
                    {t("proposals.question_see")}
                </Button>
            </EmptyState>
        </div>
    }
}
