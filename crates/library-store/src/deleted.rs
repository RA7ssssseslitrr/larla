//! What was deleted, or left behind, and can come back.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use git2::{Oid, Repository};
use library_core::place::{self, Names, Place};
use library_core::{ItemPath, Lang, file};

use crate::compare::{Allowance, compare};
use crate::error::{Result, StoreError};
use crate::git::{self, HEAD};
use crate::history::{changed, deletes};
use crate::library::{Held, Library, Reason, Writer};
use crate::local::LocalState;
use crate::names;
use crate::past::in_order;

#[derive(Clone, Debug, PartialEq)]
pub struct Deleted {
    pub path: ItemPath,
    pub title: String,
    pub at: i64,
}

fn item_of(place: Place) -> Option<ItemPath> {
    match place {
        Place::Text { path, .. } | Place::Support { path, .. } => Some(path),
        _ => None,
    }
}

fn is_text(path: &str) -> bool {
    matches!(place::understand(path), Some(Place::Text { .. }))
}

/// The title of the main text of an item: `SKILL.md` or, in the rest, the one in English if there is one.
fn title_of(repo: &Repository, files: &BTreeMap<String, Oid>) -> Option<String> {
    let mut texts: Vec<(Option<Lang>, Oid)> = files
        .iter()
        .filter_map(|(path, oid)| match place::understand(path) {
            Some(Place::Text { lang, .. }) => Some((lang, *oid)),
            _ => None,
        })
        .collect();
    texts.sort_by_key(|(lang, _)| *lang);
    texts
        .iter()
        .find_map(|(lang, oid)| file::read(&git::text(repo, *oid).ok()?, *lang).ok())
        .map(|t| t.meta.title)
}

impl Library {
    /// The items that were deleted and do not exist any more, the last one first. A skill that lost its text is one of
    /// them, although the rest of its files are still here: without its text nobody sees it.
    pub fn deleted(&self) -> Result<Vec<Deleted>> {
        let held = self.hold()?;
        held.absorb()?;
        Ok(self.deletions(&held)?.into_iter().map(|(d, _)| d).collect())
    }

    /// Each item that is not here any more, with the last files that it had on this computer. They can be newer than what
    /// was deleted: what the person wrote and never got to the others. Nobody deletes some of them, but their line of
    /// versions was left behind, so they are here too.
    pub(crate) fn deletions(&self, held: &Held) -> Result<Vec<(Deleted, BTreeMap<String, Oid>)>> {
        let repo = &held.repo;
        let alive: HashSet<ItemPath> = git::files_of(repo, git::target(repo, HEAD)?)?
            .into_values()
            .filter_map(|known| match known.place {
                Place::Text { path, .. } => Some(path),
                _ => None,
            })
            .collect();
        // In the order in which they went away, the last one first.
        let mut gone: Vec<(ItemPath, i64)> = Vec::new();
        let mut last: HashMap<ItemPath, BTreeMap<String, Oid>> = HashMap::new();
        let mut seen: HashSet<ItemPath> = HashSet::new();
        // Items that only got another name: they were not deleted.
        let mut renamed: HashSet<ItemPath> = HashSet::new();
        // The last time that each one did.
        let mut moved: HashMap<ItemPath, i64> = HashMap::new();
        let mut allowance = Allowance::for_history();
        for commit in in_order(held)?.into_iter().rev() {
            let files = match changed(repo, &commit, &mut allowance) {
                Ok(Some(files)) => files,
                Ok(None) => break,
                Err(_) => {
                    self.the_past_is_damaged();
                    // Without the one before, what it changed can be anything that it has.
                    match compare(repo, None, Some(commit.tree_id()), &mut allowance) {
                        Ok(Some(all)) => all.files,
                        _ => continue,
                    }
                }
            };
            // What had that name before it was deleted is another item.
            renamed.retain(|item| !deletes(&commit, item));
            for (old, _) in names::moves(repo, &commit) {
                moved.entry(old.clone()).or_insert(commit.time().seconds());
                renamed.insert(old);
            }
            let touched: BTreeSet<ItemPath> = files
                .iter()
                .filter_map(|(path, _, _)| item_of(place::understand(path)?))
                .filter(|item| {
                    !alive.contains(item) && !last.contains_key(item) && !renamed.contains(item)
                })
                .collect();
            let tree = commit.tree()?;
            for item in touched {
                if seen.insert(item.clone()) {
                    gone.push((item.clone(), commit.time().seconds()));
                }
                let Ok(files) = git::files_of_item(repo, &tree, &item) else {
                    self.the_past_is_damaged();
                    continue;
                };
                if files.keys().any(|path| is_text(path)) {
                    last.insert(item, files);
                }
            }
        }
        let with_files = gone
            .into_iter()
            .filter_map(|(path, at)| last.remove(&path).map(|files| (path, at, files)));
        let mut found = with_files
            .map(|(path, at, files)| {
                let title = title_of(repo, &files).unwrap_or_else(|| path.slug.clone());
                (Deleted { path, title, at }, files)
            })
            .collect();
        self.replaced(repo, &alive, &moved, &mut found);
        Ok(found)
    }

    /// The items that went away because the shared library was started again: there is no version that deletes them, so
    /// the day comes from the note that was taken then.
    fn replaced(
        &self,
        repo: &Repository,
        alive: &HashSet<ItemPath>,
        moved: &HashMap<ItemPath, i64>,
        found: &mut Vec<(Deleted, BTreeMap<String, Oid>)>,
    ) {
        let notes = LocalState::load(self.dir()).unwrap_or_default().replaced;
        for note in &notes {
            let Ok(there) = Oid::from_str(&note.tip)
                .map_err(StoreError::from)
                .and_then(|tip| git::files_of(repo, Some(tip)))
            else {
                continue;
            };
            let mut items: BTreeMap<ItemPath, BTreeMap<String, Oid>> = BTreeMap::new();
            for (path, known) in there {
                if let Some(item) = item_of(known.place).filter(|i| !alive.contains(i)) {
                    items.entry(item).or_default().insert(path, known.oid);
                }
            }
            // One that got another name afterwards was still here.
            items.retain(|item, files| {
                files.keys().any(|path| is_text(path))
                    && moved.get(item).is_none_or(|at| *at < note.at)
            });
            for (path, files) in items {
                if let Some((deleted, _)) = found.iter_mut().find(|(d, _)| d.path == path) {
                    deleted.at = deleted.at.max(note.at);
                } else {
                    let title = title_of(repo, &files).unwrap_or_else(|| path.slug.clone());
                    let at = note.at;
                    found.push((Deleted { path, title, at }, files));
                }
            }
        }
        if !notes.is_empty() {
            found.sort_by_key(|(d, _)| Reverse(d.at));
        }
    }

    pub fn restore_deleted(&self, who: &Writer, item: &ItemPath) -> Result<()> {
        let files = {
            let held = self.hold()?;
            let all = self.deletions(&held)?;
            all.into_iter()
                .find(|(d, _)| d.path == *item)
                .ok_or(StoreError::NotFound)?
                .1
        };
        self.edit(who, Reason::Restored, |draft| {
            let here = draft.paths(item);
            if here.iter().any(|path| is_text(path)) {
                return Err(StoreError::AlreadyExists);
            }
            // The files that are still here stay as they are now.
            let mut names = Names::default();
            for path in &here {
                names.take(path);
            }
            for (path, oid) in &files {
                if names.take(path) {
                    // If it cannot be read, it cannot be one of the texts of today.
                    draft.repo.find_blob(*oid)?;
                    draft.put_oid(path, *oid);
                }
            }
            Ok(())
        })
    }
}
