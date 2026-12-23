//! How the library is with respect to the shared one: what is missing, what arrived, what was sent and what stops it.

use app_shared::*;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::super::libraries::door::door;
use super::super::libraries::problem::Problem;
use super::super::libraries::words::{moved, state_icon, while_updating};
use super::question::{self, Again, Question};
use super::{Here, Sheet};
use crate::dom;
use crate::i18n::{self, t, tf, tn};
use crate::icons::Glyph;
use crate::nav::Route;
use crate::parts::{BlockedList, Fold, sync_text};
use crate::state::{Load, app, ask};
use crate::transport::call;
use crate::ui::offline::{GoOnline, is_offline};
use crate::ui::*;

#[component]
pub fn State(here: Here, sheet: RwSignal<Option<Sheet>>) -> impl IntoView {
    let sync = here.follow(|l| l.sync.clone());
    let name = here.follow(i18n::library_name);
    let offline = Memo::new(|_| is_offline());
    let busy = RwSignal::new(false);
    // What this screen asked for: the answer or the failure of the last time.
    let report = RwSignal::new(None::<SyncReport>);
    let failure = RwSignal::new(None::<ApiError>);
    // While the answer is on its way the question stays in its place.
    let asked = Memo::new(
        move |before: Option<&Option<SyncQuestion>>| match sync.get() {
            SyncState::Asks { question } => Some(question),
            SyncState::Syncing => before.cloned().flatten(),
            _ => None,
        },
    );
    let again = RwSignal::new(None::<Again>);
    // Another question is not the one that was put off.
    let later = Memo::new(move |_| {
        asked.with(|now| {
            let now = now.as_ref();
            now.is_some_and(|now| {
                here.later
                    .with(|l| l.as_ref().is_some_and(|l| question::same(l, now)))
            })
        })
    });
    let node = NodeRef::<html::Div>::new();
    // What was pressed may be another thing now, or nothing: the keyboard goes on in the same place.
    let to_row = move |always: bool| {
        dom::next_frame(move || {
            let lost = document()
                .active_element()
                .is_none_or(|e| e.tag_name() == "BODY");
            if (always || lost)
                && let Some(node) = node.try_get_untracked().flatten()
            {
                dom::focus_first(&node, ".row-end > .btn");
            }
        })
    };
    let update = Callback::new(
        move |(allow, accept): (Vec<String>, Option<SyncQuestion>)| {
            if busy.get_untracked() {
                return;
            }
            busy.set(true);
            failure.set(None);
            let library = here.id();
            spawn_local(async move {
                let order = SyncLibrary {
                    library,
                    decisions: Vec::new(),
                    allow,
                    accept: accept.clone(),
                };
                let answer = call(order).await;
                if busy.try_set(false).is_some() {
                    return;
                }
                match answer {
                    Ok(done) => {
                        if let Some(now) = &done.question {
                            again.set(
                                accept
                                    .as_ref()
                                    .and_then(|answered| question::again(answered, now)),
                            );
                            here.show_question();
                        } else {
                            again.set(None);
                            to_row(false);
                            if let Some(answered) = accept {
                                say_what_went(here, question::leaves(&answered));
                            }
                        }
                        report.set(Some(done));
                    }
                    // It was already being updated by itself: the state says it.
                    Err(e) if e.code == ErrorCode::ChangedMeanwhile => to_row(false),
                    Err(e) => {
                        report.set(None);
                        failure.set(Some(e));
                        to_row(false);
                    }
                }
            });
        },
    );
    let update_now = move || update.run((Vec::new(), None));
    Effect::new(move |before: Option<u32>| {
        let asked = here.update.get();
        if before.is_some_and(|before| before != asked) {
            update_now();
        }
        asked
    });
    let failed = Memo::new(move |_| {
        failure.get().or_else(|| match sync.get() {
            SyncState::Failed { error } => Some(while_updating(error)),
            _ => None,
        })
    });
    let working = Memo::new(move |_| busy.get() || sync.with(|s| *s == SyncState::Syncing));
    let shown = move || {
        if working.get() {
            SyncState::Syncing
        } else {
            sync.get()
        }
    };
    let pending = Memo::new(move |_| sync.with(|s| matches!(s, SyncState::Pending { .. })));
    let waits = Memo::new(move |_| {
        pending
            .get()
            .then(|| {
                let account = app().account;
                let signed_in = account.with(|a| a.as_ref().is_some_and(|a| !a.expired));
                here.get(|l| Some(waits(l, signed_in)))
            })
            .flatten()
    });

    view! {
        {move || {
            let question = asked.get().filter(|_| !later.get())?;
            let put_off = question.clone();
            Some(
                view! {
                    <Question
                        here
                        name=name.get()
                        question
                        again=again.get()
                        sheet
                        busy=working
                        on_later=move || {
                            here.later.set(Some(put_off.clone()));
                            to_row(true);
                        }
                        on_go=move |question: SyncQuestion| update.run((Vec::new(), Some(question)))
                    />
                },
            )
        }}
        <Group title=t("sharing.state_title")>
            <div class="row sync-row" node_ref=node>
                {move || {
                    let (icon, look) = state_icon(&shown());
                    view! {
                        <span class="row-icon" class:mood-warn=look class:turning=move || working.get()>
                            <Glyph icon />
                        </span>
                    }
                }}
                <span class="row-text" role="status">
                    <span class="row-title">
                        {move || match shown() {
                            SyncState::UpToDate { at: None } => t("sharing.state_never"),
                            state => sync_text(&state).unwrap_or_else(|| t("library.sync_up_to_date")),
                        }}
                    </span>
                    <span class="row-sub">
                        {move || {
                            let is_news = |done: &SyncReport| sync.with(|s| is_news(done, s));
                            let turn = waits.get().is_none_or(|w| w == Waits::Turn);
                            match report.get().filter(is_news) {
                                Some(done) if !working.get() && turn => {
                                    moved(&done)
                                }
                                _ => {
                                    let failed = here.get(|l| matches!(l.sync, SyncState::Failed { .. }).then(|| safe(l)));
                                    failed
                                        .filter(|_| !offline.get() && !working.get())
                                        .unwrap_or_else(|| when(&shown(), waits.get(), offline.get()))
                                }
                            }
                        }}
                    </span>
                </span>
                <span class="row-end">
                    {move || {
                        if offline.get() {
                            // The question above already offers it.
                            let above = asked.with(Option::is_some) && !later.get();
                            return (!above).then(|| view! { <GoOnline /> }).into_any();
                        }
                        if waits.get() == Some(Waits::Account) {
                            return view! {
                                <Go to=Route::Account class="btn">
                                    {t("errors.go_sign_in")}
                                </Go>
                            }
                                .into_any();
                        }
                        if matches!(sync.get(), SyncState::NeedsDecision { .. }) {
                            return view! {
                                <Go to=Route::Conflicts(here.id()) class="btn btn-primary">
                                    {t("sharing.choose")}
                                </Go>
                            }
                                .into_any();
                        }
                        if asked.with(Option::is_some) && later.get() {
                            return view! {
                                <Button tone=Tone::Primary on_press=move || here.show_question()>
                                    {t("sharing.ask_see")}
                                </Button>
                            }
                                .into_any();
                        }
                        let text = if asked.with(Option::is_some) { "sharing.ask_check" } else { "sharing.update_now" };
                        view! {
                            <Button busy=working on_press=update_now>
                                {t(text)}
                            </Button>
                        }
                            .into_any()
                    }}
                </span>
            </div>
            <Ignored report />
        </Group>
        {move || {
            let error = failed.get().filter(|e| !working.get() && !(offline.get() && e.code == ErrorCode::Offline))?;
            Some(view! { <Problem error /> })
        }}
        <Stopped here report sync update working />
    }
}

