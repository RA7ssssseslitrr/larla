//! The name of the file of an item follows its title until the item is sent for the first time: a title can have said
//! something that the person took out of it before sharing. From then on the name stays, because others use it. With the
//! collections it is the same.

use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

use git2::{Commit, Oid, Repository};
use library_core::manifest::CollectionFile;
use library_core::place::{self, Place};
use library_core::{ItemKind, ItemPath, ItemText, Lang, file};

use crate::error::Result;
use crate::git::{self, ORIGIN};
use crate::history;
use crate::library::{Draft, Library, numbered};
use crate::local::LocalState;
use crate::past;

/// The versions in which an item changed its name. Others can write what they want in the message of a version, but not
/// here: it never leaves the computer.
pub(crate) const MOVED: &str = "refs/local/moved";

/// An item with another name: the old one and the new one.
pub(crate) type Move = (ItemPath, ItemPath);

/// Whether a name was made from this title, also with the number that it gets when the name is taken.
fn named_after(slug: &str, title: &str) -> bool {
    let base = place::slug_from(title);
    let number = slug.rsplit_once('-').and_then(|(_, n)| n.parse().ok());
    slug == base || number.is_some_and(|n: u32| numbered(&base, n) == slug)
}

/// The path of a file of an item when the item has another name.
pub(crate) fn renamed(path: &str, to: &ItemPath) -> String {
    let to = to.clone();
    match place::understand(path) {
        Some(Place::Text { lang, .. }) => Place::Text { path: to, lang }.file(),
        Some(Place::Support { file, .. }) => Place::Support { path: to, file }.file(),
        _ => path.to_owned(),
    }
}

