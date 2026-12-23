//! What changes between two versions. Unlike the comparison of Git, it only goes into the folders of the format: outside
//! them, a few hundred bytes can unfold into millions of files.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use git2::{ObjectType, Oid, Repository, Tree, TreeEntry};
use library_core::ItemPath;
use library_core::place::{self, Place};

use crate::error::{Result, StoreError};
use crate::git::is_library_folder;
use crate::history;

/// A file that changed: path, before and after.
pub(crate) type ChangedFile = (String, Option<Oid>, Option<Oid>);

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Compared {
    /// Files of the format.
    pub files: Vec<ChangedFile>,
    /// Everything else that changed. A folder that is not of the format is one line, with only its name.
    pub others: BTreeSet<String>,
}

/// How many things can still be looked at. It ends for who prepared a library to take for ever, and the program goes on
/// with what it had seen.
pub(crate) struct Allowance(usize);

impl Allowance {
    /// About a second of work.
    pub fn for_history() -> Allowance {
        Allowance(10_000_000)
    }

    /// For what one person changes at once.
    pub fn for_one_change() -> Allowance {
        Allowance(200_000)
    }

    fn spend(&mut self, n: usize) -> bool {
        let enough = self.0 >= n;
        self.0 = self.0.saturating_sub(n);
        enough
    }
}

/// Writing down a change costs more than passing over what is the same.
const COST_OF_A_CHANGE: usize = 20;
/// A folder with a bigger list than this is not a folder of texts (100,000 names take about 5 MB).
pub(crate) const MAX_FOLDER: usize = 16 * 1024 * 1024;

/// A folder, if its list has a reasonable size: reading it already takes memory.
pub(crate) fn folder(repo: &Repository, id: Oid) -> Result<Tree<'_>> {
    if repo.odb()?.read_header(id)?.0 > MAX_FOLDER {
        return Err(StoreError::TooBig);
    }
    // One that is not well made, as a site can send, is not a failure of ours.
    repo.find_tree(id)
        .map_err(|e| StoreError::BadLibrary(format!("a folder cannot be read: {}", e.message())))
}

fn is_folder(e: &TreeEntry) -> bool {
    e.kind() == Some(ObjectType::Tree)
}

/// A normal file: not a link nor something that points to another library.
fn is_file(e: &TreeEntry) -> bool {
    matches!(e.filemode(), 0o100644 | 0o100755 | 0o100664)
}

/// The order in which Git keeps them: folders as if their name ended in `/`.
fn order(a: &TreeEntry, b: &TreeEntry) -> Ordering {
    let slash = |e: &TreeEntry| is_folder(e).then_some(b'/');
    let name = a.name_bytes().iter().copied().chain(slash(a));
    name.cmp(b.name_bytes().iter().copied().chain(slash(b)))
}

/// Compares two versions by the identifiers of their trees. `None`: there is too much to look at.
pub(crate) fn compare(
    repo: &Repository,
    before: Option<Oid>,
    after: Option<Oid>,
    allowance: &mut Allowance,
) -> Result<Option<Compared>> {
    let mut found = Compared::default();
    let mut pending = vec![(String::new(), 0, before, after)];
    while let Some((above, depth, before, after)) = pending.pop() {
        if before == after {
            continue;
        }
        let both = [before, after].map(|id| id.map(|id| folder(repo, id)).transpose());
        let [before, after] = match both {
            [Err(StoreError::TooBig), _] | [_, Err(StoreError::TooBig)] => return Ok(None),
            [before, after] => [before?, after?],
        };
        let (mut i, mut j) = (0, 0);
        loop {
            let b = before.as_ref().and_then(|t| t.get(i));
            let a = after.as_ref().and_then(|t| t.get(j));
            let turn = match (&b, &a) {
                (None, None) => break,
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (Some(b), Some(a)) => order(b, a),
            };
            let (b, a) = match turn {
                Ordering::Less => (b, None),
                Ordering::Greater => (None, a),
                Ordering::Equal => (b, a),
            };
            i += usize::from(b.is_some());
            j += usize::from(a.is_some());
            if !allowance.spend(1) {
                return Ok(None);
            }
            let same = matches!((&b, &a), (Some(b), Some(a)) if b.id() == a.id() && is_file(b) == is_file(a));
            let Some(any) = b.as_ref().or(a.as_ref()).filter(|_| !same) else {
                continue;
            };
            if !allowance.spend(COST_OF_A_CHANGE) {
                return Ok(None);
            }
            let name = String::from_utf8_lossy(any.name_bytes());
            let path = format!("{above}{name}");
            if is_folder(any) {
                if depth < 4 && (depth > 0 || is_library_folder(&name)) {
                    let id = |e: &Option<TreeEntry>| e.as_ref().map(|e| e.id());
                    pending.push((format!("{path}/"), depth + 1, id(&b), id(&a)));
                } else {
                    found.others.insert(path);
                }
                continue;
            }
            let file = |e: &Option<TreeEntry>| e.as_ref().filter(|e| is_file(e)).map(|e| e.id());
            let odd = |e: &Option<TreeEntry>| e.as_ref().is_some_and(|e| !is_file(e));
            let known =
                std::str::from_utf8(any.name_bytes()).is_ok() && place::understand(&path).is_some();
            if !known || odd(&b) || odd(&a) {
                found.others.insert(path.clone());
            }
            let (b, a) = (file(&b), file(&a));
            if known && b != a {
                found.files.push((path, b, a));
            }
        }
    }
    found.files.sort();
    Ok(Some(found))
}

