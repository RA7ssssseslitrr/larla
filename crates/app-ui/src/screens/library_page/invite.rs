//! Inviting somebody by the name of their account, and the message that explains to them how to begin.

use app_shared::*;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::super::libraries::words::{role_help, why};
use super::Here;
use super::not_done::NotDone;
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::parts::Fold;
use crate::state::app;
use crate::transport::call;
use crate::ui::*;

/// Where an organization is made: it is free.
const NEW_ORGANIZATION: &str = "https://github.com/account/organizations/new";
/// The longest name that GitHub gives to an account.
const LONGEST: usize = 39;

/// Why what was written is not the name of an account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotAName {
    Empty,
    /// It is a mail: the program cannot know of whom.
    Mail,
    Wrong,
}

/// The name of an account from what somebody writes: `ana`, `@ana` or the address of her page.
pub fn read_login(text: &str) -> Result<String, NotAName> {
    let text = text.trim();
    let name = text
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_start_matches("github.com/")
        .trim_start_matches('@')
        .trim_end_matches('/');
    if name.is_empty() {
        return Err(NotAName::Empty);
    }
    if name.contains('@') {
        return Err(NotAName::Mail);
    }
    let good = name.len() <= LONGEST
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if good {
        Ok(name.to_owned())
    } else {
        Err(NotAName::Wrong)
    }
}

/// What to send to somebody so that they open the library.
pub fn message(name: &str, url: &str, invited: bool) -> String {
    tf(
        if invited {
            "sharing.message_invited"
        } else {
            "sharing.message_public"
        },
        &[
            ("name", &name),
            ("url", &url),
            ("app", &APP_NAME),
            ("program", &PROJECT_URL),
            ("choose", &t("sharing.add_link")),
        ],
    )
}

pub fn copy_message(here: Here) {
    let text = here.now(|l| {
        let url = l.remote.as_ref().map(|r| r.url.clone()).unwrap_or_default();
        let public = l
            .remote
            .as_ref()
            .is_some_and(|r| r.visibility == Some(Visibility::Public));
        message(&i18n::library_name(l), &url, !public)
    });
    app().run_then(CopyText { text }, |()| {
        app().toasts.done(t("sharing.message_copied"))
    });
}

