//! Sharing a library for the first time: who will see it, where it is kept and, when it is done, whom to tell.

mod choose;
mod done;
mod look;
mod not_shared;
pub mod plan;
mod read;

use app_shared::*;
use leptos::prelude::*;
use leptos::task::spawn_local;

use self::choose::Choose;
use self::done::Done;
use self::look::{Look, Unread, go_to_text, unread};
use self::not_shared::{Failed, ended_alone};
use self::plan::{Plan, tidy_name};
use self::read::Read;
use super::super::libraries::words::why;
use super::{Here, go_to};
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::parts::SignIn;
use crate::state::{Load, app, ask};
use crate::transport::call;
use crate::ui::offline::is_offline;
use crate::ui::*;

/// The field with something wrong.
const WRONG: &str = "dialog[open] [aria-invalid=true]";

/// What the last button says: exactly what will happen.
fn last_button(name: &str, seen: Visibility) -> String {
    tf(
        match seen {
            Visibility::Private => "sharing.do_private",
            Visibility::Public => "sharing.do_public",
        },
        &[("name", &name)],
    )
}

/// A long name does not push the rest of the button out of sight.
fn short(name: &str) -> String {
    const ROOM: usize = 32;
    if name.chars().count() <= ROOM {
        return name.to_owned();
    }
    let start: String = name.chars().take(ROOM).collect();
    format!("{}…", start.trim_end())
}

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Choose,
    /// There is something to look at first.
    Look,
    /// One of the texts of an AI, by its `allow_id`.
    Read(String),
    /// It is kept there, as this library says.
    Done {
        shared: LibraryInfo,
        /// It is what was chosen now. If not, the last try had arrived after all, and it is that one.
        as_chosen: bool,
    },
}

/// What the steps share. It is a handful of signals: copy it freely.
#[derive(Clone, Copy)]
struct Work {
    here: Here,
    step: RwSignal<Step>,
    seen: RwSignal<Visibility>,
    organization: RwSignal<Option<String>>,
    short_name: RwSignal<String>,
    wrong_name: RwSignal<Option<String>>,
    allowed: RwSignal<Vec<String>>,
    /// The texts of an AI that were read here and are fine: the program already knows it.
    read: RwSignal<Vec<String>>,
    /// It was going to be shared, and more texts of an AI came up.
    more: RwSignal<bool>,
    /// All the texts of an AI are in sight, and not only the first ones.
    whole: RwSignal<bool>,
    /// The text of the list that was being read, to go back to it.
    back: RwSignal<Option<usize>>,
    /// What was found in the texts.
    check: RwSignal<Load<SharingCheck>>,
    checks: RwSignal<u32>,
    busy: RwSignal<bool>,
    error: RwSignal<Option<ApiError>>,
    /// The person closes the window.
    on_close: Callback<()>,
    /// It closes by itself, to go on in the page.
    leave: Callback<()>,
}

impl Work {
    fn new(here: Here, on_close: Callback<()>, leave: Callback<()>) -> Work {
        let plan = plan::of(&here.id()).unwrap_or_else(|| Plan::new(&here.now(i18n::library_name)));
        let checks = RwSignal::new(0u32);
        Work {
            here,
            step: RwSignal::new(Step::Choose),
            seen: RwSignal::new(plan.visibility),
            organization: RwSignal::new(plan.organization),
            short_name: RwSignal::new(plan.short_name),
            wrong_name: RwSignal::new(None),
            allowed: RwSignal::new(plan.allowed),
            read: RwSignal::new(Vec::new()),
            more: RwSignal::new(false),
            whole: RwSignal::new(false),
            back: RwSignal::new(None),
            check: ask(move || {
                checks.track();
                Some(CheckSharing { library: here.id() })
            }),
            checks,
            busy: RwSignal::new(false),
            error: RwSignal::new(None),
            on_close,
            leave,
        }
    }

    /// Going to look at a text, or to sign in, closes the window: coming back finds it as it was. Closing it gives up
    /// what was chosen, but nobody has to read the same texts twice.
    fn keep(self, closed: bool) {
        let allowed = self.allowed.get_untracked();
        let plan = if closed && !self.busy.get_untracked() {
            Plan {
                allowed,
                ..Plan::new(&self.here.now(i18n::library_name))
            }
        } else {
            Plan {
                visibility: self.seen.get_untracked(),
                organization: self.organization.get_untracked(),
                short_name: self.short_name.get_untracked(),
                allowed,
            }
        };
        plan::keep(self.here.id(), plan);
    }

    /// There is a key that nobody has said to be an example.
    fn stopped(self) -> bool {
        self.check.with(|check| {
            check.ready().is_none_or(|all| {
                all.blocked
                    .iter()
                    .any(|b| self.allowed.with(|a| !a.contains(&b.allow_id)))
            })
        })
    }

    fn to_look_at(self) -> Vec<Blocked> {
        self.check
            .with(|check| check.ready().map(|all| all.to_look_at.clone()))
            .unwrap_or_default()
    }

