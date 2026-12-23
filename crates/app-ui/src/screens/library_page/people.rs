//! Who is in the library, what each one can do, who has not answered yet and inviting others.

use app_shared::{
    ApiError, ApiResult, CancelInvitation, ChangeRole, CopyText, Invitation, LibraryInfo,
    ListPeople, Member, Order, RemovePerson, Role, SignInFor,
};
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::super::libraries::door::{door, stops_sending};
use super::super::libraries::problem::Problem;
use super::super::libraries::words;
use super::Here;
use super::invite::{Invite, copy_message, role_options};
use super::not_done::Below;
use crate::dom;
use crate::failure::Remedy;
use crate::i18n::{self, t, tf, tn};
use crate::icons::Icon;
use crate::nav::Route;
use crate::parts::Avatar;
use crate::state::{Load, app, ask};
use crate::transport::call;
use crate::ui::offline::GoOnline;
use crate::ui::*;

/// How many people are seen before asking for the rest.
const FIRST: usize = 8;

/// What stops the list from being asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Look {
    #[default]
    Yes,
    /// It is kept at another site: people are decided there.
    Elsewhere,
    /// It does not open any more, and the page already says it. `sign_in`: nobody is signed in and the page does not say
    /// that either, and somebody can have invited them.
    Shut {
        sign_in: bool,
    },
    NeedsAccount,
    /// GitHub only tells it to who can change the library.
    OnlyReads,
    Offline,
}

/// `reaches`: there is a session and it is enough for this.
fn look(library: &LibraryInfo, reaches: bool, offline: bool) -> Look {
    let Some(remote) = &library.remote else {
        return Look::Elsewhere;
    };
    if remote.host != "github.com" {
        Look::Elsewhere
    } else if !door(library).is_open() {
        Look::Shut {
            sign_in: !reaches && stops_sending(library) != Some(Remedy::SignIn),
        }
    } else if !reaches {
        Look::NeedsAccount
    } else if remote.role < Some(Role::Write) {
        Look::OnlyReads
    } else if offline {
        Look::Offline
    } else {
        Look::Yes
    }
}