impl<'a> Draft<'a> {
    /// The library as it was sent the last time, to look at it. Empty if it was never shared.
    pub fn sent(&self) -> Result<Draft<'a>> {
        let sent = git::target(self.repo, ORIGIN)?;
        Ok(Draft::over(self.repo, git::files_of(self.repo, sent)?))
    }

    /// Whether the library was already sent somewhere. Other programs that wait for their turn have to look at it here:
    /// what the list of libraries says comes a moment later.
    pub fn is_shared(&self) -> Result<bool> {
        Ok(git::target(self.repo, ORIGIN)?.is_some())
    }

    /// Whether others have an item with this name, or can have it.
    fn was_sent(&self, item: &ItemPath) -> Result<bool> {
        self.others_have(|there| there.exists(item))
    }

    /// Looks for something in what the others have, or can have. If it cannot be known, they have it.
    fn others_have(&self, it: impl Fn(&Draft) -> bool) -> Result<bool> {
        if it(&self.sent()?) {
            return Ok(true);
        }
        let state = match self.held {
            Some(held) => LocalState::load(held.library.dir())?,
            None => LocalState::default(),
        };
        // What the others have was lost with a repair.
        if state.unsure {
            return Ok(true);
        }
        // It was on its way, and the answer of the site is not known yet or was lost.
        let version = state.sending.and_then(|v| Oid::from_str(&v).ok());
        let files = version.and_then(|v| git::files_of(self.repo, Some(v)).ok());
        Ok(files.is_some_and(|files| it(&Draft::over(self.repo, files))))
    }

    /// The names of the items that were deleted and can come back.
    fn gone(&self) -> Result<HashSet<ItemPath>> {
        let Some(held) = self.held else {
            return Ok(HashSet::new());
        };
        let deleted = held.library.deletions(held)?;
        Ok(deleted.into_iter().map(|(d, _)| d.path).collect())
    }

    /// For an item that is about to get this text: if its name comes from the title that the text takes away, and nobody
    /// else has it yet, gives it another name. Returns the place where it is now.
    pub fn follow_title(&mut self, item: &ItemPath, text: &ItemText) -> Result<ItemPath> {
        let title = &text.meta.title;
        let (before, others): (Vec<_>, Vec<_>) = self
            .texts(item)?
            .into_iter()
            .partition(|t| t.lang == text.lang);
        let gives_it = |t: &ItemText| named_after(&item.slug, &t.meta.title);
        let goes_away = before.iter().any(gives_it)
            && !named_after(&item.slug, title)
            && !others.iter().any(gives_it);
        if !goes_away || self.was_sent(item)? {
            return Ok(item.clone());
        }
        self.take_name_from(item, title)
    }

    /// Gives an item the name of the title that it has, unless others already have it with the one of today.
    pub fn name_after_title(&mut self, item: &ItemPath) -> Result<ItemPath> {
        let title = self.texts(item)?.into_iter().next().map(|t| t.meta.title);
        match title {
            Some(title) if !self.was_sent(item)? => self.take_name_from(item, &title),
            _ => Ok(item.clone()),
        }
    }

    fn take_name_from(&mut self, item: &ItemPath, title: &str) -> Result<ItemPath> {
        // The name of a deleted item is free, but whoever takes it hides the deletion: it could not come back.
        let gone = self.gone()?;
        let to = self.free_place_except(item.kind, title, &gone);
        let paths = self.paths(item);
        // Under a longer name, a support file can have a path that does not fit in the format. The name stays then.
        let fits = |path: &String| place::understand(&renamed(path, &to)).is_some();
        if !paths.iter().all(fits) {
            return Ok(item.clone());
        }
        self.names.clear();
        for path in paths {
            let oid = self.oid(&path);
            self.changes.insert(renamed(&path, &to), oid);
            self.changes.insert(path, None);
        }
        self.say_the_name(&to)?;
        self.follow_in_collections(item, &to)?;
        self.moved.push((item.clone(), to.clone()));
        Ok(to)
    }

    /// A skill also says its name inside each of its texts.
    pub(crate) fn say_the_name(&mut self, item: &ItemPath) -> Result<()> {
        if item.kind == ItemKind::Skill {
            for text in self.texts(item)? {
                self.put(item, &text)?;
            }
        }
        Ok(())
    }

    fn follow_in_collections(&mut self, from: &ItemPath, to: &ItemPath) -> Result<()> {
        let (from, to) = (from.to_string(), to.to_string());
        for (slug, mut collection) in self.collections()? {
            if let Some(item) = collection.items.iter_mut().find(|i| **i == from) {
                *item = to.clone();
                self.put_collection(&slug, &collection)?;
            }
        }
        Ok(())
    }

    /// The ones that can be read.
    fn collections(&self) -> Result<Vec<(String, CollectionFile)>> {
        let mut found = Vec::new();
        for path in self.files.keys() {
            if let (Some(Place::Collection(slug)), Some(oid)) =
                (place::understand(path), self.oid(path))
                && let Ok(collection) = CollectionFile::read(&git::text(self.repo, oid)?)
            {
                found.push((slug, collection));
            }
        }
        Ok(found)
    }

    /// Changes a collection. If the name of its file comes from the name that this takes away, and nobody else has it yet,
    /// it gets another one. Returns the one that it has now.
    pub fn change_collection(&mut self, slug: &str, new: &CollectionFile) -> Result<String> {
        let all = self.collections()?;
        let goes_away = all
            .iter()
            .any(|(s, old)| s == slug && named_after(slug, &old.name))
            && !named_after(slug, &new.name);
        let to = if goes_away && !self.others_have(|there| there.has_collection(slug))? {
            self.remove_collection(slug)?;
            self.free_collection(&new.name)
        } else {
            slug.to_owned()
        };
        self.put_collection(&to, new)?;
        Ok(to)
    }

    /// A name for the file of a collection that no other one has.
    pub fn free_collection(&self, name: &str) -> String {
        let base = place::slug_from(name);
        let mut free = base.clone();
        let mut n = 1;
        while self.has_collection(&free) {
            n += 1;
            free = numbered(&base, n);
        }
        free
    }

    /// Takes out of the collections the items that are not in the library, except the ones that others already know: the
    /// program does not show them, and their names would leave with the rest.
    pub fn forget_missing_items(&mut self) -> Result<()> {
        let sent: BTreeMap<String, CollectionFile> =
            self.sent()?.collections()?.into_iter().collect();
        for (slug, mut collection) in self.collections()? {
            let known = sent.get(&slug).map_or(&[][..], |c| &c.items);
            let all = collection.items.len();
            collection.items.retain(|item| {
                known.contains(item) || place::item_path(item).is_none_or(|path| self.exists(&path))
            });
            if collection.items.len() != all {
                self.put_collection(&slug, &collection)?;
            }
        }
        Ok(())
    }
}

impl Library {
    /// The items that got another name here, with the old one and the new one, the oldest change first.
    pub fn renamed(&self) -> Result<Vec<(ItemPath, ItemPath)>> {
        let held = self.hold()?;
        held.absorb()?;
        let versions = past::in_order(&held)?;
        Ok(versions
            .iter()
            .flat_map(|commit| moves(&held.repo, commit))
            .collect())
    }