    /// The texts of an AI that the last check brought, in its order.
    fn unread(self) -> Vec<Unread> {
        unread(&self.to_look_at())
    }

    fn is_decided(self, id: &str) -> bool {
        let has = |all: RwSignal<Vec<String>>| all.with(|all| all.iter().any(|one| one == id));
        has(self.allowed) || has(self.read)
    }

    /// Looks for everything again: what was found can have another name or another text.
    fn check_again(self) {
        self.checks.update(|n| *n += 1);
        self.step.set(Step::Look);
    }

    /// `github.com/ana/recetas`.
    fn address(self) -> String {
        format!(
            "github.com/{}/{}",
            self.organization.get().unwrap_or_else(my_login),
            self.short_name.with(|n| tidy_name(n))
        )
    }

    /// What was being written there stays as it is if it is already in sight.
    fn to_first(self) {
        if self.step.with_untracked(|step| *step != Step::Choose) {
            self.step.set(Step::Choose);
        }
    }

    /// To the short name, which is not good.
    fn to_name(self, why: String) {
        self.to_first();
        self.wrong_name.set(Some(why));
        dom::next_frame(|| {
            if let Some(root) = dom::root() {
                dom::focus_first(&root, WRONG);
            }
        });
    }

    /// Back to the list, where that text is.
    fn to_list(self, text: usize) {
        if text >= look::FIRST {
            self.whole.set(true);
        }
        self.back.set(Some(text));
        self.step.set(Step::Look);
    }

    fn share(self) {
        if self.busy.get_untracked() || untrack(|| self.stopped()) || untrack(is_offline) {
            return;
        }
        let repo_name = self.short_name.with_untracked(|n| tidy_name(n));
        if repo_name.is_empty() {
            return self.to_name(t("errors.field.repo_name"));
        }
        // The keyboard can be in a field, and there is nothing to do there now.
        if let Some(root) = dom::root() {
            dom::focus_first(&root, "dialog[open] .dialog-actions .btn-primary");
        }
        self.busy.set(true);
        self.error.set(None);
        self.more.set(false);
        let share = ShareLibrary {
            library: self.here.id(),
            repo_name,
            organization: self.organization.get_untracked(),
            visibility: self.seen.get_untracked(),
            allow: self.allowed.get_untracked(),
        };
        let chosen = share.clone();
        let (me, address) = (my_login(), untrack(|| self.address()));
        spawn_local(async move {
            let answer = call(ShareLibraryOrder { share }).await;
            if self.busy.try_set(false).is_some() {
                return ended_alone(&chosen.library, &address, answer);
            }
            match answer {
                Ok(shared) => {
                    let as_chosen = is_as_chosen(&shared, &chosen, &me);
                    self.step.set(Step::Done { shared, as_chosen });
                }
                Err(error) => self.failed(error).await,
            }
        });
    }

    async fn failed(self, error: ApiError) {
        match error.field.as_deref() {
            Some("repo_name" | "repository") => self.to_name(why(&error)),
            Some("by_ai") => {
                self.more.set(true);
                self.check_again();
            }
            // The page of the library says what happened, and what can be done.
            Some("left_behind") => {
                app().load_libraries().await;
                if self.leave.try_run(()).is_some() {
                    go_to("#library-cut");
                }
            }
            field => {
                // Where it is kept is chosen in the first step.
                if matches!(
                    field,
                    Some("now_public" | "now_organization" | "organization")
                ) {
                    self.to_first();
                }
                // Somebody wrote a key meanwhile: it is looked for again, to show where it is.
                if error.code == ErrorCode::SecretFound {
                    self.to_first();
                    self.checks.update(|n| *n += 1);
                }
                self.error.set(Some(error));
            }
        }
    }
}

/// Before sharing, the program looks whether the last try had arrived: then it is that one, with what was chosen then.
fn is_as_chosen(shared: &LibraryInfo, chosen: &ShareLibrary, me: &str) -> bool {
    let owner = chosen.organization.as_deref().unwrap_or(me);
    shared.remote.as_ref().is_some_and(|r| {
        r.repo.eq_ignore_ascii_case(&chosen.repo_name)
            && r.owner.eq_ignore_ascii_case(owner)
            && r.visibility == Some(chosen.visibility)
    })
}