#[component]
pub fn People(here: Here) -> impl IntoView {
    let state = Memo::new(move |_| {
        let account = app().account;
        let reaches = account.with(|a| a.as_ref().is_some_and(|a| a.reaches(SignInFor::Teams)));
        let offline = app().settings.with(|s| s.privacy.offline);
        here.get(|l| look(l, reaches, offline))
    });
    let again = RwSignal::new(0u32);
    let people = ask(move || {
        again.track();
        here.people.track();
        (state.get() == Look::Yes).then(|| ListPeople { library: here.id() })
    });
    let on_change = Callback::from(move |new: app_shared::People| people.set(Load::Ready(new)));
    // What is asked for once stays while it is asked again: the field to invite is not lost.
    let roles =
        Memo::new(move |_| people.with(|p| p.ready().is_some_and(|p| p.read_only_possible)));
    let manages = Memo::new(move |_| people.with(|p| p.ready().is_some_and(|p| p.can_manage)));
    let url = here.follow(|l| l.remote.as_ref().map(|r| r.url.clone()).unwrap_or_default());
    let place = move || url.get().trim_start_matches("https://").to_owned();
    let note = move |text: String| view! { <p class="row muted">{text}</p> }.into_any();
    let sign_in = move |why: &'static str| {
        view! {
            <div class="row">
                <span class="row-text">{t(why)}</span>
                <span class="row-end">
                    <Go to=Route::Account class="btn">
                        {t("errors.go_sign_in")}
                    </Go>
                </span>
            </div>
        }
        .into_any()
    };
    // The list is not everybody: that is said before the list. Of one that does not open, nobody knows.
    let everybody = here.follow(|l| words::whole_organization(l).filter(|_| door(l).is_open()));

    view! {
        <Group title=t("sharing.people_title")>
            {move || {
                everybody
                    .get()
                    .map(|name| {
                        view! {
                            <Row
                                icon=Icon::People
                                title=tf("sharing.sees_organization", &[("name", &name)])
                                text=t("sharing.organization_text")
                            />
                        }
                    })
            }}
            {move || match state.get() {
                Look::Elsewhere => {
                    let site = here.now(|l| l.remote.as_ref().map(|r| r.host.clone()).unwrap_or_default());
                    note(tf("sharing.people_elsewhere", &[("site", &site)]))
                }
                Look::Shut { sign_in: false } => ().into_any(),
                Look::OnlyReads => note(t("sharing.people_only_reads")),
                Look::Offline => {
                    view! {
                        <div class="row">
                            <span class="row-text">{t("sharing.people_offline")}</span>
                            <span class="row-end">
                                <GoOnline />
                            </span>
                        </div>
                    }
                        .into_any()
                }
                Look::Shut { sign_in: true } => sign_in("sharing.people_invited"),
                Look::NeedsAccount => sign_in("sharing.people_account"),
                Look::Yes => {
                    view! {
                        {move || match people.get() {
                            Load::Waiting => view! { <Skeleton rows=2 /> }.into_any(),
                            Load::Failed(error) => {
                                view! {
                                    <div class="row-below">
                                        <Problem error retry=move || again.update(|n| *n += 1) />
                                    </div>
                                }
                                    .into_any()
                            }
                            Load::Ready(all) => view! { <Everybody here all on_change /> }.into_any(),
                        }}
                        {move || {
                            manages
                                .get()
                                .then(|| {
                                    view! {
                                        <div class="row row-form">
                                            <Invite here roles on_change />
                                        </div>
                                    }
                                })
                        }}
                    }
                        .into_any()
                }
            }}
            <div class="row">
                <span class="row-text">
                    <span class="row-title">{t("sharing.address")}</span>
                    <span class="row-sub" translate="no">
                        {place}
                    </span>
                </span>
                <span class="row-end">
                    <IconButton
                        icon=Icon::External
                        label=t("sharing.address_open")
                        on_press=move || app().ask_to_open(url.get_untracked())
                    />
                    <IconButton
                        icon=Icon::Copy
                        label=t("sharing.address_copy")
                        on_press=move || {
                            app()
                                .run_then(
                                    CopyText { text: url.get_untracked() },
                                    |()| app().toasts.done(t("sharing.address_copied")),
                                )
                        }
                    />
                    // With that message nobody would get into one that does not open.
                    {move || {
                        (!matches!(state.get(), Look::Shut { .. }))
                            .then(|| {
                                view! {
                                    <Button on_press=move || copy_message(here)>
                                        {t("sharing.message_copy")}
                                    </Button>
                                }
                            })
                    }}
                </span>
            </div>
        </Group>
    }
}

/// Gives an order about people and shows them as they are afterwards.
fn order<O>(
    order: O,
    busy: RwSignal<bool>,
    failed: RwSignal<Option<ApiError>>,
    on_change: Callback<(app_shared::People,)>,
    done: impl FnOnce() + 'static,
) where
    O: Order<Answer = app_shared::People> + 'static,
{
    if busy.get_untracked() {
        return;
    }
    busy.set(true);
    failed.set(None);
    spawn_local(async move {
        let answer: ApiResult<app_shared::People> = call(order).await;
        let _ = busy.try_set(false);
        match answer {
            Ok(people) => {
                // The person may be in another place by now.
                let _ = on_change.try_run((people,));
                done();
            }
            Err(error) => {
                if failed.try_set(Some(error.clone())).is_some() {
                    app().toasts.error(&error);
                }
            }
        }
    });
}

