//! The door of a shared library that is here: what is said when it does not open, and what stays written about it. Every
//! order that asks GitHub for that library passes through here, so that a page does not give two explanations.

use app_shared::*;
use library_forge::{ForgeError, GitHub, RepoName, Repository};

use crate::error::forge as failed;
use crate::state::Remote;
use crate::{Service, lock};

/// GitHub says «not found» of what was deleted and of what this person may not see, and never which of the two. What the
/// program knows of the library and of the session tells how much of it can be said:
///
/// | who asks | the library | what is said |
/// | --- | --- | --- |
/// | anybody | at another site, where nobody enters | it was deleted, or this person is not in it: `shut` |
/// | nobody | it was not public, or this person changed it with their account | sign in |
/// | nobody | it was public, to read it | `shut` |
/// | a session that ended | | sign in again |
/// | a session that is only for proposing | it was not public | it lacks a permission: `permission` |
/// | its owner | | it was deleted: `library` |
/// | any other person, also who manages it for an organization | | `shut` |
pub(crate) fn not_there(known: &Remote, who: Option<&Account>) -> ApiError {
    let shut = || ApiError::new(ErrorCode::NoAccess).field("shut");
    let public = known.visibility == Some(Visibility::Public);
    match who {
        _ if known.repo().is_none() => shut(),
        None if public && known.role <= Some(Role::Read) => shut(),
        None => ErrorCode::NotSignedIn.into(),
        Some(me) if me.expired => ErrorCode::SignInAgain.into(),
        Some(me) if me.can == SignInFor::Community && !public => {
            ApiError::new(ErrorCode::NoAccess).field("permission")
        }
        Some(me) if me.login.eq_ignore_ascii_case(&known.owner) => {
            ApiError::new(ErrorCode::NotFound).field("library")
        }
        Some(_) => shut(),
    }
}

/// It was deleted or this person is not in it any more, and trying again later does not change it.
fn is_shut(e: &ApiError) -> bool {
    matches!(
        (e.code, e.field.as_deref()),
        (ErrorCode::NoAccess, Some("shut")) | (ErrorCode::NotFound, Some("library"))
    )
}

impl Service {
    /// What GitHub refused about a library that is here, when what was asked for is the library itself.
    pub(crate) fn at_the_door(&self, known: &Remote, e: ForgeError) -> ApiError {
        match e {
            ForgeError::NotFound | ForgeError::NoAccess => {
                not_there(known, self.account().as_ref())
            }
            // It was asked as a visitor because the session does not work.
            ForgeError::NotSignedIn if self.account().is_some() => ErrorCode::SignInAgain.into(),
            e => failed(e),
        }
    }

    /// The repository of a library that is here, as GitHub has it now.
    pub(crate) fn at_github(
        &self,
        github: &GitHub,
        id: &str,
        repo: &RepoName,
    ) -> ApiResult<Repository> {
        let known = self.record(id)?.remote.ok_or(ErrorCode::BadRequest)?;
        github
            .repository(repo)
            .map_err(|e| self.at_the_door(&known, e))
    }

    /// Asks GitHub for something that can be public. If the session has just ended, it asks again without it.
    pub(crate) fn look<T>(
        &self,
        ask: impl Fn(&GitHub) -> Result<T, ForgeError>,
    ) -> ApiResult<(GitHub, Result<T, ForgeError>)> {
        let turn = self.turn();
        let (github, without) = self.github_to_look()?;
        let answer = ask(&github);
        if github.token().is_some() && matches!(answer, Err(ForgeError::SignInAgain)) {
            self.session_ended(turn);
            let (github, _) = self.github_to_look()?;
            let answer = ask(&github);
            return Ok((github, answer));
        }
        let is_not_shown = matches!(
            answer,
            Err(ForgeError::NotFound | ForgeError::NoAccess | ForgeError::NotSignedIn)
        );
        match without {
            // The session is good and could not be renewed now: what a visitor is not shown can be there all the same.
            Some(why) if why.code != ErrorCode::SignInAgain && is_not_shown => Err(why),
            _ => Ok((github, answer)),
        }
    }

