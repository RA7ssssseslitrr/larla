//! Proposing a change to a library of others.

use std::collections::BTreeMap;

use git2::Oid;

use crate::arriving::Arriving;
use crate::error::{Result, StoreError};
use crate::git::{self, ORIGIN};
use crate::library::{self, Draft, Library, Reason, Writer};
use crate::remote::{self, Access, RemoteUrl, Sending, Sent};
use crate::sync::{BlockedSecret, secrets};

/// Where a proposal is sent: a new branch of the copy of the person.
#[derive(Clone, Copy)]
pub struct Destination<'a> {
    /// Asked only when the change is ready and nothing stops it: the copy may have to be made.
    pub url: &'a dyn Fn() -> Result<RemoteUrl>,
    pub branch: &'a str,
}

type Changes = BTreeMap<String, Option<Oid>>;

/// What `f` changes in a version, and the keys that it adds.
fn change_over(
    repo: &git2::Repository,
    base: Oid,
    allow: &[String],
    f: impl FnOnce(&mut Draft) -> Result<()>,
) -> Result<(git::Files, Changes, Vec<BlockedSecret>)> {
    let tree = repo.find_commit(base)?.tree()?;
    let (files, changes) = Draft::prepare(repo, git::files(repo, &tree)?.0, f)?;
    let new = changes
        .iter()
        .filter_map(|(p, o)| o.map(|o| (p.clone(), o)));
    let blocked = secrets(repo, new, allow)?;
    Ok((files, changes, blocked))
}

impl Library {
    /// Prepares a change on top of the shared library, which is in `from`, and sends it to the copy of the person.
    /// The library of this computer does not change.
    pub fn send_proposal(
        &self,
        from: &RemoteUrl,
        to: Destination,
        who: &Writer,
        allow: &[String],
        access: Access,
        f: impl FnOnce(&mut Draft) -> Result<()>,
    ) -> Result<Vec<BlockedSecret>> {
        // All of it happens apart from the library: what is proposed is not part of it.
        let apart = self.apart()?;
        let repo = &apart.repo;
        let base = apart
            .bring(from, "HEAD", access)?
            .commit
            .ok_or_else(|| StoreError::BadLibrary("it is empty".into()))?;
        let commit = repo.find_commit(base)?;
        let (files, changes, blocked) = change_over(repo, base, allow, f)?;
        if changes.is_empty() {
            return Err(StoreError::AlreadyExists);
        }
        if !blocked.is_empty() {
            return Ok(blocked);
        }
        let tree = git::tree_with(repo, commit.tree_id(), &changes)?;
        let message = library::message(&files, &changes, |_| Reason::Edited);
        let new = git::commit(repo, Some(base), tree, who, &message)?;
        let sending = Sending {
            commit: new,
            branch: to.branch,
            over: None,
        };
        match remote::push(repo, &(to.url)()?, &sending, access)? {
            Sent::Done => Ok(Vec::new()),
            Sent::Behind => Err(StoreError::AlreadyExists),
        }
    }

    /// The keys that would stop that proposal, without asking the site: over what it had the last time or, if nobody has
    /// asked it yet, over what is here.
    pub fn keys_in_proposal(
        &self,
        allow: &[String],
        f: impl FnOnce(&mut Draft) -> Result<()>,
    ) -> Result<Vec<BlockedSecret>> {
        let apart = self.apart()?;
        let here = git::open(self.dir())?;
        let base = match git::target(&here, ORIGIN)? {
            Some(there) => there,
            None => git::target(&here, git::HEAD)?.ok_or(StoreError::NotFound)?,
        };
        let (_, _, blocked) = change_over(&apart.repo, base, allow, f)?;
        Ok(blocked)
    }

    /// A place to look at what is in the site without bringing it to the library.
    pub(crate) fn apart(&self) -> Result<Arriving> {
        let known = git::target(&git::open(self.dir())?, ORIGIN)?;
        Arriving::start(self.dir(), known)
    }
}

impl<'a> Draft<'a> {
    /// Runs `f` over some files and returns what it changed.
    pub(crate) fn prepare(
        repo: &'a git2::Repository,
        files: git::Files,
        f: impl FnOnce(&mut Draft) -> Result<()>,
    ) -> Result<(git::Files, Changes)> {
        let mut draft = Draft::over(repo, files);
        f(&mut draft)?;
        Ok(draft.finish())
    }
}
