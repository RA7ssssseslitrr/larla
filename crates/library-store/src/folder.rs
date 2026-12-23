//! The folder of a library and its versions say the same: what the person changes with other programs becomes a version,
//! and what changes in the program is written in the folder.
//!
//! [`SHOWN`] remembers what is in the folder, as the index of Git does. A file that is missing is a deletion only if it
//! was there: one that could not be written, or that is behind a link, was not. And no file is replaced or removed
//! without looking at it first, because somebody could have saved it a moment ago.

use std::collections::{BTreeMap, HashSet};

use git2::{ObjectType, Oid};
use library_core::file;
use library_core::manifest::{CollectionFile, Manifest};
use library_core::place::{self, Place};

use crate::disk::{self, Found, There};
use crate::error::{Result, StoreError};
use crate::git::{self, Files, HEAD, KEPT, Known, ORIGIN, SHOWN};
use crate::library::{Held, Problem, Reason, Writer, message, unpoisoned};
use crate::local::LocalState;

/// What a file has now.
pub(crate) enum Content {
    Text(Oid),
    NotText,
    /// Another program has it, or it went away since the folder was looked at.
    Unknown,
}

/// What changed in the folder since the last time.
#[derive(Default)]
struct Outside {
    changes: BTreeMap<String, Option<Oid>>,
    /// Of those, the files that also changed in the library before they could be written here, with what both started
    /// from.
    clashes: BTreeMap<String, Option<Oid>>,
    /// What is in the folder now.
    now: Files,
    problems: Vec<Problem>,
}

/// What can be done with a file that is going to be replaced or removed.
enum Way {
    Free,
    /// It already is as it has to be.
    Done,
    /// It stays, with this content, and why.
    Taken(Option<Oid>, &'static str),
}

impl Held<'_> {
    pub fn head(&self) -> Result<Oid> {
        git::target(&self.repo, HEAD)
            .map_err(git::damage)?
            .ok_or_else(|| StoreError::Damaged("there is no version".into()))
    }

    /// Turns what was changed with other programs into a version, and finishes what could not be written. Returns the
    /// files that cannot be used.
    pub fn absorb(&self) -> Result<Vec<Problem>> {
        let repo = &self.repo;
        let head = self.head()?;
        let at_head = git::files_of(repo, Some(head)).map_err(git::damage)?;
        // If it cannot be known what was in the folder, nothing that is missing is a deletion.
        let shown = git::target(repo, SHOWN).ok().flatten();
        let other = match shown {
            Some(s) if s != head => git::files_of(repo, Some(s)).ok(),
            _ => None,
        };
        let expected = if shown == Some(head) {
            Some(&at_head)
        } else {
            other.as_ref()
        };

        let known =
            |p: &str| expected.is_some_and(|e| e.contains_key(p)) || at_head.contains_key(p);
        let scan = disk::scan(&self.library.dir, known)?;
        if scan.found.is_empty() && !scan.cut && !at_head.is_empty() {
            // Everything vanished at once, even `library.yaml`: it is damage and not a decision.
            let mut problems = scan.problems;
            problems.extend(self.settle(head, &Files::new(), head)?);
            return Ok(problems);
        }
        let mut outside = self.compare(scan, expected, &at_head);

        let new = if outside.changes.is_empty() {
            head
        } else {
            let tree = self.apply(repo.find_commit(head)?.tree_id(), &mut outside)?;
            if tree == repo.find_commit(head)?.tree_id() {
                head
            } else {
                // The versions that said who wrote each text are perhaps not here any more. Only the text says then that
                // it is of an AI.
                let lost = self.library.was_just_repaired();
                let oid = |path: &str| outside.changes.get(path).copied().flatten();
                let why = |path: &str| {
                    let of_ai = lost && oid(path).is_some_and(|o| git::says_ai(repo, path, o));
                    if of_ai { Reason::Ai } else { Reason::Outside }
                };
                let message = message(&at_head, &outside.changes, why);
                git::commit(repo, Some(head), tree, &Writer::local(""), &message)?
            }
        };
        if new != head {
            self.note_clashes(&outside.clashes)?;
            git::point(repo, HEAD, new)?;
        }
        let mut problems = outside.problems;
        if new != head || shown != Some(head) || outside.now != at_head {
            problems.extend(self.settle(head, &outside.now, new)?);
        }
        problems.sort();
        problems.dedup();
        Ok(problems)
    }

