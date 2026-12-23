//! Where an item comes from, and what another library can say of it: the title that it had there, who wrote it and which
//! library it is.

use std::collections::{BTreeSet, HashSet};
use std::sync::{Arc, OnceLock};

use app_shared::*;
use library_core::checks::{Finding, Severity};
use library_core::safety::for_a_list;
use library_core::{BasedOn, ItemPath, ItemText, Lang, fingerprint};
use library_store::{Library, Reason, Snapshot};

use crate::error::{not_written, store};
use crate::items::place_of;
use crate::libraries::can_edit;
use crate::sharing::is_known_site;
use crate::state::Record;
use crate::{Service, lock};

/// Everybody can already read what is in this library.
pub(crate) fn is_public(record: &Record) -> bool {
    let Some(remote) = &record.remote else {
        return record.kind == LibraryKind::Community;
    };
    // The session never goes to the other sites. From one that somebody looks after, only what is public can be brought;
    // any other can be the one of a company, that only answers inside.
    let is_open_site = remote.host != "github.com" && is_known_site(&remote.host);
    record.kind == LibraryKind::Community
        || remote.visibility == Some(Visibility::Public)
        || is_open_site
}

/// What is known now to decide on the origins of the items of a library.
pub(crate) struct Origins {
    /// The library where they would be said.
    id: String,
    library: Arc<Library>,
    renamed: OnceLock<Vec<(ItemPath, ItemPath)>>,
    /// «My library», which never leaves.
    is_personal: bool,
    /// The names of this person.
    me: Vec<String>,
    known: Vec<(Record, Arc<Snapshot>)>,
    /// The ones that somebody already says in public.
    in_public: HashSet<BasedOn>,
}

impl Origins {
    /// The origin as it can be said there, or `None`. It names that same library, as its items are now, or a public one.
    pub(crate) fn told(&self, origin: &BasedOn, lang: Lang) -> Option<BasedOn> {
        if self.is_personal {
            return Some(origin.clone());
        }
        // Two libraries can say that they are the same one: then all of them count.
        let mut named = self
            .known
            .iter()
            .filter(|(_, s)| s.manifest.id == origin.library)
            .peekable();
        if named.peek().is_none() {
            return self.in_public.get(origin).cloned();
        }
        if !named.all(|(r, _)| r.id == self.id || is_public(r)) {
            return None;
        }
        let Some((_, here)) = self.itself(origin) else {
            return Some(origin.clone());
        };
        // Its title of before can be one that nobody else has to know.
        match self.original(origin, here) {
            Some(path) => Some(BasedOn {
                title: here.items[&path].best(Some(lang)).item.meta.title.clone(),
                path: path.to_string(),
                ..origin.clone()
            }),
            None if self.is_mine(origin) => None,
            None => Some(origin.clone()),
        }
    }

    /// The library where they would be said, if it is also the one that the origin names.
    fn itself(&self, origin: &BasedOn) -> Option<&(Record, Arc<Snapshot>)> {
        self.known
            .iter()
            .find(|(r, s)| r.id == self.id && s.manifest.id == origin.library)
    }

    /// The original, with the name that it has now.
    fn original(&self, origin: &BasedOn, here: &Snapshot) -> Option<ItemPath> {
        let is_here = |path: &ItemPath| here.items.contains_key(path);
        let mut path = place_of(&origin.path)?;
        if is_here(&path) {
            return Some(path);
        }
        let renamed = self
            .renamed
            .get_or_init(|| self.library.renamed().unwrap_or_default());
        for (old, new) in renamed {
            if *old == path {
                path = new.clone();
            }
        }
        Some(path).filter(is_here)
    }

    /// There is no credit to keep in what this person wrote.
    fn is_mine(&self, origin: &BasedOn) -> bool {
        let author = origin.author.trim();
        author.is_empty() || self.me.iter().any(|me| me.eq_ignore_ascii_case(author))
    }

    /// What the person has to know of the origin of a text before it leaves: that the credit of somebody else is taken out,
    /// or that it goes with the title of something that is not there any more.
    pub(crate) fn to_look_at(&self, item: &ItemRef, text: &ItemText) -> Option<Blocked> {
        let origin = text.meta.based_on.as_ref()?;
        if self.is_personal || self.is_mine(origin) {
            return None;
        }
        let code = match (self.told(origin, text.lang), self.itself(origin)) {
            (None, _) => "credit_taken_out",
            (Some(_), Some((_, here))) if self.original(origin, here).is_none() => {
                "original_missing"
            }
            _ => return None,
        };
        Some(Blocked {
            item: Some(item.clone()),
            title: text.meta.title.clone(),
            finding: Finding {
                code: code.into(),
                severity: Severity::Warning,
                field: None,
                excerpt: None,
                values: vec![for_a_list(&origin.title), for_a_list(&origin.author)],
                blocks_sharing: false,
                more: 0,
            },
            allow_id: String::new(),
        })
    }
}

