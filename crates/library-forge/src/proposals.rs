//! Proposing changes to a library of somebody else, and deciding on the ones that arrive. At GitHub: a copy (fork), a
//! branch and a pull request.

use std::time::Duration;

use serde::Deserialize;
use serde_json::json;
use ureq::http::Method;

use crate::client::GitHub;
use crate::error::{ForgeError, Result, bad_answer};
use crate::http::{Answer, MAX_JSON};
use crate::names::{self, RepoName};
use crate::repositories::{RepoAnswer, repo_path};
use crate::time::unix_seconds;
use crate::token::Purpose;

const MAX_OPEN: usize = 300;
const RECENTLY_CLOSED: usize = 30;
/// Each proposal in a list brings its whole message, which anybody can make very long.
const MAX_PAGE: u64 = 24 * 1024 * 1024;
const MAX_TITLE: usize = 250;
const MAX_MESSAGE: usize = 60_000;
/// How long the program waits for a copy, in seconds between questions: a library of texts takes a few.
const WAITS: &[u64] = &[1, 1, 2, 2, 3, 3, 5, 5, 8, 10, 10, 10];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProposalState {
    InReview,
    Accepted,
    Declined,
}

/// A change that somebody proposes. The title and the message are theirs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub number: u64,
    pub title: String,
    pub message: String,
    /// `ghost` if that account does not exist any more.
    pub author: String,
    pub state: ProposalState,
    /// Its author has not finished it.
    pub draft: bool,
    /// Unix seconds.
    pub created_at: i64,
    pub closed_at: Option<i64>,
    pub url: String,
    /// The exact commit that is proposed. The text to review is the one of this commit, and only this commit is accepted.
    pub head_sha: String,
    pub head_branch: String,
    /// Where it comes from. `None` if its author deleted the copy.
    pub head_repo: Option<RepoName>,
    /// The commit of the library it started from, or a later one.
    pub base_sha: String,
    pub base_branch: String,
    /// Whether it can be joined with the library as it is now. `None`: GitHub has not worked it out yet, or it was not
    /// asked (lists do not say it).
    pub fits: Option<bool>,
}

/// What is needed to open a proposal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewProposal {
    pub title: String,
    pub message: String,
    /// Where the change is: the copy, or the library itself for those who can write in it.
    pub from: RepoName,
    pub branch: String,
    /// The branch of the library that would receive it.
    pub into: String,
}

#[derive(Deserialize)]
struct PullAnswer {
    number: u64,
    title: String,
    body: Option<String>,
    user: Option<UserAnswer>,
    state: String,
    #[serde(default)]
    draft: bool,
    created_at: String,
    closed_at: Option<String>,
    merged_at: Option<String>,
    head: SideAnswer,
    base: SideAnswer,
    mergeable: Option<bool>,
}

#[derive(Deserialize)]
struct UserAnswer {
    login: String,
}

#[derive(Deserialize)]
struct SideAnswer {
    #[serde(rename = "ref")]
    branch: String,
    sha: String,
    repo: Option<SideRepo>,
}

#[derive(Deserialize)]
struct SideRepo {
    full_name: String,
}

impl PullAnswer {
    fn read(self, repo: &RepoName) -> Result<Proposal> {
        if !names::is_commit(&self.head.sha) || !names::is_commit(&self.base.sha) {
            return Err(bad_answer("the commit of the proposal is not valid"));
        }
        let date =
            |text: &str| unix_seconds(text).ok_or_else(|| bad_answer("the date is not valid"));
        Ok(Proposal {
            state: match (self.state.as_str(), &self.merged_at) {
                ("open", _) => ProposalState::InReview,
                ("closed", Some(_)) => ProposalState::Accepted,
                ("closed", None) => ProposalState::Declined,
                _ => return Err(bad_answer("the state of the proposal is not valid")),
            },
            created_at: date(&self.created_at)?,
            closed_at: self.closed_at.as_deref().map(date).transpose()?,
            url: format!("{}/pull/{}", repo.web_url(), self.number),
            number: self.number,
            title: self.title,
            message: self.body.unwrap_or_default(),
            author: self.user.map_or_else(|| "ghost".to_owned(), |u| u.login),
            draft: self.draft,
            head_sha: self.head.sha,
            head_branch: self.head.branch,
            head_repo: self.head.repo.and_then(|r| r.full_name.parse().ok()),
            base_sha: self.base.sha,
            base_branch: self.base.branch,
            fits: self.mergeable,
        })
    }
}