    /// Compares what there is in the folder with what there was, `expected`, and with what the library has.
    fn compare(&self, scan: disk::Scan, expected: Option<&Files>, at_head: &Files) -> Outside {
        let mut out = Outside {
            now: expected.cloned().unwrap_or_default(),
            problems: scan.problems,
            ..Outside::default()
        };
        let mut there: HashSet<&str> = HashSet::new();
        let mut keys: HashSet<String> = HashSet::new();
        let mut folders: HashSet<String> = HashSet::new();
        for f in &scan.found {
            there.insert(&f.path);
            let key = place::disk_key(&f.path);
            if let Some((folder, _)) = key.rsplit_once('/') {
                folders.extend(place::steps(folder).map(String::from));
            }
            keys.insert(key);
            let oid = match self.library.content(&self.repo, f) {
                Content::Text(oid) => oid,
                Content::NotText => {
                    out.problems.push(Problem::new(&f.path, "not_text"));
                    continue;
                }
                Content::Unknown => {
                    out.problems.push(Problem::new(&f.path, "unreadable"));
                    continue;
                }
            };
            let before = expected.and_then(|e| e.get(&f.path)).map(|k| k.oid);
            if before == Some(oid) {
                continue;
            }
            let ours = at_head.get(&f.path).map(|k| k.oid);
            let place = f.place.clone();
            if ours != Some(oid) {
                // The last one that could be read stays. One that never could is taken, because it is all there is, but
                // for the first file.
                let can_be_read = |oid: Oid| {
                    let blob = self.repo.find_blob(oid);
                    blob.is_ok_and(|blob| is_understood(&place, blob.content()))
                };
                if !can_be_read(oid) && (place == Place::Manifest || ours.is_some_and(can_be_read))
                {
                    out.problems.push(Problem::new(&f.path, "unreadable"));
                    continue;
                }
                if expected.is_some() && ours != before {
                    out.clashes.insert(f.path.clone(), before);
                }
                out.changes.insert(f.path.clone(), Some(oid));
            }
            out.now.insert(f.path.clone(), Known { place, oid });
        }
        for (path, known) in expected.into_iter().flatten() {
            if scan.cut || there.contains(path.as_str()) {
                continue;
            }
            // With other capitals it is the same file for some disks, that open it with both names: it was renamed. Or
            // a file took the place of its folder, or a folder with files its own place.
            let key = place::disk_key(path);
            let replaced =
                folders.contains(&key) || place::steps(&key).any(|step| keys.contains(step));
            if !replaced && !disk::is_gone(&self.library.dir, path) {
                continue;
            }
            out.now.remove(path);
            // What is removed is what was seen: if the library has another text now, it is written again. The library
            // is nothing without its first file.
            if at_head.get(path) == Some(known) && known.place != Place::Manifest {
                out.changes.insert(path.clone(), None);
            }
        }
        out
    }

    /// The files of a version with the changes on top. What does not fit, because the shared library has something else
    /// in that place, is noted down and left in the folder as it is.
    fn apply(&self, tree: Oid, outside: &mut Outside) -> Result<Oid> {
        match git::tree_with(&self.repo, tree, &outside.changes) {
            Err(StoreError::BadLibrary(_)) => {}
            other => return other,
        }
        let (removed, written): (Vec<_>, Vec<_>) = std::mem::take(&mut outside.changes)
            .into_iter()
            .partition(|(_, to)| to.is_none());
        let mut tree = tree;
        for (path, to) in removed.into_iter().chain(written) {
            let one = BTreeMap::from([(path.clone(), to)]);
            match git::tree_with(&self.repo, tree, &one) {
                Ok(with) => {
                    tree = with;
                    outside.changes.extend(one);
                }
                Err(StoreError::BadLibrary(_)) => {
                    outside.now.remove(&path);
                    outside.clashes.remove(&path);
                    outside.problems.push(Problem::new(path, "link"));
                }
                Err(e) => return Err(e),
            }
        }
        Ok(tree)
    }

