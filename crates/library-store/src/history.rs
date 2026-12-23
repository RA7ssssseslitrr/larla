//! The versions of an item: who changed it, when and why.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::rc::Rc;
use std::str::FromStr;

use git2::{Commit, ObjectType, Oid, Repository, Sort, Tree};
use library_core::checks::SupportFiles;
use library_core::place::{self, Place};
use library_core::safety::hidden;
use library_core::{ItemKind, ItemPath, ItemText, Lang, file, fingerprint};

use crate::compare::{Allowance, ChangedFile, compare};
use crate::error::{Result, StoreError};
use crate::git;
use crate::library::{Draft, Held, Library, NOBODY, NOWHERE, Reason, Writer};
use crate::names::{self, Move};
use crate::past::{MAX_VERSIONS_READ, Past, in_order, lost_its_past, walk};

#[derive(Clone, Debug, PartialEq)]
pub struct Version {
    /// 1 is the oldest.
    pub number: u32,
    /// For [`Library::version`].
    pub id: String,
    pub at: i64,
    /// Empty if they have not said their name.
    pub author: String,
    pub reason: Reason,
    pub fingerprint: String,
}

/// What a file belongs to: `prompts/meeting-minutes`, or its own path if it is not part of an item.
pub(crate) fn subject(path: &str) -> String {
    match place::understand(path) {
        Some(Place::Text { path, .. } | Place::Support { path, .. }) => path.to_string(),
        _ => path.to_owned(),
    }
}

/// Who wrote a version, as it can be shown. The name comes from the computer of somebody else: it can be as long as they
/// want, and have letters that are not seen or that turn the rest around. Empty if they have not said their name: a real
/// person can be called like the invented one, so the address counts too.
pub(crate) fn author(commit: &Commit) -> String {
    let author = commit.author();
    if author.name() == Ok(NOBODY) && author.email() == Ok(NOWHERE) {
        return String::new();
    }
    let name: String = author
        .name()
        .unwrap_or_default()
        .chars()
        .take(400)
        .collect();
    let name: String = hidden::remove(&name)
        .chars()
        .filter(|c| !c.is_control())
        .take(100)
        .collect();
    name.trim().to_owned()
}

/// The reason written in the message of a version for this item.
fn reason(commit: &Commit, what: &str) -> Option<Reason> {
    let message = commit.message().ok()?;
    message.lines().find_map(|line| {
        let (why, item) = line.strip_prefix("Item: ")?.split_once(' ')?;
        if item == what {
            Reason::from_str(why).ok()
        } else {
            None
        }
    })
}

/// Whether a version says that this item was deleted in it.
pub(crate) fn deletes(commit: &Commit, item: &ItemPath) -> bool {
    reason(commit, &item.to_string()) == Some(Reason::Deleted)
}

pub(crate) fn blob_at(commit: &Commit, path: &str) -> Result<Option<Oid>> {
    in_tree(&commit.tree()?, path)
}

