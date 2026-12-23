//! One library on this computer.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::{self, File};
use std::ops::Bound;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use git2::{ObjectType, Oid, Repository};
use library_core::file::{self, MAX_FILE};
use library_core::manifest::{CollectionFile, FORMAT, Manifest};
use library_core::place::{self, Place};
use library_core::{ItemKind, ItemPath, ItemText, Lang};

use crate::apart;
use crate::disk::{self, Found};
use crate::error::{Result, StoreError};
use crate::folder::Content;
use crate::git::{self, Files, HEAD, Known};
use crate::history;
use crate::names::{self, Move};
use crate::repair::Repaired;
use crate::turn;

/// The name in the versions of whoever has not said theirs, because Git asks for one. It is never shown: see
/// `history::author`.
pub(crate) const NOBODY: &str = "Someone";
/// The address of whoever has no account. Git asks for one too, and this one cannot exist (RFC 2606).
pub(crate) const NOWHERE: &str = "local@computer.invalid";

/// Who signs what is written. The address is never the real one of the person: see [`Writer::local`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Writer {
    pub name: String,
    pub email: String,
}

impl Writer {
    /// Without an account there is no address.
    pub fn local(name: &str) -> Self {
        Writer {
            name: name.to_owned(),
            email: NOWHERE.into(),
        }
    }

    pub(crate) fn signature(&self) -> Result<git2::Signature<'static>> {
        let clean = |s: &str| {
            let s: String = s
                .chars()
                .filter(|c| !c.is_control() && !matches!(c, '<' | '>'))
                .take(100)
                .collect();
            s.trim().to_owned()
        };
        let name = clean(&self.name);
        let email = clean(&self.email);
        let name = if name.is_empty() { NOBODY } else { &name };
        let email = if email.is_empty() { NOWHERE } else { &email };
        Ok(git2::Signature::new(
            name,
            email,
            &git2::Time::new(now(), 0),
        )?)
    }
}

pub(crate) fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// The message of the first version of every library.
pub(crate) const FIRST: &str = "Start the library";

/// Why a version exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reason {
    Created,
    Edited,
    Restored,
    Imported,
    Synced,
    /// Changed with another program.
    Outside,
    /// Written by an AI through the connector.
    Ai,
    Deleted,
}

impl Reason {
    pub const ALL: [Reason; 8] = [
        Reason::Created,
        Reason::Edited,
        Reason::Restored,
        Reason::Imported,
        Reason::Synced,
        Reason::Outside,
        Reason::Ai,
        Reason::Deleted,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Reason::Created => "created",
            Reason::Edited => "edited",
            Reason::Restored => "restored",
            Reason::Imported => "imported",
            Reason::Synced => "synced",
            Reason::Outside => "outside",
            Reason::Ai => "ai",
            Reason::Deleted => "deleted",
        }
    }
}

impl FromStr for Reason {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        Reason::ALL.into_iter().find(|r| r.as_str() == s).ok_or(())
    }
}

/// A file that was left out, and why: `link`, `unsafe_path`, `not_known`, `too_big`, `not_text`, `unreadable`,
/// `same_name`, `too_many` (`path` is how many), or `not_written`: it is in the library but not in the folder.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Problem {
    pub path: String,
    pub reason: &'static str,
}

