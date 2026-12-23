//! Who is in a shared library, and the invitations.

use app_shared::*;
use library_forge as forge;

use crate::Service;
use crate::error::{forge as failed, invalid};
use crate::sharing::role;

fn their_role(r: Role) -> forge::Role {
    match r {
        Role::Read => forge::Role::Read,
        Role::Write => forge::Role::Write,
        Role::Admin => forge::Role::Admin,
    }
}

impl Service {
    /// The library on GitHub, to change who is in it, if it is still the same one.
    fn managed(&self, id: &str) -> ApiResult<(forge::GitHub, forge::RepoName)> {
        let (_, repo) = self.shared(id)?;
        let github = self.github()?;
        let there = self.at_github(&github, id, &repo)?;
        self.same_library(id, &there)?;
        // Another person who manages it can have changed it a moment ago. They are still in it.
        if there.role.is_some_and(|r| r < forge::Role::Admin) {
            return Err(ErrorCode::NotAllowed.into());
        }
        Ok((github, repo))
    }

    pub(crate) fn people(&self, id: &str) -> ApiResult<People> {
        let (_, repo) = self.shared(id)?;
        let github = self.github()?;
        let there = self.at_github(&github, id, &repo)?;
        if there.role == Some(forge::Role::Read) {
            // GitHub does not say it to who only reads. Until a moment ago this person could change it.
            self.update_record(id, |r| {
                if let Some(remote) = &mut r.remote {
                    remote.role = Some(Role::Read);
                }
            })?;
            self.system.changed(Changed::Libraries);
            return Err(ErrorCode::ReadOnlyLibrary.into());
        }
        let can_manage = there.role == Some(forge::Role::Admin);
        let me = self.account().map(|a| a.login).unwrap_or_default();
        let members = github.people(&repo).map_err(failed)?.members;
        // Only who manages the library may see who was invited.
        let invitations = if can_manage {
            github.invitations(&repo).map_err(failed)?
        } else {
            Vec::new()
        };
        Ok(People {
            members: members
                .into_iter()
                .map(|p| Member {
                    is_me: p.login.eq_ignore_ascii_case(&me),
                    login: p.login,
                    name: p.name,
                    role: role(p.role),
                    is_owner: p.is_owner,
                })
                .collect(),
            invitations: invitations
                .into_iter()
                .filter(|i| !i.expired)
                .map(|i| Invitation {
                    id: i.id,
                    login: i.login,
                    role: role(i.role),
                    sent_at: i.sent_at,
                })
                .collect(),
            can_manage,
            read_only_possible: there.of_organization,
        })
    }

    pub(crate) fn add_person(&self, id: &str, login: &str, r: Role) -> ApiResult<People> {
        let login = login.trim().trim_start_matches('@');
        if !forge::names::is_login(login) {
            return Err(invalid("login"));
        }
        let (github, repo) = self.managed(id)?;
        github
            .add_person(&repo, login, their_role(r))
            .map_err(|e| match e {
                // The library is there: who does not exist is the person.
                forge::ForgeError::NotFound => ApiError::new(ErrorCode::NotFound).field("login"),
                e => failed(e),
            })?;
        self.people(id)
    }

    pub(crate) fn set_role(&self, id: &str, login: &str, r: Role) -> ApiResult<People> {
        let (github, repo) = self.managed(id)?;
        github
            .change_role(&repo, login, their_role(r))
            .map_err(failed)?;
        self.people(id)
    }

    pub(crate) fn take_out(&self, id: &str, login: &str) -> ApiResult<People> {
        let (github, repo) = self.managed(id)?;
        github.remove_person(&repo, login).map_err(failed)?;
        self.people(id)
    }

    pub(crate) fn withdraw(&self, id: &str, invitation: u64) -> ApiResult<People> {
        let (github, repo) = self.managed(id)?;
        github
            .cancel_invitation(&repo, invitation)
            .map_err(failed)?;
        self.people(id)
    }

    pub(crate) fn invitations(&self) -> ApiResult<Vec<InvitationForMe>> {
        let list = self.github()?.my_invitations().map_err(failed)?;
        Ok(list
            .into_iter()
            .filter(|i| !i.expired)
            .map(|i| InvitationForMe {
                id: i.id,
                from: i.from,
                url: i.repo.web_url(),
                library_name: i.repo.name().to_owned(),
                role: role(i.role),
                private: i.visibility == forge::Visibility::Private,
            })
            .collect())
    }

    pub(crate) fn answer(&self, invitation: u64, accept: bool) -> ApiResult<Option<LibraryInfo>> {
        let github = self.github()?;
        // It was taken back, or answered in the browser.
        let gone = || ApiError::new(ErrorCode::NotFound).field("invitation");
        let failed = |e: forge::ForgeError| match e {
            forge::ForgeError::NotFound => gone(),
            e => failed(e),
        };
        if !accept {
            github.decline_invitation(invitation).map_err(failed)?;
            return Ok(None);
        }
        let list = github.my_invitations().map_err(failed)?;
        let found = list.into_iter().find(|i| i.id == invitation);
        let found = found.ok_or_else(gone)?;
        github.accept_invitation(invitation).map_err(failed)?;
        let url = found.repo.web_url();
        // Its name can have changed since it came here. If GitHub does not say it now, the address is enough.
        let number = github.repository(&found.repo).ok().and_then(|r| r.id);
        let Some(id) = self.already_here(&url, number) else {
            return self.join(&url, true).map(Some);
        };
        // They were taken out and are invited again, or they could only read it. If this fails, they are in all the
        // same, and the library says what happened.
        let _ = self.sync(&id, &[], Vec::new(), None);
        Ok(Some(self.info(&self.record(&id)?)))
    }
}