fn in_tree(tree: &Tree, path: &str) -> Result<Option<Oid>> {
    match tree.get_path(std::path::Path::new(path)) {
        Ok(e) => Ok(Some(e.id())),
        Err(e) if e.code() == git2::ErrorCode::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// The files that a commit changed compared with the previous one. `None`: there is too much to look at, or something is
/// missing in the versions of others. The library opens anyway, without knowing it.
pub(crate) fn changed(
    repo: &Repository,
    commit: &Commit,
    allowance: &mut Allowance,
) -> Result<Option<Vec<ChangedFile>>> {
    let before = commit.parent(0).ok().map(|p| p.tree_id());
    match compare(repo, before, Some(commit.tree_id()), allowance) {
        Ok(found) => Ok(found.map(|c| c.files)),
        Err(StoreError::BadLibrary(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

/// When each file of `head` changed for the last time. `before` is an earlier answer: only what is new is looked at.
pub(crate) fn dates(
    repo: &Repository,
    head: Oid,
    before: Option<(Oid, HashMap<String, i64>)>,
) -> Result<HashMap<String, i64>> {
    let mut walk = repo.revwalk()?;
    walk.set_sorting(Sort::TOPOLOGICAL | Sort::TIME)?;
    walk.push(head)?;
    let mut old = HashMap::new();
    if let Some((at, dates)) = before {
        if at == head {
            return Ok(dates);
        }
        if repo.graph_descendant_of(head, at).unwrap_or(false) {
            walk.hide(at)?;
            old = dates;
        }
    }
    let mut dates: HashMap<String, i64> = HashMap::new();
    let mut allowance = Allowance::for_history();
    for oid in walk.take(MAX_VERSIONS_READ) {
        let commit = repo.find_commit(oid?)?;
        let Some(files) = changed(repo, &commit, &mut allowance)? else {
            break;
        };
        for (path, _, _) in files {
            dates.entry(path).or_insert_with(|| commit.time().seconds());
        }
    }
    old.extend(dates);
    Ok(old)
}

/// The items of a version with a text that says that it was made with an AI.
fn texts_of_ai(repo: &Repository, commit: &Commit) -> Vec<ItemPath> {
    let files = git::files_of(repo, Some(commit.id())).unwrap_or_default();
    let of_ai = files
        .iter()
        .filter(|(path, known)| git::says_ai(repo, path, known.oid));
    of_ai
        .filter_map(|(_, known)| match &known.place {
            Place::Text { path, .. } => Some(path.clone()),
            _ => None,
        })
        .collect()
}

/// The folders that were read last. In a library with thousands of items each of them is a long list, and reading it again
/// for every item, and for every version and the one before, is most of the work.
struct Folders<'r> {
    repo: &'r Repository,
    read: VecDeque<(Oid, Tree<'r>)>,
    /// One could not be read: what it had is not known.
    damaged: bool,
}

impl<'r> Folders<'r> {
    /// The top and every folder of the format, in a version and in the one before.
    const MOST: usize = 2 * (ItemKind::ALL.len() + 1);

    fn of(repo: &'r Repository) -> Self {
        Folders {
            repo,
            read: VecDeque::new(),
            damaged: false,
        }
    }

    fn folder(&mut self, id: Oid) -> Result<&Tree<'r>> {
        let at = match self.read.iter().position(|(known, _)| *known == id) {
            Some(at) => at,
            None => {
                self.read.truncate(Self::MOST - 1);
                self.read.push_front((id, self.repo.find_tree(id)?));
                0
            }
        };
        Ok(&self.read[at].1)
    }

    /// The same as [`blob_at`], noting down that something could not be read.
    fn blob_at(&mut self, commit: &Commit, path: &str) -> Option<Oid> {
        self.find(commit, path).unwrap_or_else(|_| {
            self.damaged = true;
            None
        })
    }

    fn find(&mut self, commit: &Commit, path: &str) -> Result<Option<Oid>> {
        let Some((top, rest)) = path.split_once('/') else {
            return blob_at(commit, path);
        };
        let top = self.folder(commit.tree_id())?.get_name(top);
        let Some(top) = top.filter(|e| e.kind() == Some(ObjectType::Tree)) else {
            return Ok(None);
        };
        let id = top.id();
        drop(top);
        in_tree(self.folder(id)?, rest)
    }
}

/// The versions of one text while the history goes by, the oldest first.
struct Line {
    lang: Lang,
    /// The file where it is now.
    path: String,
    /// The name that the item had in each version.
    names: Vec<Option<Rc<ItemPath>>>,
    versions: Vec<(Oid, Version)>,
}

impl Line {
    fn look_at(&mut self, folders: &mut Folders, commit: &Commit, name: &ItemPath, moves: &[Move]) {
        let path = names::renamed(&self.path, name);
        let Some(blob) = folders.blob_at(commit, &path) else {
            return;
        };
        let before = match (commit.parent(0), names::before(name, moves)) {
            (Ok(p), Some(old)) => folders.blob_at(&p, &names::renamed(&path, &old)),
            _ => None,
        };
        // The version that was sent has the same text as the last one written here.
        if before == Some(blob) || self.versions.last().is_some_and(|(last, _)| *last == blob) {
            return;
        }
        let lost = folders.damaged || lost_its_past(commit);
        let fallback = match before {
            Some(_) => Reason::Edited,
            // The version that said who wrote it was lost: only the text says it.
            None if lost && git::says_ai(folders.repo, &path, blob) => Reason::Ai,
            None => Reason::Created,
        };
        let fingerprint = git::text(folders.repo, blob)
            .ok()
            .and_then(|t| file::read(&t, Some(self.lang)).ok())
            .map(|t| fingerprint::of(&t))
            .unwrap_or_default();
        let version = Version {
            number: 0,
            id: commit.id().to_string(),
            at: commit.time().seconds(),
            author: author(commit),
            reason: reason(commit, &name.to_string()).unwrap_or(fallback),
            fingerprint,
        };
        self.versions.push((blob, version));
    }

    /// The newest first, with the text of `now` before the others.
    fn finish(mut self, now: Option<Oid>) -> Vec<Version> {
        if let Some(at) = self
            .versions
            .iter()
            .rposition(|(blob, _)| Some(*blob) == now)
        {
            self.versions[at..].rotate_left(1);
        }
        let numbered = (1..)
            .zip(self.versions)
            .map(|(number, (_, version))| Version { number, ..version });
        let mut versions: Vec<Version> = numbered.collect();
        versions.reverse();
        versions
    }
}

impl Library {
    /// The file where an item is written in a language, now or before it was deleted.
    fn file_of(&self, held: &Held, item: &ItemPath, lang: Lang) -> Result<String> {
        let repo = &held.repo;
        let named = Place::Text {
            path: item.clone(),
            lang: Some(lang),
        }
        .file();
        if item.kind != library_core::ItemKind::Skill {
            return Ok(named);
        }
        let main = Place::Text {
            path: item.clone(),
            lang: None,
        }
        .file();
        // First what it has now: another one that was left behind can be newer and have another language there.
        let now = repo.find_commit(held.head()?)?;
        for commit in std::iter::once(now).chain(walk(held)?) {
            let oid = blob_at(&commit, &main);
            match oid.and_then(|oid| oid.map(|oid| git::text(repo, oid)).transpose()) {
                Ok(None) => {}
                Ok(Some(text)) => {
                    let is_main = file::read(&text, None).is_ok_and(|t| t.lang == lang);
                    return Ok(if is_main { main } else { named });
                }
                Err(_) => self.the_past_is_damaged(),
            }
        }
        Ok(named)
    }

    /// The versions of an item in a language, the newest first: that one is always the text that it has now. It can be older
    /// than others, when the person chose what somebody had written before.
    pub fn versions(&self, item: &ItemPath, lang: Lang) -> Result<Vec<Version>> {
        let mut found = self.versions_of(&[(item.clone(), lang)])?;
        Ok(found.pop().unwrap_or_default())
    }

    /// The same for several texts, in the same order, going through the history only once.
    pub fn versions_of(&self, texts: &[(ItemPath, Lang)]) -> Result<Vec<Vec<Version>>> {
        let held = self.hold()?;
        held.absorb()?;
        let repo = &held.repo;
        let past = Past::of(&held)?;
        let mut lines = Vec::new();
        for (item, lang) in texts {
            lines.push(Line {
                lang: *lang,
                path: self.file_of(&held, item, *lang)?,
                names: past.names(item),
                versions: Vec::new(),
            });
        }
        let mut folders = Folders::of(repo);
        for (n, commit) in past.commits.iter().enumerate() {
            for line in &mut lines {
                // Before this version the name was of nobody, or of another item.
                if let Some(name) = line.names[n].clone() {
                    line.look_at(&mut folders, commit, &name, &past.moves[n]);
                }
            }
        }
        let head = repo.find_commit(held.head()?)?;
        let found = lines.into_iter().map(|line| {
            let now = folders.blob_at(&head, &line.path);
            line.finish(now)
        });
        let found = found.collect();
        if folders.damaged {
            self.the_past_is_damaged();
        }
        Ok(found)
    }

    /// The items that can have something written by an AI: those that say so in one of their versions, with the name that
    /// they have now. It only reads what is said of each version, which is quick also in a big library. Who wrote a text of
    /// them is in its [`versions`](Library::versions_of).
    pub fn maybe_from_ai(&self) -> Result<BTreeSet<ItemPath>> {
        let held = self.hold()?;
        held.absorb()?;
        let start = format!("Item: {} ", Reason::Ai.as_str());
        let mut items = BTreeSet::new();
        for commit in in_order(&held)? {
            let said = commit.message().unwrap_or_default();
            items.extend(
                said.lines()
                    .filter_map(|line| place::item_path(line.strip_prefix(&start)?)),
            );
            if lost_its_past(&commit) {
                items.extend(texts_of_ai(&held.repo, &commit));
            }
            for (from, to) in names::moves(&held.repo, &commit) {
                if items.contains(&from) {
                    items.insert(to);
                }
            }
        }
        Ok(items)
    }

    fn version_blob(
        &self,
        held: &Held,
        item: &ItemPath,
        lang: Lang,
        id: &str,
    ) -> Result<(String, Oid)> {
        let oid = Oid::from_str(id).map_err(|_| StoreError::NotFound)?;
        let path = self.file_of(held, item, lang)?;
        // Only versions of this library: `id` comes from the interface.
        let past = Past::of(held)?;
        let names = past.names(item);
        let found = past.commits.iter().zip(names).find(|(c, _)| c.id() == oid);
        let Some((commit, Some(name))) = found else {
            return Err(StoreError::NotFound);
        };
        let path = names::renamed(&path, &name);
        let blob = blob_at(commit, &path)?.ok_or(StoreError::NotFound)?;
        Ok((path, blob))
    }

    /// The text of an item in one of its [`versions`](Library::versions).
    pub fn version(&self, item: &ItemPath, lang: Lang, id: &str) -> Result<ItemText> {
        let held = self.hold()?;
        let (_, blob) = self.version_blob(&held, item, lang, id)?;
        file::read(&git::text(&held.repo, blob)?, Some(lang))
            .map_err(|e| StoreError::BadLibrary(e.to_string()))
    }

    /// The item in all its languages, and its support files, each time that something was different, the oldest first.
    /// What cannot be read is left out.
    pub fn every_state(&self, item: &ItemPath) -> Result<Vec<(Vec<ItemText>, SupportFiles)>> {
        let held = self.hold()?;
        let past = Past::of(&held)?;
        let mut seen = BTreeSet::new();
        let mut states = Vec::new();
        for (commit, name) in past.commits.iter().zip(past.names(item)) {
            let Some(name) = name else { continue };
            let files = git::files_of_item(&held.repo, &commit.tree()?, &name)?;
            if files.is_empty() || !seen.insert(files.clone()) {
                continue;
            }
            let (mut texts, mut support) = (Vec::new(), SupportFiles::new());
            for (path, blob) in &files {
                let Ok(text) = git::text(&held.repo, *blob) else {
                    continue;
                };
                match place::understand(path) {
                    Some(Place::Text { lang, .. }) => texts.extend(file::read(&text, lang).ok()),
                    Some(Place::Support { file, .. }) => {
                        support.insert(file, text);
                    }
                    _ => {}
                }
            }
            states.push((texts, support));
        }
        Ok(states)
    }

    /// Goes back to an older text, as a new version: nothing is lost.
    pub fn restore_version(
        &self,
        who: &Writer,
        item: &ItemPath,
        lang: Lang,
        id: &str,
    ) -> Result<()> {
        let (path, blob) = {
            let held = self.hold()?;
            let found = self.version_blob(&held, item, lang, id)?;
            // If it cannot be read, it cannot be the text of today.
            held.repo.find_blob(found.1)?;
            found
        };
        self.edit(who, Reason::Restored, |draft: &mut Draft| {
            let now = names::renamed(&path, item);
            draft.put_oid(&now, blob);
            if now != path {
                draft.say_the_name(item)?;
            }
            Ok(())
        })
    }
}