    /// Whether the name of an item was made from a title that it does not have any more. If a version is missing, it can
    /// have been that one: yes is the answer that tells nothing to others.
    pub fn has_an_old_name(&self, item: &ItemPath) -> Result<bool> {
        let held = self.hold()?;
        held.absorb()?;
        let repo = &held.repo;
        let paths: Vec<(Option<Lang>, String)> = std::iter::once(None)
            .chain(Lang::ALL.iter().copied().map(Some))
            .map(|lang| {
                let path = item.clone();
                (lang, Place::Text { path, lang }.file())
            })
            .collect();
        let mut seen = HashSet::new();
        let mut comes_from_it = |commit: &Commit| -> Result<bool> {
            for (lang, path) in &paths {
                if let Some(oid) = history::blob_at(commit, path)?
                    && seen.insert(oid)
                    && file::read(&git::text(repo, oid)?, *lang)
                        .is_ok_and(|t| named_after(&item.slug, &t.meta.title))
                {
                    return Ok(true);
                }
            }
            Ok(false)
        };
        if comes_from_it(&repo.find_commit(held.head()?)?)? {
            return Ok(false);
        }
        for commit in past::walk(&held)? {
            match comes_from_it(&commit) {
                Ok(false) if !past::lost_its_past(&commit) => {}
                Ok(_) => return Ok(true),
                Err(_) => {
                    self.the_past_is_damaged();
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

/// Remembers, before the library shows it, that in this version some items only changed their name.
pub(crate) fn remember(repo: &Repository, version: Oid, moved: &[Move]) -> Result<()> {
    if moved.is_empty() {
        return Ok(());
    }
    git::point(repo, &format!("{MOVED}/{version}"), version)
}

/// The items that changed their name in this version.
pub(crate) fn moves(repo: &Repository, commit: &Commit) -> Vec<Move> {
    let Ok(message) = commit.message() else {
        return Vec::new();
    };
    let found: Vec<Move> = message
        .lines()
        .filter_map(|line| {
            let (from, to) = line.strip_prefix("Moved: ")?.split_once(' ')?;
            Some((place::item_path(from)?, place::item_path(to)?))
        })
        .collect();
    let ours = || git::target(repo, &format!("{MOVED}/{}", commit.id()));
    if found.is_empty() || !matches!(ours(), Ok(Some(_))) {
        return Vec::new();
    }
    found
}

/// The name that an item had just before a version, if it existed. `item`: the one that it has in it.
pub(crate) fn before(item: &ItemPath, moves: &[Move]) -> Option<ItemPath> {
    if let Some((from, _)) = moves.iter().find(|(_, to)| to == item) {
        return Some(from.clone());
    }
    // Who had this name has another one from here on: what comes before is of that one.
    (!moves.iter().any(|(from, _)| from == item)).then(|| item.clone())
}

/// The history of an item, followed from today back.
#[derive(Clone)]
enum Trail {
    Named(Rc<ItemPath>),
    /// Another item had its name before. If one was deleted still before, it is this one, that came back.
    Taken,
    Over,
}

impl Trail {
    /// The name in one version, going on to the version before. `deleted`: whether this version deletes an item. What had
    /// the name before that was another one.
    fn back(
        &mut self,
        item: &Rc<ItemPath>,
        moves: &[Move],
        deleted: impl Fn(&ItemPath) -> bool,
    ) -> Option<Rc<ItemPath>> {
        let name = match self {
            Trail::Named(name) => name.clone(),
            Trail::Taken => {
                if deleted(item) {
                    *self = Trail::Named(item.clone());
                }
                return None;
            }
            Trail::Over => return None,
        };
        // An item that always had the same name does go on: its versions are also those of the one that it replaced.
        let is_older = name != *item;
        if is_older && deleted(&name) {
            *self = Trail::Over;
            return None;
        }
        if !moves.is_empty() {
            *self = match before(&name, moves) {
                Some(old) => Trail::Named(Rc::new(old)),
                None if is_older => Trail::Over,
                None => Trail::Taken,
            };
        }
        Some(name)
    }
}

/// The name that an item had in each version, from the changes of name of each one. They go from the oldest to the newest.
/// `beside`: whether a version is only of this computer, because it was joined with others before sending it. A change of
/// name there says nothing of the shared ones: somebody else can have an item with that name.
pub(crate) fn through(
    moves: &[Vec<Move>],
    item: &ItemPath,
    beside: &[bool],
    deleted: impl Fn(usize, &ItemPath) -> bool,
) -> Vec<Option<Rc<ItemPath>>> {
    let item = Rc::new(item.clone());
    let mut of_all = Trail::Named(item.clone());
    let mut of_here = of_all.clone();
    let mut names = vec![None; moves.len()];
    for (n, moves) in moves.iter().enumerate().rev() {
        let deleted = |name: &ItemPath| deleted(n, name);
        names[n] = of_here.back(&item, moves, deleted);
        if !beside[n] {
            names[n] = of_all.back(&item, moves, deleted);
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_known_by_the_title_that_it_comes_from() {
        let long =
            "The minutes of the meetings of the whole year of the committee of the neighbours";
        let base = place::slug_from(long);
        for (slug, title, yes) in [
            ("meeting-minutes", "Meeting minutes", true),
            ("meeting-minutes-2", "Meeting minutes", true),
            ("meeting-minutes-of-may", "Meeting minutes", false),
            ("meeting", "Meeting minutes", false),
            ("top-10", "Top 10", true),
            ("top-10-3", "Top 10", true),
            ("top-10", "Top", true),
            (&base, long, true),
            (&numbered(&base, 12), long, true),
        ] {
            assert_eq!(named_after(slug, title), yes, "{slug} {title}");
        }
    }
}
