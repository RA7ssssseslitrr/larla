//! Joining what two people changed. Most of the time nobody notices: it only asks when both changed the same place of the
//! same item, and then only about that item.

use std::collections::{BTreeMap, BTreeSet};

use git2::{MergeFileInput, Oid, Repository};
use library_core::manifest::{CollectionFile, Manifest};
use library_core::place::{self, Place};
use library_core::{ItemKind, ItemPath, ItemText, file};
use sha2::{Digest, Sha256};

use crate::error::Result;
use crate::git::{self, Files};
use crate::library::{Problem, free};
use crate::local::UNKNOWN;
use crate::names::renamed;

/// What the person chooses when two people changed the same item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Mine,
    Theirs,
    /// Theirs stays in its place and mine is kept beside it with another name.
    Both,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub path: ItemPath,
    pub choice: Choice,
    /// [`Conflict::seen`] of what the person was looking at. If the others changed it meanwhile, it is asked again.
    pub seen: String,
}

/// One of the two versions of an item: its texts, or nothing if that side deleted it.
pub type Side = Option<Vec<ItemText>>;

/// An item that waits for a decision.
#[derive(Clone, Debug, PartialEq)]
pub struct Conflict {
    pub path: ItemPath,
    pub mine: Side,
    pub theirs: Side,
    pub their_author: Option<String>,
    pub their_at: Option<i64>,
    /// Which one of theirs this is.
    pub seen: String,
    /// The files of the item that are not the same on both sides, with their path in the library.
    pub files: Vec<String>,
}

/// An item that somebody has to decide.
#[derive(Debug)]
pub(crate) struct Clash {
    pub item: ItemPath,
    pub seen: String,
    pub files: Vec<String>,
}

#[derive(Debug, Default)]
pub(crate) struct Merged {
    /// What has to change in their version to include mine: this is what is sent.
    pub send: BTreeMap<String, Option<Oid>>,
    /// What stays only here until the person decides, on top of the above.
    pub hold: BTreeMap<String, Option<Oid>>,
    /// The files that wait, with what both started from.
    pub undecided: BTreeMap<String, Option<String>>,
    pub conflicts: Vec<Clash>,
}

/// The version of the others.
pub(crate) struct Theirs<'a> {
    pub files: &'a Files,
    /// What is there and cannot be used: too big, a link… It is not a deletion, and nothing is written over it.
    pub odd: &'a [Problem],
}

/// What both started from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Base {
    Known(Option<Oid>),
    Unknown,
}

/// What to do with a file, looking only at it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Only they changed it.
    Theirs,
    /// Only I changed it.
    Mine,
    /// Both, in different places.
    Joined(Oid),
    /// Both, in the same place.
    Clash,
    /// They have something there that cannot be used.
    Odd,
}

struct Change {
    path: String,
    is_text: bool,
    base: Base,
    mine: Option<Oid>,
    theirs: Option<Oid>,
    step: Step,
}

fn item_of(path: &str) -> Option<ItemPath> {
    match place::understand(path) {
        Some(Place::Text { path, .. } | Place::Support { path, .. }) => Some(path),
        _ => None,
    }
}

type OfItems<'a> = BTreeMap<ItemPath, BTreeMap<&'a str, Oid>>;

fn by_item(files: &Files) -> OfItems<'_> {
    let mut all = OfItems::new();
    for (path, known) in files {
        if let Some(item) = item_of(path) {
            all.entry(item).or_default().insert(path, known.oid);
        }
    }
    all
}

fn is_text(path: &str) -> bool {
    matches!(place::understand(path), Some(Place::Text { .. }))
}

