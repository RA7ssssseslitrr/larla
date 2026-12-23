//! The collections of the demo.

use super::*;

impl Demo {
    pub fn keep_collection(&self, order: SaveCollection) -> ApiResult<Collection> {
        let CollectionDraft {
            id,
            library,
            name,
            description,
            items,
            expected,
        } = order.draft;
        if !self.library(&library)?.can_edit {
            return Err(ErrorCode::ReadOnlyLibrary.into());
        }
        if name.trim().is_empty() || name.chars().count() > 100 {
            return Err(ApiError::new(ErrorCode::Invalid).field("name"));
        }
        if items.iter().any(|i| i.library != library) {
            return Err(ApiError::new(ErrorCode::Invalid).field("items"));
        }
        if let Some(id) = &id {
            let mut all = self.collections.borrow_mut();
            if in_out::others_change_collections() && !self.touch() {
                in_out::others_change(&mut all, id);
            }
            let now = all.iter().find(|c| c.id == *id);
            if expected.is_some_and(|e| now.is_none_or(|now| e != now.fingerprint)) {
                return Err(ErrorCode::ChangedMeanwhile.into());
            }
            now.ok_or_else(missing)?;
        }
        let shared = self.library(&library)?.remote.is_some();
        let before = id.as_ref().and_then(|id| {
            let all = self.collections.borrow();
            all.iter().find(|c| c.id == *id).map(|c| c.name.clone())
        });
        let named = |name: &str| format!("{library}/{}-", library_core::place::slug_from(name));
        let follows = id.as_ref().zip(before).is_some_and(|(id, before)| {
            // The address follows the name while nobody else has the collection, as in the program.
            !shared && id.starts_with(&named(&before)) && named(&before) != named(&name)
        });
        let new_id = match &id {
            Some(id) if !follows => id.clone(),
            _ => format!("{}{}", named(&name), self.number()),
        };
        let old_id = id.unwrap_or_else(|| new_id.clone());
        let id = new_id;
        let made = Collection {
            id: id.clone(),
            library: library.clone(),
            name,
            description,
            items,
            can_edit: true,
            fingerprint: format!("collection-{}", self.number()),
        };
        {
            let mut all = self.collections.borrow_mut();
            match all.iter_mut().find(|c| c.id == old_id) {
                Some(found) => *found = made.clone(),
                None => all.push(made.clone()),
            }
        }
        announce(Changed::Library { id: library });
        Ok(made)
    }

    pub fn drop_collection(&self, order: DeleteCollection) -> ApiResult<()> {
        let library = order.id.split('/').next().unwrap_or_default();
        let changed = || announce(Changed::Library { id: library.into() });
        if in_out::others_change_collections() && !self.touch() {
            in_out::others_change(&mut self.collections.borrow_mut(), &order.id);
            changed();
        }
        let mut all = self.collections.borrow_mut();
        let now = all.iter().find(|c| c.id == order.id).ok_or_else(missing)?;
        if order.expected.is_some_and(|e| e != now.fingerprint) {
            return Err(ErrorCode::ChangedMeanwhile.into());
        }
        all.retain(|c| c.id != order.id);
        drop(all);
        changed();
        Ok(())
    }
}