impl Problem {
    pub fn new(path: impl Into<String>, reason: &'static str) -> Self {
        Problem {
            path: path.into(),
            reason,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StoredText {
    pub item: ItemText,
    /// Path inside the library.
    pub file: String,
    /// Unix seconds of its last version.
    pub updated_at: i64,
    oid: Oid,
}

impl StoredText {
    /// Two texts with the same one are equal, letter by letter.
    pub fn content_id(&self) -> String {
        self.oid.to_string()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoredItem {
    /// One per language, in the order of [`Lang::ALL`]; never empty.
    pub texts: Vec<StoredText>,
    /// Support files of a skill, relative to its folder. Only those that are text.
    pub support: Vec<String>,
}

impl StoredItem {
    pub fn text(&self, lang: Lang) -> Option<&StoredText> {
        self.texts.iter().find(|t| t.item.lang == lang)
    }

    /// In the wanted language or, if it is not written in it, in English or in the first one.
    pub fn best(&self, wanted: Option<Lang>) -> &StoredText {
        wanted
            .and_then(|l| self.text(l))
            .or_else(|| self.text(Lang::En))
            .unwrap_or_else(|| &self.texts[0])
    }
}

/// Everything a library has at one moment.
#[derive(Clone, Debug)]
pub struct Snapshot {
    /// Identifies this exact state.
    pub head: String,
    pub manifest: Manifest,
    pub items: BTreeMap<ItemPath, StoredItem>,
    pub collections: BTreeMap<String, CollectionFile>,
    /// Files that could not be used.
    pub problems: Vec<Problem>,
    /// What is only in the folder, and in none of the versions.
    pub apart: BTreeSet<String>,
}

/// A file as it was the last time it was read, so as not to read it again.
#[derive(Clone, Copy)]
pub(crate) struct Stamp {
    pub len: u64,
    pub modified: SystemTime,
    /// `None`: it is not text.
    oid: Option<Oid>,
}

impl Stamp {
    pub fn content(&self) -> Content {
        self.oid.map_or(Content::NotText, Content::Text)
    }
}

type Dates = Option<(Oid, HashMap<String, i64>)>;

pub struct Library {
    pub(crate) dir: PathBuf,
    pub(crate) stamps: Mutex<HashMap<String, Stamp>>,
    dates: Mutex<Dates>,
    /// Whether each support file is text.
    texts: Mutex<HashMap<Oid, bool>>,
    pub(crate) beside: Mutex<Vec<String>>,
    pub(crate) repaired: Option<Repaired>,
    past_is_damaged: AtomicBool,
    closed: AtomicBool,
}

/// Nobody else (another window, the connector for AIs) writes in the library while this exists.
pub(crate) struct Held<'a> {
    _turn: File,
    pub repo: Repository,
    pub library: &'a Library,
}

pub(crate) fn unpoisoned<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Library {
    pub(crate) fn at(dir: &Path) -> Library {
        Library {
            dir: dir.to_path_buf(),
            stamps: Mutex::default(),
            dates: Mutex::default(),
            texts: Mutex::default(),
            beside: Mutex::default(),
            repaired: None,
            past_is_damaged: AtomicBool::new(false),
            closed: AtomicBool::new(false),
        }
    }

    /// Makes a new library in a folder that does not exist yet or is empty: whole, or nothing.
    pub fn create(dir: &Path, manifest: &Manifest, who: &Writer) -> Result<Library> {
        match fs::read_dir(dir).map(|mut inside| inside.next().is_some()) {
            Ok(true) => return Err(StoreError::AlreadyExists),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        let above = dir.parent().ok_or(StoreError::Invalid("path"))?;
        fs::create_dir_all(above)?;
        let beside = tempfile::Builder::new()
            .prefix(".making-")
            .tempdir_in(above)?;
        {
            let library = Library::at(beside.path());
            let held = library.hold_repo(git::init(beside.path())?)?;
            let blob = held.repo.blob(manifest.write().as_bytes())?;
            let changes = BTreeMap::from([(Place::Manifest.file(), Some(blob))]);
            let tree = git::tree_with(&held.repo, git::empty_tree(&held.repo)?, &changes)?;
            let first = git::commit(&held.repo, None, tree, who, FIRST)?;
            held.move_to(first)?;
        }
        // Windows does not put a folder in the place of another one, not even of an empty one.
        match fs::remove_dir(dir) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        fs::rename(beside.path(), dir)?;
        // The folder has another name now: there is nothing to clean.
        let _ = beside.keep();
        disk::flush_folder(above);
        Ok(Library::at(dir))
    }

    /// Opens a library. [`StoreError::Damaged`]: its versions cannot be read, and [`Library::repair`] can start again.
    pub fn open(dir: &Path) -> Result<Library> {
        if !dir.is_dir() {
            return Err(StoreError::NotFound);
        }
        match git::current(dir).map_err(git::damage) {
            // An empty folder, or one with other things, is not a damaged library.
            Err(StoreError::Damaged(_)) if !dir.join(".git").exists() && !disk::has_files(dir) => {
                return Err(StoreError::NotFound);
            }
            current => current?,
        };
        disk::clean(&dir.join(".git"));
        Ok(Library::at(dir).after_a_repair())
    }

    /// Files that somebody changed with another program, that could not be a version (too big, or not a text) and that
    /// were in the place of another text: they are in the folder with these names. Each one is told once.
    pub fn take_beside(&self) -> Vec<String> {
        std::mem::take(&mut unpoisoned(&self.beside))
    }

    /// An older version could not be read. What the library has today is fine, and [`Library::repair`] puts the rest in
    /// order.
    pub fn is_the_past_damaged(&self) -> bool {
        self.past_is_damaged.load(Ordering::Relaxed)
    }

    pub(crate) fn the_past_is_damaged(&self) {
        self.past_is_damaged.store(true, Ordering::Relaxed);
    }

    /// Its folder is about to go away. Waits for whoever is writing in it; what comes after with this library finds
    /// nothing, and does not make the folder again.
    pub fn close(&self) {
        let _held = self.hold();
        self.closed.store(true, Ordering::Relaxed);
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Where the file of a place is on the disk.
    pub fn path_of(&self, file: &str) -> Option<PathBuf> {
        place::understand(file).map(|p| self.dir.join(p.file()))
    }

    pub(crate) fn hold(&self) -> Result<Held<'_>> {
        let turn = turn::wait(&self.dir.join(".git"));
        // After the turn: whoever had it can have put other versions here, with a repair.
        let repo = git::open(&self.dir).map_err(git::damage)?;
        self.held(turn?, repo)
    }

    /// The same for one that was just made, before anybody else knows it.
    pub(crate) fn hold_repo(&self, repo: Repository) -> Result<Held<'_>> {
        self.held(turn::wait(&self.dir.join(".git"))?, repo)
    }

    fn held(&self, turn: File, repo: Repository) -> Result<Held<'_>> {
        if self.closed.load(Ordering::Relaxed) {
            return Err(StoreError::NotFound);
        }
        git::drop_locks(&self.dir.join(".git"));
        Ok(Held {
            _turn: turn,
            repo,
            library: self,
        })
    }

    /// Identifies the current state without reading it, to know if somebody else wrote.
    pub fn head(&self) -> Result<String> {
        let repo = git::open(&self.dir)?;
        Ok(git::target(&repo, HEAD)?
            .map(|o| o.to_string())
            .unwrap_or_default())
    }

    /// Reads the library. What was changed with other programs becomes a version first. `before` saves reading again
    /// what did not change.
    pub fn read(&self, before: Option<&Snapshot>) -> Result<Snapshot> {
        let held = self.hold()?;
        let mut problems = held.absorb()?;
        let apart = apart::paths(&self.dir, &problems);
        let head = held.head()?;
        if let Some(b) = before
            .filter(|b| b.head == head.to_string() && b.problems.is_empty() && problems.is_empty())
        {
            return Ok(Snapshot { apart, ..b.clone() });
        }
        let (files, left_out) = git::files(&held.repo, &held.repo.find_commit(head)?.tree()?)?;
        problems.extend(left_out);
        let dates = held.dates(head);

        let known: HashMap<Oid, &StoredText> = before
            .iter()
            .flat_map(|b| b.items.values())
            .flat_map(|i| &i.texts)
            .map(|t| (t.oid, t))
            .collect();
        let mut items: BTreeMap<ItemPath, StoredItem> = BTreeMap::new();
        let mut collections = BTreeMap::new();
        let mut manifest = None;
        for (path, Known { place, oid }) in files {
            let read = || match git::text(&held.repo, oid) {
                Err(e @ StoreError::Internal(_)) => Err(git::damage(e)),
                text => text,
            };
            match place {
                Place::Manifest => match read().ok().and_then(|t| Manifest::read(&t).ok()) {
                    Some(m) if m.format > FORMAT => {
                        return Err(StoreError::BadLibrary(
                            "it needs a newer version of the program".into(),
                        ));
                    }
                    Some(m) => manifest = Some(m),
                    None => problems.push(Problem::new(path, "unreadable")),
                },
                Place::Collection(slug) => {
                    match read().ok().and_then(|t| CollectionFile::read(&t).ok()) {
                        Some(c) => {
                            collections.insert(slug, c);
                        }
                        None => problems.push(Problem::new(path, "unreadable")),
                    }
                }
                Place::Support { path: item, file } => {
                    if self.is_text(&held.repo, oid)? {
                        items.entry(item).or_default().support.push(file);
                    } else {
                        problems.push(Problem::new(path, "not_text"));
                    }
                }
                Place::Text { path: item, lang } => {
                    let updated_at = dates.get(&path).copied();
                    let updated_at = updated_at.unwrap_or_else(|| disk::date(&self.dir, &path));
                    let text = match known.get(&oid).filter(|t| t.file == path) {
                        Some(t) => Ok(t.item.clone()),
                        None => read().and_then(|t| {
                            file::read(&t, lang).map_err(|e| StoreError::BadLibrary(e.to_string()))
                        }),
                    };
                    match text {
                        // The folder says what it is; a front matter that says something else is a mistake.
                        Ok(text) if text.meta.kind == item.kind => {
                            let entry = items.entry(item).or_default();
                            if entry.text(text.lang).is_none() {
                                entry.texts.push(StoredText {
                                    item: text,
                                    file: path,
                                    updated_at,
                                    oid,
                                });
                            }
                        }
                        Err(e @ StoreError::Damaged(_)) => return Err(e),
                        _ => problems.push(Problem::new(path, "unreadable")),
                    }
                }
            }
        }
        items.retain(|_, i| !i.texts.is_empty());
        for item in items.values_mut() {
            item.texts.sort_by_key(|t| t.item.lang);
        }
        let manifest = manifest.unwrap_or_else(|| Manifest {
            format: FORMAT,
            id: String::new(),
            name: self
                .dir
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            description: String::new(),
            color: String::new(),
        });
        problems.sort();
        problems.dedup();
        Ok(Snapshot {
            head: head.to_string(),
            manifest,
            items,
            collections,
            problems,
            apart,
        })
    }

    /// The text of a support file of a skill.
    pub fn support_file(&self, item: &ItemPath, file: &str) -> Result<String> {
        let path = Place::Support {
            path: item.clone(),
            file: file.to_owned(),
        }
        .file();
        if !matches!(place::understand(&path), Some(Place::Support { .. })) {
            return Err(StoreError::Invalid("file"));
        }
        let held = self.hold()?;
        let files = git::files_of(&held.repo, Some(held.head()?))?;
        git::text(
            &held.repo,
            files.get(&path).ok_or(StoreError::NotFound)?.oid,
        )
    }

    /// Changes the library: all that `f` asks for, or nothing. While it runs nobody else can write, so what `f` reads is
    /// what will be changed.
    pub fn edit<T>(
        &self,
        who: &Writer,
        reason: Reason,
        f: impl FnOnce(&mut Draft) -> Result<T>,
    ) -> Result<T> {
        let held = self.hold()?;
        held.absorb()?;
        let head = held.head()?;
        let commit = held.repo.find_commit(head)?;
        let mut draft = Draft::over(&held.repo, git::files(&held.repo, &commit.tree()?)?.0);
        draft.held = Some(&held);
        let result = f(&mut draft)?;
        let moved = std::mem::take(&mut draft.moved);
        let (files, changes) = draft.finish();
        if changes.is_empty() {
            return Ok(result);
        }
        let tree = git::tree_with(&held.repo, commit.tree_id(), &changes)?;
        let message = message_with(&files, &changes, |_| reason, &moved);
        let new = git::commit(&held.repo, Some(head), tree, who, &message)?;
        names::remember(&held.repo, new, &moved)?;
        held.move_to(new)?;
        Ok(result)
    }
}

/// The message of a version: a sentence and, below, why each item changed.
pub(crate) fn message(
    before: &Files,
    changes: &BTreeMap<String, Option<Oid>>,
    reason: impl Fn(&str) -> Reason,
) -> String {
    message_with(before, changes, reason, &[])
}

/// The same, with the items that only changed their name.
fn message_with(
    before: &Files,
    changes: &BTreeMap<String, Option<Oid>>,
    reason: impl Fn(&str) -> Reason,
    moved: &[Move],
) -> String {
    let moved: Vec<_> = moved
        .iter()
        .map(|(from, to)| (from.to_string(), to.to_string()))
        .collect();
    let mut items: BTreeMap<String, Reason> = BTreeMap::new();
    for (path, to) in changes {
        let what = history::subject(path);
        if moved.iter().any(|(from, _)| *from == what) {
            continue;
        }
        if moved.iter().any(|(_, to)| *to == what) {
            items.insert(what, reason(path));
            continue;
        }
        let why = match (before.contains_key(path), to) {
            (true, None) => Reason::Deleted,
            (false, Some(_)) if reason(path) == Reason::Edited => Reason::Created,
            _ => reason(path),
        };
        // An item with several files is deleted only if none of them stays.
        let entry = items.entry(what).or_insert(why);
        if *entry == Reason::Deleted {
            *entry = why;
        }
    }
    let mut text = match items.iter().next() {
        Some((one, _)) if items.len() == 1 => format!("Change {one}\n\n"),
        _ => format!("Change {} items\n\n", items.len()),
    };
    // A first import can have thousands: beyond this, the reason is the one of the whole.
    for (what, why) in items.iter().take(2_000) {
        text.push_str(&format!("Item: {} {what}\n", why.as_str()));
    }
    for (from, to) in moved {
        text.push_str(&format!("Moved: {from} {to}\n"));
    }
    text
}

impl Held<'_> {
    /// When each file changed for the last time, as far as it is known.
    fn dates(&self, head: Oid) -> HashMap<String, i64> {
        let mut cache = unpoisoned(&self.library.dates);
        match history::dates(&self.repo, head, cache.take()) {
            Ok(dates) => {
                *cache = Some((head, dates.clone()));
                dates
            }
            Err(_) => {
                self.library.the_past_is_damaged();
                HashMap::new()
            }
        }
    }
}

impl Library {
    fn is_text(&self, repo: &Repository, oid: Oid) -> Result<bool> {
        let mut texts = unpoisoned(&self.texts);
        if let Some(known) = texts.get(&oid) {
            return Ok(*known);
        }
        let is_text = git::is_text(repo, oid).map_err(git::damage)?;
        texts.insert(oid, is_text);
        Ok(is_text)
    }

    /// Keeps the content of a file in the repository and remembers it, so as not to read it again while it does not
    /// change.
    pub(crate) fn stamp(&self, repo: &Repository, f: &Found, bytes: &[u8]) -> Result<Content> {
        // Everything in the format is text. What is not does not enter in the versions, so it is never sent.
        let oid = match std::str::from_utf8(bytes) {
            Ok(_) => Some(Oid::hash_object(ObjectType::Blob, bytes)?),
            Err(_) => None,
        };
        if let Some(oid) = oid
            && !repo.odb()?.exists(oid)
        {
            repo.blob(bytes)?;
        }
        // Clocks of disks are coarse: a file written right now could change again without its date changing.
        let stamp = Stamp {
            len: f.len,
            modified: f.modified.unwrap_or_else(SystemTime::now),
            oid,
        };
        if f.modified
            .is_some_and(|m| m.elapsed().is_ok_and(|e| e > Duration::from_secs(3)))
        {
            unpoisoned(&self.stamps).insert(f.path.clone(), stamp);
        }
        Ok(stamp.content())
    }
}

/// The changes of [`Library::edit`] while they are being prepared.
pub struct Draft<'a> {
    pub(crate) repo: &'a Repository,
    /// `None`: it is not of a library of this computer.
    pub(crate) held: Option<&'a Held<'a>>,
    pub(crate) files: Files,
    pub(crate) changes: BTreeMap<String, Option<Oid>>,
    /// Items that got another name: see [`Draft::follow_title`].
    pub(crate) moved: Vec<Move>,
    /// The last place that was free for each name: many notes can have the same title.
    numbers: RefCell<BTreeMap<ItemPath, u32>>,
    /// The names of the files of the skills where something was written: there can be thousands. They are forgotten when
    /// a file changes in any other way.
    pub(crate) names: HashMap<ItemPath, place::Names>,
}

impl<'a> Draft<'a> {
    pub(crate) fn over(repo: &'a Repository, files: Files) -> Self {
        Draft {
            repo,
            held: None,
            files,
            changes: BTreeMap::new(),
            numbers: RefCell::default(),
            names: HashMap::new(),
            moved: Vec::new(),
        }
    }

