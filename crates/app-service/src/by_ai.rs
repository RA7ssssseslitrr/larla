//! What an AI wrote and nobody has looked at yet. Until the person says that it is fine it is not their voice: another AI is
//! told so, and it is not installed where an AI would obey it.

use std::collections::{BTreeMap, BTreeSet};

use app_shared::*;
use library_core::{ItemKind, ItemPath, ItemText, Lang, fingerprint};
use library_store::{Reason, Snapshot, Version};

use crate::error::store;
use crate::state::key;
use crate::{Service, known_place};

/// The texts that the person said are fine, by `<library>/<folder>/<slug>.<language>`: the fingerprint of what they saw.
/// It is not with the rest of what they did, because that can be forgotten and this cannot.
const LOOKED_AT: &str = "looked_at.json";
type LookedAt = BTreeMap<String, String>;

fn name(library: &str, item: &ItemPath, lang: Lang) -> String {
    format!("{}.{lang}", key(library, item))
}

/// The other thing that is kept there: an AI wrote the text with this fingerprint, and the history does not say it because
/// it came from a backup, or because its skill got another name.
fn name_from_ai(library: &str, item: &ItemPath, lang: Lang) -> String {
    format!("{}.ai", name(library, item, lang))
}

/// Whether the text of today came from an AI. `versions`: the newest first. Taking an item out of the deleted ones, or going
/// back to an old version, does not change who wrote it.
pub(crate) fn from_ai(versions: &[Version]) -> bool {
    let Some(now) = versions.first() else {
        return false;
    };
    versions
        .iter()
        .rev()
        .find(|v| v.fingerprint == now.fingerprint)
        .is_some_and(|first| first.reason == Reason::Ai)
}

/// What the person accepts when the text can leave as it is. It is of that exact text, and it goes with the keys that they
/// said are an example. The origin does not count, because it can be taken out before sending.
pub(crate) fn allow_id(text: &ItemText) -> String {
    let mut text = text.clone();
    text.meta.based_on = None;
    let whole = fingerprint::of(&text);
    let digits = whole.trim_start_matches("sha256:");
    digits.chars().take(16).collect()
}

pub(crate) fn by_ai() -> ApiError {
    ApiError::new(ErrorCode::NotAllowed).field("by_ai")
}

/// How many texts are asked for at once: what is remembered of each one is as long as the history.
const AT_ONCE: usize = 200;