/// The field to invite. `on_change` gets the people as they are after it.
#[component]
pub fn Invite(
    here: Here,
    /// The library can have people who only read.
    #[prop(into)]
    roles: Signal<bool>,
    #[prop(into)] on_change: Callback<(People,)>,
    /// Closes what this is in, when the page is where to go on.
    #[prop(optional, into)]
    on_update: Option<Callback<()>>,
) -> impl IntoView {
    let login = RwSignal::new(String::new());
    let role = RwSignal::new(Role::Write);
    let busy = RwSignal::new(false);
    let wrong = RwSignal::new(None::<String>);
    let error = RwSignal::new(None::<ApiError>);
    // Who was invited the last time, and whether they had to be: somebody of the organization is already in.
    let done = RwSignal::new(None::<(String, bool)>);
    let node = NodeRef::<html::Input>::new();
    Effect::new(move |_| {
        login.track();
        wrong.set(None);
    });
    let invite = move || {
        if busy.get_untracked() {
            return;
        }
        error.set(None);
        let name = match login.with_untracked(|l| read_login(l)) {
            Ok(name) => name,
            Err(why) => {
                return wrong.set(Some(t(match why {
                    NotAName::Empty => "errors.field.login",
                    NotAName::Mail => "sharing.invite_mail",
                    NotAName::Wrong => "sharing.invite_wrong",
                })));
            }
        };
        busy.set(true);
        let order = app_shared::Invite {
            library: here.id(),
            login: name.clone(),
            role: if roles.get_untracked() {
                role.get_untracked()
            } else {
                Role::Write
            },
        };
        spawn_local(async move {
            let answer = call(order).await;
            if busy.try_set(false).is_some() {
                return app().toasts.if_failed(&answer);
            }
            match answer {
                Ok(people) => {
                    let inside = people
                        .members
                        .iter()
                        .any(|m| m.login.eq_ignore_ascii_case(&name));
                    login.set(String::new());
                    done.set(Some((name, !inside)));
                    on_change.run((people,));
                    if let Some(node) = node.get_untracked() {
                        let _ = node.focus();
                    }
                }
                Err(e) if matches!(e.field.as_deref(), Some("login")) => wrong.set(Some(why(&e))),
                Err(e) => error.set(Some(e)),
            }
        });
    };
    view! {
        <div class="invite">
            <div class="invite-line">
                <TextField
                    label=t("sharing.invite_label")
                    value=login
                    hint=t("sharing.invite_hint")
                    error=wrong
                    icon=Icon::Person
                    literal=true
                    max=120
                    on_enter=invite
                    node
                />
                {move || {
                    roles
                        .get()
                        .then(|| {
                            view! {
                                <Select
                                    label=t("sharing.invite_role")
                                    value=role
                                    options=role_options()
                                    on_change=move |r: Role| role.set(r)
                                />
                            }
                        })
                }}
                <Button busy icon=Icon::Send class="invite-send" on_press=invite>
                    {t("sharing.invite")}
                </Button>
            </div>
            <p class="field-help">{move || role_help(if roles.get() { role.get() } else { Role::Write })}</p>
            {move || {
                (!roles.get())
                    .then(|| {
                        view! {
                            <Fold title=t("sharing.only_read_title")>
                                <p>{t("sharing.only_read_text")}</p>
                                <Button
                                    icon=Icon::External
                                    on_press=|| app().ask_to_open(NEW_ORGANIZATION.to_owned())
                                >
                                    {t("sharing.only_read_make")}
                                </Button>
                            </Fold>
                        }
                    })
            }}
            <NotDone here error on_update />
            <div role="status">
                {move || {
                    done.get()
                        .map(|(name, invited)| {
                            let title = tf(
                                if invited { "sharing.invite_sent" } else { "sharing.invite_inside" },
                                &[("name", &name)],
                            );
                            view! {
                                <Notice mood=Mood::Good title>
                                    <p>{t("sharing.invite_tell")}</p>
                                    <Button icon=Icon::Copy on_press=move || copy_message(here)>
                                        {t("sharing.message_copy")}
                                    </Button>
                                </Notice>
                            }
                        })
                }}
            </div>
        </div>
    }
}

pub fn role_options() -> Vec<(Role, String)> {
    [Role::Read, Role::Write, Role::Admin]
        .map(|r| (r, i18n::role(r)))
        .to_vec()
}

#[cfg(test)]
mod tests {
    use library_core::Lang;

    use super::super::super::libraries::link::{Link, read};
    use super::*;

    #[test]
    fn an_account_is_understood_however_it_is_written() {
        for text in [
            "ana-ruiz",
            " @ana-ruiz ",
            "https://github.com/ana-ruiz",
            "github.com/ana-ruiz/",
        ] {
            assert_eq!(read_login(text).as_deref(), Ok("ana-ruiz"), "{text}");
        }
        assert_eq!(read_login("  "), Err(NotAName::Empty));
        assert_eq!(read_login("@"), Err(NotAName::Empty));
        assert_eq!(read_login("ana@example.com"), Err(NotAName::Mail));
        for text in ["Ana Ruiz", "-ana", "aña", "ana/recetas", &"a".repeat(40)] {
            assert_eq!(read_login(text), Err(NotAName::Wrong), "{text}");
        }
    }

    /// Whoever receives it can paste it whole in the program.
    #[test]
    fn the_message_opens_the_library_in_every_language() {
        let url = "https://github.com/ana-ruiz/ventas";
        for lang in Lang::ALL {
            i18n::use_lang(*lang);
            for invited in [true, false] {
                let text = message("Ventas", url, invited);
                assert!(!text.contains('{'), "{lang}: {text}");
                assert!(text.contains(PROJECT_URL), "{lang}: {text}");
                match read(&text) {
                    Link::Library(place) => assert_eq!(place.url, url, "{lang}: {text}"),
                    other => panic!("{lang}: {other:?}"),
                }
            }
        }
    }
}