    /// The files as they were, and what really changes in them.
    pub(crate) fn finish(self) -> (Files, BTreeMap<String, Option<Oid>>) {
        let Draft {
            files, mut changes, ..
        } = self;
        changes.retain(|path, to| files.get(path).map(|k| k.oid) != *to);
        (files, changes)
    }

    pub(crate) fn oid(&self, path: &str) -> Option<Oid> {
        match self.changes.get(path) {
            Some(change) => *change,
            None => self.files.get(path).map(|k| k.oid),
        }
    }

    /// The paths of the files of an item, as they are now.
    pub fn paths(&self, item: &ItemPath) -> Vec<String> {
        // `skills/voice/…` or `prompts/voice.…`: they are together, so there is no need to look at the rest.
        let end = if item.kind == ItemKind::Skill {
            '/'
        } else {
            '.'
        };
        let start = format!("{item}{end}");
        let mut all: BTreeSet<&String> = BTreeSet::new();
        all.extend(under(&self.files, &start));
        all.extend(under(&self.changes, &start));
        all.into_iter()
            .filter(|p| self.oid(p).is_some())
            .cloned()
            .collect()
    }

    pub fn exists(&self, item: &ItemPath) -> bool {
        !self.paths(item).is_empty()
    }

    /// The texts of an item, in every language that can be read.
    pub fn texts(&self, item: &ItemPath) -> Result<Vec<ItemText>> {
        let mut texts = Vec::new();
        for path in self.paths(item) {
            if let (Some(Place::Text { lang, .. }), Some(oid)) =
                (place::understand(&path), self.oid(&path))
                && let Ok(text) = git::text(self.repo, oid).and_then(|t| {
                    file::read(&t, lang).map_err(|e| StoreError::BadLibrary(e.to_string()))
                })
            {
                texts.push(text);
            }
        }
        texts.sort_by_key(|t| t.lang);
        Ok(texts)
    }

