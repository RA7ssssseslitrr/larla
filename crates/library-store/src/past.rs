//! Every version that there is on this computer, one after the other.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::rc::Rc;

use git2::{Commit, Oid};
use library_core::ItemPath;

use crate::error::Result;
use crate::git::KEPT;
use crate::history::deletes;
use crate::library::Held;
use crate::names::{self, Move};

/// Further back than this, history is not looked at: it would make every screen wait.
pub(crate) const MAX_VERSIONS_READ: usize = 20_000;

/// Every version that exists on this computer, the newest first: those of the library and those that were joined into
/// one before sending them. The walk of Git gives nothing if one of them cannot be read. In this one, only that one and
/// those before it are missing.
pub(crate) fn walk<'h>(held: &'h Held) -> Result<impl Iterator<Item = Commit<'h>>> {
    let mut walk = Walk {
        held,
        seen: HashSet::new(),
        waiting: HashMap::new(),
        turns: BinaryHeap::new(),
    };
    walk.add(held.head()?);
    for kept in held.repo.references_glob(&format!("{KEPT}/*"))? {
        match kept.map(|r| r.target()) {
            Ok(Some(version)) => walk.add(version),
            _ => held.library.the_past_is_damaged(),
        }
    }
    Ok(walk.take(MAX_VERSIONS_READ))
}

struct Walk<'h> {
    held: &'h Held<'h>,
    seen: HashSet<Oid>,
    waiting: HashMap<Oid, Commit<'h>>,
    /// The moment of each one that waits and, in the same moment, the one that was found first.
    turns: BinaryHeap<(i64, Reverse<usize>, Oid)>,
}

impl Walk<'_> {
    fn add(&mut self, version: Oid) {
        if !self.seen.insert(version) {
            return;
        }
        let Ok(commit) = self.held.repo.find_commit(version) else {
            self.held.library.the_past_is_damaged();
            return;
        };
        let turn = Reverse(self.seen.len());
        self.turns.push((commit.time().seconds(), turn, version));
        self.waiting.insert(version, commit);
    }
}

impl<'h> Iterator for Walk<'h> {
    type Item = Commit<'h>;

    fn next(&mut self) -> Option<Commit<'h>> {
        let (_, _, version) = self.turns.pop()?;
        let commit = self.waiting.remove(&version)?;
        for before in commit.parent_ids() {
            self.add(before);
        }
        Some(commit)
    }
}

/// Whether a version says that it comes from another one that is not here any more.
pub(crate) fn lost_its_past(commit: &Commit) -> bool {
    let mut lines = commit.raw_header_bytes().split(|b| *b == b'\n');
    let says_so = lines.any(|l| l.starts_with(b"parent "));
    says_so && commit.parent(0).is_err()
}

/// Of these versions, those that the library of today comes from. The rest were joined into one before sending them.
fn of_the_library(held: &Held, commits: &[Commit]) -> Result<HashSet<Oid>> {
    let all: HashMap<Oid, &Commit> = commits.iter().map(|c| (c.id(), c)).collect();
    let mut found = HashSet::new();
    let mut pending = vec![held.head()?];
    while let Some(version) = pending.pop() {
        if found.insert(version)
            && let Some(commit) = all.get(&version)
        {
            pending.extend(commit.parent_ids());
        }
    }
    Ok(found)
}

/// The same versions as [`walk`], the oldest first. The clock of a computer can be wrong and a second has room for many
/// versions, so first come those that a version comes from, whatever their moment. In the same moment, what was written
/// here goes before what was sent from it, and each line of versions goes whole.
pub(crate) fn in_order<'h>(held: &'h Held) -> Result<Vec<Commit<'h>>> {
    let commits: Vec<Commit> = walk(held)?.collect();
    let place: HashMap<Oid, usize> = commits
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id(), i))
        .collect();
    let of_the_library = of_the_library(held, &commits)?;
    let mut waiting = vec![0usize; commits.len()];
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); commits.len()];
    for (i, commit) in commits.iter().enumerate() {
        for parent in commit.parent_ids() {
            if let Some(&before) = place.get(&parent) {
                waiting[i] += 1;
                next[before].push(i);
            }
        }
    }
    let mut turns = 0usize..;
    let mut turn = |i: usize| {
        let sent = of_the_library.contains(&commits[i].id());
        Reverse((commits[i].time().seconds(), sent, Reverse(turns.next()), i))
    };
    let mut ready: BinaryHeap<_> = (0..commits.len())
        .filter(|&i| waiting[i] == 0)
        .map(&mut turn)
        .collect();
    let mut order = Vec::with_capacity(commits.len());
    while let Some(Reverse((_, _, _, i))) = ready.pop() {
        order.push(i);
        for &after in &next[i] {
            waiting[after] -= 1;
            if waiting[after] == 0 {
                ready.push(turn(after));
            }
        }
    }
    let mut commits: Vec<Option<Commit>> = commits.into_iter().map(Some).collect();
    Ok(order
        .into_iter()
        .filter_map(|i| commits[i].take())
        .collect())
}

/// Every version, the oldest first, with what it takes to follow an item that changed its name.
pub(crate) struct Past<'h> {
    pub commits: Vec<Commit<'h>>,
    pub moves: Vec<Vec<Move>>,
    /// Whether each one is only of this computer.
    beside: Vec<bool>,
}

impl<'h> Past<'h> {
    pub fn of(held: &'h Held) -> Result<Self> {
        let commits = in_order(held)?;
        let of_the_library = of_the_library(held, &commits)?;
        let moves = commits.iter().map(|c| names::moves(&held.repo, c));
        let beside = commits.iter().map(|c| !of_the_library.contains(&c.id()));
        Ok(Past {
            moves: moves.collect(),
            beside: beside.collect(),
            commits,
        })
    }

    /// The name that an item had in each version.
    pub fn names(&self, item: &ItemPath) -> Vec<Option<Rc<ItemPath>>> {
        names::through(&self.moves, item, &self.beside, |n, name| {
            deletes(&self.commits[n], name)
        })
    }
}