fn pull_path(repo: &RepoName, number: u64) -> String {
    format!("{}/pulls/{number}", repo_path(repo))
}

impl GitHub {
    /// The copy of a library in the account of this person, where the change is sent before proposing it. It uses the one
    /// that exists or makes it, and waits (about a minute at most) until GitHub has it ready. If the library is already
    /// in the account of this person, no copy is needed and it returns the library itself.
    pub fn fork(&self, library: &RepoName) -> Result<RepoName> {
        self.need(Purpose::Community)?;
        let me = self.account()?.login;
        if library.owner().eq_ignore_ascii_case(&me) {
            return Ok(library.clone());
        }
        let body = json!({ "default_branch_only": true });
        // If there is one already, GitHub returns it, whatever its name is now.
        let answer = self.change(
            Method::POST,
            &format!("{}/forks", repo_path(library)),
            Some(&body),
            |_| None,
        )?;
        let created = answer.json::<RepoAnswer>()?;
        let fork = created.name()?;
        if !fork.owner().eq_ignore_ascii_case(&me) {
            return Err(bad_answer("the copy is not in the account of this person"));
        }
        for wait in WAITS.iter().map(Some).chain([None]) {
            // The copy exists from the first moment, but its content arrives later.
            match self.repository(&fork) {
                Ok(ready) if !ready.is_copy => return Err(bad_answer("it is not a copy")),
                Ok(ready) => {
                    if self
                        .commit_of_branch(&fork, &ready.default_branch)?
                        .is_some()
                    {
                        return Ok(ready.name);
                    }
                }
                Err(ForgeError::NotFound) => {}
                Err(other) => return Err(other),
            }
            if let Some(seconds) = wait {
                self.clock.sleep(Duration::from_secs(*seconds));
            }
        }
        Err(ForgeError::NotReady)
    }

    /// Opens a proposal from a branch that was sent before.
    pub fn propose(&self, library: &RepoName, new: &NewProposal) -> Result<Proposal> {
        self.need(Purpose::Community)?;
        if !names::is_branch(&new.branch) || !names::is_branch(&new.into) {
            return Err(ForgeError::Invalid("branch"));
        }
        if new.message.len() > MAX_MESSAGE {
            return Err(ForgeError::TooBig);
        }
        let title: String = new
            .title
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(MAX_TITLE)
            .collect();
        if title.is_empty() {
            return Err(ForgeError::Invalid("title"));
        }
        let body = json!({
            "title": title,
            "body": new.message,
            "head": format!("{}:{}", new.from.owner(), new.branch),
            "base": new.into,
            // Whoever reviews can say yes or no, not write in the copy of this person.
            "maintainer_can_modify": false,
        });
        let answer = self.change(
            Method::POST,
            &format!("{}/pulls", repo_path(library)),
            Some(&body),
            |a| match a.status {
                422 if a.says("already exists") => Some(ForgeError::AlreadyExists),
                422 if a.says("no commits between") => Some(ForgeError::NothingToPropose),
                _ => None,
            },
        )?;
        answer.json::<PullAnswer>()?.read(library)
    }

    /// The proposal that was opened from a branch, if there is one: the answer of [`GitHub::propose`] can be lost on the
    /// way back.
    pub fn proposal_from(
        &self,
        library: &RepoName,
        from: &RepoName,
        branch: &str,
    ) -> Result<Option<Proposal>> {
        if !names::is_branch(branch) {
            return Err(ForgeError::Invalid("branch"));
        }
        let path = format!(
            "{}/pulls?state=all&per_page=10&head={}:{}",
            repo_path(library),
            names::encode(from.owner()),
            names::encode(branch),
        );
        let found = self.list::<PullAnswer>(&path, 10, MAX_PAGE)?;
        found
            .items
            .into_iter()
            // GitHub gives all of them when it does not understand the question.
            .find(|p| p.head.branch == branch)
            .map(|p| p.read(library))
            .transpose()
    }

