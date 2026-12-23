use serde::{Deserialize, Serialize};
use serde_json::json;
use ureq::http::Method;

use crate::client::GitHub;
use crate::error::{ForgeError, Result, bad_answer};
use crate::names::{self, RepoName};
use crate::token::Purpose;

const MAX_DESCRIPTION: usize = 350;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    /// Also the repositories that only a company can see.
    Private,
    Public,
}

/// What somebody can do in a repository.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Read,
    Write,
    Admin,
}

impl Role {
    /// GitHub has more roles, also ones with a name chosen by each organization: each counts as the closest one below.
    pub(crate) fn from_word(word: &str) -> Option<Role> {
        match word {
            "admin" => Some(Role::Admin),
            "write" | "push" | "maintain" => Some(Role::Write),
            "read" | "pull" | "triage" | "moderate" => Some(Role::Read),
            _ => None,
        }
    }
}

/// `permissions` in the answers of GitHub.
#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct Permissions {
    admin: bool,
    maintain: bool,
    push: bool,
    triage: bool,
    pull: bool,
}

impl Permissions {
    pub(crate) fn role(&self) -> Option<Role> {
        if self.admin {
            Some(Role::Admin)
        } else if self.maintain || self.push {
            Some(Role::Write)
        } else if self.triage || self.pull {
            Some(Role::Read)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repository {
    /// The number that GitHub gives it. It stays when the repository changes its name, and nobody else has it: another
    /// repository with the same name has another number.
    pub id: Option<u64>,
    pub name: RepoName,
    /// Written by its owner.
    pub description: String,
    pub visibility: Visibility,
    /// It is private, but everybody in its company can see it, also who was not invited.
    pub internal: bool,
    pub default_branch: String,
    /// GitHub works it out once an hour, so a repository that was just made says 0.
    pub size_kb: u64,
    /// What this person can do in it. `None` without a session.
    pub role: Option<Role>,
    /// Nobody can change it any more.
    pub archived: bool,
    /// This person can propose a change. Its owner can turn proposals off, or leave them for who can write there.
    pub takes_proposals: bool,
    /// It belongs to an organization and not to a person: only then can somebody have just permission to read.
    pub of_organization: bool,
    /// The license that GitHub finds at its root: `MIT`…, `NOASSERTION` if it has one that GitHub does not know.
    pub license: Option<String>,
    /// It is a copy (fork) of another repository.
    pub is_copy: bool,
    /// The repository it was copied from, if this person can see it.
    pub copy_of: Option<RepoName>,
}

/// What GitHub sends about a repository. The rest of the answer (there is even a temporary key) is not read.
#[derive(Deserialize)]
pub(crate) struct RepoAnswer {
    id: Option<u64>,
    pub full_name: String,
    description: Option<String>,
    private: Option<bool>,
    visibility: Option<String>,
    default_branch: Option<String>,
    size: Option<u64>,
    permissions: Option<Permissions>,
    #[serde(default)]
    archived: bool,
    #[serde(default)]
    disabled: bool,
    #[serde(default)]
    fork: bool,
    has_pull_requests: Option<bool>,
    pull_request_creation_policy: Option<String>,
    owner: Option<OwnerAnswer>,
    license: Option<LicenseAnswer>,
    parent: Option<Box<ParentAnswer>>,
}

#[derive(Deserialize)]
struct OwnerAnswer {
    #[serde(rename = "type")]
    kind: Option<String>,
}

#[derive(Deserialize)]
struct LicenseAnswer {
    spdx_id: Option<String>,
}

#[derive(Deserialize)]
struct ParentAnswer {
    full_name: String,
}

impl RepoAnswer {
    pub(crate) fn name(&self) -> Result<RepoName> {
        self.full_name
            .parse()
            .map_err(|_| bad_answer("the name of the repository is not valid"))
    }

    /// Public only if everything says so: with any doubt, it is private.
    pub(crate) fn visibility(&self) -> Visibility {
        if self.private == Some(false) && self.visibility.as_deref().is_none_or(|v| v == "public") {
            Visibility::Public
        } else {
            Visibility::Private
        }
    }

    fn read(self) -> Result<Repository> {
        let default_branch = self
            .default_branch
            .clone()
            .filter(|b| names::is_branch(b))
            .ok_or_else(|| bad_answer("the main branch is not valid"))?;
        let role = self.permissions.as_ref().and_then(Permissions::role);
        let only_who_writes =
            self.pull_request_creation_policy.as_deref() == Some("collaborators_only");
        Ok(Repository {
            id: self.id,
            name: self.name()?,
            visibility: self.visibility(),
            internal: self.visibility.as_deref() == Some("internal"),
            takes_proposals: self.has_pull_requests != Some(false)
                && (!only_who_writes || role >= Some(Role::Write)),
            default_branch,
            size_kb: self.size.unwrap_or(0),
            role,
            archived: self.archived || self.disabled,
            of_organization: self
                .owner
                .is_some_and(|o| o.kind.as_deref() == Some("Organization")),
            license: self
                .license
                .and_then(|l| l.spdx_id)
                .filter(|l| !l.is_empty()),
            is_copy: self.fork,
            copy_of: if self.fork {
                self.parent.and_then(|p| p.full_name.parse().ok())
            } else {
                None
            },
            description: self.description.unwrap_or_default(),
        })
    }
}

/// A repository to create. It has no visibility by default: the person always says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewRepository {
    pub name: String,
    pub description: String,
    pub visibility: Visibility,
    /// `None`: the account of the person.
    pub organization: Option<String>,
}

pub(crate) fn repo_path(repo: &RepoName) -> String {
    format!(
        "/repos/{}/{}",
        names::encode(repo.owner()),
        names::encode(repo.name())
    )
}

/// The description of a library as GitHub takes it.
fn as_description(text: &str) -> String {
    let line: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MAX_DESCRIPTION)
        .collect();
    line.trim().to_owned()
}

impl GitHub {
    /// What a repository is like, and what this person can do in it. Without a session, only the public ones are found.
    pub fn repository(&self, repo: &RepoName) -> Result<Repository> {
        self.get::<RepoAnswer>(&repo_path(repo))?.read()
    }