impl Service {
    /// The texts of a library that an AI wrote and nobody has looked at, as they are in `snapshot`. No more than `most`,
    /// and without those that can leave as they are.
    pub(crate) fn all_unseen_from_ai<'a>(
        &self,
        id: &str,
        snapshot: &'a Snapshot,
        allow: &[String],
        most: usize,
    ) -> ApiResult<Vec<(&'a ItemPath, &'a ItemText)>> {
        let texts = snapshot
            .items
            .iter()
            .flat_map(|(path, item)| item.texts.iter().map(move |t| (path, &t.item)));
        self.unseen_of(id, texts, allow, most)
    }

    /// The same, but only of some of its texts.
    fn unseen_of<'a>(
        &self,
        id: &str,
        texts: impl Iterator<Item = (&'a ItemPath, &'a ItemText)>,
        allow: &[String],
        most: usize,
    ) -> ApiResult<Vec<(&'a ItemPath, &'a ItemText)>> {
        let library = self.library(id)?;
        let maybe = library.maybe_from_ai().map_err(store)?;
        let looked_at: LookedAt = self.home.look(LOOKED_AT);
        // The ones that a backup brought are few or none: the names are looked at before making any fingerprint.
        let brought = |path: &ItemPath, text: &ItemText| {
            let of_ai = looked_at.get(&name_from_ai(id, path, text.lang));
            of_ai.is_some_and(|f| *f == fingerprint::of(text))
        };
        let is_seen = |path: &ItemPath, text: &ItemText| {
            let seen = looked_at.get(&name(id, path, text.lang));
            seen.is_some_and(|f| *f == fingerprint::of(text))
        };
        let texts: Vec<(&ItemPath, &ItemText)> = texts
            .filter(|(path, text)| maybe.contains(path) || brought(path, text))
            .filter(|(path, text)| !is_seen(path, text))
            .filter(|(_, text)| allow.is_empty() || !allow.contains(&allow_id(text)))
            .collect();
        let mut unseen = Vec::new();
        for some in texts.chunks(AT_ONCE) {
            let asked: Vec<(ItemPath, Lang)> =
                some.iter().map(|(p, t)| ((*p).clone(), t.lang)).collect();
            let versions = library.versions_of(&asked).map_err(store)?;
            let texts = some.iter().zip(versions);
            let of_ai = texts.filter(|((p, t), v)| from_ai(v) || brought(p, t));
            unseen.extend(of_ai.map(|(text, _)| *text));
            if unseen.len() >= most {
                break;
            }
        }
        unseen.truncate(most);
        Ok(unseen)
    }

    /// Refuses to send a library with something of an AI that nobody has looked at.
    pub(crate) fn nothing_unseen_from_ai(&self, id: &str, allow: &[String]) -> ApiResult<()> {
        let snapshot = self.snapshot(id, true)?;
        let unseen = self.all_unseen_from_ai(id, &snapshot, allow, 1)?;
        unseen.is_empty().then_some(()).ok_or_else(by_ai)
    }

    /// The texts of an item that an AI wrote and nobody has looked at, with who sent the last one.
    pub(crate) fn unseen_of_item<'a>(
        &self,
        item: &ItemRef,
        texts: impl Iterator<Item = &'a ItemText>,
    ) -> ApiResult<Vec<(&'a ItemText, String)>> {
        let library = self.library(&item.library)?;
        let mut unseen = Vec::new();
        for text in texts {
            let versions = library.versions(&item.path, text.lang).map_err(store)?;
            if self.unseen_from_ai(item, text.lang, &versions)
                && let Some(last) = versions.first()
            {
                unseen.push((text, last.author.clone()));
            }
        }
        Ok(unseen)
    }

    /// Says in the cards of a list which texts an AI wrote and nobody has looked at. It says yes when it cannot know it.
    /// The history is read once for each library, and not at all if no AI wrote in it.
    pub(crate) fn say_who_wrote(&self, cards: &mut [ItemCard]) {
        let unseen = self.unseen_among(cards);
        for (card, unseen) in cards.iter_mut().zip(unseen) {
            card.written_by_ai = unseen;
        }
    }

    fn unseen_among(&self, cards: &[ItemCard]) -> Vec<bool> {
        let mut unseen = vec![false; cards.len()];
        let mut by_library: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        // What an AI writes here always says that it was made with one. The person changes that only by looking at it.
        for (n, card) in cards.iter().enumerate().filter(|(_, c)| c.ai_generated) {
            by_library.entry(&card.item.library).or_default().push(n);
        }
        for (library, places) in by_library {
            let found = self.snapshot(library, false).and_then(|snapshot| {
                let text = |n: &usize| {
                    let card = &cards[*n];
                    let (path, stored) = snapshot.items.get_key_value(&card.item.path)?;
                    let text = stored.texts.iter().find(|t| t.item.lang == card.lang)?;
                    Some((path, &text.item))
                };
                let there: Vec<_> = places.iter().map(text).collect();
                let texts = there.iter().flatten().copied();
                let found = self.unseen_of(library, texts, &[], usize::MAX)?;
                let is_unseen = |t: &Option<(&ItemPath, &ItemText)>| {
                    t.is_none_or(|(p, t)| found.iter().any(|(q, u)| *q == p && u.lang == t.lang))
                };
                Ok(there.iter().map(is_unseen).collect::<Vec<bool>>())
            });
            let found = found.unwrap_or_else(|_| vec![true; places.len()]);
            for (n, is_unseen) in places.into_iter().zip(found) {
                unseen[n] = is_unseen;
            }
        }
        unseen
    }

    pub(crate) fn unseen_from_ai(&self, item: &ItemRef, lang: Lang, versions: &[Version]) -> bool {
        let Some(now) = versions.first() else {
            return false;
        };
        let looked_at: LookedAt = self.home.look(LOOKED_AT);
        let is_now = |name: String| looked_at.get(&name) == Some(&now.fingerprint);
        (from_ai(versions) || is_now(name_from_ai(&item.library, &item.path, lang)))
            && !is_now(name(&item.library, &item.path, lang))
    }

    /// The same as [`Service::all_unseen_from_ai`], for a backup. A library that cannot be read whole does not say it.
    pub(crate) fn fingerprints_from_ai(&self, id: &str) -> BTreeSet<String> {
        let unseen = self.snapshot(id, true).and_then(|snapshot| {
            let unseen = self.all_unseen_from_ai(id, &snapshot, &[], usize::MAX)?;
            Ok(unseen.iter().map(|(_, t)| fingerprint::of(t)).collect())
        });
        unseen.unwrap_or_default()
    }

    /// Says of the texts that come from a backup, before they are written, which ones an AI wrote and nobody looked at.
    pub(crate) fn mark_unseen_from_ai(
        &self,
        id: &str,
        unseen: &BTreeSet<String>,
        texts: impl Iterator<Item = (ItemPath, ItemText)>,
    ) -> ApiResult<()> {
        let marks: LookedAt = texts
            .map(|(path, text)| (name_from_ai(id, &path, text.lang), fingerprint::of(&text)))
            .filter(|(_, fingerprint)| unseen.contains(fingerprint))
            .collect();
        if marks.is_empty() {
            return Ok(());
        }
        self.home
            .change(LOOKED_AT, &LookedAt::default(), |all| {
                all.extend(marks);
                Ok(())
            })
            .map(|_| ())
    }

    pub(crate) fn mark_looked_at(
        &self,
        item: &ItemRef,
        lang: Lang,
        fingerprint: String,
    ) -> ApiResult<()> {
        self.home
            .change(LOOKED_AT, &LookedAt::default(), |looked_at| {
                // Nothing is kept of the libraries that are no longer here. One that is coming back from a backup has its
                // folder before it is in the list.
                looked_at.retain(|name, _| {
                    let library = name.split('/').next().unwrap_or_default();
                    self.record(library).is_ok() || self.home.library(library).is_dir()
                });
                looked_at.insert(name(&item.library, &item.path, lang), fingerprint);
                Ok(())
            })
            .map(|_| ())
    }

    /// What is known of the texts of an item goes on being so when it gets another name, which is already saved.
    pub(crate) fn looked_at_with_another_name(
        &self,
        library: &str,
        from: &ItemPath,
        to: &ItemPath,
    ) -> ApiResult<()> {
        let unseen = self.unseen_with_another_name(library, from, to)?;
        let (old, new) = (format!("{}.", key(library, from)), key(library, to));
        let looked_at: LookedAt = self.home.look(LOOKED_AT);
        if unseen.is_empty() && !looked_at.keys().any(|k| k.starts_with(&old)) {
            return Ok(());
        }
        let change = |all: &mut LookedAt| {
            *all = std::mem::take(all)
                .into_iter()
                .map(|(k, seen)| match k.strip_prefix(&old) {
                    Some(lang) => (format!("{new}.{lang}"), seen),
                    None => (k, seen),
                })
                .collect();
            all.extend(unseen);
            Ok(())
        };
        self.home
            .change(LOOKED_AT, &LookedAt::default(), change)
            .map(|_| ())
    }

    /// Each text of a skill says its name, so a new one changes also the texts that the person did not touch: in the
    /// history they look like theirs. These are the ones of an AI that nobody has looked at, as they are noted down.
    fn unseen_with_another_name(
        &self,
        library: &str,
        from: &ItemPath,
        to: &ItemPath,
    ) -> ApiResult<LookedAt> {
        let mut unseen = LookedAt::new();
        if to.kind != ItemKind::Skill {
            return Ok(unseen);
        }
        let snapshot = self.snapshot(library, true)?;
        let there = self.library(library)?;
        let before = ItemRef {
            library: library.to_owned(),
            path: from.clone(),
        };
        for text in snapshot.items.get(to).into_iter().flat_map(|i| &i.texts) {
            let (text, lang) = (&text.item, text.item.lang);
            let versions = there.versions(to, lang).map_err(store)?;
            let Some((now, older)) = versions.split_first() else {
                continue;
            };
            if let Some(last) = older.first()
                && self.unseen_from_ai(&before, lang, older)
            {
                let mut old = there.version(to, lang, &last.id).map_err(store)?;
                old.meta.name.clone_from(&text.meta.name);
                if old == *text {
                    unseen.insert(name_from_ai(library, to, lang), now.fingerprint.clone());
                }
            }
        }
        Ok(unseen)
    }

    /// The person read this exact text and it is fine.
    pub(crate) fn say_it_is_fine(&self, item: &ItemRef, seen: &str) -> ApiResult<ItemDetail> {
        known_place(&item.path)?;
        let snapshot = self.snapshot(&item.library, true)?;
        let stored = snapshot.items.get(&item.path).ok_or(ErrorCode::NotFound)?;
        let (lang, whole) = stored
            .texts
            .iter()
            .map(|t| (t.item.lang, fingerprint::of(&t.item)))
            .find(|(_, whole)| fingerprint::same(seen, whole))
            .ok_or(ErrorCode::ChangedMeanwhile)?;
        self.mark_looked_at(item, lang, whole)?;
        self.changed(&item.library);
        self.item(item, Some(lang))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_wrote_it_is_who_wrote_it_first() {
        let history = |all: &[(Reason, &str)]| -> Vec<Version> {
            let version = |(n, (reason, text)): (usize, &(Reason, &str))| Version {
                number: n as u32 + 1,
                id: n.to_string(),
                at: n as i64,
                author: "X".into(),
                reason: *reason,
                fingerprint: (*text).into(),
            };
            let mut all: Vec<Version> = all.iter().enumerate().map(version).collect();
            all.reverse();
            all
        };
        use Reason::{Ai, Created, Edited, Restored};
        for (all, by_ai) in [
            (&[][..], false),
            (&[(Created, "a")], false),
            (&[(Ai, "a")], true),
            (&[(Created, "a"), (Ai, "b")], true),
            (&[(Ai, "a"), (Edited, "b")], false),
            (&[(Ai, "a"), (Edited, "b"), (Restored, "a")], true),
            (&[(Created, "a"), (Ai, "b"), (Ai, "a")], false),
            (&[(Ai, "a"), (Restored, "a")], true),
        ] {
            assert_eq!(from_ai(&history(all)), by_ai, "{all:?}");
        }
    }
}
