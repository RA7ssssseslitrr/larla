//! One file with everything the person has, encrypted with a password. It holds the files of the libraries exactly as
//! they are and the settings, not the old versions and never the session of GitHub.
//!
//! The format is `age` (age-encryption.org) with a ZIP inside: any `age` program opens it with the password, so nobody
//! depends on this one to get their texts back.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use age::secrecy::SecretString;
use app_shared::*;
use library_core::safety::for_a_list;
use library_store::{Problem, raw_files};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::contents::{Contents, Files};
use crate::error::{disk, fail, invalid};
use crate::pack::{self, Limits, Packed};
use crate::state::now;
use crate::system::FileKind;
use crate::{Service, lock};

pub(crate) const FORMAT: u32 = 1;
const LIMITS: Limits = Limits {
    files: 200_000,
    each: 20 * 1024 * 1024,
    total: 1024 * 1024 * 1024,
};
pub(crate) const MAX_FILE: u64 = 1024 * 1024 * 1024;
/// A file that somebody can copy and try passwords on without limit deserves a long one.
const MIN_PASSWORD: usize = 10;
/// How much work it is to try a password, always the same: measured in each computer, a fast one would make a file that
/// a slow one refuses to open. It is what `age` uses, about a second.
const WORK: u8 = if cfg!(debug_assertions) { 10 } else { 18 };
/// More than this would keep the computer busy for minutes: no backup made by this program asks for it.
const MAX_WORK: u8 = 20;
/// Files named among those left out.
const MAX_LEFT_OUT: usize = 300;

pub(crate) const LIST: &str = "backup.json";
pub(crate) const SETTINGS: &str = "settings.json";
pub(crate) const PICTURE: &str = "background.jpg";

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct List {
    pub format: u32,
    pub made_at: i64,
    pub libraries: Vec<Kept>,
}

/// A library inside a backup. Its files are in `libraries/<id>/`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Kept {
    pub id: String,
    pub name: String,
    pub kind: Option<LibraryKind>,
    /// Where it was shared, or where it had been before.
    pub url: Option<String>,
    pub trusted: bool,
    /// The fingerprints of the texts that an AI wrote and nobody has looked at. The backups made before this existed do
    /// not say it.
    pub unseen_from_ai: BTreeSet<String>,
}

pub(crate) fn folder(id: &str) -> String {
    format!("libraries/{id}/")
}

/// The files that another program left in a way that nobody understands. Their last good texts are the ones that are in
/// `libraries/<id>/`.
pub(crate) fn broken(id: &str) -> String {
    format!("broken/{id}/")
}

/// What a backup could not keep or bring back, without filling the screen.
#[derive(Default)]
pub(crate) struct LeftOutList {
    named: Vec<LeftOut>,
    more: usize,
}

impl LeftOutList {
    pub fn add(&mut self, library: &str, path: impl Into<String>, reason: &str) {
        if self.named.len() == MAX_LEFT_OUT {
            self.more += 1;
            return;
        }
        self.named.push(LeftOut {
            library: for_a_list(library),
            file: SkippedFile {
                path: path.into(),
                reason: reason.to_owned(),
            },
        });
    }

    pub fn add_all(&mut self, library: &str, problems: Vec<Problem>) {
        for p in problems {
            self.add(library, p.path, p.reason);
        }
    }

    pub fn finish(mut self) -> Vec<LeftOut> {
        if self.more > 0 {
            self.named.push(LeftOut {
                library: String::new(),
                file: SkippedFile {
                    path: self.more.to_string(),
                    reason: "too_many".into(),
                },
            });
        }
        self.named
    }
}

/// The same letters can be written in two ways (`ñ`, or `n` and a tilde), and each system chooses one.
fn secret(password: &str) -> SecretString {
    SecretString::from(password.nfc().collect::<String>())
}

fn close(zip: &[u8], password: &str) -> ApiResult<Vec<u8>> {
    let mut recipient = age::scrypt::Recipient::new(secret(password));
    recipient.set_work_factor(WORK);
    age::encrypt(&recipient, zip).map_err(|e| fail(ErrorCode::Internal, e))
}

