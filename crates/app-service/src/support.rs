//! The files that go with a skill. An AI reads them like its text, so they go through the same checks, and the person can
//! read them here before trusting them.

use std::collections::HashMap;

use app_shared::*;
use library_core::checks::{self, Finding, Severity, SupportFiles};
use library_core::{ItemPath, ItemText, safety};
use library_store::{Library, Snapshot, StoredItem};

use crate::error::store;
use crate::state::key;
use crate::{Service, known_place, lock};

/// How much of a file is shown.
const MAX_SHOWN: usize = 200_000;

/// The text of a file, or `None` if it is not one: then nobody can check it, and it is given to nobody.
pub(crate) fn text_of(library: &Library, item: &ItemRef, file: &str) -> Option<String> {
    let text = library.support_file(&item.path, file).ok()?;
    (!text.contains('\0')).then_some(text)
}

/// What every file says, to know whether a person reviewed it. `None`: one cannot be read.
pub(crate) fn all_of(library: &Library, item: &ItemPath, files: &[String]) -> Option<SupportFiles> {
    files
        .iter()
        .map(|file| Some((file.clone(), library.support_file(item, file).ok()?)))
        .collect()
}

/// What there is to look at in all of them, with the name of each one in `field`.
fn findings(library: &Library, item: &ItemRef, stored: &StoredItem, of: &ItemText) -> Vec<Finding> {
    stored
        .support
        .iter()
        .flat_map(|file| checks::support_file(of, file, text_of(library, item, file).as_deref()))
        .collect()
}

pub(crate) fn is_warning(found: &[Finding]) -> bool {
    found.iter().any(|f| f.severity >= Severity::Warning)
}

/// Whether the files of a skill have something to look at. They only change when the library does.
#[derive(Default)]
pub struct Known(HashMap<String, (String, bool)>);

impl Service {
    /// Adds to a report what is in the files of the item, the most serious first.
    pub(crate) fn check_support(
        &self,
        report: &mut CheckReport,
        item: &ItemRef,
        stored: &StoredItem,
        shown: &ItemText,
    ) -> ApiResult<()> {
        if stored.support.is_empty() {
            return Ok(());
        }
        let library = self.library(&item.library)?;
        report
            .safety
            .extend(findings(&library, item, stored, shown));
        report.safety.sort_by_key(|f| std::cmp::Reverse(f.severity));
        Ok(())
    }

    /// What there is to look at in the text of a card and in the files of its item.
    pub(crate) fn safety_of(&self, card: &ItemCard) -> ApiResult<Vec<Finding>> {
        let snapshot = self.snapshot(&card.item.library, false)?;
        let stored = snapshot.items.get(&card.item.path);
        let stored = stored.ok_or(ErrorCode::NotFound)?;
        let shown = &stored.best(Some(card.lang)).item;
        let mut report = checks::check(shown);
        self.check_support(&mut report, &card.item, stored, shown)?;
        Ok(report.safety)
    }

    /// The cards know the text of each item. This adds what is in its files, only for the ones that are going to be seen.
    pub(crate) fn warn_of_support(&self, cards: &mut [ItemCard]) {
        for card in cards.iter_mut().filter(|c| !c.has_warnings) {
            let snapshot = lock(&self.catalog)
                .shelves
                .get(&card.item.library)
                .map(|s| s.snapshot.clone());
            if let Some(snapshot) = snapshot {
                card.has_warnings = self.support_warns(&snapshot, card);
            }
        }
    }

    fn support_warns(&self, snapshot: &Snapshot, card: &ItemCard) -> bool {
        let item = &card.item;
        let Some(stored) = snapshot
            .items
            .get(&item.path)
            .filter(|i| !i.support.is_empty())
        else {
            return false;
        };
        let name = format!("{}.{}", key(&item.library, &item.path), card.lang);
        if let Some((head, warns)) = lock(&self.catalog).support.0.get(&name)
            && *head == snapshot.head
        {
            return *warns;
        }
        let Ok(library) = self.library(&item.library) else {
            return false;
        };
        let text = &stored.best(Some(card.lang)).item;
        let warns = is_warning(&findings(&library, item, stored, text));
        let known = (snapshot.head.clone(), warns);
        lock(&self.catalog).support.0.insert(name, known);
        warns
    }

    /// A file of a skill as an AI would read it. Only the ones that the item names.
    pub(crate) fn support_text(&self, item: &ItemRef, file: String) -> ApiResult<SupportText> {
        known_place(&item.path)?;
        let snapshot = self.snapshot(&item.library, false)?;
        let stored = snapshot
            .items
            .get(&item.path)
            .filter(|i| i.support.contains(&file))
            .ok_or(ErrorCode::NotFound)?;
        let library = self.library(&item.library)?;
        let shown = &stored.best(Some(self.language())).item;
        let raw = text_of(&library, item, &file);
        let findings = checks::support_file(shown, &file, raw.as_deref());
        let mut text = raw.map(|t| safety::for_ai(&t));
        let cut = text.as_ref().is_some_and(|t| t.len() > MAX_SHOWN);
        if let Some(t) = &mut text {
            t.truncate(t.floor_char_boundary(MAX_SHOWN));
        }
        Ok(SupportText {
            file,
            text,
            cut,
            findings,
        })
    }

    /// The files of a skill that can be put in the folder of an AI program: only texts, without what a person does not
    /// see, and none of those that the programs look for by their name.
    pub(crate) fn support_to_install(
        &self,
        item: &ItemRef,
        stored: &StoredItem,
    ) -> ApiResult<Vec<(String, String)>> {
        let library = self.library(&item.library)?;
        let mut files = Vec::new();
        for name in &stored.support {
            if library_core::skill::is_read_by_programs(name) {
                continue;
            }
            match library.support_file(&item.path, name) {
                Ok(text) if !text.contains('\0') => {
                    files.push((name.clone(), safety::for_ai(&text)));
                }
                // It is not a text.
                Ok(_) | Err(library_store::StoreError::BadLibrary(_)) => {}
                Err(e) => return Err(store(e)),
            }
        }
        Ok(files)
    }
}