    /// Two people changed the same file: the next synchronization has to compare with what both started from, or it would
    /// put this text over the other one without asking.
    fn note_clashes(&self, clashes: &BTreeMap<String, Option<Oid>>) -> Result<()> {
        if clashes.is_empty() || git::target(&self.repo, ORIGIN)?.is_none() {
            return Ok(());
        }
        let mut state = LocalState::load(&self.library.dir)?;
        for (path, base) in clashes {
            state
                .undecided
                .entry(path.clone())
                .or_insert(base.map(|o| o.to_string()));
        }
        state.save(&self.library.dir)
    }

    /// Makes `to` the current state and writes in the folder what is different from the state that is now in it. What
    /// cannot be written stays pending: every look at the folder tries again.
    pub fn move_to(&self, to: Oid) -> Result<()> {
        let old = git::target(&self.repo, HEAD)?.unwrap_or(to);
        let before = git::target(&self.repo, SHOWN)
            .and_then(|s| git::files_of(&self.repo, s))
            .unwrap_or_default();
        git::point(&self.repo, HEAD, to)?;
        // It is already the current version: whoever wrote it would do it twice if this said that it is not.
        let _ = self.settle(old, &before, to);
        Ok(())
    }

    /// Takes the folder from `now` to the version `to`, and notes down what is in it at the end. `old` is the version
    /// that was current before.
    fn settle(&self, old: Oid, now: &Files, to: Oid) -> Result<Vec<Problem>> {
        let repo = &self.repo;
        let root = &self.library.dir;
        let wanted = git::files_of(repo, Some(to))?;
        let mut there = wanted.clone();
        let mut problems = Vec::new();
        let mut touched: Vec<&str> = Vec::new();
        let mut stays = |path: &String, place: &Place, oid: Option<Oid>, why| {
            match oid {
                Some(oid) => {
                    let place = place.clone();
                    there.insert(path.clone(), Known { place, oid });
                }
                None => {
                    there.remove(path);
                }
            }
            problems.push(Problem::new(path, why));
        };
        // First what goes away: it can be in the place of something else.
        for (path, known) in now.iter().filter(|(p, _)| !wanted.contains_key(*p)) {
            touched.push(path);
            unpoisoned(&self.library.stamps).remove(path);
            match self.make_way(old, path, Some(known.oid), None)? {
                Way::Free => {
                    if disk::remove(root, path).is_err() {
                        stays(path, &known.place, Some(known.oid), "not_written");
                    }
                }
                Way::Done => {}
                Way::Taken(oid, why) => stays(path, &known.place, oid, why),
            }
        }
        for (path, known) in &wanted {
            let before = now.get(path).map(|k| k.oid);
            if before == Some(known.oid) {
                continue;
            }
            touched.push(path);
            match self.make_way(old, path, before, Some(known.oid))? {
                Way::Free => {
                    let blob = repo.find_blob(known.oid)?;
                    if disk::write(root, path, blob.content()).is_err() {
                        let left = (!disk::is_gone(root, path)).then_some(before).flatten();
                        stays(path, &known.place, left, "not_written");
                    }
                }
                Way::Done => {}
                Way::Taken(oid, why) => stays(path, &known.place, oid, why),
            }
        }
        // Before saying that it is there.
        disk::flush_folders(root, touched);
        // With the note of before, the next look finds each file as it was or as it has to be, and notes it down.
        let _ = self.note_shown(to, &wanted, &there);
        Ok(problems)
    }