    /// Does something with GitHub, and writes down what its failure says of the session and of the door of a library.
    pub(crate) fn noticing<T>(
        &self,
        library: Option<&str>,
        order: impl FnOnce() -> ApiResult<T>,
    ) -> ApiResult<T> {
        let turn = self.turn();
        let could_share = self.account().is_some_and(|a| a.can == SignInFor::Teams);
        let answer = order().map_err(|e| match (e.code, e.field.as_deref()) {
            // Somebody took the permission away in the page of GitHub: entering again gives it back.
            (ErrorCode::NoAccess, Some("permission")) if could_share => {
                ErrorCode::SignInAgain.into()
            }
            _ => e,
        });
        answer.inspect_err(|e| {
            if e.code == ErrorCode::SignInAgain {
                self.session_ended(turn);
            }
            if let Some(id) = library.filter(|_| is_shut(e)) {
                self.door_is_shut(id);
            }
        })
    }

    /// It is written because the program can be closed before the next try, and until then what is here may be the only
    /// copy. Opening it again takes this away: see [`Service::look_at`].
    fn door_is_shut(&self, id: &str) {
        let who = self.account().map(|me| me.login);
        let known = |r: &Remote| r.shut && r.shut_to == who;
        let was = self
            .record(id)
            .is_ok_and(|r| r.remote.as_ref().is_some_and(known));
        if was {
            return;
        }
        let shut = |r: &mut crate::state::Record| {
            if let Some(remote) = &mut r.remote {
                remote.shut = true;
                remote.shut_to.clone_from(&who);
            }
        };
        // If it cannot be written, it is known until the program closes.
        if self.update_record(id, shut).is_err()
            && let Some(r) = lock(&self.records).iter_mut().find(|r| r.id == id)
        {
            shut(r);
        }
        self.system.changed(Changed::Libraries);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_person_reads_what_can_be_known() {
        use SignInFor::{Community, Teams};
        use Visibility::{Private, Public};
        let library = |host: &str, visibility| Remote {
            url: format!("https://{host}/Ana/team"),
            host: host.into(),
            owner: "Ana".into(),
            repo: "team".into(),
            visibility,
            role: Some(Role::Admin),
            id: Some(1),
            whole_organization: false,
            shut: false,
            shut_to: None,
        };
        let person = |login: &str, can, expired| Account {
            login: login.into(),
            name: None,
            can,
            remembered: true,
            expired,
        };
        let hub = |visibility| library("github.com", visibility);
        let (private, public) = (hub(Some(Private)), hub(Some(Public)));
        let read = Remote {
            role: None,
            ..public.clone()
        };
        let cases = [
            (&library("git.example", None), None, "no_access.shut"),
            (
                &library("git.example", None),
                Some(person("ana", Teams, true)),
                "no_access.shut",
            ),
            (&private, None, "not_signed_in"),
            (&hub(None), None, "not_signed_in"),
            (&read, None, "no_access.shut"),
            // Its owner signed out: asking somebody else for it makes no sense.
            (&public, None, "not_signed_in"),
            (&private, Some(person("ana", Teams, true)), "sign_in_again"),
            (&public, Some(person("ben", Teams, true)), "sign_in_again"),
            (
                &private,
                Some(person("ana", Community, false)),
                "no_access.permission",
            ),
            (
                &public,
                Some(person("ana", Community, false)),
                "not_found.library",
            ),
            (
                &private,
                Some(person("ana", Teams, false)),
                "not_found.library",
            ),
            // The role was to manage it, and that can be taken away: only the owner is always in it.
            (
                &private,
                Some(person("ben", Teams, false)),
                "no_access.shut",
            ),
            (
                &public,
                Some(person("ben", Community, false)),
                "no_access.shut",
            ),
        ];
        for (n, (known, who, said)) in cases.into_iter().enumerate() {
            let e = not_there(known, who.as_ref());
            let code = serde_json::to_value(e.code).unwrap();
            let mut told = code.as_str().unwrap().to_owned();
            if let Some(field) = &e.field {
                told = format!("{told}.{field}");
            }
            assert_eq!(told, said, "{n}");
        }
    }
}
