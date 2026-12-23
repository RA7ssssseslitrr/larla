//! What the program finds in an item as it would be sent there, before sending it: the same that would stop it.

use app_shared::{
    ApiError, ApiResult, Blocked, CheckProposal, Finding, GetItem, ItemRef, ProposeItem,
    SharingCheck,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::Lang;

use super::logic::{self, Checked, is_in_message};
use crate::transport::call;

/// Where it would go, and whether it takes the place of the original.
pub type To = (String, bool);

#[derive(Clone, Copy)]
pub struct Found {
    item: StoredValue<ItemRef>,
    to: Memo<Option<To>>,
    texts: RwSignal<Vec<Checked>>,
    /// The last answer. `None`: there is not one yet, or it could not be known.
    check: RwSignal<Option<SharingCheck>>,
    failure: RwSignal<Option<ApiError>>,
}

impl Found {
    /// Looks again every time that the place changes.
    pub fn of(item: &ItemRef, to: Memo<Option<To>>, texts: RwSignal<Vec<Checked>>) -> Found {
        let found = Found {
            item: StoredValue::new(item.clone()),
            to,
            texts,
            check: RwSignal::new(None),
            failure: RwSignal::new(None),
        };
        Effect::new(move |_| {
            to.track();
            spawn_local(found.look());
        });
        found
    }

    fn proposal(self, message: String) -> Option<ProposeItem> {
        let (to_library, improve_original) = self.to.try_get_untracked()??;
        Some(ProposeItem {
            item: self.item.try_get_value()?,
            to_library,
            message,
            improve_original,
            // The ones that were allowed stay in the list, with their mark.
            allow: vec![],
        })
    }

    pub async fn look(self) {
        let Some(proposal) = self.proposal(String::new()) else {
            return;
        };
        let asked = (proposal.to_library.clone(), proposal.improve_original);
        let answer = call(CheckProposal { proposal }).await;
        // Another place was chosen meanwhile.
        if self.to.try_get_untracked().flatten() != Some(asked) {
            return;
        }
        let (check, failure) = match answer {
            Ok(check) => (Some(check), None),
            Err(failure) => (None, Some(failure)),
        };
        let _ = self.check.try_set(check);
        let _ = self.failure.try_set(failure);
    }

    /// There is an answer, or the reason why there is none.
    pub fn is_known(self) -> bool {
        self.check.with(Option::is_some) || self.failure.with(Option::is_some)
    }

    /// The texts are not as they were when the sheet was opened.
    pub async fn read_again(self) {
        let Some(langs) = (self.texts).try_with_untracked(|t| t.iter().map(|t| t.lang).collect())
        else {
            return;
        };
        bring(self.item, self.texts, langs).await;
        self.look().await;
    }

    /// The keys that somebody wrote in the message, to let them through as an example.
    pub async fn keys_in(self, message: String) -> ApiResult<Vec<String>> {
        let Some(proposal) = self.proposal(message) else {
            return Ok(vec![]);
        };
        let check = call(CheckProposal { proposal }).await?;
        let keys = check.blocked.into_iter().filter(is_in_message);
        Ok(keys.map(|key| key.allow_id).collect())
    }

    /// Why it could not be looked at: it could not be sent either.
    pub fn failure(self) -> Option<ApiError> {
        self.failure.get()
    }

    pub fn keys(self) -> Vec<Blocked> {
        self.check.get().map(logic::keys).unwrap_or_default()
    }

    /// One of those keys is still there, and the person has not said that it is an example.
    pub fn has_a_key(self, allowed: RwSignal<Vec<String>>) -> bool {
        let keys = self.keys();
        allowed.with(|a| keys.iter().any(|key| !a.contains(&key.allow_id)))
    }

    pub fn personal(self) -> Vec<Finding> {
        self.check
            .with(|check| check.as_ref().map(logic::personal).unwrap_or_default())
    }

    pub fn origins(self) -> Vec<Finding> {
        // The first text is the one that was open.
        let title = (self.texts)
            .with(|t| t.first().map(|t| t.title.clone()))
            .unwrap_or_default();
        self.check.with(|check| {
            let origins = |check| logic::origins(check, &title);
            check.as_ref().map(origins).unwrap_or_default()
        })
    }

    /// What an AI wrote and the person has to read before it goes in their name.
    pub fn unread(self) -> Vec<Checked> {
        self.texts.with(|texts| {
            let langs = self
                .check
                .with(|check| logic::unread(check.as_ref(), texts));
            let mut texts = texts.clone();
            texts.retain(|t| langs.contains(&t.lang));
            texts
        })
    }

    pub fn was_read(self, lang: Lang) {
        let _ = self.texts.try_update(|texts| {
            let mut that = texts.iter_mut().filter(|t| t.lang == lang);
            that.by_ref().for_each(|t| t.by_ai = false);
        });
        let _ = self
            .check
            .try_update(|check| check.iter_mut().for_each(|c| logic::was_read(c, lang)));
    }
}

/// Reads the item in these languages.
pub async fn bring(item: StoredValue<ItemRef>, texts: RwSignal<Vec<Checked>>, langs: Vec<Lang>) {
    for lang in langs {
        let Some(item) = item.try_get_value() else {
            return;
        };
        let order = GetItem {
            item,
            lang: Some(lang),
        };
        // If one cannot be read, sending says why.
        let Ok(detail) = call(order).await else {
            continue;
        };
        let read = Checked::of(&detail);
        let _ = texts.try_update(|all| match all.iter_mut().find(|t| t.lang == lang) {
            Some(before) => *before = read,
            None => all.push(read),
        });
    }
}
