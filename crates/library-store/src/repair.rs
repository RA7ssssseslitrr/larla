//! When what Git keeps of a library cannot be read any more: a way out that loses no text. The damaged part is put aside
//! without deleting anything, and the library starts again with the versions that can still be read, or without them, and
//! with the files of the folder, which are the truth.
//!
//! A damaged version is only a hole: the ones after it start the history again, as in a shallow copy of Git.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use git2::{Oid, Repository};
use library_core::manifest::{FORMAT, Manifest};
use library_core::place::Place;

use crate::compare::{Allowance, compare};
use crate::disk;
use crate::error::{Result, StoreError};
use crate::folder::ONLY_SHOWN;
use crate::git::{self, HEAD, KEPT, ORIGIN, SHOWN};
use crate::library::{self, FIRST, Library, Reason, Writer};
use crate::local::{self, LocalState};
use crate::names::MOVED;
use crate::pieces::Pieces;
use crate::turn;

/// How the folder with the damaged versions is called. It is not a folder of the format, so nobody looks inside.
pub(crate) const ASIDE: &str = "versions.damaged";
/// Where the library is made again. One that is still here was left by a repair that did not finish.
const BESIDE: &str = ".repairing-";
/// Inside `.git`: what was repaired and the person does not know yet. It arrives with the repaired versions, so a power
/// cut does not forget it.
const NOT_TOLD: &str = "repaired";
/// The most folders with damaged versions that there can be.
const MOST_ASIDE: usize = 1_000;

/// What [`Library::repair`] did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repaired {
    /// Where the damaged versions are now, inside the folder of the library. `None`: there was nothing left of them.
    pub aside: Option<PathBuf>,
    /// The versions could be saved, except the damaged ones and, if those do not say it any more, what was before them.
    /// If not, the library starts again with the texts that it has today.
    pub versions_kept: bool,
}

/// What could be read of the damaged versions.
#[derive(Default)]
struct Saved {
    head: Option<Oid>,
    /// What the person had already deleted, if that version is an older one.
    gone: BTreeMap<String, Option<Oid>>,
    /// Other references, with their names.
    others: Vec<(String, Oid)>,
}

impl Library {
    /// Opens a library whose versions cannot be read ([`StoreError::Damaged`]). If they can, it only opens it.
    pub fn repair(dir: &Path) -> Result<Library> {
        if !dir.is_dir() {
            return Err(StoreError::NotFound);
        }
        // Two windows that find the damage at once.
        let turn = dir.join(".repairing");
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&turn)?;
        file.lock()?;
        let result = match read_whole(dir).map_err(git::damage) {
            Ok(()) => Library::open(dir),
            Err(StoreError::Damaged(_)) => start_again(dir),
            // The disk does not answer: nothing says that it is damaged.
            Err(e) => Err(e),
        };
        drop(file);
        let _ = fs::remove_file(turn);
        result
    }

    /// What was done to open this library, if it had to be repaired and nobody has [told](Library::repair_is_told) it.
    pub fn repaired(&self) -> Option<&Repaired> {
        self.repaired.as_ref()
    }

    /// The person knows it: it is not said again the next time.
    pub fn repair_is_told(&self) {
        let _ = fs::remove_file(self.dir.join(".git").join(NOT_TOLD));
    }

    pub(crate) fn was_just_repaired(&self) -> bool {
        self.dir.join(".git").join(NOT_TOLD).exists()
    }

    /// The last step of a repair, also of one that was cut there. What is in the folder and not in the last version that
    /// could be saved is one more version. If it cannot be now, every look at the library tries again.
    pub(crate) fn after_a_repair(mut self) -> Library {
        if let Ok(note) = fs::read_to_string(self.dir.join(".git").join(NOT_TOLD)) {
            let (kept, aside) = note.split_once(' ').unwrap_or((&note, ""));
            self.repaired = Some(Repaired {
                aside: (!aside.is_empty()).then(|| self.dir.join(aside)),
                versions_kept: kept == "true",
            });
            let _ = self.hold().and_then(|held| held.absorb());
        }
        self
    }
}

/// Reads everything that the library keeps.
fn read_whole(dir: &Path) -> Result<()> {
    let (repo, _) = git::current(dir)?;
    let mut pieces = Pieces::of(&repo);
    for name in [HEAD, ORIGIN] {
        if let Some(version) = git::target(&repo, name)? {
            pieces.go_back(version);
        }
    }
    for kept in repo.references_glob(&format!("{KEPT}/*"))? {
        if let Some(version) = kept?.target() {
            pieces.go_back(version);
        }
    }
    match pieces.disk.take() {
        Some(e) => Err(e),
        None if pieces.are_whole() => Ok(()),
        None => Err(StoreError::Damaged("a version cannot be read".into())),
    }
}