#[component]
pub fn Share(
    here: Here,
    /// The last try had not arrived, and it is the moment of trying again.
    again: bool,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let closed = StoredValue::new(false);
    let close = Callback::new(move |()| {
        closed.set_value(true);
        on_close.run(());
    });
    let work = Work::new(here, close, on_close);
    let step = work.step;
    let enough = Memo::new(|_| {
        app()
            .account
            .with(|a| a.as_ref().is_some_and(|a| a.reaches(SignInFor::Teams)))
    });
    on_cleanup(move || match step.try_get_untracked() {
        None | Some(Step::Done { .. }) => {}
        Some(_) => work.keep(closed.try_get_value().unwrap_or(false)),
    });
    // Each step begins at its first control; the first one is a matter of the dialog.
    Effect::new(move |before: Option<()>| {
        step.track();
        // Read, and not only tracked: a memo that nobody has read yet warns of nothing.
        let _ = enough.get();
        if before.is_none() {
            return;
        }
        if let Some(text) = work.back.try_update_untracked(Option::take).flatten() {
            return go_to_text(text);
        }
        dom::next_frame(|| {
            if let Some(root) = dom::root() {
                let _ = dom::focus_first(&root, WRONG)
                    || dom::focus_first(
                        &root,
                        "dialog[open] .dialog-body :is(input, select, button, [tabindex])",
                    );
            }
        });
    });
    // In a small window, what is said at the end is seen without looking for it.
    Effect::new(move |_| {
        if work.busy.get() || work.error.with(Option::is_some) {
            dom::next_frame(|| {
                let end =
                    dom::root().map(|r| dom::all(&r, "dialog[open] .dialog-body > :last-child"));
                if let Some(end) = end.unwrap_or_default().first() {
                    dom::scroll_to_see(end);
                }
            });
        }
    });
    view! {
        <Dialog title=title(here) on_close=close place=Place::Wide>
            {move || match step.get() {
                Step::Done { shared, as_chosen } => {
                    view! { <Done here shared as_chosen on_close=close /> }.into_any()
                }
                _ if !enough.get() => {
                    view! {
                        <DialogBody>
                            <SignIn purpose=SignInFor::Teams />
                        </DialogBody>
                    }
                        .into_any()
                }
                Step::Choose => view! { <Choose work again /> }.into_any(),
                Step::Look => view! { <Look work /> }.into_any(),
                Step::Read(id) => view! { <Read work id /> }.into_any(),
            }}
        </Dialog>
    }
}

fn title(here: Here) -> String {
    tf(
        "sharing.share_title",
        &[("name", &here.now(i18n::library_name))],
    )
}

/// What had been cut arrived in the end: the same that is seen after sharing.
#[component]
pub fn Arrived(here: Here, #[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let shared = here.library.get_untracked();
    view! {
        <Dialog title=title(here) on_close place=Place::Wide>
            {shared.map(|shared| view! { <Done here shared as_chosen=true on_close /> })}
        </Dialog>
    }
}

/// What was chosen. Once it is being sent it is not touched: the button would say something else than what is going on.
#[component]
fn Fields(work: Work, children: Children) -> impl IntoView {
    view! {
        <div class="share-fields" inert=move || work.busy.get()>
            {children()}
        </div>
    }
}

/// It is being sent, and nobody has to stay looking.
#[component]
fn Sending() -> impl IntoView {
    view! {
        <div class="sending" role="status">
            <Progress label=t("sharing.sending") />
            <p class="muted">{t("sharing.first_text")}</p>
        </div>
    }
}

fn my_login() -> String {
    app()
        .account
        .with_untracked(|a| a.as_ref().map(|a| a.login.clone()))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use library_core::Lang;

    use super::*;

    #[test]
    fn what_was_shared_before_is_not_taken_for_what_was_chosen_now() {
        let chosen = |organization: Option<&str>, visibility| ShareLibrary {
            library: "x".into(),
            repo_name: "recetas".into(),
            organization: organization.map(Into::into),
            visibility,
            allow: Vec::new(),
        };
        let shared = LibraryInfo {
            id: "x".into(),
            name: "Recetas".into(),
            description: String::new(),
            kind: LibraryKind::Shared,
            color: String::new(),
            items: 1,
            can_edit: true,
            remote: Some(RemoteInfo {
                url: "https://github.com/ana/recetas".into(),
                host: "github.com".into(),
                owner: "ana".into(),
                repo: "recetas".into(),
                visibility: Some(Visibility::Private),
                role: Some(Role::Admin),
                whole_organization: false,
            }),
            sync: SyncState::UpToDate { at: None },
            trusted: true,
            unsent: 0,
            shut: false,
            apart: 0,
        };
        let is = |chosen: ShareLibrary| is_as_chosen(&shared, &chosen, "Ana");
        assert!(is(chosen(None, Visibility::Private)));
        assert!(!is(chosen(None, Visibility::Public)));
        assert!(!is(chosen(Some("sol"), Visibility::Private)));
        let mut other = chosen(None, Visibility::Private);
        other.repo_name = "comidas".into();
        assert!(!is(other));
    }

    #[test]
    fn the_last_button_says_what_will_happen() {
        for lang in Lang::ALL {
            i18n::use_lang(*lang);
            let private = last_button("Ventas", Visibility::Private);
            let public = last_button("Ventas", Visibility::Public);
            assert!(
                private.contains("Ventas") && public.contains("Ventas"),
                "{lang}"
            );
            assert_ne!(private, public, "{lang}");
        }
        assert_eq!(short("Ventas"), "Ventas");
        assert_eq!(short(&"あ".repeat(40)).chars().count(), 33);
    }
}
