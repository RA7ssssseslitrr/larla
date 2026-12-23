//! Saving a collection that somebody else can be changing at the same time.

use app_shared::{
    ApiError, Collection, CollectionDraft, DeleteCollection, ErrorCode, ListCollections,
    SaveCollection,
};

use super::join::join;
use crate::transport::call;

/// Changing again and again while it is being saved is not a person.
const TRIES: u32 = 5;

pub struct Saved {
    pub collection: Collection,
    /// Somebody else had changed it, and both changes are in it.
    pub joined: bool,
    /// Both changed the order, and this is the one that did not stay.
    pub other_order: Option<Vec<app_shared::ItemRef>>,
}

pub enum NotSaved {
    Failed(ApiError),
    /// The name or the description that the others gave it and the ones of the person are not the same: the person
    /// chooses. This is how it is now.
    BothNamed(Box<Collection>),
}

impl From<ApiError> for NotSaved {
    fn from(error: ApiError) -> NotSaved {
        NotSaved::Failed(error)
    }
}

impl NotSaved {
    pub fn error(self) -> ApiError {
        match self {
            NotSaved::Failed(error) => error,
            NotSaved::BothNamed(_) => ErrorCode::ChangedMeanwhile.into(),
        }
    }
}

/// `base`: what the person had in front, with its fingerprint. `mine`: how they leave it.
pub async fn save(mut base: Collection, mut mine: Collection) -> Result<Saved, NotSaved> {
    let (mut joined, mut other_order) = (false, None);
    for _ in 0..TRIES {
        let order = SaveCollection {
            draft: CollectionDraft {
                id: Some(mine.id.clone()),
                library: mine.library.clone(),
                name: mine.name.clone(),
                description: mine.description.clone(),
                items: mine.items.clone(),
                expected: Some(base.fingerprint.clone()),
            },
        };
        match call(order).await {
            Ok(collection) => {
                return Ok(Saved {
                    collection,
                    joined,
                    other_order,
                });
            }
            Err(error) if error.code == ErrorCode::ChangedMeanwhile => {
                let now = call(ListCollections {}).await?;
                let Some(theirs) = now.into_iter().find(|c| c.id == base.id) else {
                    return Err(NotSaved::Failed(ErrorCode::NotFound.into()));
                };
                let both = join(&base, &mine, &theirs);
                if both.both_named {
                    return Err(NotSaved::BothNamed(Box::new(theirs)));
                }
                joined = true;
                other_order = both.other_order.or(other_order);
                (base, mine) = (theirs, both.kept);
            }
            Err(error) => return Err(error.into()),
        }
    }
    Err(NotSaved::Failed(ErrorCode::ChangedMeanwhile.into()))
}

/// Deletes a collection as the person saw it. What they changed a moment ago can have been saved since then: only if
/// what is there is not what they saw, it stays and the answer is that it changed.
pub async fn delete(seen: &Collection) -> Result<(), ApiError> {
    let mut expected = seen.fingerprint.clone();
    for _ in 0..TRIES {
        let order = DeleteCollection {
            id: seen.id.clone(),
            expected: Some(expected.clone()),
        };
        match call(order).await {
            // Somebody deleted it before: it is what the person wanted.
            Err(error) if error.code == ErrorCode::NotFound => return Ok(()),
            Err(error) if error.code == ErrorCode::ChangedMeanwhile => {
                let all = call(ListCollections {}).await?;
                let Some(now) = all.into_iter().find(|c| c.id == seen.id) else {
                    return Ok(());
                };
                if !is_as_seen(&now, seen) {
                    return Err(error);
                }
                expected = now.fingerprint;
            }
            answer => return answer,
        }
    }
    Err(ErrorCode::ChangedMeanwhile.into())
}

fn is_as_seen(now: &Collection, seen: &Collection) -> bool {
    (&now.name, &now.description, &now.items) == (&seen.name, &seen.description, &seen.items)
}
