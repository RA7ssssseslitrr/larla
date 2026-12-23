//! What is looked at before something leaves the computer: the keys that stop it, and what the person is only told about:
//! personal data, and the texts of an AI that nobody has looked at.

use std::collections::BTreeSet;

use app_shared::*;
use library_core::checks::{self, Finding, Severity};
use library_core::safety::{personal, secrets};
use library_core::{ItemKind, ItemPath, ItemText};
use library_store::{BlockedSecret, Reason};

use crate::Service;
use crate::by_ai::allow_id;
use crate::error::{fail, store};
use crate::origins::is_public;
use crate::sharing::blocked;

/// More than these are not read by anybody.
const MAX_TO_LOOK_AT: usize = 200;

/// Refuses something that the person wrote outside an item. `allow`: what they said that is only an example.
pub(crate) fn without_keys(field: &str, text: &str, allow: &[String]) -> ApiResult<()> {
    let found = secrets::find(text);
    match found.iter().find(|s| !allow.contains(&s.id)) {
        Some(s) => Err(fail(
            ErrorCode::SecretFound,
            format!("{}: {}", s.provider, s.covered),
        )
        .field(field)),
        None => Ok(()),
    }
}

/// Refuses to send files with these keys.
pub(crate) fn no_keys(found: &[BlockedSecret]) -> ApiResult<()> {
    match found.first() {
        Some(b) => {
            let said = format!("{}: {}: {}", b.file, b.provider, b.covered);
            let error = fail(ErrorCode::SecretFound, said);
            Err(if b.in_name {
                error.field("file_name")
            } else {
                error
            })
        }
        None => Ok(()),
    }
}

/// It does not leave until the person says that it is fine, or that it can go as it is with this `allow_id`.
pub(crate) fn of_ai(item: ItemRef, text: &ItemText) -> Blocked {
    Blocked {
        item: Some(item),
        title: text.meta.title.clone(),
        finding: Finding {
            code: "written_by_ai".into(),
            severity: Severity::Warning,
            field: None,
            excerpt: None,
            values: vec![text.lang.to_string()],
            blocks_sharing: false,
            more: 0,
        },
        allow_id: allow_id(text),
    }
}

impl Service {
    /// The keys that the person said are an example, in this library.
    pub(crate) fn allowed(&self, id: &str) -> ApiResult<Vec<String>> {
        Ok(self.record(id)?.allowed.into_iter().collect())
    }

    pub(crate) fn would_block(&self, id: &str) -> ApiResult<Vec<Blocked>> {
        let found = self.library(id)?.secrets(&self.allowed(id)?);
        Ok(blocked(id, found.map_err(store)?))
    }

    pub(crate) fn before_sharing(&self, id: &str) -> ApiResult<SharingCheck> {
        // A skill says its name in its text: what the person looks at now has to be what is sent.
        if self.record(id)?.kind == LibraryKind::Local {
            self.forget_old_names(id)?;
        }
        let blocked = self.would_block(id)?;
        let mut to_look_at = self.of_ai_to_look_at(id)?;
        to_look_at.extend(self.origins_to_look_at(id)?);
        to_look_at.extend(self.personal_data(id)?);
        Ok(SharingCheck {
            blocked,
            to_look_at,
        })
    }

    fn of_ai_to_look_at(&self, id: &str) -> ApiResult<Vec<Blocked>> {
        let snapshot = self.snapshot(id, true)?;
        let unseen = self.all_unseen_from_ai(id, &snapshot, &self.allowed(id)?, MAX_TO_LOOK_AT)?;
        let item = |path: &ItemPath| ItemRef {
            library: id.to_owned(),
            path: path.clone(),
        };
        Ok(unseen
            .into_iter()
            .map(|(path, text)| of_ai(item(path), text))
            .collect())
    }

    fn origins_to_look_at(&self, id: &str) -> ApiResult<Vec<Blocked>> {
        let snapshot = self.snapshot(id, true)?;
        let unsent = self.library(id)?.unsent().map_err(store)?;
        let origins = self.origins_in(id)?;
        let texts = snapshot
            .items
            .iter()
            .filter(|(path, _)| unsent.contains(path))
            .flat_map(|(path, item)| item.texts.iter().map(move |t| (path, &t.item)));
        Ok(texts
            .filter_map(|(path, text)| {
                let item = ItemRef {
                    library: id.to_owned(),
                    path: path.clone(),
                };
                origins.to_look_at(&item, text)
            })
            .take(MAX_TO_LOOK_AT)
            .collect())
    }