/// Identifies the version of an item that the others have, with all its files.
fn seen(files: Option<&BTreeMap<&str, Oid>>) -> String {
    let Some(files) = files else {
        return "deleted".into();
    };
    let mut hash = Sha256::new();
    for (path, oid) in files {
        hash.update(path.as_bytes());
        hash.update([0]);
        hash.update(oid.as_bytes());
    }
    hash.finalize()
        .iter()
        .take(16)
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Whether two changes to an item can be joined without asking. An item is one thing: nobody decided to have half of it.
fn joins_alone(changes: &[Change], mine: &OfItems, theirs: &OfItems, item: &ItemPath) -> bool {
    if changes.iter().any(|c| c.step == Step::Clash) {
        return false;
    }
    let has_text = |side: &OfItems| {
        side.get(item)
            .is_some_and(|files| files.keys().any(|p| is_text(p)))
    };
    let odd = changes.iter().any(|c| c.step == Step::Odd);
    let (mine_alive, theirs_alive) = (has_text(mine), has_text(theirs) || odd);
    let i_wrote = |c: &Change| c.mine.is_some() && matches!(c.step, Step::Mine | Step::Joined(_));
    let they_wrote =
        |c: &Change| c.theirs.is_some() && matches!(c.step, Step::Theirs | Step::Joined(_));
    match (mine_alive, theirs_alive) {
        // One deleted it and the other wrote in it.
        (true, false) => !changes.iter().any(i_wrote) || !was_there(changes),
        (false, true) => !changes.iter().any(they_wrote) || !was_there(changes),
        // Each one took away a different text, and none would be left.
        (true, true) => {
            let mut texts: BTreeSet<&str> = theirs
                .get(item)
                .into_iter()
                .flat_map(BTreeMap::keys)
                .copied()
                .filter(|p| is_text(p))
                .collect();
            for c in changes.iter().filter(|c| c.is_text) {
                match c.step {
                    Step::Mine if c.mine.is_none() => texts.remove(c.path.as_str()),
                    Step::Theirs if c.theirs.is_none() => texts.remove(c.path.as_str()),
                    _ => texts.insert(&c.path),
                };
            }
            !texts.is_empty()
        }
        (false, false) => true,
    }
}

/// The side that has no text had one before: it was deleted, and it is not that the other has just made it.
fn was_there(changes: &[Change]) -> bool {
    changes
        .iter()
        .any(|c| c.is_text && c.base != Base::Known(None))
}

/// Joins `mine` and `theirs`, that both come from `base`. `undecided` are the files that already waited for a decision:
/// they are compared with what both started from at that moment.
pub(crate) fn merge(
    repo: &Repository,
    base: &Files,
    mine: &Files,
    theirs: &Theirs,
    undecided: &BTreeMap<String, Option<String>>,
    decisions: &[Decision],
) -> Result<Merged> {
    let mut merged = Merged::default();
    let mut items: BTreeMap<ItemPath, Vec<Change>> = BTreeMap::new();
    let paths: BTreeSet<&String> = base
        .keys()
        .chain(mine.keys())
        .chain(theirs.files.keys())
        .collect();
    let odd: BTreeSet<&str> = theirs.odd.iter().map(|p| p.path.as_str()).collect();
    // Also what goes inside a folder that is a link there.
    let is_odd = |path: &str| {
        odd.contains(path) || (path.match_indices('/')).any(|(at, _)| odd.contains(&path[..at]))
    };
    let oid = |files: &Files, path: &str| files.get(path).map(|k| k.oid);
    for path in paths {
        let (m, t) = (oid(mine, path), oid(theirs.files, path));
        if m == t {
            continue;
        }
        let b = match undecided.get(path) {
            Some(Some(saved)) if saved == UNKNOWN => Base::Unknown,
            Some(saved) => Base::Known(saved.as_deref().and_then(|o| Oid::from_str(o).ok())),
            None => Base::Known(oid(base, path)),
        };
        let item = item_of(path);
        let step = if t.is_none() && is_odd(path) {
            Step::Odd
        } else if b == Base::Known(m) {
            Step::Theirs
        } else if b == Base::Known(t) {
            Step::Mine
        } else if item.is_none() {
            // The name of the library and the collections are never asked.
            let known = match b {
                Base::Known(b) => b,
                Base::Unknown => None,
            };
            let joined = match place::understand(path) {
                // Theirs stays if nobody knows who changed it: it is what everybody already sees.
                Some(Place::Manifest) if b == Base::Unknown => t,
                Some(Place::Manifest) => join_manifests(repo, known, m, t)?,
                _ => join_collections(repo, known, m, t)?,
            };
            if joined != t {
                merged.send.insert(path.clone(), joined);
            }
            continue;
        } else {
            match (b, m, t) {
                (Base::Known(Some(b)), Some(m), Some(t)) => {
                    join_texts(repo, path, b, m, t)?.map_or(Step::Clash, Step::Joined)
                }
                _ => Step::Clash,
            }
        };
        let change = Change {
            path: path.clone(),
            is_text: is_text(path),
            base: b,
            mine: m,
            theirs: t,
            step,
        };
        match item {
            Some(item) => items.entry(item).or_default().push(change),
            None => merged.take(&change),
        }
    }

    let (mine_of, theirs_of) = (by_item(mine), by_item(theirs.files));
    for (item, changes) in items {
        if joins_alone(&changes, &mine_of, &theirs_of, &item) {
            changes.iter().for_each(|c| merged.take(c));
            continue;
        }
        let seen = seen(theirs_of.get(&item));
        let choice = decisions
            .iter()
            .find(|d| d.path == item && d.seen == seen)
            .map(|d| d.choice);
        let files = mine_of.get(&item);
        // If they deleted it, there is no «theirs» to keep beside mine.
        let both = choice == Some(Choice::Both) && theirs_of.contains_key(&item);
        let place = if both {
            let taken: BTreeSet<ItemPath> = base
                .keys()
                .chain(mine.keys())
                .chain(theirs.files.keys())
                .chain(merged.send.keys())
                .filter_map(|p| item_of(p))
                .collect();
            place_beside(&item, files, &taken)
        } else {
            None
        };
        match (choice, place) {
            (Some(Choice::Theirs), _) => {}
            (Some(Choice::Both), Some((beside, number))) => {
                for (path, oid) in files.into_iter().flatten() {
                    if let Some((to, content)) =
                        move_file(repo, path, Some(*oid), &beside, &number)?
                    {
                        merged.send.insert(to, Some(content));
                    }
                }
            }
            (Some(_), _) if !both => merged.mine(&changes),
            // Nobody decided, or it cannot be done.
            _ => {
                merged.wait(&changes);
                merged.conflicts.push(Clash {
                    files: changes.into_iter().map(|c| c.path).collect(),
                    item,
                    seen,
                });
            }
        }
    }
    Ok(merged)
}

impl Merged {
    /// Does with a file what it says by itself.
    fn take(&mut self, c: &Change) {
        match c.step {
            Step::Theirs | Step::Clash => {}
            Step::Mine => {
                self.send.insert(c.path.clone(), c.mine);
            }
            Step::Joined(both) => {
                self.send.insert(c.path.clone(), Some(both));
            }
            Step::Odd => {
                self.hold.insert(c.path.clone(), c.mine);
            }
        }
    }

    /// Mine, whole.
    fn mine(&mut self, changes: &[Change]) {
        for c in changes {
            let to = match c.step {
                Step::Odd => &mut self.hold,
                _ => &mut self.send,
            };
            to.insert(c.path.clone(), c.mine);
        }
    }

    /// Mine stays here, whole, and theirs there, until somebody decides.
    fn wait(&mut self, changes: &[Change]) {
        for c in changes {
            self.hold.insert(c.path.clone(), c.mine);
            if c.step != Step::Odd {
                let base = match c.base {
                    Base::Known(b) => b.map(|o| o.to_string()),
                    Base::Unknown => Some(UNKNOWN.into()),
                };
                self.undecided.insert(c.path.clone(), base);
            }
        }
    }
}

/// A free name for an item beside another one, and the number for its title. A long support file needs a shorter name, so
/// that its path fits in the format. `None`: with no name do they all fit.
fn place_beside(
    item: &ItemPath,
    files: Option<&BTreeMap<&str, Oid>>,
    taken: &BTreeSet<ItemPath>,
) -> Option<(ItemPath, String)> {
    let fits = |beside: &ItemPath| {
        let mut paths = files.into_iter().flatten();
        paths.all(|(path, _)| place::understand(&renamed(path, beside)).is_some())
    };
    let beside = (1..=item.slug.len()).rev().find_map(|len| {
        let short = item.slug.get(..len)?.trim_end_matches('-');
        Some(free(item.kind, short, |p| taken.contains(p))).filter(fits)
    })?;
    let last = beside.slug.rsplit('-').next().unwrap_or_default();
    let number = last.parse().map_or(2, |n: u32| n);
    Some((beside, number.to_string()))
}

/// The same file for another item. Its title carries a number, so that both can be told apart.
fn move_file(
    repo: &Repository,
    path: &str,
    oid: Option<Oid>,
    to: &ItemPath,
    number: &str,
) -> Result<Option<(String, Oid)>> {
    let (Some(place), Some(oid)) = (place::understand(path), oid) else {
        return Ok(None);
    };
    Ok(match place {
        Place::Support { file, .. } => Some((
            Place::Support {
                path: to.clone(),
                file,
            }
            .file(),
            oid,
        )),
        Place::Text { lang, .. } => {
            let place = Place::Text {
                path: to.clone(),
                lang,
            }
            .file();
            match file::read(&git::text(repo, oid)?, lang) {
                Ok(mut text) => {
                    text.meta.title = format!("{} ({number})", text.meta.title);
                    if to.kind == ItemKind::Skill {
                        text.meta.name = Some(to.slug.clone());
                    }
                    Some((place, repo.blob(file::write(&text).as_bytes())?))
                }
                Err(_) => Some((place, oid)),
            }
        }
        _ => None,
    })
}

/// Joins two versions of a text line by line, when they changed different places and the result still makes sense.
fn join_texts(
    repo: &Repository,
    path: &str,
    base: Oid,
    mine: Oid,
    theirs: Oid,
) -> Result<Option<Oid>> {
    let Some(Place::Text { lang, .. }) = place::understand(path) else {
        return Ok(None);
    };
    let (b, m, t) = (
        repo.find_blob(base)?,
        repo.find_blob(mine)?,
        repo.find_blob(theirs)?,
    );
    let (mut bi, mut mi, mut ti) = (
        MergeFileInput::new(),
        MergeFileInput::new(),
        MergeFileInput::new(),
    );
    let joined = git2::merge_file(
        bi.content(b.content()),
        mi.content(m.content()),
        ti.content(t.content()),
        None,
    )?;
    if !joined.is_automergeable() {
        return Ok(None);
    }
    let Ok(text) = std::str::from_utf8(joined.content()) else {
        return Ok(None);
    };
    Ok(match file::read(text, lang) {
        Ok(_) => Some(repo.blob(text.as_bytes())?),
        Err(_) => None,
    })
}

/// Field by field; if both changed the same one, theirs stays, because it is what everybody already sees.
fn join_manifests(
    repo: &Repository,
    b: Option<Oid>,
    m: Option<Oid>,
    t: Option<Oid>,
) -> Result<Option<Oid>> {
    let read = |oid: Option<Oid>| {
        oid.and_then(|o| git::text(repo, o).ok())
            .and_then(|s| Manifest::read(&s).ok())
    };
    let (Some(mine), Some(mut theirs)) = (read(m), read(t)) else {
        return Ok(t);
    };
    let base = read(b).unwrap_or_else(|| theirs.clone());
    let pick = |b: &str, m: &str, t: &mut String| {
        if *t == b {
            *t = m.to_owned();
        }
    };
    pick(&base.name, &mine.name, &mut theirs.name);
    pick(
        &base.description,
        &mine.description,
        &mut theirs.description,
    );
    pick(&base.color, &mine.color, &mut theirs.color);
    Ok(Some(repo.blob(theirs.write().as_bytes())?))
}

/// What either of the two added is there, and what either of the two removed is not.
fn join_collections(
    repo: &Repository,
    b: Option<Oid>,
    m: Option<Oid>,
    t: Option<Oid>,
) -> Result<Option<Oid>> {
    let read = |oid: Option<Oid>| {
        oid.and_then(|o| git::text(repo, o).ok())
            .and_then(|s| CollectionFile::read(&s).ok())
    };
    let (mine, theirs) = match (read(m), read(t)) {
        (Some(m), Some(t)) => (m, t),
        // One deleted it and the other changed it: the one that has something wins.
        (Some(_), None) => return Ok(m),
        (None, _) => return Ok(t),
    };
    let base = read(b).unwrap_or(CollectionFile {
        name: String::new(),
        description: String::new(),
        items: Vec::new(),
    });
    let mut joined = theirs.clone();
    joined
        .items
        .retain(|i| mine.items.contains(i) || !base.items.contains(i));
    for i in &mine.items {
        if !base.items.contains(i) && !joined.items.contains(i) {
            joined.items.push(i.clone());
        }
    }
    if theirs.name == base.name {
        joined.name = mine.name;
    }
    if theirs.description == base.description {
        joined.description = mine.description;
    }
    Ok(Some(repo.blob(joined.write().as_bytes())?))
}