    /// Leaves free the place of a file: if somebody saved it since the folder was looked at, that text is kept as a
    /// version or, if it cannot be one or nobody could read it there, beside it.
    fn make_way(&self, old: Oid, path: &str, before: Option<Oid>, to: Option<Oid>) -> Result<Way> {
        let root = &self.library.dir;
        let bytes = match disk::look(root, path) {
            There::Nothing if to.is_none() => return Ok(Way::Done),
            There::Nothing => return Ok(Way::Free),
            There::NotOurs(why) => return Ok(Way::Taken(before, why)),
            There::Text(bytes) => Some(bytes),
            There::Other => None,
        };
        if let Some(bytes) = bytes {
            let oid = Oid::hash_object(ObjectType::Blob, &bytes)?;
            if Some(oid) == to {
                return Ok(Way::Done);
            }
            // A version that nobody can open would hide the work of whoever wrote it.
            let can_be_read =
                || place::understand(path).is_some_and(|place| is_understood(&place, &bytes));
            if Some(oid) == before || (can_be_read() && self.keep(old, path, &bytes)?) {
                return Ok(Way::Free);
            }
        }
        // Moved, it leaves its place free, and the person can see it.
        Ok(match disk::put_beside(root, path) {
            Ok(beside) => {
                unpoisoned(&self.library.beside).push(beside);
                Way::Free
            }
            Err(_) => Way::Taken(before, "not_written"),
        })
    }

    /// Keeps a text as one more version of `old`, that is never sent. `false`: it cannot be there.
    fn keep(&self, old: Oid, path: &str, bytes: &[u8]) -> Result<bool> {
        let repo = &self.repo;
        let under = repo.find_commit(old)?.tree_id();
        let changes = BTreeMap::from([(path.to_owned(), Some(repo.blob(bytes)?))]);
        let tree = match git::tree_with(repo, under, &changes) {
            Err(StoreError::BadLibrary(_)) => return Ok(false),
            tree => tree?,
        };
        if tree != under {
            let before = git::files_of(repo, Some(old))?;
            let message = message(&before, &changes, |_| Reason::Outside);
            let kept = git::commit(repo, Some(old), tree, &Writer::local(""), &message)?;
            git::point(repo, &format!("{KEPT}/{kept}"), kept)?;
        }
        Ok(true)
    }

    /// Notes down what is in the folder: the version itself or, if something is still to be written, a commit that has
    /// only what there is. It is a commit so that it changes at once, and is as sure in the disk as the rest.
    fn note_shown(&self, version: Oid, wanted: &Files, there: &Files) -> Result<()> {
        let repo = &self.repo;
        if there == wanted {
            return git::point(repo, SHOWN, version);
        }
        let files = there.iter().map(|(p, k)| (p.clone(), Some(k.oid)));
        let tree = git::tree_with(repo, git::empty_tree(repo)?, &files.collect())?;
        let same = git::target(repo, SHOWN)?
            .and_then(|s| repo.find_commit(s).ok())
            .is_some_and(|c| c.tree_id() == tree);
        if same {
            return Ok(());
        }
        let shown = git::commit(repo, None, tree, &Writer::local(""), ONLY_SHOWN)?;
        git::point(repo, SHOWN, shown)
    }
}

/// Whether the program can use a file with this content in this place.
fn is_understood(place: &Place, content: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(content) else {
        return false;
    };
    match place {
        Place::Manifest => Manifest::read(text).is_ok(),
        Place::Collection(_) => CollectionFile::read(text).is_ok(),
        Place::Text { path, lang } => {
            file::read(text, *lang).is_ok_and(|i| i.meta.kind == path.kind)
        }
        Place::Support { .. } => true,
    }
}

/// The message of a commit that is not a version.
pub(crate) const ONLY_SHOWN: &str = "What is in the folder";

impl crate::Library {
    /// What a file has now, reading it only if it changed.
    pub(crate) fn content(&self, repo: &git2::Repository, f: &Found) -> Content {
        if let (Some(s), Some(m)) = (unpoisoned(&self.stamps).get(&f.path), f.modified)
            && s.len == f.len
            && s.modified == m
        {
            return s.content();
        }
        let Ok(bytes) = disk::read(&self.dir, &f.path) else {
            return Content::Unknown;
        };
        self.stamp(repo, f, &bytes).unwrap_or(Content::Unknown)
    }
}