    /// Creates an empty repository. If GitHub makes it with another visibility than the one that was asked for, this is
    /// an error, so that nothing is ever sent there.
    pub fn create_repository(&self, new: &NewRepository) -> Result<Repository> {
        self.need(
            if new.visibility == Visibility::Private || new.organization.is_some() {
                Purpose::Teams
            } else {
                Purpose::Community
            },
        )?;
        if !names::is_repository(&new.name) {
            return Err(ForgeError::Invalid("repository"));
        }
        let path = match &new.organization {
            None => "/user/repos".to_owned(),
            Some(org) if names::is_login(org) => format!("/orgs/{}/repos", names::encode(org)),
            Some(_) => return Err(ForgeError::Invalid("organization")),
        };
        let body = json!({
            "name": new.name,
            "description": as_description(&new.description),
            "private": new.visibility == Visibility::Private,
            "auto_init": false,
        });
        let answer = self.change(Method::POST, &path, Some(&body), |a| {
            (a.status == 422 && a.says("already exists")).then_some(ForgeError::AlreadyExists)
        })?;
        let created = answer.json::<RepoAnswer>()?.read()?;
        if created.visibility != new.visibility {
            return Err(bad_answer("it was created with another visibility"));
        }
        Ok(created)
    }

    /// Changes the description that GitHub shows, if it is still the one that the library had. `false`: somebody wrote
    /// another one there, and it stays.
    pub fn change_description(&self, repo: &RepoName, before: &str, now: &str) -> Result<bool> {
        let there = self.repository(repo)?;
        if there.description.trim() != as_description(before) {
            return Ok(false);
        }
        self.need(if there.visibility == Visibility::Private {
            Purpose::Teams
        } else {
            Purpose::Community
        })?;
        if there.role != Some(Role::Admin) || there.archived {
            return Err(ForgeError::NoAccess);
        }
        let body = json!({ "description": as_description(now) });
        self.change(Method::PATCH, &repo_path(repo), Some(&body), |_| None)?;
        Ok(true)
    }
}