/// The texts that went away with an answer, and where they are.
fn say_what_went(here: Here, gone: u32) {
    if gone > 0 && here.now(|l| l.can_edit) {
        app().toasts.done_with(
            tn("sharing.ask_went", gone),
            t("sharing.ask_see_deleted"),
            move || here.show_deleted(),
        );
    }
}

/// What the changes of this computer wait for to be sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Waits {
    /// Only their turn.
    Turn,
    /// Nobody is signed in.
    Account,
    /// This person may read, and no longer change.
    Leave,
}

fn waits(library: &LibraryInfo, signed_in: bool) -> Waits {
    if !library.can_edit {
        Waits::Leave
    } else if signed_in {
        Waits::Turn
    } else {
        Waits::Account
    }
}

/// Whether what moved in an update can be told. Not when something stopped it, and «nothing new» is not true when there
/// is something to choose.
fn is_news(done: &SyncReport, state: &SyncState) -> bool {
    match state {
        SyncState::Asks { .. } | SyncState::Failed { .. } => false,
        SyncState::NeedsDecision { .. } => done.received > 0 || done.sent > 0,
        _ => true,
    }
}

/// When it was equal to the shared one for the last time, or when it will be.
fn when(state: &SyncState, waits: Option<Waits>, offline: bool) -> String {
    if offline {
        return t("sharing.state_offline");
    }
    match (state, waits) {
        (SyncState::UpToDate { at: Some(at) }, _) => {
            tf("sharing.state_last", &[("when", &i18n::ago(*at))])
        }
        // Its title says that it was never updated.
        (SyncState::UpToDate { at: None } | SyncState::LocalOnly, _) => String::new(),
        (SyncState::Pending { .. }, Some(Waits::Account)) => t("sharing.state_account"),
        (SyncState::Pending { .. }, Some(Waits::Leave)) => t("sharing.state_only_reads"),
        (SyncState::Pending { .. }, _) => match app()
            .settings
            .with(|s| u32::from(s.privacy.sync_every_minutes))
        {
            0 => t("sharing.state_by_hand"),
            minutes => tn("sharing.state_by_itself", minutes),
        },
        (SyncState::Syncing, _) => t("sharing.state_working"),
        (SyncState::NeedsDecision { .. }, _) => t("sharing.state_decide"),
        (SyncState::Asks { .. }, _) => t("sharing.state_asks"),
        (SyncState::Failed { .. }, _) => t("sharing.state_failed"),
    }
}

