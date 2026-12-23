use serde::Deserialize;
use serde_json::json;
use ureq::http::Method;

use crate::client::GitHub;
use crate::error::{ForgeError, Result, bad_answer};
use crate::http::MAX_JSON;
use crate::names::{self, RepoName};
use crate::repositories::{Permissions, Role, Visibility, repo_path};
use crate::time::unix_seconds;
use crate::token::Purpose;

const MAX_PEOPLE: usize = 500;
const MAX_INVITATIONS: usize = 300;

/// Somebody with access to a repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub login: String,
    pub name: Option<String>,
    pub role: Role,
    /// The repository is in the account of this person.
    pub is_owner: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct People {
    pub members: Vec<Person>,
    /// There are more people than the program reads.
    pub more: bool,
}

/// An invitation that was sent and has no answer yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invitation {
    pub id: u64,
    pub login: String,
    pub role: Role,
    /// Unix seconds.
    pub sent_at: i64,
    pub expired: bool,
}

/// An invitation for this person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvitationForMe {
    pub id: u64,
    pub from: String,
    pub repo: RepoName,
    /// Written by the owner of the repository.
    pub description: String,
    pub visibility: Visibility,
    pub role: Role,
    pub sent_at: i64,
    pub expired: bool,
}

/// What happened when somebody was added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Added {
    /// They have to accept first.
    Invited(Invitation),
    /// They had access already, or belong to the organization: the role is in force.
    Member,
}

#[derive(Deserialize)]
struct UserAnswer {
    login: String,
}

#[derive(Deserialize)]
struct PersonAnswer {
    login: String,
    name: Option<String>,
    permissions: Option<Permissions>,
    role_name: Option<String>,
}

#[derive(Deserialize)]
struct InvitationAnswer {
    id: u64,
    invitee: Option<UserAnswer>,
    inviter: Option<UserAnswer>,
    #[serde(default)]
    permissions: String,
    created_at: String,
    #[serde(default)]
    expired: bool,
    repository: Option<InvitedRepo>,
}

#[derive(Deserialize)]
struct InvitedRepo {
    full_name: String,
    description: Option<String>,
    private: Option<bool>,
}

impl InvitationAnswer {
    fn role(&self) -> Role {
        // A role with a name chosen by the organization: at least they can read.
        Role::from_word(&self.permissions).unwrap_or(Role::Read)
    }

    fn sent(self) -> Result<Invitation> {
        let role = self.role();
        Ok(Invitation {
            id: self.id,
            login: self
                .invitee
                .map(|u| u.login)
                .filter(|l| names::is_login(l))
                .unwrap_or_default(),
            role,
            sent_at: unix_seconds(&self.created_at)
                .ok_or_else(|| bad_answer("the date is not valid"))?,
            expired: self.expired,
        })
    }
}

/// How GitHub calls each role when it is given.
const fn word(role: Role) -> &'static str {
    match role {
        Role::Read => "pull",
        Role::Write => "push",
        Role::Admin => "admin",
    }
}

fn person_path(repo: &RepoName, login: &str) -> Result<String> {
    if !names::is_login(login) {
        return Err(ForgeError::Invalid("login"));
    }
    Ok(format!(
        "{}/collaborators/{}",
        repo_path(repo),
        names::encode(login)
    ))
}

impl GitHub {
    /// The people with access, the owner first. Only who can write in it may ask.
    pub fn people(&self, repo: &RepoName) -> Result<People> {
        self.need(Purpose::Teams)?;
        let list = self.list::<PersonAnswer>(
            &format!("{}/collaborators?per_page=100", repo_path(repo)),
            MAX_PEOPLE,
            MAX_JSON,
        )?;
        let mut members: Vec<Person> = list
            .items
            .into_iter()
            .filter(|p| names::is_login(&p.login))
            .map(|p| Person {
                // The two can differ (a team can give more than the person has): the highest is what they can really do.
                role: p
                    .permissions
                    .and_then(|p| p.role())
                    .max(p.role_name.as_deref().and_then(Role::from_word))
                    .unwrap_or(Role::Read),
                is_owner: p.login.eq_ignore_ascii_case(repo.owner()),
                login: p.login,
                name: p.name.filter(|n| !n.is_empty()),
            })
            .collect();
        members.sort_by_key(|p| {
            (
                !p.is_owner,
                std::cmp::Reverse(p.role),
                p.login.to_ascii_lowercase(),
            )
        });
        Ok(People {
            members,
            more: list.more,
        })
    }