/// Further back than this it is not looked for who changed something: it is only to say it in a question.
const MAX_BACK: usize = 500;

/// Who changed each item for the last time, and when, going back from a version. Those that are not found in time are not
/// in the answer.
pub(crate) fn last_changes(
    repo: &Repository,
    from: Oid,
    items: impl IntoIterator<Item = ItemPath>,
) -> Result<BTreeMap<ItemPath, (Option<String>, i64)>> {
    let mut wanted: BTreeSet<ItemPath> = items.into_iter().collect();
    let mut found = BTreeMap::new();
    let mut allowance = Allowance::for_history();
    let mut at = repo.find_commit(from)?;
    for _ in 0..MAX_BACK {
        if wanted.is_empty() {
            break;
        }
        let parent = at.parent(0).ok();
        let before = parent.as_ref().map(|p| p.tree_id());
        // What is missing or does not end in the history of others is no reason to stop.
        let Ok(Some(changed)) = compare(repo, before, Some(at.tree_id()), &mut allowance) else {
            break;
        };
        for (path, _, _) in changed.files {
            if let Some(Place::Text { path: item, .. } | Place::Support { path: item, .. }) =
                place::understand(&path)
                && wanted.remove(&item)
            {
                let name = Some(history::author(&at)).filter(|n| !n.is_empty());
                found.insert(item, (name, at.time().seconds()));
            }
        }
        match parent {
            Some(p) => at = p,
            None => break,
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes a tree without any check, as an attacker does.
    fn tree(repo: &Repository, entries: &[(&str, &str, Oid)]) -> Oid {
        let mut bytes = Vec::new();
        for (mode, name, oid) in entries {
            bytes.extend_from_slice(format!("{mode} {name}\0").as_bytes());
            bytes.extend_from_slice(oid.as_bytes());
        }
        repo.odb().unwrap().write(ObjectType::Tree, &bytes).unwrap()
    }

    #[test]
    fn it_says_everything_that_changes_and_does_not_go_outside_the_format() {
        let dir = tempfile::TempDir::new().unwrap();
        let repo = Repository::init_bare(dir.path()).unwrap();
        let blob = |s: &str| repo.blob(s.as_bytes()).unwrap();
        let (one, two) = (blob("1"), blob("2"));
        let file = "100644";
        let before = tree(
            &repo,
            &[
                (file, "gone.en.md", one),
                (file, "link.en.md", one),
                (file, "same.en.md", one),
                (file, "text.en.md", one),
            ],
        );
        let after = tree(
            &repo,
            &[
                ("120000", "link.en.md", one),
                (file, "same.en.md", one),
                (file, "text.en.md", two),
                (file, "virus.exe", one),
            ],
        );
        let top = |folder: Oid| {
            tree(
                &repo,
                &[
                    (file, "README.md", folder),
                    ("40000", "docs", folder),
                    ("40000", "prompts", folder),
                ],
            )
        };
        let (old, new) = (top(before), top(after));
        let mut enough = Allowance::for_one_change();
        let found = compare(&repo, Some(old), Some(new), &mut enough)
            .unwrap()
            .unwrap();
        let file = |name: &str, b, a| (format!("prompts/{name}.en.md"), b, a);
        assert_eq!(
            found.files,
            [
                file("gone", Some(one), None),
                file("link", Some(one), None),
                file("text", Some(one), Some(two)),
            ]
        );
        let others: Vec<&str> = found.others.iter().map(String::as_str).collect();
        assert_eq!(
            others,
            [
                "README.md",
                "docs",
                "prompts/link.en.md",
                "prompts/virus.exe"
            ]
        );
        assert_eq!(
            compare(&repo, None, Some(new), &mut Allowance(50)).unwrap(),
            None
        );
    }
}