    /// Before a library is sent for the first time: the name of a file can still tell a title that an AI changed.
    pub(crate) fn forget_old_names(&self, id: &str) -> ApiResult<()> {
        let library = self.library(id)?;
        let mut old = Vec::new();
        for item in library.maybe_from_ai().map_err(store)? {
            if library.has_an_old_name(&item).map_err(store)? {
                old.push(item);
            }
        }
        if old.is_empty() {
            return Ok(());
        }
        let new = library
            .edit(&self.writer(), Reason::Edited, |d| {
                old.iter().map(|item| d.name_after_title(item)).collect()
            })
            .map_err(store)?;
        let new: Vec<ItemPath> = new;
        for (from, to) in old.iter().zip(&new).filter(|(from, to)| from != to) {
            self.has_another_name(id, from, to);
        }
        self.after_change(id)
    }

    /// What the name of an item is made from when it goes to another library: its title or, in a skill, the name that it
    /// has, because other things may use it to call it. That one does not go if all it tells is a title of before.
    pub(crate) fn name_to_give(&self, item: &ItemRef, title: String) -> ApiResult<String> {
        if item.path.kind != ItemKind::Skill {
            return Ok(title);
        }
        let old = !is_public(&self.record(&item.library)?)
            && self
                .library(&item.library)?
                .has_an_old_name(&item.path)
                .map_err(store)?;
        Ok(if old { title } else { item.path.slug.clone() })
    }

    fn personal_data(&self, id: &str) -> ApiResult<Vec<Blocked>> {
        let snapshot = self.snapshot(id, true)?;
        let library = self.library(id)?;
        let mut all = PersonalData::default();
        let about = &snapshot.manifest;
        for (field, text) in [("name", &about.name), ("description", &about.description)] {
            all.in_plain(None, "library.yaml", Some(field), text);
        }
        for list in snapshot.collections.values() {
            for (field, text) in [("name", &list.name), ("description", &list.description)] {
                all.in_plain(None, &list.name, Some(field), text);
            }
        }
        for (path, stored) in &snapshot.items {
            let item = ItemRef {
                library: id.to_owned(),
                path: path.clone(),
            };
            for text in &stored.texts {
                all.in_text(&item, &text.item);
            }
            for file in &stored.support {
                let content = library.support_file(path, file).map_err(store)?;
                all.in_support(&item, file, &content);
            }
        }
        Ok(all.found)
    }
}

/// The personal data of what is going to leave. The same telephone in forty items is said once, with the first one.
#[derive(Default)]
pub(crate) struct PersonalData {
    seen: BTreeSet<(Vec<String>, Option<String>)>,
    found: Vec<Blocked>,
}

impl PersonalData {
    fn add(&mut self, item: Option<&ItemRef>, title: &str, finding: Finding) {
        let what = (finding.values.clone(), finding.excerpt.clone());
        if self.found.len() < MAX_TO_LOOK_AT && self.seen.insert(what) {
            self.found.push(Blocked {
                item: item.cloned(),
                title: title.to_owned(),
                finding: Finding {
                    blocks_sharing: false,
                    ..finding
                },
                allow_id: String::new(),
            });
        }
    }

    fn in_plain(&mut self, item: Option<&ItemRef>, title: &str, field: Option<&str>, text: &str) {
        for data in personal::find(text) {
            let finding = Finding {
                code: "personal_data".into(),
                severity: Severity::Warning,
                field: field.map(str::to_owned),
                excerpt: Some(data.covered),
                values: vec![data.kind.into()],
                blocks_sharing: false,
                more: 0,
            };
            self.add(item, title, finding);
        }
    }

    pub(crate) fn in_text(&mut self, item: &ItemRef, text: &ItemText) {
        for finding in checks::check(text).safety {
            if finding.code == "personal_data" {
                self.add(Some(item), &text.meta.title, finding);
            }
        }
    }

    pub(crate) fn in_support(&mut self, item: &ItemRef, file: &str, content: &str) {
        self.in_plain(Some(item), file, Some("file_name"), file);
        self.in_plain(Some(item), file, None, content);
    }

    pub(crate) fn found(self) -> Vec<Blocked> {
        self.found
    }
}