    pub fn text(&self, item: &ItemPath, lang: Lang) -> Result<Option<ItemText>> {
        Ok(self.texts(item)?.into_iter().find(|t| t.lang == lang))
    }

    /// Support files of a skill with their content. Those that are not text are not part of it.
    pub fn support(&self, item: &ItemPath) -> Result<Vec<(String, String)>> {
        let mut found = Vec::new();
        for path in self.paths(item) {
            if let (Some(Place::Support { file, .. }), Some(oid)) =
                (place::understand(&path), self.oid(&path))
                && git::is_text(self.repo, oid)?
            {
                found.push((file, git::text(self.repo, oid)?));
            }
        }
        Ok(found)
    }

    /// A place for a new item: the wanted name or, if it is taken, the same with a number.
    pub fn free_place(&self, kind: ItemKind, title: &str) -> ItemPath {
        self.free_place_except(kind, title, &HashSet::new())
    }

    /// The same for a skill that comes with these support files: under a long name, the path of one could be too long for
    /// the format. The name is as long as they allow.
    pub fn free_place_with(&self, kind: ItemKind, title: &str, files: &[&str]) -> ItemPath {
        let slug = place::slug_from(title);
        let fits = |path: &ItemPath| {
            files.iter().all(|file| {
                let path = path.clone();
                let file = (*file).to_owned();
                place::understand(&Place::Support { path, file }.file()).is_some()
            })
        };
        (1..=slug.len())
            .rev()
            .filter_map(|len| slug.get(..len))
            .map(|short| self.free_place(kind, short))
            .find(fits)
            .unwrap_or_else(|| self.free_place(kind, title))
    }

