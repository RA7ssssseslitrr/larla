//! The list of libraries of this computer, and how each one is opened. The record of a library is also kept inside its
//! folder, so that the list can be made again if it is lost.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use app_shared::*;
use library_core::file::MAX_FILE;
use library_core::manifest::Manifest;
use library_store::{Library, StoreError};
use serde::{Deserialize, Serialize};

use crate::error::{fail, store};
use crate::home::understand;
use crate::libraries::{COMMUNITY, PERSONAL};
use crate::state::{Halfway, LIBRARIES, Record, Remote};
use crate::{Service, lock};

/// The record inside a folder, beside the versions of the library, where nothing leaves the computer. It does not say
/// that the library is trusted: that is only in the list.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Inside {
    remote: Option<There>,
    origin: Option<String>,
    halfway: Option<Cut>,
    allowed: BTreeSet<String>,
}

/// As [`Halfway`].
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Cut {
    remote: There,
    version: String,
    by: String,
}

/// As [`Remote`], but a value of a newer version does not lose the rest.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct There {
    url: String,
    host: String,
    owner: String,
    repo: String,
    visibility: Option<Visibility>,
    role: Option<Role>,
    id: Option<u64>,
    whole_organization: bool,
}

impl From<Remote> for There {
    fn from(r: Remote) -> There {
        There {
            url: r.url,
            host: r.host,
            owner: r.owner,
            repo: r.repo,
            visibility: r.visibility,
            role: r.role,
            id: r.id,
            whole_organization: r.whole_organization,
        }
    }
}

impl There {
    fn known(self) -> Option<Remote> {
        (!self.url.is_empty()).then_some(Remote {
            url: self.url,
            host: self.host,
            owner: self.owner,
            repo: self.repo,
            visibility: self.visibility,
            role: self.role,
            id: self.id,
            whole_organization: self.whole_organization,
            shut: false,
            shut_to: None,
        })
    }
}

fn inside(dir: &Path) -> PathBuf {
    dir.join(".git").join("library.json")
}

/// The identifiers that this program gives: with them it makes the names of the folders.
pub(crate) fn is_id(id: &str) -> bool {
    let random = |hex: &str| {
        hex.len() == 16
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    };
    [PERSONAL, COMMUNITY].contains(&id) || id.strip_prefix("lib-").is_some_and(random)
}

fn keep_inside(dir: &Path, record: &Record) -> ApiResult<()> {
    if !dir.join(".git").is_dir() {
        return Ok(());
    }
    let inside_it = Inside {
        remote: record.remote.clone().map(There::from),
        origin: record.origin.clone(),
        halfway: record.halfway.clone().map(|h| Cut {
            remote: h.remote.into(),
            version: h.version,
            by: h.by,
        }),
        allowed: record.allowed.clone(),
    };
    let bytes = serde_json::to_vec_pretty(&inside_it).map_err(|e| fail(ErrorCode::Internal, e))?;
    library_store::write_file(&inside(dir), &bytes).map_err(store)
}

/// The record of a library that the list does not have. Nobody knows any more if the person trusted it, so it is not
/// trusted.
fn record_inside(dir: &Path, id: &str) -> Record {
    let bytes = fs::read(inside(dir)).unwrap_or_default();
    let known: Inside = understand(&bytes).0;
    let remote = known.remote.and_then(There::known);
    let halfway = known.halfway.and_then(|h| {
        Some(Halfway {
            remote: h.remote.known()?,
            version: h.version,
            by: h.by,
        })
    });
    Record {
        id: id.to_owned(),
        kind: match remote {
            Some(_) => LibraryKind::Shared,
            None => LibraryKind::Local,
        },
        trusted: false,
        remote,
        origin: known.origin,
        halfway,
        allowed: known.allowed,
    }
}

/// Whether there is nothing of a person in the place of a library: no folder, or one where only its versions were
/// started. If it cannot be known, there is.
pub(crate) fn nothing_in(dir: &Path) -> bool {
    match fs::read_dir(dir) {
        Ok(entries) => entries
            .into_iter()
            .all(|e| e.is_ok_and(|e| e.file_name().as_encoded_bytes().starts_with(b"."))),
        Err(e) => e.kind() == ErrorKind::NotFound,
    }
}

