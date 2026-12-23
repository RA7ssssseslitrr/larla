//! The files of a library exactly as they are, for a backup: also what cannot be understood, and also when the library
//! is damaged.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use library_core::place;

use crate::disk;
use crate::error::{Result, StoreError};
use crate::git;
use crate::library::{Held, Library, Problem};

#[derive(Debug, Default)]
pub struct RawFiles {
    pub files: BTreeMap<String, Vec<u8>>,
    /// The last good text of the files that another program broke: the one that the library goes on using.
    pub shown: BTreeMap<String, Vec<u8>>,
    /// What is not in `files`, and why.
    pub left_out: Vec<Problem>,
    /// The versions of the library are damaged: these are the files that could be found.
    pub damaged: bool,
}

impl RawFiles {
    fn add(&mut self, path: &str, bytes: Vec<u8>, left: &mut u64) -> Result<()> {
        *left = left
            .checked_sub(bytes.len() as u64)
            .ok_or(StoreError::TooBig)?;
        self.files.insert(path.to_owned(), bytes);
        Ok(())
    }
}

/// Reads every file of the library of a folder, `most` bytes in all. Links are never followed. It only fails if there is
/// nothing to read.
pub fn raw_files(dir: &Path, most: u64) -> Result<RawFiles> {
    if !fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()) {
        return Err(StoreError::NotFound);
    }
    let library = Library::at(dir);
    let mut raw = RawFiles::default();
    let mut left = most;
    // Nobody writes while this is alive.
    let held = library.hold();
    let up_to_date = match &held {
        Ok(held) => {
            let absorbed = held.absorb();
            let up_to_date = absorbed.is_ok();
            raw.left_out = absorbed.unwrap_or_default();
            raw.damaged = !up_to_date;
            match from_versions(held, &mut raw, &mut left) {
                Ok(()) => {}
                Err(StoreError::TooBig) => return Err(StoreError::TooBig),
                Err(_) => raw.damaged = true,
            }
            up_to_date
        }
        Err(_) => {
            raw.damaged = true;
            false
        }
    };
    // The files that have in the copy the text of the versions, which can be older than the one of the folder.
    let mut of_versions: BTreeSet<String> = raw.files.keys().cloned().collect();
    let no_texts: BTreeSet<String> = raw
        .left_out
        .iter()
        .filter(|p| matches!(p.reason, "not_text" | "unreadable"))
        .map(|p| p.path.clone())
        .collect();
    match disk::scan(dir, |_| true) {
        Ok(scan) => {
            raw.left_out.extend(scan.problems);
            for f in scan.found {
                // What was changed with another program is already a version, unless they are damaged or it is not a text.
                let is_version = up_to_date && !no_texts.contains(&f.path);
                if is_version && of_versions.contains(&f.path) {
                    continue;
                }
                match disk::read(dir, &f.path) {
                    Ok(bytes) => {
                        let good = raw.files.remove(&f.path).filter(|_| up_to_date);
                        raw.shown.extend(good.map(|good| (f.path.clone(), good)));
                        of_versions.remove(&f.path);
                        raw.add(&f.path, bytes, &mut left)?;
                    }
                    Err(_) => raw.left_out.push(Problem::new(f.path, "unreadable")),
                }
            }
        }
        Err(e) if raw.files.is_empty() => return Err(e),
        Err(_) => raw.damaged = true,
    }
    let RawFiles {
        files, left_out, ..
    } = &mut raw;
    // What is in the copy is not left out, unless it is an older text.
    left_out.retain(|p| {
        let differs = matches!(p.reason, "not_text" | "unreadable" | "too_big");
        !files.contains_key(&p.path) || (differs && of_versions.contains(&p.path))
    });
    left_out.sort();
    left_out.dedup();
    Ok(raw)
}

fn from_versions(held: &Held, raw: &mut RawFiles, left: &mut u64) -> Result<()> {
    let head = held.repo.find_commit(held.head()?)?;
    let (files, left_out) = git::files(&held.repo, &head.tree()?)?;
    raw.left_out.extend(left_out);
    for (path, known) in files {
        match held.repo.find_blob(known.oid) {
            Ok(blob) => raw.add(&path, blob.content().to_vec(), left)?,
            Err(_) => {
                raw.damaged = true;
                raw.left_out.push(Problem::new(path, "damaged"));
            }
        }
    }
    Ok(())
}

impl Library {
    /// Leaves a file in the folder as it is, without making it part of the versions: something that is not a text, which
    /// the library never uses or sends, but which is of the person.
    pub fn leave_file(&self, path: &str, bytes: &[u8]) -> Result<()> {
        place::understand(path).ok_or(StoreError::Invalid("path"))?;
        let _held = self.hold()?;
        disk::write(self.dir(), path, bytes)
    }
}