    pub(crate) fn free_place_except(
        &self,
        kind: ItemKind,
        title: &str,
        not: &HashSet<ItemPath>,
    ) -> ItemPath {
        let wanted = ItemPath {
            kind,
            slug: place::slug_from(title),
        };
        let from = self.numbers.borrow().get(&wanted).copied().unwrap_or(1);
        let (place, number) = free_from(from, &wanted, |p| self.exists(p) || not.contains(p));
        self.numbers.borrow_mut().insert(wanted, number);
        place
    }

    /// Writes an item in the language that it says.
    pub fn put(&mut self, item: &ItemPath, text: &ItemText) -> Result<()> {
        if text.meta.kind != item.kind {
            return Err(StoreError::Invalid("type"));
        }
        let mut text = text.clone();
        let place = if item.kind == ItemKind::Skill {
            // `SKILL.md` is the first language that the skill was written in.
            let main = Place::Text {
                path: item.clone(),
                lang: None,
            };
            // If it is there and cannot be read, nobody knows which one it is: a translation would take its place.
            let main_lang = match self.oid(&main.file()) {
                Some(oid) => Some(
                    git::text(self.repo, oid)
                        .ok()
                        .and_then(|t| file::read(&t, None).ok())
                        .map(|t| t.lang)
                        .ok_or_else(|| {
                            StoreError::BadLibrary(format!("`{}` cannot be read", main.file()))
                        })?,
                ),
                None => None,
            };
            text.meta.name = Some(item.slug.clone());
            let translation = Place::Text {
                path: item.clone(),
                lang: Some(text.lang),
            };
            if main_lang.is_none_or(|l| l == text.lang) {
                // The main text was missing and this was a translation: now it is the main one, and it is there once.
                if self.oid(&translation.file()).is_some() {
                    self.names.clear();
                    self.changes.insert(translation.file(), None);
                }
                text.meta.lang = Some(text.lang);
                main
            } else {
                text.meta.lang = None;
                translation
            }
        } else {
            text.meta.name = None;
            text.meta.lang = None;
            Place::Text {
                path: item.clone(),
                lang: Some(text.lang),
            }
        };
        let content = file::write(&text);
        // Written but impossible to open again (a front matter that is too long) would lose the item.
        if content.len() > MAX_FILE || file::read(&content, Some(text.lang)).is_err() {
            return Err(StoreError::TooBig);
        }
        self.write(&place, &content)
    }