/// After a failure: what is here is safe, and what of it the others do not have.
fn safe(library: &LibraryInfo) -> String {
    let SyncState::Failed { error } = &library.sync else {
        return String::new();
    };
    // What is said below about the failure already says it.
    let is_said = !door(library).is_open()
        || error.code == ErrorCode::NoConnection && error.field.as_deref() != Some("certificate");
    let safe = (!is_said).then(|| t("sharing.state_failed"));
    let unsent = (library.unsent > 0).then(|| tn("sharing.lose_unsent", library.unsent));
    let said: Vec<String> = unsent.into_iter().chain(safe).collect();
    said.join(" · ")
}

/// The keys that stop what was going to be sent.
#[component]
fn Stopped(
    here: Here,
    report: RwSignal<Option<SyncReport>>,
    sync: Memo<SyncState>,
    update: Callback<(Vec<String>, Option<SyncQuestion>)>,
    working: Memo<bool>,
) -> impl IntoView {
    let can_edit = here.follow(|l| l.can_edit);
    // When it updates by itself nobody is looking: if there is something to send, it is worth knowing what stops it.
    let found = ask(move || {
        app().follow_content();
        (can_edit.get() && matches!(sync.get(), SyncState::Pending { .. }))
            .then(|| CheckSharing { library: here.id() })
    });
    let blocked = Memo::new(move |_| match report.get() {
        Some(done) => done.blocked,
        None => match found.get() {
            Load::Ready(all) => all.blocked,
            _ => Vec::new(),
        },
    });
    let allowed = RwSignal::new(Vec::<String>::new());
    move || {
        let blocked = blocked.get();
        (!blocked.is_empty()).then(|| {
            view! {
                <div class="stopped">
                    <BlockedList blocked allowed />
                    <div class="form-actions">
                        <Button
                            busy=working
                            disabled=move || allowed.with(Vec::is_empty)
                            on_press=move || update.run((allowed.get_untracked(), None))
                        >
                            {t("sharing.send_marked")}
                        </Button>
                    </div>
                </div>
            }
        })
    }
}