/// The files of a backup. It is the only way in: a new backup is not given for good until it has been read by here.
pub(crate) fn open(locked: &[u8], password: &str) -> ApiResult<Vec<Packed>> {
    if locked.len() as u64 > MAX_FILE {
        return Err(ErrorCode::TooBig.into());
    }
    let mut identity = age::scrypt::Identity::new(secret(password));
    identity.set_max_work_factor(MAX_WORK);
    let zip = age::decrypt(&identity, locked).map_err(|e| match e {
        age::DecryptError::KeyDecryptionFailed
        | age::DecryptError::DecryptionFailed
        | age::DecryptError::NoMatchingKeys => ErrorCode::WrongPassword.into(),
        e => fail(ErrorCode::BadLibrary, e),
    })?;
    pack::read(&zip, LIMITS, |_| true)
}

/// Encrypts the files, and checks that they come back equal as they would on another computer.
fn seal(files: &BTreeMap<String, Vec<u8>>, password: &str) -> ApiResult<Vec<u8>> {
    let locked = close(&pack::write(files)?, password)?;
    let back = open(&locked, password)?;
    let same = back.len() == files.len()
        && back.iter().all(|p| {
            let bytes = p.content.as_ref().ok();
            bytes.is_some() && files.get(&p.name) == bytes
        });
    if same {
        Ok(locked)
    } else {
        Err(fail(
            ErrorCode::Internal,
            "the backup does not come back as it was",
        ))
    }
}

/// Some disks say that they have written when they have not.
fn check_written(path: &Path, bytes: &[u8]) -> ApiResult<()> {
    if fs::read(path).map_err(disk)? == bytes {
        Ok(())
    } else {
        Err(fail(
            ErrorCode::DiskFailed,
            "the file is not as it was written",
        ))
    }
}

