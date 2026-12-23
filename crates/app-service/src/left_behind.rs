//! What something cut while it was being sent. It may have arrived, although nobody said so: it is noted down before it
//! leaves, and afterwards it is ended or taken back, also another day.

use std::sync::{MutexGuard, TryLockError};

use app_shared::*;
use library_forge::{ForgeError, GitHub, RepoName};
use library_store::{Access, StoreError};
use serde::{Deserialize, Serialize};

use crate::error::{fail, forge as failed, store};
use crate::state::Remote;
use crate::{Service, lock};

const PROPOSALS: &str = "proposals_halfway.json";

/// The branch of a proposal that is not open yet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct SentBranch {
    pub library: RepoName,
    /// Where the branch is.
    pub copy: RepoName,
    pub branch: String,
    /// The GitHub name of who sent it: nobody else can take it back.
    pub by: String,
}

/// The first sharing of a library, from just before it leaves until it is known that it arrived.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Halfway {
    pub remote: Remote,
    /// The version that was sent.
    pub version: String,
    pub by: String,
}

/// Other people may be able to see it. The detail is its address, to look at it or to erase it by hand.
fn left_behind(place: String) -> ApiError {
    fail(ErrorCode::RemoteFailed, place).field("left_behind")
}

/// The site did not let it in, so nothing of it is there.
pub(crate) fn was_refused(why: &StoreError) -> bool {
    matches!(why, StoreError::SignInAgain | StoreError::NoAccess)
}

impl Halfway {
    pub(crate) fn left_behind(&self) -> ApiError {
        left_behind(self.remote.url.clone())
    }
}

impl SentBranch {
    pub(crate) fn left_behind(&self) -> ApiError {
        left_behind(format!("{}/tree/{}", self.copy.web_url(), self.branch))
    }
}

impl Service {
    /// While it is held, what is being sent now is not taken for something that was cut.
    pub(crate) fn sending(&self) -> MutexGuard<'_, ()> {
        lock(&self.sending)
    }

    fn login(&self) -> ApiResult<String> {
        Ok(self.account().ok_or(ErrorCode::NotSignedIn)?.login)
    }

    pub(crate) fn note_branch(&self, sent: &SentBranch) -> ApiResult<()> {
        self.change_branches(|all| all.push(sent.clone()))
    }

    /// Its proposal is open, or it is no longer there. If this cannot be written, it is found out again another day.
    pub(crate) fn forget_branch(&self, sent: &SentBranch) {
        let _ = self.change_branches(|all| all.retain(|s| s != sent));
    }

    fn change_branches(&self, change: impl FnOnce(&mut Vec<SentBranch>)) -> ApiResult<()> {
        let change = |all: &mut Vec<SentBranch>| {
            change(all);
            Ok(())
        };
        self.home.change(PROPOSALS, &Vec::new(), change).map(|_| ())
    }

    /// Takes away a branch whose proposal could not be made. Returns what to tell the person: why it failed or, if the
    /// text may still be there, where.
    pub(crate) fn take_back(&self, github: &GitHub, sent: &SentBranch, why: ApiError) -> ApiError {
        if self.online().is_err() || github.delete_branch(&sent.copy, &sent.branch).is_err() {
            return sent.left_behind();
        }
        self.forget_branch(sent);
        why
    }

    /// Ends or takes back what was cut some other time, if it can be now.
    pub(crate) fn end_what_was_cut(&self) {
        let _one = match self.sending.try_lock() {
            Ok(one) => one,
            Err(TryLockError::Poisoned(e)) => e.into_inner(),
            Err(TryLockError::WouldBlock) => return,
        };
        self.take_back_branches();
        let halfway: Vec<String> = lock(&self.records)
            .iter()
            .filter(|r| r.halfway.is_some())
            .map(|r| r.id.clone())
            .collect();
        for id in halfway {
            // Until it is known, the library says it.
            let _ = self.finish_sharing(&id);
        }
    }

    pub(crate) fn take_back_branches(&self) {
        let mut branches: Vec<SentBranch> = self.home.look(PROPOSALS);
        let me = self.login().unwrap_or_default();
        branches.retain(|s| s.by == me);
        if branches.is_empty() {
            return;
        }
        let Ok(github) = self.github() else {
            return;
        };
        for sent in branches {
            let is_there = match github.proposal_from(&sent.library, &sent.copy, &sent.branch) {
                // It was opened after all: the branch is of the proposal.
                Ok(Some(_)) => false,
                Ok(None) | Err(ForgeError::NotFound) => {
                    let gone = github.delete_branch(&sent.copy, &sent.branch);
                    !matches!(gone, Ok(()) | Err(ForgeError::NotFound))
                }
                Err(_) => true,
            };
            if !is_there {
                self.forget_branch(&sent);
            }
        }
    }

    /// Ends a first sharing whose answer was lost. `false`: it did not arrive, and the library is only here. Fails if it
    /// cannot be known now.
    pub(crate) fn finish_sharing(&self, id: &str) -> ApiResult<bool> {
        let Some(halfway) = self.record(id)?.halfway else {
            return Ok(false);
        };
        let github = self.github()?;
        if self.login()? != halfway.by {
            return Err(halfway.left_behind());
        }
        let repo = halfway.remote.repo().ok_or(ErrorCode::Unsupported)?;
        let is_it = match github.repository(&repo) {
            Ok(there) => there.id == halfway.remote.id,
            // It was erased by hand.
            Err(ForgeError::NotFound) => false,
            Err(e) => return Err(failed(e)),
        };
        let token = self.token()?;
        let access = Access {
            token: token.as_ref().map(|t| t.access().expose()),
            cancel: &self.offline,
        };
        let url = self.sites.remote(&repo.clone_url())?;
        let arrived = is_it
            && self
                .library(id)?
                .finish_publishing(&url, &self.writer(), &halfway.version, access)
                .map_err(store)?;
        if arrived {
            self.is_shared_now(id, halfway.remote)?;
        } else {
            self.update_record(id, |r| r.halfway = None)?;
            self.system.changed(Changed::Libraries);
        }
        Ok(arrived)
    }

    pub(crate) fn is_shared_now(&self, id: &str, remote: Remote) -> ApiResult<()> {
        self.update_record(id, |r| {
            r.kind = LibraryKind::Shared;
            r.remote = Some(remote);
            r.halfway = None;
        })?;
        self.no_more_ai_writing(id);
        self.snapshot(id, true)?;
        self.system.changed(Changed::Libraries);
        Ok(())
    }
}