/// How many of each reason are seen at first.
const FIRST: usize = 5;

/// Files of the shared library that were not brought, gathered by reason: one after another they would be the same
/// sentence many times.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Left {
    /// Each reason, already said, with its files.
    pub reasons: Vec<(String, Vec<String>)>,
    /// How many more there are, that nobody has listed.
    pub more: u32,
    pub total: u32,
}

pub(super) fn left(files: Vec<SkippedFile>) -> Left {
    let mut left = Left::default();
    for file in files {
        if file.reason == "too_many" {
            left.more += file.path.trim().parse::<u32>().unwrap_or(1);
            continue;
        }
        left.total += 1;
        let said = i18n::skip_reason(&file.reason);
        match left.reasons.iter_mut().find(|(r, _)| *r == said) {
            Some((_, paths)) => paths.push(file.path),
            None => left.reasons.push((said, vec![file.path])),
        }
    }
    left.total += left.more;
    left
}

#[component]
fn Ignored(report: RwSignal<Option<SyncReport>>) -> impl IntoView {
    move || {
        let files = report.with(|r| r.as_ref().map(|r| r.ignored.clone()).unwrap_or_default());
        let left = left(files);
        (left.total > 0).then(|| {
            view! {
                <div class="row">
                    <Fold title=tn("sharing.ignored", left.total)>
                        <p class="muted">{t("sharing.ignored_text")}</p>
                        {left
                            .reasons
                            .into_iter()
                            .map(|(reason, paths)| view! { <Reason reason paths /> })
                            .collect_view()}
                        {(left.more > 0).then(|| view! { <p class="muted">{tn("sharing.ignored_more", left.more)}</p> })}
                    </Fold>
                </div>
            }
        })
    }
}

#[component]
pub(super) fn Reason(reason: String, paths: Vec<String>) -> impl IntoView {
    let hidden = paths.len().saturating_sub(FIRST);
    let whole = RwSignal::new(hidden == 0);
    let title = format!("{reason} ({})", paths.len());
    let paths = StoredValue::new(paths);
    let list = NodeRef::<html::Ul>::new();
    view! {
        <section class="ignored">
            <h3>{title}</h3>
            <ul node_ref=list>
                {move || {
                    let shown = if whole.get() { usize::MAX } else { FIRST };
                    paths
                        .get_value()
                        .into_iter()
                        .take(shown)
                        .map(|path| {
                            view! {
                                <li class="ignored-path" translate="no">
                                    {path}
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ul>
            {move || {
                (!whole.get())
                    .then(|| {
                        view! {
                            <button
                                type="button"
                                class="link-btn"
                                on:click=move |_| {
                                    whole.set(true);
                                    dom::go_on_in(list, FIRST);
                                }
                            >
                                {tn("sharing.deleted_more", hidden as u32)}
                            </button>
                        }
                    })
            }}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_new_is_not_said_when_there_is_something_to_choose() {
        let choose = SyncState::NeedsDecision { items: 1 };
        let nothing = SyncReport::default();
        let some = SyncReport {
            received: 1,
            ..SyncReport::default()
        };
        assert!(!is_news(&nothing, &choose));
        assert!(is_news(&some, &choose), "the rest did arrive");
        assert!(is_news(&nothing, &SyncState::UpToDate { at: Some(1) }));
    }

    #[test]
    fn what_was_left_out_is_gathered_and_a_number_is_not_a_file() {
        i18n::use_lang(library_core::Lang::Es);
        let file = |path: &str, reason: &str| SkippedFile {
            path: path.into(),
            reason: reason.into(),
        };
        let left = left(vec![
            file("a.exe", "code_file"),
            file("b.png", "not_text"),
            file("c.exe", "code_file"),
            file("120", "too_many"),
        ]);
        assert_eq!((left.total, left.more), (123, 120));
        let files: Vec<usize> = left.reasons.iter().map(|(_, p)| p.len()).collect();
        assert_eq!(files, [2, 1]);
    }
}