fn manifest_in(dir: &Path) -> Option<Manifest> {
    let file = dir.join("library.yaml");
    let small = |m: fs::Metadata| m.is_file() && m.len() <= MAX_FILE as u64;
    if !fs::symlink_metadata(&file).is_ok_and(small) {
        return None;
    }
    Manifest::read(&fs::read_to_string(file).ok()?).ok()
}

impl Service {
    pub(crate) fn record(&self, id: &str) -> ApiResult<Record> {
        lock(&self.records)
            .iter()
            .find(|r| r.id == id)
            .cloned()
            .ok_or_else(|| ErrorCode::NotFound.into())
    }

    /// Changes the list from what the disk says now: another window can have added a library.
    pub(crate) fn change_records<R>(
        &self,
        change: impl FnOnce(&mut Vec<Record>) -> ApiResult<R>,
    ) -> ApiResult<R> {
        let mut records = lock(&self.records);
        let mine = records.clone();
        let (mut all, result) = self.home.change(LIBRARIES, &mine, |all| {
            // The ones that this process found in their folders. Without a folder, another window took it away.
            for r in &mine {
                if !all.iter().any(|a| a.id == r.id) && self.home.library(&r.id).exists() {
                    all.push(r.clone());
                }
            }
            change(all)
        })?;
        all.retain(|r| is_id(&r.id));
        *records = all;
        Ok(result)
    }

    pub(crate) fn add_record(&self, record: Record) -> ApiResult<()> {
        self.change_records(|all| {
            keep_inside(&self.home.library(&record.id), &record)?;
            all.retain(|r| r.id != record.id);
            all.push(record);
            Ok(())
        })
    }

    pub(crate) fn update_record(
        &self,
        id: &str,
        change: impl FnOnce(&mut Record),
    ) -> ApiResult<()> {
        self.change_records(|all| {
            let record = all
                .iter_mut()
                .find(|r| r.id == id)
                .ok_or(ErrorCode::NotFound)?;
            let before = record.remote.clone();
            change(record);
            if let (Some(before), None) = (before, &record.remote) {
                record.origin = Some(before.url);
            }
            // First inside: if the list were lost, a library that is not shared any more must not come back as shared.
            keep_inside(&self.home.library(id), record)
        })
    }

    /// Adds to the list what is missing in it. If it cannot be written now, they are here until the program closes.
    pub(crate) fn remember(&self, records: Vec<Record>) {
        if records.is_empty() {
            return;
        }
        let add = |all: &mut Vec<Record>| {
            for record in &records {
                if !all.iter().any(|r| r.id == record.id) {
                    // It is only a second copy.
                    let _ = keep_inside(&self.home.library(&record.id), record);
                    all.push(record.clone());
                }
            }
        };
        let kept = self.change_records(|all| {
            add(all);
            Ok(())
        });
        if kept.is_err() {
            add(&mut lock(&self.records));
        }
    }

    /// The libraries whose folder is here and that the list does not have. Only folders with a name made by this
    /// program: a link, or a folder that somebody put there, is not a library of this person.
    pub(crate) fn forgotten(&self) -> Vec<Record> {
        let known: Vec<String> = lock(&self.records).iter().map(|r| r.id.clone()).collect();
        let mut found = Vec::new();
        for entry in fs::read_dir(self.home.libraries())
            .into_iter()
            .flatten()
            .flatten()
        {
            let name = entry.file_name();
            let Some(id) = name.to_str().filter(|n| is_id(n) && n.starts_with("lib-")) else {
                continue;
            };
            let dir = entry.path();
            if known.iter().any(|k| k == id)
                || !entry.file_type().is_ok_and(|t| t.is_dir())
                || (Library::open(&dir).is_err() && nothing_in(&dir))
            {
                continue;
            }
            found.push(record_inside(&dir, id));
        }
        found.sort_by(|a, b| a.id.cmp(&b.id));
        found
    }

