//! When a synchronization stops to ask before doing anything. Other programs that keep two places equal do the same
//! (rclone does not go on if more than half of the files would be deleted).

use std::collections::BTreeSet;

use library_core::place::{self, Place};
use library_core::{ItemKind, ItemPath};
use sha2::{Digest, Sha256};

use crate::git::Files;

/// Nothing was brought or sent until the person answers. A yes is only for the question with the same `which`: it tells
/// what is asked and about which items, because the same number of others can be missing a minute later. The other
/// numbers can change with every version that arrives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    /// The shared library does not come from the one that was here. `gone`: items that would leave this computer.
    /// `which` also says what library it is now.
    StartedAgain {
        gone: u32,
        another_library: bool,
        which: String,
    },
    /// Many items would disappear. `here`: they are missing on this computer and would be removed for everybody; if not,
    /// others removed them and they would be removed from this computer.
    ManyGone {
        items: u32,
        of: u32,
        here: bool,
        which: String,
    },
}

impl Question {
    /// What a yes to it says yes to.
    pub(crate) fn which(&self) -> &str {
        match self {
            Question::StartedAgain { which, .. } | Question::ManyGone { which, .. } => which,
        }
    }
}

/// Fewer than these are never «many».
const MANY: usize = 5;

/// The items that exist: those with a text.
pub(crate) fn items(files: &Files) -> BTreeSet<ItemPath> {
    files
        .keys()
        .filter_map(|p| match place::understand(p) {
            Some(Place::Text { path, .. }) => Some(path),
            _ => None,
        })
        .collect()
}

/// The items that disappear, always in the same order.
pub(crate) fn gone<'a>(
    before: &'a BTreeSet<ItemPath>,
    after: &'a BTreeSet<ItemPath>,
) -> Vec<&'a ItemPath> {
    before.difference(after).collect()
}

/// Whether so many items disappear that nobody deletes them on purpose: more than half, or every one of a kind.
pub(crate) fn are_many(gone: &[&ItemPath], before: &BTreeSet<ItemPath>) -> bool {
    let whole_kind = |kind: ItemKind| {
        let of_kind = before.iter().filter(|i| i.kind == kind).count();
        of_kind >= MANY && of_kind == gone.iter().filter(|i| i.kind == kind).count()
    };
    gone.len() >= MANY
        && (gone.len() * 2 > before.len() || ItemKind::ALL.iter().any(|k| whole_kind(*k)))
}

/// A short name for what is asked about some items.
pub(crate) fn which(what: &str, items: &[&ItemPath]) -> String {
    let mut hash = Sha256::new();
    hash.update(format!("{what}\n"));
    for item in items {
        hash.update(format!("{item}\n"));
    }
    let hash = hash.finalize();
    hash.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_is_more_than_half_or_a_whole_kind() {
        let of = |kind: ItemKind, n: usize| {
            (0..n).map(move |i| ItemPath {
                kind,
                slug: format!("i{i}"),
            })
        };
        let prompts = |n| of(ItemKind::Prompt, n).collect::<BTreeSet<_>>();
        let many = |before: BTreeSet<ItemPath>, after: BTreeSet<ItemPath>| {
            are_many(&gone(&before, &after), &before)
        };
        assert!(many(prompts(10), prompts(4)));
        assert!(!many(prompts(10), prompts(5)));
        assert!(!many(prompts(4), prompts(0)));
        assert!(many(prompts(5), prompts(0)));
        assert!(!many(prompts(5), prompts(9)));
        let all: BTreeSet<_> = prompts(100)
            .into_iter()
            .chain(of(ItemKind::Skill, 5))
            .collect();
        assert!(many(all, prompts(100)));
    }
}