fn start_again(dir: &Path) -> Result<Library> {
    let here = dir.join(".git");
    // If this was interrupted after putting it aside, it goes on from there.
    let was_here = fs::symlink_metadata(&here).is_ok();
    let old = if was_here {
        Some(here.clone())
    } else {
        last_aside(dir).map(|n| aside(dir, n))
    };
    // An old version can be damaged while the library is in use: nobody writes in what is being copied.
    let mut turn = was_here.then(|| turn::wait(&here).ok()).flatten();

    // Only one repairs at a time, so nobody is using them.
    for entry in fs::read_dir(dir)?.flatten() {
        if entry.file_name().to_string_lossy().starts_with(BESIDE) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
    let beside = tempfile::Builder::new().prefix(BESIDE).tempdir_in(dir)?;
    let saved = {
        let repo = git::init(beside.path())?;
        match &old {
            Some(old) => save(dir, old, &repo, beside.path())?,
            None => Saved::default(),
        }
    };
    let versions_kept = saved.head.is_some();
    {
        // Opened again, it only has what was saved.
        let repo = git::open(beside.path())?;
        let head = match saved.head {
            Some(head) => without(&repo, head, &saved.gone)?,
            None => first_version(&repo, dir)?,
        };
        for (name, oid) in &saved.others {
            git::point(&repo, name, *oid)?;
        }
        git::point(&repo, HEAD, head)?;
    }
    let new = beside.path().join(".git");
    let aside = if was_here { Some(free_name(dir)?) } else { old };
    let name = aside.as_deref().and_then(Path::file_name);
    let name = name.unwrap_or_default().to_string_lossy();
    let note = format!("{versions_kept} {name}");
    disk::write_whole(&new.join(NOT_TOLD), note.as_bytes())?;
    disk::flush_folder(&new);

    if cfg!(windows) {
        // It does not move a folder where a file is open.
        drop(turn.take());
    }
    if let Some(aside) = aside.as_deref().filter(|_| was_here) {
        disk::put_in_place(&here, aside)?;
    }
    let opened = disk::put_in_place(&new, &here)
        .map_err(StoreError::from)
        .and_then(|()| Library::open(dir));
    match opened {
        Ok(library) => {
            disk::flush_folder(dir);
            Ok(library)
        }
        // Whatever closes it is not the damage. It stays as it was: if not, each try would leave one more copy.
        Err(e) => {
            let _ = disk::put_in_place(&here, &new);
            if let Some(aside) = aside.filter(|_| was_here) {
                disk::put_in_place(&aside, &here)?;
            }
            Err(e)
        }
    }
}

fn aside(dir: &Path, n: usize) -> PathBuf {
    match n {
        1 => dir.join(ASIDE),
        n => dir.join(format!("{ASIDE}-{n}")),
    }
}

/// The number of the last ones that were left aside. The person can have removed any of them.
fn last_aside(dir: &Path) -> Option<usize> {
    let is_free = |n| matches!(fs::symlink_metadata(aside(dir, n)), Err(e) if e.kind() == ErrorKind::NotFound);
    (1..=MOST_ASIDE).rev().find(|n| !is_free(*n))
}

fn free_name(dir: &Path) -> Result<PathBuf> {
    match last_aside(dir).unwrap_or(0) + 1 {
        n if n > MOST_ASIDE => Err(StoreError::AlreadyExists),
        n => Ok(aside(dir, n)),
    }
}

/// A version without some files that were deleted later.
fn without(repo: &Repository, version: Oid, gone: &BTreeMap<String, Option<Oid>>) -> Result<Oid> {
    let before = repo.find_commit(version)?.tree_id();
    let tree = git::tree_with(repo, before, gone)?;
    if tree == before {
        return Ok(version);
    }
    let files = git::files_of(repo, Some(version))?;
    let message = library::message(&files, gone, |_| Reason::Deleted);
    git::commit(repo, Some(version), tree, &Writer::local(""), &message)
}

/// The library starts with its own description, or with the name of its folder.
fn first_version(repo: &Repository, dir: &Path) -> Result<Oid> {
    let here = disk::read(dir, "library.yaml")
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .filter(|t| Manifest::read(t).is_ok());
    let manifest = here.unwrap_or_else(|| {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        Manifest {
            format: FORMAT,
            id: name.clone().into_owned(),
            name: name.into_owned(),
            description: String::new(),
            color: String::new(),
        }
        .write()
    });
    let blob = repo.blob(manifest.as_bytes())?;
    let changes = [(Place::Manifest.file(), Some(blob))].into();
    let tree = git::tree_with(repo, git::empty_tree(repo)?, &changes)?;
    git::commit(repo, None, tree, &Writer::local(""), FIRST)
}

/// Copies to a new repository what can be read of the old one, whose configuration and references can be damaged too:
/// only its pieces are given to Git, which checks each one, and the rest is read by hand.
fn save(dir: &Path, old: &Path, repo: &Repository, to: &Path) -> Result<Saved> {
    // If this fails nothing of it can be read, and the notes are saved all the same.
    if let Some(pieces) = old.join("objects").to_str() {
        let _ = repo.odb()?.add_disk_alternate(pieces);
    }
    let mut pieces = Pieces::of(repo);
    mend(dir, to, &mut pieces)?;
    let references = references(old);
    let noted = last_versions(old, references.get(HEAD).copied());
    // The last hope, if the notes are damaged too: what is in the folder is usually the current version.
    let shown = references.get(SHOWN).copied().filter(|oid| {
        repo.find_commit(*oid)
            .is_ok_and(|c| c.message() != Ok(ONLY_SHOWN))
    });
    let mut tries = noted.iter().copied().chain(shown);
    let mut saved = Saved {
        head: tries.find(|v| pieces.is_good(*v)),
        ..Saved::default()
    };
    if let Some(head) = saved.head {
        saved.gone = gone_since(repo, head, &noted);
        pieces.go_back(head);
    }
    let of = |group: &str| {
        let group = format!("{group}/");
        let all = references.iter();
        all.filter(move |(name, _)| name.starts_with(&group))
    };
    let mut others: Vec<_> = references.get_key_value(ORIGIN).into_iter().collect();
    others.extend(of(KEPT));
    // What could not be written in the folder is only known beside the version that it had to show. With an older one,
    // the folder is right.
    if saved.head.is_some() && saved.head.as_ref() == references.get(HEAD) {
        others.extend(references.get_key_value(SHOWN));
    }
    for (name, version) in others {
        pieces.go_back(*version);
        if pieces.is_good(*version) {
            saved.others.push((name.clone(), *version));
        }
    }
    // A version that cannot be read does not say which one was before it, and the notes do.
    for version in noted {
        if !pieces.went_by(version) && pieces.is_good(version) {
            pieces.left.insert(version);
            pieces.go_back(version);
        }
    }
    for version in &pieces.left {
        saved.others.push((format!("{KEPT}/{version}"), *version));
    }
    for (name, version) in of(MOVED) {
        if pieces.went_by(*version) && pieces.is_good(*version) {
            saved.others.push((name.clone(), *version));
        }
    }
    if let Some(state) = save_notes(old, &saved, &mut pieces, to)? {
        state.save(to)?;
    }
    git::cut_history(&to.join(".git"), &pieces.cut)?;

    let mut pack = repo.packbuilder()?;
    for piece in pieces.to_copy() {
        pack.insert_object(piece, None)?;
    }
    if pack.object_count() > 0 {
        pack.write(&repo.path().join("objects/pack"), 0)?;
    }
    Ok(saved)
}

/// Many versions have the texts that are now in the folder, and the same lists of files. If one of those pieces was
/// damaged, this is a good copy.
fn mend(dir: &Path, to: &Path, pieces: &mut Pieces) -> Result<()> {
    // Apart from the damaged ones: Git writes nothing that seems to be there.
    let apart = tempfile::tempdir_in(to)?;
    let copy = Repository::init_bare(apart.path())?;
    let mut files = BTreeMap::new();
    for found in disk::scan(dir, |_| false)?.found {
        if let Ok(bytes) = disk::read(dir, &found.path)
            && std::str::from_utf8(&bytes).is_ok()
        {
            files.insert(found.path, Some(copy.blob(&bytes)?));
        }
    }
    git::tree_with(&copy, git::empty_tree(&copy)?, &files)?;
    let copies = copy.odb()?;
    let mut all = Vec::new();
    copies.foreach(|piece| {
        all.push(*piece);
        true
    })?;
    let clean = git::open(to)?;
    for piece in all {
        if !pieces.is_good(piece) {
            let good = copies.read(piece)?;
            clean.odb()?.write(good.kind(), good.data())?;
            pieces.is_mended(piece);
        }
    }
    Ok(())
}

/// The files that a version has and a later one does not. The list of files of that one can be read although one of its
/// texts cannot.
fn gone_since(repo: &Repository, version: Oid, noted: &[Oid]) -> BTreeMap<String, Option<Oid>> {
    let list = |version: Oid| repo.find_commit(version).ok().map(|c| c.tree_id());
    let mut later = noted.iter().take_while(|v| **v != version);
    let changed = later.find_map(|later| {
        let mut allowance = Allowance::for_history();
        compare(repo, list(version), Some(list(*later)?), &mut allowance).ok()?
    });
    let files = changed.map(|c| c.files).unwrap_or_default().into_iter();
    files
        .filter(|(_, _, now)| now.is_none())
        .map(|(path, _, _)| (path, None))
        .collect()
}

/// Where each reference points. They are read by hand: Git gives none if one is damaged.
fn references(old: &Path) -> BTreeMap<String, Oid> {
    let id = |text: &str| {
        let oid = text.trim().parse::<Oid>().ok();
        oid.filter(|oid| !oid.is_zero())
    };
    // Any other program of Git that opens the folder can put them together in one file.
    let together = fs::read_to_string(old.join("packed-refs")).unwrap_or_default();
    let mut found: BTreeMap<String, Oid> = together
        .lines()
        .filter_map(|line| line.split_once(' '))
        .filter_map(|(oid, name)| Some((name.to_owned(), id(oid)?)))
        .collect();
    let mut alone = [HEAD, ORIGIN, SHOWN].map(str::to_owned).to_vec();
    for group in [KEPT, MOVED] {
        let entries = fs::read_dir(old.join(group)).into_iter().flatten();
        let names = entries.flatten().map(|e| e.file_name());
        alone.extend(names.map(|name| format!("{group}/{}", name.to_string_lossy())));
    }
    for name in alone.into_iter().filter(|name| !name.ends_with(".lock")) {
        let file = old.join(&name);
        if fs::symlink_metadata(&file).is_ok() {
            // It is the newest one. If it is damaged, nobody knows where it pointed.
            found.remove(&name);
            let text = fs::read_to_string(file).unwrap_or_default();
            found.extend(id(&text).map(|oid| (name, oid)));
        }
    }
    found
}

/// What this computer remembered of the library, with the texts that what waits for a decision is compared with. `None`:
/// nothing was remembered.
fn save_notes(
    old: &Path,
    saved: &Saved,
    pieces: &mut Pieces,
    to: &Path,
) -> Result<Option<LocalState>> {
    let mut state = match fs::copy(old.join(local::FILE), to.join(".git").join(local::FILE)) {
        Ok(_) => LocalState::load(to)?,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        // Something was perhaps waiting, and nobody knows what.
        Err(_) => LocalState {
            unsure: true,
            ..LocalState::default()
        },
    };
    // It was shared, and what the others had can not be known: what is different is not always a change of this person.
    if state.branch.is_some() && !saved.others.iter().any(|(name, _)| name == ORIGIN) {
        state.unsure = true;
    }
    for base in state.undecided.values_mut() {
        match base.as_deref().and_then(|b| Oid::from_str(b).ok()) {
            Some(oid) if pieces.is_good(oid) => {}
            // Without what both started from, two different texts are always asked.
            Some(_) => *base = Some(local::UNKNOWN.to_owned()),
            None => {}
        }
    }
    Ok(Some(state))
}

/// The versions that the library had, the last one first: Git notes down every change of a branch.
fn last_versions(old: &Path, head: Option<Oid>) -> Vec<Oid> {
    let notes = fs::read(old.join("logs").join(HEAD)).unwrap_or_default();
    let notes = String::from_utf8_lossy(&notes);
    let noted = notes.lines().rev().flat_map(|line| {
        let mut ids = line.split(' ').map(|id| id.parse::<Oid>().ok());
        let (before, after) = (ids.next().flatten(), ids.next().flatten());
        [after, before].into_iter().flatten()
    });
    let mut seen = BTreeSet::new();
    head.into_iter()
        .chain(noted)
        .filter(|oid| !oid.is_zero() && seen.insert(*oid))
        .collect()
}
