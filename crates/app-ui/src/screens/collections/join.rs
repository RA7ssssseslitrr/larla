//! Two changes to the same collection, made at the same time from two places, in one. Without the page, to be able to
//! test it.

use app_shared::{Collection, ItemRef};

/// What is kept, and what the other side did that had to give way.
#[derive(Clone, Debug, PartialEq)]
pub struct Joined {
    pub kept: Collection,
    /// Both changed the name or the description, each one in its way.
    pub both_named: bool,
    /// Both changed the order: this is the one of the others, with the same texts that are kept.
    pub other_order: Option<Vec<ItemRef>>,
}

/// `base`: how it was before both. What only one of them changed is kept as they left it; where both did, what the
/// person did.
pub fn join(base: &Collection, mine: &Collection, theirs: &Collection) -> Joined {
    let (name, one) = one_of(&base.name, &mine.name, &theirs.name);
    let (description, other) = one_of(&base.description, &mine.description, &theirs.description);
    let (items, other_order) = join_items(&base.items, &mine.items, &theirs.items);
    let kept = Collection {
        name,
        description,
        items,
        ..theirs.clone()
    };
    Joined {
        kept,
        both_named: one || other,
        other_order,
    }
}

fn one_of(base: &str, mine: &str, theirs: &str) -> (String, bool) {
    let both = mine != base && theirs != base && mine != theirs;
    let kept = if mine == base { theirs } else { mine };
    (kept.to_owned(), both)
}

/// The texts of both, without the ones that any of them took out. The second value is the order of the others, when both
/// changed it.
pub fn join_items(
    base: &[ItemRef],
    mine: &[ItemRef],
    theirs: &[ItemRef],
) -> (Vec<ItemRef>, Option<Vec<ItemRef>>) {
    let taken_out =
        |item: &ItemRef| base.contains(item) && !(mine.contains(item) && theirs.contains(item));
    let with_the_rest = |first: &[ItemRef], rest: &[ItemRef]| {
        let mut all: Vec<ItemRef> = first.iter().filter(|i| !taken_out(i)).cloned().collect();
        for (at, item) in rest.iter().enumerate() {
            if !all.contains(item) && !taken_out(item) {
                all.insert(place_for(&all, rest, at), item.clone());
            }
        }
        all
    };
    let (as_mine, as_theirs) = (with_the_rest(mine, theirs), with_the_rest(theirs, mine));
    if in_the_same_order(base, mine) {
        (as_theirs, None)
    } else if in_the_same_order(base, theirs) || in_the_same_order(mine, theirs) {
        (as_mine, None)
    } else {
        (as_mine, Some(as_theirs))
    }
}

/// Beside the one that it had beside it.
fn place_for(all: &[ItemRef], from: &[ItemRef], at: usize) -> usize {
    let place = |item: &ItemRef| all.iter().position(|i| i == item);
    let before = from[..at].iter().rev().find_map(place).map(|n| n + 1);
    before
        .or_else(|| from[at + 1..].iter().find_map(place))
        .unwrap_or(all.len())
}

/// The ones that both have go one after another in the same way.
fn in_the_same_order(one: &[ItemRef], other: &[ItemRef]) -> bool {
    let ours = one.iter().filter(|i| other.contains(i));
    ours.eq(other.iter().filter(|i| one.contains(i)))
}

#[cfg(test)]
mod tests {
    use library_core::{ItemKind, ItemPath};

    use super::*;

    fn items(names: &str) -> Vec<ItemRef> {
        let item = |name: char| ItemRef {
            library: "team".into(),
            path: ItemPath {
                kind: ItemKind::Prompt,
                slug: name.into(),
            },
        };
        names.chars().map(item).collect()
    }

    fn names(items: &[ItemRef]) -> String {
        items.iter().map(|i| i.path.slug.as_str()).collect()
    }

    fn collection(name: &str, description: &str, of: &str) -> Collection {
        Collection {
            id: "team/one".into(),
            library: "team".into(),
            name: name.into(),
            description: description.into(),
            items: items(of),
            can_edit: true,
            fingerprint: format!("{name}{description}{of}"),
        }
    }

    #[test]
    fn what_each_one_adds_and_takes_out_is_joined() {
        // (before, mine, theirs, together)
        for (base, mine, theirs, together) in [
            ("abc", "abcd", "abc", "abcd"),
            ("abc", "abc", "abcd", "abcd"),
            ("abc", "abcd", "abce", "abcde"),
            ("abc", "ac", "abcd", "acd"),
            ("abc", "bc", "ab", "b"),
            // Each one beside the text that it was put beside.
            ("abc", "axbc", "abcy", "axbcy"),
            ("abc", "xabc", "abc", "xabc"),
            // Both added the same one.
            ("ab", "abc", "acb", "acb"),
            // One took out what the other one had moved.
            ("abc", "cab", "bc", "cb"),
            ("", "a", "b", "ba"),
            ("ab", "", "abc", "c"),
        ] {
            let (all, other) = join_items(&items(base), &items(mine), &items(theirs));
            assert_eq!(names(&all), together, "{base} {mine} {theirs}");
            assert_eq!(other, None, "{base} {mine} {theirs}");
        }
    }

    #[test]
    fn the_order_of_the_only_one_who_changed_it_is_kept() {
        for (base, mine, theirs, together) in [
            ("abc", "cba", "abc", "cba"),
            ("abc", "abc", "cba", "cba"),
            ("abc", "cba", "abcd", "cdba"),
            ("abc", "abcd", "cba", "cdba"),
            // The same change, made twice.
            ("abc", "cba", "cba", "cba"),
        ] {
            let (all, other) = join_items(&items(base), &items(mine), &items(theirs));
            assert_eq!(names(&all), together, "{base} {mine} {theirs}");
            assert_eq!(other, None, "{base} {mine} {theirs}");
        }
    }

    #[test]
    fn when_both_change_the_order_mine_stays_and_the_other_one_is_told() {
        let (all, other) = join_items(&items("abc"), &items("cab"), &items("bacd"));
        assert_eq!(names(&all), "cdab");
        // With the same texts, to be able to choose it.
        assert_eq!(names(&other.unwrap_or_default()), "bacd");
    }

    #[test]
    fn the_name_is_told_only_when_both_changed_it() {
        let base = collection("Lunes", "", "ab");
        let renamed = collection("Los lunes", "", "ab");
        let added = collection("Lunes", "", "abc");
        let joined = join(&base, &renamed, &added);
        assert_eq!(joined.kept.name, "Los lunes");
        assert_eq!(names(&joined.kept.items), "abc");
        // It is saved over the one of the others.
        assert_eq!(joined.kept.fingerprint, added.fingerprint);
        assert!(!joined.both_named);

        let other = collection("Cada lunes", "Para empezar", "ab");
        let joined = join(&base, &renamed, &other);
        assert!(joined.both_named);
        assert_eq!(joined.kept.name, "Los lunes");
        assert_eq!(joined.kept.description, "Para empezar");
        assert!(!join(&base, &renamed, &renamed).both_named);
    }
}