    /// Invites somebody. GitHub writes to them.
    pub fn add_person(&self, repo: &RepoName, login: &str, role: Role) -> Result<Added> {
        let path = person_path(repo, login)?;
        let body = self.role_body(repo, role)?;
        let answer = self.change(Method::PUT, &path, Some(&body), |_| None)?;
        if answer.status == 201 {
            Ok(Added::Invited(answer.json::<InvitationAnswer>()?.sent()?))
        } else {
            Ok(Added::Member)
        }
    }

    /// Changes what somebody who already has access can do. It never invites anybody.
    pub fn change_role(&self, repo: &RepoName, login: &str, role: Role) -> Result<()> {
        let path = person_path(repo, login)?;
        let body = self.role_body(repo, role)?;
        let member = self.ask(Method::GET, &path, None, MAX_JSON)?;
        if !member.is_good() {
            return Err(self.refusal(&Method::GET, &member));
        }
        self.change(Method::PUT, &path, Some(&body), |_| None)
            .map(|_| ())
    }

    /// Takes away the access of somebody. What they already have in their computer stays there.
    pub fn remove_person(&self, repo: &RepoName, login: &str) -> Result<()> {
        self.need(Purpose::Teams)?;
        self.change(Method::DELETE, &person_path(repo, login)?, None, |_| None)
            .map(|_| ())
    }

    /// The invitations of a repository that nobody has answered yet.
    pub fn invitations(&self, repo: &RepoName) -> Result<Vec<Invitation>> {
        self.need(Purpose::Teams)?;
        let list = self.list::<InvitationAnswer>(
            &format!("{}/invitations?per_page=100", repo_path(repo)),
            MAX_INVITATIONS,
            MAX_JSON,
        )?;
        // One with strange values does not hide the others.
        Ok(list
            .items
            .into_iter()
            .filter_map(|i| i.sent().ok())
            .collect())
    }

    pub fn cancel_invitation(&self, repo: &RepoName, id: u64) -> Result<()> {
        self.need(Purpose::Teams)?;
        self.change(
            Method::DELETE,
            &format!("{}/invitations/{id}", repo_path(repo)),
            None,
            |_| None,
        )
        .map(|_| ())
    }

    /// The invitations that this person has not answered yet.
    pub fn my_invitations(&self) -> Result<Vec<InvitationForMe>> {
        self.need(Purpose::Teams)?;
        let list = self.list::<InvitationAnswer>(
            "/user/repository_invitations?per_page=100",
            MAX_INVITATIONS,
            MAX_JSON,
        )?;
        let mut found = Vec::new();
        for invitation in list.items {
            let role = invitation.role();
            // Without a repository or the name of who invites there is nothing to decide about. One that cannot be read
            // does not hide the others.
            let (Some(repo), Some(from), Some(sent_at)) = (
                invitation.repository,
                invitation.inviter,
                unix_seconds(&invitation.created_at),
            ) else {
                continue;
            };
            let (Ok(name), true) = (repo.full_name.parse(), names::is_login(&from.login)) else {
                continue;
            };
            found.push(InvitationForMe {
                id: invitation.id,
                from: from.login,
                repo: name,
                description: repo.description.unwrap_or_default(),
                visibility: if repo.private == Some(false) {
                    Visibility::Public
                } else {
                    Visibility::Private
                },
                role,
                sent_at,
                expired: invitation.expired,
            });
        }
        Ok(found)
    }

    pub fn accept_invitation(&self, id: u64) -> Result<()> {
        self.need(Purpose::Teams)?;
        self.change(
            Method::PATCH,
            &format!("/user/repository_invitations/{id}"),
            Some(&json!({})),
            |_| None,
        )
        .map(|_| ())
    }

    pub fn decline_invitation(&self, id: u64) -> Result<()> {
        self.need(Purpose::Teams)?;
        self.change(
            Method::DELETE,
            &format!("/user/repository_invitations/{id}"),
            None,
            |_| None,
        )
        .map(|_| ())
    }

    /// What is sent to give a role. In a personal account GitHub ignores the role and lets everybody write, so any other
    /// is refused here instead of making the person believe that it was given.
    fn role_body(&self, repo: &RepoName, role: Role) -> Result<serde_json::Value> {
        self.need(Purpose::Teams)?;
        if self.repository(repo)?.of_organization {
            Ok(json!({ "permission": word(role) }))
        } else if role == Role::Write {
            Ok(json!({}))
        } else {
            Err(ForgeError::RoleNeedsOrganization)
        }
    }
}
