//! Changes to what a collection has, without the page, to be able to test them.

use app_shared::{Collection, ItemRef, LibraryInfo};

/// With it, at the end; or without it. Nothing is twice.
pub fn with_or_without(items: &[ItemRef], item: &ItemRef, on: bool) -> Vec<ItemRef> {
    let mut items = items.to_vec();
    if !on {
        items.retain(|i| i != item);
    } else if !items.contains(item) {
        items.push(item.clone());
    }
    items
}

/// Undoing: it goes back to its place, or to the end if the list is shorter now.
pub fn put_back(items: &[ItemRef], item: &ItemRef, at: usize) -> Vec<ItemRef> {
    let mut items = with_or_without(items, item, false);
    items.insert(at.min(items.len()), item.clone());
    items
}

/// The collections of each library, in the order of the libraries. Those without any do not appear.
pub fn by_library(
    collections: Vec<Collection>,
    libraries: Vec<LibraryInfo>,
) -> Vec<(LibraryInfo, Vec<Collection>)> {
    libraries
        .into_iter()
        .filter_map(|library| {
            let own: Vec<_> = collections
                .iter()
                .filter(|c| c.library == library.id)
                .cloned()
                .collect();
            (!own.is_empty()).then_some((library, own))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use library_core::{ItemKind, ItemPath};

    use super::*;

    fn item(slug: &str) -> ItemRef {
        ItemRef {
            library: "personal".into(),
            path: ItemPath {
                kind: ItemKind::Prompt,
                slug: slug.into(),
            },
        }
    }

    #[test]
    fn what_is_added_goes_last_and_only_once() {
        let items = [item("a"), item("b")];
        assert_eq!(
            with_or_without(&items, &item("c"), true),
            [item("a"), item("b"), item("c")]
        );
        assert_eq!(with_or_without(&items, &item("a"), true), items);
        assert_eq!(with_or_without(&items, &item("a"), false), [item("b")]);
        assert_eq!(with_or_without(&items, &item("z"), false), items);
    }

    #[test]
    fn what_was_removed_goes_back_to_its_place() {
        let items = [item("a"), item("c")];
        assert_eq!(
            put_back(&items, &item("b"), 1),
            [item("a"), item("b"), item("c")]
        );
        // Others were removed meanwhile, or it was added again.
        assert_eq!(put_back(&[], &item("b"), 5), [item("b")]);
        assert_eq!(put_back(&items, &item("c"), 0), [item("c"), item("a")]);
    }
}