    /// The library, open. Only those of the list: the interface cannot name a folder.
    pub(crate) fn library(&self, id: &str) -> ApiResult<Arc<Library>> {
        self.record(id)?;
        let opened = {
            let mut open = lock(&self.open);
            if let Some(library) = open.get(id) {
                return Ok(library.clone());
            }
            let library = Library::open(&self.home.library(id)).map(Arc::new);
            if let Ok(library) = &library {
                open.insert(id.to_owned(), library.clone());
            }
            library
        };
        match opened {
            Ok(library) => {
                self.tell_the_repair(id, &library);
                Ok(library)
            }
            Err(failure) => self.start_again(id, failure),
        }
    }

    /// If a library was repaired and the program was closed before saying it, it is said now.
    fn tell_the_repair(&self, id: &str, library: &Library) {
        // The connector for AIs has nobody to tell.
        let Some(repaired) = library.repaired().filter(|_| self.home.keeps()) else {
            return;
        };
        let mut values = vec![self.name_of(id)];
        let aside = repaired.aside.as_deref().and_then(Path::file_name);
        values.extend(aside.map(|name| name.to_string_lossy().into_owned()));
        self.notice_of(id, NoticeKind::LibraryRepaired, values);
        library.repair_is_told();
    }

    /// If the versions of a library are damaged, it starts again with what can be read of them and with its texts, and
    /// the person is told. Any other failure stays as it is. It is done only once until the program opens again, whatever
    /// comes out of it: each time copies all the versions.
    pub(crate) fn start_again(&self, id: &str, failure: StoreError) -> ApiResult<Arc<Library>> {
        let dir = self.home.library(id);
        let was_tried = || lock(&self.repair_was_tried).contains(id);
        if !self.home.keeps() || !matches!(failure, StoreError::Damaged(_)) || was_tried() {
            return Err(store(failure));
        }
        let library = {
            let mut open = lock(&self.open);
            // If somebody did it while this one waited, it only opens it.
            let repaired = Library::repair(&dir);
            lock(&self.repair_was_tried).insert(id.to_owned());
            let library = Arc::new(repaired.map_err(store)?);
            open.insert(id.to_owned(), library.clone());
            if library.repaired().is_none() {
                return Ok(library);
            }
            library
        };
        lock(&self.catalog).remove(id);
        if let Ok(record) = self.record(id) {
            // It is only a second copy.
            let _ = keep_inside(&dir, &record);
        }
        self.tell_the_repair(id, &library);
        Ok(library)
    }

    /// The name of a library that may be impossible to open: the one its folder says, the one of its address if it is
    /// shared or, if not, the folder.
    pub(crate) fn name_of(&self, id: &str) -> String {
        let shared = || Some(self.record(id).ok()?.remote?.repo);
        manifest_in(&self.home.library(id))
            .map(|manifest| manifest.name)
            .or_else(shared)
            .unwrap_or_else(|| id.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_folders_that_the_program_makes_are_libraries() {
        for good in ["personal", "community", "lib-0123456789abcdef"] {
            assert!(is_id(good), "{good}");
        }
        for bad in [
            "",
            ".",
            "lib-",
            "lib-mine",
            "lib-0123456789ABCDEF",
            "lib-0123456789abcdef0",
            "lib-../../../../etc1",
            "../personal",
        ] {
            assert!(!is_id(bad), "{bad}");
        }
    }

    #[test]
    fn a_kept_record_with_unknown_values_still_says_where_it_was_shared() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();
        let text = r#"{ "remote": { "url": "https://github.com/a/b", "host": "github.com", "owner": "a", "repo": "b",
            "visibility": "of_the_future", "role": "write" }, "trusted": true }"#;
        fs::write(inside(dir.path()), text).unwrap();
        let record = record_inside(dir.path(), "lib-0123456789abcdef");
        assert_eq!((record.kind, record.trusted), (LibraryKind::Shared, false));
        let remote = record.remote.unwrap();
        assert_eq!((remote.visibility, remote.role), (None, Some(Role::Write)));
        fs::write(inside(dir.path()), "{ half").unwrap();
        let record = record_inside(dir.path(), "lib-0123456789abcdef");
        assert_eq!((record.kind, record.remote), (LibraryKind::Local, None));
    }
}
