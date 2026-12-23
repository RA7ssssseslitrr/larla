//! What can still be read of the versions of a library, piece by piece, and where its history has to be cut.

use std::collections::{BTreeSet, HashMap, HashSet};

use git2::{ObjectType, Oid, Repository};

use crate::error::StoreError;

pub(crate) struct Pieces<'r> {
    repo: &'r Repository,
    /// Whether each piece, and all that is inside it, can be read to the last letter. The versions that one comes from
    /// are not inside it.
    known: HashMap<Oid, bool>,
    /// Those that were damaged and have now a good copy, already in its place.
    mended: HashSet<Oid>,
    visited: HashSet<Oid>,
    /// Versions that come from another one that cannot be read: the history starts again in them.
    pub cut: BTreeSet<Oid>,
    /// Good versions from which only one that cannot be read came: they are left at the end of their own line.
    pub left: BTreeSet<Oid>,
    /// The disk did not answer, which is not the same as damage.
    pub disk: Option<StoreError>,
}

impl<'r> Pieces<'r> {
    pub fn of(repo: &'r Repository) -> Self {
        Pieces {
            repo,
            known: HashMap::new(),
            mended: HashSet::new(),
            visited: HashSet::new(),
            cut: BTreeSet::new(),
            left: BTreeSet::new(),
            disk: None,
        }
    }

    /// The pieces that are directly inside another one, or why it cannot be read.
    fn inside(&self, piece: Oid) -> Result<Vec<Oid>, git2::Error> {
        // Git compares what it reads with its name, so a changed letter is an error too.
        match self.repo.odb()?.read(piece)?.kind() {
            ObjectType::Commit => Ok(vec![self.repo.find_commit(piece)?.tree_id()]),
            ObjectType::Tree => {
                // One that is not well made came like that from others: nothing happened to it here.
                let Ok(tree) = self.repo.find_tree(piece) else {
                    return Ok(Vec::new());
                };
                // What others put there from another repository has nothing here.
                let ours = tree.iter().filter(|e| e.kind() != Some(ObjectType::Commit));
                Ok(ours.map(|e| e.id()).collect())
            }
            _ => Ok(Vec::new()),
        }
    }

    /// Whether a piece can be read with everything inside it.
    pub fn is_good(&mut self, piece: Oid) -> bool {
        let mut pending = vec![(piece, None)];
        while let Some((piece, inside)) = pending.pop() {
            if self.known.contains_key(&piece) {
                continue;
            }
            let inside: Vec<Oid> = match inside {
                // Those that it has were looked at after it was put here again.
                Some(inside) => inside,
                None => match self.inside(piece) {
                    Ok(inside) => {
                        let first: Vec<_> = inside.iter().map(|i| (*i, None)).collect();
                        pending.push((piece, Some(inside)));
                        pending.extend(first);
                        continue;
                    }
                    Err(e) => {
                        let e = StoreError::from(e);
                        if matches!(e, StoreError::Disk(_)) {
                            self.disk.get_or_insert(e);
                        }
                        self.known.insert(piece, false);
                        continue;
                    }
                },
            };
            let good = inside.iter().all(|i| self.known.get(i) == Some(&true));
            self.known.insert(piece, good);
        }
        self.known.get(&piece) == Some(&true)
    }

    /// There is a good copy of it now.
    pub fn is_mended(&mut self, piece: Oid) {
        self.known.insert(piece, true);
        self.mended.insert(piece);
    }

    /// Looks at a version and at all those that it comes from.
    pub fn go_back(&mut self, from: Oid) {
        let mut pending = vec![from];
        while let Some(version) = pending.pop() {
            if !self.visited.insert(version) {
                continue;
            }
            let good = self.is_good(version);
            // If not even this can be read, nobody knows what came before.
            let Ok(commit) = self.repo.find_commit(version) else {
                continue;
            };
            let before: Vec<Oid> = commit.parent_ids().collect();
            let readable: Vec<Oid> = before
                .iter()
                .copied()
                .filter(|b| self.is_good(*b))
                .collect();
            if !good || readable.len() < before.len() {
                if good {
                    self.cut.insert(version);
                }
                self.left.extend(readable);
            }
            pending.extend(before);
        }
    }

    pub fn went_by(&self, version: Oid) -> bool {
        self.visited.contains(&version)
    }

    /// Whether every version that was looked at is good.
    pub fn are_whole(&self) -> bool {
        self.visited
            .iter()
            .all(|v| self.known.get(v) == Some(&true))
    }

    /// The good ones that are still to be copied.
    pub fn to_copy(&self) -> impl Iterator<Item = Oid> {
        let good = self.known.iter().filter(|(_, good)| **good);
        good.map(|(piece, _)| *piece)
            .filter(|piece| !self.mended.contains(piece))
    }
}