    pub fn put_support(&mut self, item: &ItemPath, file: &str, content: &str) -> Result<()> {
        self.write(
            &Place::Support {
                path: item.clone(),
                file: file.to_owned(),
            },
            content,
        )
    }

    pub fn put_manifest(&mut self, manifest: &Manifest) -> Result<()> {
        self.write(&Place::Manifest, &manifest.write())
    }

    pub fn put_collection(&mut self, slug: &str, collection: &CollectionFile) -> Result<()> {
        self.write(&Place::Collection(slug.to_owned()), &collection.write())
    }

    pub fn has_collection(&self, slug: &str) -> bool {
        self.oid(&Place::Collection(slug.to_owned()).file())
            .is_some()
    }

    pub fn remove_collection(&mut self, slug: &str) -> Result<()> {
        let path = Place::Collection(slug.to_owned()).file();
        self.oid(&path).ok_or(StoreError::NotFound)?;
        self.changes.insert(path, None);
        Ok(())
    }

    /// Removes an item in every language, with its support files.
    pub fn remove(&mut self, item: &ItemPath) -> Result<()> {
        let paths = self.paths(item);
        if paths.is_empty() {
            return Err(StoreError::NotFound);
        }
        self.names.clear();
        self.changes.extend(paths.into_iter().map(|p| (p, None)));
        Ok(())
    }