    /// Takes away a branch that this program made. It is fine if it was not there any more.
    pub fn delete_branch(&self, repo: &RepoName, branch: &str) -> Result<()> {
        self.need(Purpose::Community)?;
        if !names::is_branch(branch) {
            return Err(ForgeError::Invalid("branch"));
        }
        let path = format!(
            "{}/git/refs/heads/{}",
            repo_path(repo),
            names::encode_path(branch)
        );
        let answer = self.ask(Method::DELETE, &path, None, MAX_JSON)?;
        let was_not_there = answer.status == 422 && answer.says("does not exist");
        if answer.is_good() || was_not_there {
            return Ok(());
        }
        Err(self.refusal(&Method::DELETE, &answer))
    }

    /// The proposals that wait for a decision, the newest first, and the last ones that had it.
    pub fn proposals(&self, library: &RepoName) -> Result<Vec<Proposal>> {
        let pulls = format!("{}/pulls", repo_path(library));
        let open = self.list::<PullAnswer>(
            &format!("{pulls}?state=open&sort=created&direction=desc&per_page=50"),
            MAX_OPEN,
            MAX_PAGE,
        )?;
        let closed = self.list::<PullAnswer>(
            &format!("{pulls}?state=closed&sort=updated&direction=desc&per_page={RECENTLY_CLOSED}"),
            RECENTLY_CLOSED,
            MAX_PAGE,
        )?;
        // One with strange values does not hide the others.
        Ok(open
            .items
            .into_iter()
            .chain(closed.items)
            .filter_map(|p| p.read(library).ok())
            .collect())
    }

    pub fn proposal(&self, library: &RepoName, number: u64) -> Result<Proposal> {
        self.get::<PullAnswer>(&pull_path(library, number))?
            .read(library)
    }

    /// Accepts a proposal, as one single change, and returns its commit. `reviewed` is the `head_sha` of what the person
    /// saw: if the author has changed it since then, GitHub refuses and nothing gets in.
    pub fn accept(&self, library: &RepoName, number: u64, reviewed: &str) -> Result<String> {
        #[derive(Deserialize)]
        struct Merged {
            sha: String,
            merged: bool,
        }
        self.need(Purpose::Community)?;
        if !names::is_commit(reviewed) {
            return Err(ForgeError::Invalid("commit"));
        }
        let body = json!({ "sha": reviewed, "merge_method": "squash" });
        let answer = self.change(
            Method::PUT,
            &format!("{}/merge", pull_path(library, number)),
            Some(&body),
            |a: &Answer| (a.status == 405).then(|| ForgeError::CannotAccept(self.reason(a))),
        )?;
        let merged: Merged = answer.json()?;
        if !merged.merged || !names::is_commit(&merged.sha) {
            return Err(bad_answer("it does not say that the proposal was accepted"));
        }
        Ok(merged.sha)
    }

    /// Writes something under a proposal, for its author and for whoever can see it.
    pub fn comment(&self, library: &RepoName, number: u64, text: &str) -> Result<()> {
        self.need(Purpose::Community)?;
        if text.len() > MAX_MESSAGE {
            return Err(ForgeError::TooBig);
        }
        self.change(
            Method::POST,
            &format!("{}/issues/{number}/comments", repo_path(library)),
            Some(&json!({ "body": text.trim() })),
            |_| None,
        )?;
        Ok(())
    }

    /// Says no to a proposal (or withdraws one's own), with a message for its author if there is something to say.
    pub fn decline(
        &self,
        library: &RepoName,
        number: u64,
        comment: Option<&str>,
    ) -> Result<Proposal> {
        self.need(Purpose::Community)?;
        let comment = comment.map(str::trim).filter(|c| !c.is_empty());
        if comment.is_some_and(|c| c.len() > MAX_MESSAGE) {
            return Err(ForgeError::TooBig);
        }
        // Before writing to anybody: it may have been decided already.
        if self.proposal(library, number)?.state != ProposalState::InReview {
            return Err(ForgeError::ChangedMeanwhile);
        }
        if let Some(comment) = comment {
            self.comment(library, number, comment)?;
        }
        let answer = self.change(
            Method::PATCH,
            &pull_path(library, number),
            Some(&json!({ "state": "closed" })),
            |_| None,
        )?;
        answer.json::<PullAnswer>()?.read(library)
    }
}