impl Service {
    /// To decide on the origins that the items of this library say.
    pub(crate) fn origins_in(&self, id: &str) -> ApiResult<Origins> {
        let records = lock(&self.records).clone();
        let is_personal = self.record(id)?.kind == LibraryKind::Personal;
        let known: Vec<(Record, Arc<Snapshot>)> = records
            .into_iter()
            .filter_map(|r| {
                let snapshot = self.snapshot(&r.id, false).ok()?;
                Some((r, snapshot))
            })
            .collect();
        let in_public = known
            .iter()
            .filter(|(r, _)| is_public(r))
            .flat_map(|(_, s)| s.items.values().flat_map(|i| &i.texts))
            .filter_map(|t| t.item.meta.based_on.clone())
            .collect();
        let name = lock(&self.settings).author_name.trim().to_owned();
        let login = self.account().map(|a| a.login);
        Ok(Origins {
            id: id.to_owned(),
            library: self.library(id)?,
            renamed: OnceLock::new(),
            is_personal,
            me: login
                .into_iter()
                .chain((!name.is_empty()).then_some(name))
                .collect(),
            known,
            in_public,
        })
    }

    /// Takes out of a library, before sending it, what the program does not show and nobody else has to know.
    pub(crate) fn tidy(&self, id: &str) -> ApiResult<()> {
        if !can_edit(&self.record(id)?) {
            return Ok(());
        }
        self.library(id)?
            .edit(&self.writer(), Reason::Edited, |d| d.forget_missing_items())
            .map_err(store)?;
        self.settle_origins(id)
    }

    /// Leaves in the items of a library only the origins that can be told, and as they are now: when
    /// they were written it may have been only of this person. What was already sent, by them or by others, stays as it is.
    fn settle_origins(&self, id: &str) -> ApiResult<()> {
        let snapshot = self.snapshot(id, true)?;
        let library = self.library(id)?;
        let unsent = library.unsent().map_err(store)?;
        let say_one: Vec<(&ItemPath, &ItemText, &BasedOn)> = snapshot
            .items
            .iter()
            .filter(|(path, _)| unsent.contains(path))
            .flat_map(|(path, item)| item.texts.iter().map(move |t| (path, &t.item)))
            .filter_map(|(path, t)| Some((path, t, t.meta.based_on.as_ref()?)))
            .collect();
        if say_one.is_empty() {
            return Ok(());
        }
        let origins = self.origins_in(id)?;
        let changes: Vec<(&ItemPath, &ItemText, Option<BasedOn>)> = say_one
            .into_iter()
            .map(|(path, text, origin)| (path, text, origins.told(origin, text.lang)))
            .filter(|(_, text, told)| *told != text.meta.based_on)
            .collect();
        if changes.is_empty() {
            return Ok(());
        }
        // Who wrote the rest of the text does not change.
        let unseen = self.all_unseen_from_ai(id, &snapshot, &[], usize::MAX)?;
        let mut is_changed = false;
        library
            .edit(&self.writer(), Reason::Edited, |d| {
                let sent = d.sent()?;
                let mut of_ai = BTreeSet::new();
                let mut changed = Vec::new();
                for (path, text, told) in changes {
                    let there = sent.text(path, text.lang)?;
                    let Some(mut now) = d.text(path, text.lang)? else {
                        continue;
                    };
                    if there.is_some_and(|t| t.meta.based_on == now.meta.based_on) {
                        continue;
                    }
                    let was_unseen = unseen.iter().any(|(p, t)| *p == path && **t == now);
                    // Somebody can have written another one meanwhile.
                    let is_that = now.meta.based_on == text.meta.based_on;
                    now.meta.based_on = told.filter(|_| is_that);
                    d.put(path, &now)?;
                    if was_unseen {
                        of_ai.insert(fingerprint::of(&now));
                    }
                    changed.push((path.clone(), now));
                }
                is_changed = !changed.is_empty();
                // Before the texts are written: if this fails, they must not look like texts of the person.
                self.mark_unseen_from_ai(id, &of_ai, changed.into_iter())
                    .map_err(not_written)
            })
            .map_err(store)?;
        if is_changed {
            self.after_change(id)?;
        }
        Ok(())
    }
}
