//! Lists of items of a library, in the order the person chose.

use app_shared::*;
use library_core::fingerprint;
use library_core::manifest::{CollectionFile, MAX_DESCRIPTION, MAX_NAME};
use library_core::place::{self, Place};
use library_core::safety::{for_a_list, hidden};
use library_store::{Reason, StoreError};

use crate::error::{invalid, store};
use crate::items::place_of;
use crate::{Service, libraries, lock};

/// More than this is not a list that somebody reads.
const MAX_ITEMS: usize = 2_000;

fn fingerprint_of(c: &CollectionFile) -> String {
    fingerprint::of_text(&c.write())
}

/// Whether the file of a collection is still the one that the person opened.
fn is_still(expected: &str, now: Option<&[u8]>) -> bool {
    now.and_then(|bytes| std::str::from_utf8(bytes).ok())
        .and_then(|text| CollectionFile::read(text).ok())
        .is_some_and(|c| fingerprint::same(expected, &fingerprint_of(&c)))
}

impl Service {
    pub(crate) fn collections(&self) -> ApiResult<Vec<Collection>> {
        self.refresh_all();
        let records = lock(&self.records).clone();
        let catalog = lock(&self.catalog);
        let mut found = Vec::new();
        for record in &records {
            let Some(shelf) = catalog.shelves.get(&record.id) else {
                continue;
            };
            for (slug, c) in &shelf.snapshot.collections {
                found.push(Collection {
                    id: format!("{}/{slug}", record.id),
                    library: record.id.clone(),
                    name: for_a_list(&c.name),
                    // It can have several lines.
                    description: hidden::remove(&c.description),
                    items: c
                        .items
                        .iter()
                        .filter_map(|i| place_of(i))
                        .filter(|p| shelf.snapshot.items.contains_key(p))
                        .map(|path| ItemRef {
                            library: record.id.clone(),
                            path,
                        })
                        .collect(),
                    can_edit: libraries::can_edit(record),
                    fingerprint: fingerprint_of(c),
                });
            }
        }
        Ok(found)
    }

    pub(crate) fn collection(&self, id: &str) -> ApiResult<Collection> {
        self.collections()?
            .into_iter()
            .find(|c| c.id == id)
            .ok_or_else(|| ErrorCode::NotFound.into())
    }

    pub(crate) fn put_collection(&self, draft: CollectionDraft) -> ApiResult<Collection> {
        let name = draft.name.trim().to_owned();
        if name.is_empty() || name.chars().count() > MAX_NAME {
            return Err(invalid("name"));
        }
        if draft.description.chars().count() > MAX_DESCRIPTION {
            return Err(invalid("description"));
        }
        // A shared library cannot point to items that others do not have.
        if draft.items.len() > MAX_ITEMS || draft.items.iter().any(|i| i.library != draft.library) {
            return Err(invalid("items"));
        }
        let slug = match &draft.id {
            None => None,
            Some(id) => match id.split_once('/') {
                Some((library, slug)) if library == draft.library && place::is_slug(slug) => {
                    Some(slug.to_owned())
                }
                _ => return Err(ErrorCode::NotFound.into()),
            },
        };
        let file = CollectionFile {
            name: name.clone(),
            description: draft.description.trim().to_owned(),
            items: draft.items.iter().map(|i| i.path.to_string()).collect(),
        };
        let slug = self
            .editable(&draft.library)?
            .edit(&self.writer(), Reason::Edited, |d| {
                match slug {
                    Some(slug) => {
                        let now = d.raw_file(&Place::Collection(slug.clone()).file())?;
                        match (&draft.expected, now) {
                            // Somebody changed it, or removed it, while the person had it open.
                            (Some(e), now) if !is_still(e, now.as_deref()) => {
                                Err(StoreError::ChangedMeanwhile)
                            }
                            (_, None) => Err(StoreError::NotFound),
                            _ => d.change_collection(&slug, &file),
                        }
                    }
                    None => {
                        let slug = d.free_collection(&name);
                        d.put_collection(&slug, &file)?;
                        Ok(slug)
                    }
                }
            })
            .map_err(store)?;
        self.after_change(&draft.library)?;
        self.collection(&format!("{}/{slug}", draft.library))
    }

    pub(crate) fn drop_collection(&self, id: &str, expected: Option<&str>) -> ApiResult<()> {
        let (library, slug) = id.split_once('/').ok_or(ErrorCode::NotFound)?;
        if !place::is_slug(slug) {
            return Err(ErrorCode::NotFound.into());
        }
        self.editable(library)?
            .edit(&self.writer(), Reason::Edited, |d| {
                let now = d.raw_file(&Place::Collection(slug.to_owned()).file())?;
                // One that is not there any more is not one that changed: what the person wanted is already so.
                if now.is_some() && expected.is_some_and(|e| !is_still(e, now.as_deref())) {
                    return Err(StoreError::ChangedMeanwhile);
                }
                d.remove_collection(slug)
            })
            .map_err(store)?;
        self.after_change(library)
    }
}
