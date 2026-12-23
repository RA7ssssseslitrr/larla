//! The name and the description of a shared library are also in the page that people see first there.

use std::collections::BTreeMap;

use git2::{ObjectType, Oid, Repository};
use library_core::manifest::Manifest;
use library_core::place::Place;

use crate::error::Result;
use crate::git::{self, Files};
use crate::sync::SyncRequest;

/// It is not of the format: it is never brought to the folder of the person.
pub(crate) const PAGE: &str = "README.md";

/// See [`SyncRequest::page`].
pub type NextPage = dyn Fn(&str, &Manifest, &Manifest) -> Option<String>;

/// What the shared library says of itself changed with what was sent.
#[derive(Clone, Debug, PartialEq)]
pub struct AboutSent {
    pub before: Manifest,
    pub now: Manifest,
    /// The page, as it is there now.
    pub page: Option<String>,
}

/// If the library is going to say something else of itself, its page goes with it.
pub(crate) fn with_its_page(
    repo: &Repository,
    incoming: Oid,
    theirs: &Files,
    send: &mut BTreeMap<String, Option<Oid>>,
    request: &SyncRequest,
) -> Result<Option<AboutSent>> {
    let manifest = Place::Manifest.file();
    let there = theirs.get(&manifest).map(|k| k.oid);
    let (Some(old), Some(new)) = (there, send.get(&manifest).copied().flatten()) else {
        return Ok(None);
    };
    let read = |oid| git::text(repo, oid).map(|text| Manifest::read(&text));
    let (Ok(before), Ok(now)) = (read(old)?, read(new)?) else {
        return Ok(None);
    };
    let tree = repo.find_commit(incoming)?.tree()?;
    let page = tree
        .get_name(PAGE)
        .filter(|e| e.kind() == Some(ObjectType::Blob))
        .and_then(|e| git::text(repo, e.id()).ok());
    let next = page
        .as_ref()
        .and_then(|page| request.page?(page, &before, &now));
    if let Some(next) = &next {
        send.insert(PAGE.into(), Some(repo.blob(next.as_bytes())?));
    }
    Ok(Some(AboutSent {
        before,
        now,
        page: next.or(page),
    }))
}