#[component]
fn Everybody(
    here: Here,
    all: app_shared::People,
    on_change: Callback<(app_shared::People,)>,
) -> impl IntoView {
    let (can_manage, roles) = (all.can_manage, all.can_manage && all.read_only_possible);
    let whole = RwSignal::new(all.members.len() <= FIRST + 1);
    let hidden = all.members.len().saturating_sub(FIRST);
    let members = StoredValue::new(all.members);
    view! {
        {move || {
            let shown = if whole.get() { usize::MAX } else { FIRST };
            members
                .get_value()
                .into_iter()
                .take(shown)
                .map(|one| view! { <Person here one can_manage roles on_change /> })
                .collect_view()
        }}
        {move || {
            (!whole.get())
                .then(|| {
                    view! {
                        <div class="row">
                            <Button
                                tone=Tone::Quiet
                                class="row-more"
                                on_press=move || {
                                    whole.set(true);
                                    dom::go_on_at(".person", FIRST);
                                }
                            >
                                {tn("sharing.people_more", hidden as u32)}
                            </Button>
                        </div>
                    }
                })
        }}
        {all
            .invitations
            .into_iter()
            .map(|one| view! { <Waiting here one can_manage roles=all.read_only_possible on_change /> })
            .collect_view()}
    }
}

#[component]
fn Person(
    here: Here,
    one: Member,
    can_manage: bool,
    roles: bool,
    on_change: Callback<(app_shared::People,)>,
) -> impl IntoView {
    let busy = RwSignal::new(false);
    let failed = RwSignal::new(None::<ApiError>);
    let sure = RwSignal::new(false);
    Effect::new(move |_| {
        if failed.with(Option::is_some) {
            sure.set(false);
        }
    });
    let name = one.name.clone().unwrap_or_else(|| one.login.clone());
    let shown = if one.is_me {
        tf("sharing.people_you", &[("name", &name)])
    } else {
        name.clone()
    };
    // Nobody takes away from themselves, or from the owner, what keeps the library going.
    let changes = can_manage && !one.is_me && !one.is_owner;
    let (login, called) = (one.login.clone(), name.clone());
    let set = move |new: Role| {
        // Undoing happens when this row is no longer here, so nothing of the row is asked then.
        let (library, login, called) = (here.id(), login.clone(), called.clone());
        let give = move |role: Role| ChangeRole {
            library: library.clone(),
            login: login.clone(),
            role,
        };
        let before = one.role;
        order(give(new), busy, failed, on_change, move || {
            app().toasts.done_with(
                tf(
                    "sharing.role_changed",
                    &[("name", &called), ("role", &i18n::role(new))],
                ),
                t("common.undo"),
                move || {
                    app().run_then(give(before), move |people| {
                        let _ = on_change.try_run((people,));
                    })
                },
            );
        });
    };
    let (login, called) = (one.login.clone(), name.clone());
    let take_out = move || {
        let out = RemovePerson {
            library: here.id(),
            login: login.clone(),
        };
        let called = called.clone();
        order(out, busy, failed, on_change, move || {
            app()
                .toasts
                .done(tf("sharing.people_removed", &[("name", &called)]))
        });
    };
    let title = tf("sharing.people_remove_title", &[("name", &name)]);
    view! {
        <div class="row person">
            <Avatar name=name.clone() />
            <span class="row-text">
                <span class="row-title">{shown}</span>
                <span class="row-sub" translate="no">
                    {format!("@{}", one.login)}
                </span>
            </span>
            <span class="row-end">
                {if changes && roles {
                    view! {
                        <Select
                            label=tf("sharing.role_of", &[("name", &name)])
                            hide_label=true
                            value=Signal::stored(one.role)
                            options=role_options()
                            disabled=busy
                            on_change=set
                        />
                    }
                        .into_any()
                } else {
                    view! { <span class="muted">{i18n::role(one.role)}</span> }.into_any()
                }}
                {changes
                    .then(|| {
                        view! {
                            <IconButton
                                icon=Icon::Close
                                label=tf("sharing.people_remove", &[("name", &name)])
                                disabled=busy
                                on_press=move || sure.set(true)
                            />
                        }
                    })}
            </span>
            <Below here failed />
            <Show when=move || sure.get()>
                <Confirm
                    title=title.clone()
                    text=t("sharing.people_remove_text")
                    confirm=t("sharing.people_remove_do")
                    tone=Tone::Danger
                    busy
                    on_confirm=take_out.clone()
                    on_close=move || sure.set(false)
                />
            </Show>
        </div>
    }
}