    /// The files as they are now, byte by byte, also what cannot be understood.
    pub fn raw(&self) -> Result<BTreeMap<String, Vec<u8>>> {
        let mut all = BTreeMap::new();
        for path in self.files.keys().chain(self.changes.keys()) {
            if let Some(bytes) = self.raw_file(path)? {
                all.insert(path.clone(), bytes);
            }
        }
        Ok(all)
    }

    pub fn raw_file(&self, path: &str) -> Result<Option<Vec<u8>>> {
        self.oid(path)
            .map(|oid| Ok(self.repo.find_blob(oid)?.content().to_vec()))
            .transpose()
    }

    /// Writes a file exactly as it came. Written again by [`Draft::put`] it could stop fitting, and would not be the same.
    pub fn put_raw(&mut self, path: &str, bytes: &[u8]) -> Result<()> {
        let place = place::understand(path).ok_or(StoreError::Invalid("path"))?;
        let text = std::str::from_utf8(bytes).map_err(|_| StoreError::Invalid("text"))?;
        self.write(&place, text)
    }

    /// Puts back a file of an older version.
    pub(crate) fn put_oid(&mut self, path: &str, oid: Oid) {
        self.names.clear();
        self.changes.insert(path.to_owned(), Some(oid));
    }

    fn write(&mut self, place: &Place, content: &str) -> Result<()> {
        let path = place.file();
        // The same check as for what comes from outside: a place built by hand can carry a wrong name.
        if place::understand(&path).as_ref() != Some(place) {
            return Err(StoreError::Invalid("path"));
        }
        if content.len() > MAX_FILE {
            return Err(StoreError::TooBig);
        }
        // Two names that Windows or macOS take for one would end in the same file. Only the files of one skill can have
        // them: the names of the items are always in small letters.
        if let Place::Text { path: item, .. } | Place::Support { path: item, .. } = place
            && item.kind == ItemKind::Skill
            && self.oid(&path).is_none()
        {
            let mut names = match self.names.remove(item) {
                Some(names) => names,
                None => {
                    let mut names = place::Names::default();
                    for other in self.paths(item) {
                        names.take(&other);
                    }
                    names
                }
            };
            let is_free = names.take(&path);
            self.names.insert(item.clone(), names);
            if !is_free {
                return Err(StoreError::AlreadyExists);
            }
        }
        let oid = self.repo.blob(content.as_bytes())?;
        self.changes.insert(path, Some(oid));
        Ok(())
    }
}

/// The paths that start with some letters.
fn under<'a, T>(all: &'a BTreeMap<String, T>, start: &'a str) -> impl Iterator<Item = &'a String> {
    all.range::<str, _>((Bound::Included(start), Bound::Unbounded))
        .map(|(path, _)| path)
        .take_while(move |path| path.starts_with(start))
}

/// `slug`, or `slug-2`, `slug-3`… whichever is the first that is not taken.
pub(crate) fn free(kind: ItemKind, slug: &str, taken: impl Fn(&ItemPath) -> bool) -> ItemPath {
    let wanted = ItemPath {
        kind,
        slug: slug.to_owned(),
    };
    free_from(1, &wanted, taken).0
}

/// The same, knowing that the ones before a number are taken. Returns also the number it got.
fn free_from(first: u32, wanted: &ItemPath, taken: impl Fn(&ItemPath) -> bool) -> (ItemPath, u32) {
    let slug = &wanted.slug;
    let mut path = wanted.clone();
    let mut n = first;
    loop {
        if n > 1 {
            path.slug = numbered(slug, n);
        }
        if !taken(&path) {
            return (path, n);
        }
        n += 1;
    }
}

pub(crate) fn numbered(slug: &str, n: u32) -> String {
    let number = format!("-{n}");
    let keep = slug.len().min(64 - number.len());
    format!("{}{number}", slug[..keep].trim_end_matches('-'))
}
