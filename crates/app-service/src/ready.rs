//! An item as another library would have it if it was proposed there, and what has to be looked at before.

use app_shared::*;
use library_core::place::{Names, Place};
use library_core::safety::secrets;
use library_core::{BasedOn, ItemPath, ItemText, Lang};
use library_store::Draft;

use crate::by_ai::by_ai;
use crate::error::{fail, store};
use crate::items::place_of;
use crate::leaving::{PersonalData, of_ai};
use crate::sharing::{a_key, blocked};
use crate::{Service, known_place};

const MAX_MESSAGE: usize = 4_000;

/// What the text says of itself that only the library that receives it can say.
fn without_marks(text: &mut ItemText) {
    let meta = &mut text.meta;
    meta.score = None;
    meta.tested_with.clear();
    meta.tested_on = None;
    meta.tested_hash = None;
    meta.reviewed = false;
    meta.reviewed_hash = None;
}

pub(crate) struct Ready {
    from: ItemPath,
    texts: Vec<ItemText>,
    support: Vec<(String, String)>,
    pub title: String,
    /// What its name there is made from.
    base: String,
    /// The one that it improves, if it is in that library and the person wants to.
    pub original: Option<ItemPath>,
    /// What an AI wrote and nobody has looked at.
    unseen: Vec<Blocked>,
    /// What there is to know of where it comes from.
    of_origins: Vec<Blocked>,
}

impl Ready {
    pub(crate) fn was_looked_at(&self, allow: &[String]) -> ApiResult<()> {
        let is_fine = |b: &Blocked| allow.contains(&b.allow_id);
        self.unseen
            .iter()
            .all(is_fine)
            .then_some(())
            .ok_or_else(by_ai)
    }

    pub(crate) fn write(&self, d: &mut Draft) -> library_store::Result<()> {
        let path = match &self.original {
            Some(path) => path.clone(),
            None => d.free_place(self.from.kind, &self.base),
        };
        for text in &self.texts {
            d.put(&path, text)?;
        }
        let mut names = Names::default();
        for there in d.paths(&path) {
            names.take(&there);
        }
        for (file, content) in &self.support {
            let (path, file) = (path.clone(), file.clone());
            let file = names.spelling(&Place::Support { path, file }.file());
            d.put_raw(&file, content.as_bytes())?;
        }
        Ok(())
    }
}

impl Service {
    pub(crate) fn ready(&self, o: &ProposeItem) -> ApiResult<Ready> {
        known_place(&o.item.path)?;
        let snapshot = self.snapshot(&o.item.library, true)?;
        let stored = snapshot
            .items
            .get(&o.item.path)
            .ok_or(ErrorCode::NotFound)?;
        let unseen = self.unseen_of_item(&o.item, stored.texts.iter().map(|t| &t.item))?;
        let unseen = unseen
            .into_iter()
            .map(|(text, _)| of_ai(o.item.clone(), text))
            .collect();
        let target = self.snapshot(&o.to_library, false)?;
        let mut texts: Vec<ItemText> = stored.texts.iter().map(|t| t.item.clone()).collect();
        texts.iter_mut().for_each(without_marks);

        let original: Option<ItemPath> = if o.improve_original {
            let from = texts
                .iter()
                .find_map(|t| t.meta.based_on.as_ref())
                .filter(|b| b.library == target.manifest.id);
            let place = from
                .and_then(|b: &BasedOn| place_of(&b.path))
                .filter(|p| target.items.contains_key(p));
            Some(place.ok_or_else(|| {
                fail(ErrorCode::NotFound, "the original is not in that library").field("original")
            })?)
        } else {
            None
        };
        if let Some(path) = &original {
            let there = &target.items[path];
            for text in &mut texts {
                // It goes back to being the item of its author, with a change.
                text.meta.based_on = None;
                text.meta.author = there.best(Some(text.lang)).item.meta.author.clone();
            }
        }
        let origins = self.origins_in(&o.to_library)?;
        let mut of_origins = Vec::new();
        for text in &mut texts {
            of_origins.extend(origins.to_look_at(&o.item, text));
            let origin = text.meta.based_on.take();
            text.meta.based_on = origin.and_then(|o| origins.told(&o, text.lang));
        }
        let mut support = Vec::new();
        let from = self.library(&o.item.library)?;
        for file in &stored.support {
            support.push((
                file.clone(),
                from.support_file(&o.item.path, file).map_err(store)?,
            ));
        }
        let title = stored.best(Some(Lang::En)).item.meta.title.clone();
        let base = self.name_to_give(&o.item, title.clone())?;
        Ok(Ready {
            from: o.item.path.clone(),
            texts,
            support,
            title,
            base,
            original,
            unseen,
            of_origins,
        })
    }

    /// What the person said that can leave, now and before.
    pub(crate) fn allowed_in(&self, o: &ProposeItem) -> ApiResult<Vec<String>> {
        if o.message.chars().count() > MAX_MESSAGE {
            return Err(ApiError::new(ErrorCode::TooBig).field("message"));
        }
        let mut allow = self.allowed(&o.item.library)?;
        allow.extend(o.allow.iter().cloned());
        Ok(allow)
    }

    /// The same keys that stop the proposal, wherever they are: in the message, in the item, or in the name that it would
    /// have there.
    pub(crate) fn before_proposing(&self, o: ProposeItem) -> ApiResult<SharingCheck> {
        let allow = self.allowed_in(&o)?;
        self.shared(&o.to_library)?;
        let ready = self.ready(&o)?;
        let in_message = secrets::find(&o.message)
            .into_iter()
            .filter(|s| !allow.contains(&s.id))
            .map(|s| Blocked {
                item: Some(o.item.clone()),
                title: secrets::covered_text(&ready.title),
                finding: a_key(Some("message"), s.provider.to_owned(), s.covered, &s.id),
                allow_id: s.id,
            });
        let in_item = self
            .library(&o.to_library)?
            .keys_in_proposal(&allow, |d| ready.write(d))
            .map_err(store)?;
        let in_item = blocked(&o.to_library, in_item)
            .into_iter()
            // It has no place there yet: the person has it here.
            .map(|b| Blocked {
                item: Some(o.item.clone()),
                ..b
            });
        let stops = in_message.chain(in_item).collect();

        let mut personal = PersonalData::default();
        for text in &ready.texts {
            personal.in_text(&o.item, text);
        }
        for (file, content) in &ready.support {
            personal.in_support(&o.item, file, content);
        }
        let unseen = ready.unseen.into_iter();
        let to_look_at = unseen
            .filter(|b| !allow.contains(&b.allow_id))
            .chain(ready.of_origins)
            .chain(personal.found())
            .collect();
        Ok(SharingCheck {
            blocked: stops,
            to_look_at,
        })
    }
}