/// Somebody who was invited and has not answered.
#[component]
fn Waiting(
    here: Here,
    one: Invitation,
    can_manage: bool,
    roles: bool,
    on_change: Callback<(app_shared::People,)>,
) -> impl IntoView {
    let busy = RwSignal::new(false);
    let failed = RwSignal::new(None::<ApiError>);
    let name = if one.login.is_empty() {
        t("sharing.people_unknown")
    } else {
        format!("@{}", one.login)
    };
    let sub = tf("sharing.waiting", &[("when", &i18n::ago(one.sent_at))]);
    let (login, role, id) = (one.login.clone(), one.role, one.id);
    let cancel = move || {
        let login = login.clone();
        let back = app_shared::Invite {
            library: here.id(),
            login: login.clone(),
            role: if roles { role } else { Role::Write },
        };
        let gone = CancelInvitation {
            library: here.id(),
            id,
        };
        order(gone, busy, failed, on_change, move || {
            let text = t("sharing.waiting_cancelled");
            if login.is_empty() {
                return app().toasts.done(text);
            }
            app()
                .toasts
                .done_with(text, t("sharing.waiting_again"), move || {
                    app().run_then(back.clone(), move |people| {
                        let _ = on_change.try_run((people,));
                    })
                });
        });
    };
    view! {
        <div class="row person waiting">
            <Avatar name=one.login.clone() />
            <span class="row-text">
                <span class="row-title" translate="no">
                    {name.clone()}
                </span>
                <span class="row-sub">{sub}</span>
            </span>
            <span class="row-end">
                <span class="muted">{i18n::role(one.role)}</span>
                {can_manage
                    .then(|| {
                        view! {
                            <Button busy tone=Tone::Quiet on_press=cancel>
                                {t("sharing.waiting_cancel")} <span class="only-read">{name}</span>
                            </Button>
                        }
                    })}
            </span>
            <Below here failed />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use app_shared::{ErrorCode, LibraryKind, RemoteInfo, SyncState};

    use super::*;

    #[test]
    fn people_are_only_asked_for_when_there_can_be_an_answer() {
        let library = |host: &str, role| LibraryInfo {
            id: "x".into(),
            name: "X".into(),
            description: String::new(),
            kind: LibraryKind::Shared,
            color: String::new(),
            items: 1,
            can_edit: true,
            remote: Some(RemoteInfo {
                url: format!("https://{host}/a/b"),
                host: host.into(),
                owner: "a".into(),
                repo: "b".into(),
                visibility: None,
                role,
                whole_organization: false,
            }),
            sync: SyncState::LocalOnly,
            trusted: false,
            unsent: 0,
            shut: false,
            apart: 0,
        };
        let ours = library("github.com", Some(Role::Write));
        assert_eq!(look(&ours, true, false), Look::Yes);
        assert_eq!(look(&ours, true, true), Look::Offline);
        assert_eq!(look(&ours, false, false), Look::NeedsAccount);
        let not_open = |error| LibraryInfo {
            shut: true,
            sync: SyncState::Failed { error },
            ..ours.clone()
        };
        let shut = not_open(ApiError::new(ErrorCode::NoAccess).field("shut"));
        for reaches in [true, false] {
            let sign_in = !reaches;
            assert_eq!(look(&shut, reaches, false), Look::Shut { sign_in });
        }
        let said = not_open(ErrorCode::NotSignedIn.into());
        assert_eq!(look(&said, false, false), Look::Shut { sign_in: false });
        for role in [None, Some(Role::Read)] {
            assert_eq!(
                look(&library("github.com", role), true, false),
                Look::OnlyReads
            );
        }
        assert_eq!(
            look(&library("gitlab.com", None), true, false),
            Look::Elsewhere
        );
    }
}