impl Service {
    pub(crate) fn backup_out(&self, password: &str) -> ApiResult<Option<BackupSaved>> {
        if password.chars().count() < MIN_PASSWORD {
            return Err(invalid("password"));
        }
        let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        let mut kept = Vec::new();
        let mut left_out = LeftOutList::default();
        if let Ok(picture) = fs::read(self.home.background()) {
            if picture.len() as u64 > LIMITS.each {
                left_out.add("", PICTURE, "too_big");
            } else {
                files.insert(PICTURE.into(), picture);
            }
        }
        // Something is left for the list and the settings.
        let mut room = LIMITS.total - 2 * LIMITS.each;
        let mut records = lock(&self.records).clone();
        // The one of the community comes with the program.
        records.retain(|r| r.kind != LibraryKind::Community);
        // What only this person has goes first, in case not everything fits.
        records.sort_by_key(|r| match r.kind {
            LibraryKind::Personal => 0,
            LibraryKind::Local => 1,
            _ => 2,
        });
        for record in records {
            let name = self.name_of(&record.id);
            let said = self.info(&record).said_name();
            let mut raw = match raw_files(&self.home.library(&record.id), room) {
                Ok(raw) if files.len() + raw.files.len() + raw.shown.len() + 2 > LIMITS.files => {
                    left_out.add(&said, record.id, "too_big");
                    continue;
                }
                Ok(raw) => raw,
                Err(e) => {
                    let big = matches!(e, library_store::StoreError::TooBig);
                    let reason = if big { "too_big" } else { "damaged" };
                    left_out.add(&said, record.id, reason);
                    continue;
                }
            };
            left_out.add_all(&said, raw.left_out);
            let mut apart = Files::new();
            for (path, good) in raw.shown {
                let bad = raw.files.insert(path.clone(), good);
                apart.extend(bad.map(|bad| (path, bad)));
            }
            for (place, own) in [(folder(&record.id), raw.files), (broken(&record.id), apart)] {
                let contents = Contents::read(own);
                left_out.add_all(&said, contents.problems);
                for (path, bytes) in contents.files {
                    room = room.saturating_sub(bytes.len() as u64);
                    files.insert(format!("{place}{path}"), bytes);
                }
            }
            kept.push(Kept {
                unseen_from_ai: self.fingerprints_from_ai(&record.id),
                id: record.id,
                name,
                kind: Some(record.kind),
                url: record.remote.map(|r| r.url).or(record.origin),
                trusted: record.trusted,
            });
        }
        let libraries = kept.len() as u32;
        let json = |v: serde_json::Result<Vec<u8>>| v.map_err(|e| fail(ErrorCode::Internal, e));
        let list = List {
            format: FORMAT,
            made_at: now(),
            libraries: kept,
        };
        files.insert(LIST.into(), json(serde_json::to_vec_pretty(&list))?);
        let settings = serde_json::to_vec_pretty(&self.settings());
        files.insert(SETTINGS.into(), json(settings)?);

        let locked = seal(&files, password)?;
        let name = format!("{APP_COMMAND}-backup.age");
        let Some(saved) = self.write_where_asked(&name, FileKind::Backup, &locked)? else {
            return Ok(None);
        };
        check_written(Path::new(&saved.path), &locked)?;
        Ok(Some(BackupSaved {
            path: saved.path,
            libraries,
            left_out: left_out.finish(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::{Understood, understand};

    const PASSWORD: &str = "a long pa\u{f1}word";

    #[test]
    fn a_backup_is_opened_with_the_same_limits_that_made_it() {
        let files = BTreeMap::from([
            ("a.md".to_owned(), b"text".to_vec()),
            ("b.csv".to_owned(), vec![0xff, 0, 0xfe]),
        ]);
        let locked = seal(&files, PASSWORD).unwrap();
        // The same password, with the letter written in two pieces.
        let back = open(&locked, "a long pan\u{303}word").unwrap();
        assert_eq!(back.len(), 2);
        let code = |r: ApiResult<Vec<Packed>>| r.err().map(|e| e.code);
        assert_eq!(
            code(open(&locked, "another password")),
            Some(ErrorCode::WrongPassword)
        );
        let mut cut = locked.clone();
        cut.pop();
        assert!(open(&cut, PASSWORD).is_err());
        let mut changed = locked.clone();
        let last = changed.len() - 1;
        changed[last] ^= 1;
        assert!(open(&changed, PASSWORD).is_err());
        const { assert!(WORK <= MAX_WORK) };
        // Something that restoring would refuse is not a backup.
        let big = BTreeMap::from([("a".to_owned(), vec![0; LIMITS.each as usize + 1])]);
        assert!(seal(&big, PASSWORD).is_err());
    }

    #[test]
    fn a_backup_made_before_texts_of_an_ai_were_marked_is_understood_whole() {
        let old = br#"{"format": 1, "made_at": 5, "libraries": [
            {"id": "personal", "name": "Mine", "kind": "personal", "url": null, "trusted": true}]}"#;
        let (list, how): (List, _) = understand(old);
        assert_eq!(how, Understood::Whole);
        assert!(list.libraries[0].trusted && list.libraries[0].unseen_from_ai.is_empty());
    }

    #[test]
    fn a_disk_that_lies_is_noticed() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("x");
        fs::write(&file, "abc").unwrap();
        assert!(check_written(&file, b"abc").is_ok());
        assert!(check_written(&file, b"abd").is_err());
        assert!(check_written(&dir.path().join("y"), b"abc").is_err());
    }

    #[test]
    fn a_long_list_ends_saying_how_many_more() {
        let mut list = LeftOutList::default();
        for n in 0..MAX_LEFT_OUT + 7 {
            list.add("L", n.to_string(), "link");
        }
        let list = list.finish();
        assert_eq!(list.len(), MAX_LEFT_OUT + 1);
        let last = &list[MAX_LEFT_OUT].file;
        assert_eq!(
            (last.path.as_str(), last.reason.as_str()),
            ("7", "too_many")
        );
    }
}
