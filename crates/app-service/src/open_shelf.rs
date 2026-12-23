//! What an AI can ask of the libraries that the person opened, and what it can write.

use std::sync::Mutex;

use app_shared::*;
use library_core::checks::{Finding, Severity};
use library_core::{BasedOn, ItemKind, Lang, Meta, checks, fingerprint, text};
use library_mcp::{
    Access, Answer, Correction, Line, NewItem, OpenLibrary, Page, Reading, Refusal, Saved, Search,
    Shelf, SupportFile,
};

use crate::given::{self, handed};
use crate::items::place_of;
use crate::state::now;
use crate::{Service, lock, support};

/// How much all the AIs together can write in an hour. Nobody asks for that much, and one that was fooled, or that goes
/// round in circles, does not stop by itself.
const MAX_WRITES: usize = 60;

/// The libraries as an AI sees them: only the open ones, and as they are now.
pub(crate) struct OpenShelf {
    pub(crate) service: Service,
    /// One writes at a time, so as to count well.
    pub(crate) writing: Mutex<()>,
}

fn refusal(e: ApiError) -> Refusal {
    match e.code {
        ErrorCode::NotFound | ErrorCode::BadRequest => Refusal::NotFound,
        ErrorCode::ReadOnlyLibrary => Refusal::ReadOnly,
        ErrorCode::ChangedMeanwhile => Refusal::ChangedMeanwhile,
        ErrorCode::Invalid => Refusal::Invalid {
            field: e.field.unwrap_or_default(),
            code: e.detail.unwrap_or_default(),
        },
        // The detail can have paths of the person: they are not for the AI.
        code => Refusal::Failed(format!("{code:?}")),
    }
}

fn id_of(item: &ItemRef) -> String {
    crate::state::key(&item.library, &item.path)
}

impl OpenShelf {
    /// The libraries that the person opened, or a refusal if they opened none.
    fn open(&self) -> Answer<AiAccess> {
        self.service.look_again();
        let mut ai = self.service.settings().ai;
        ai.libraries.retain(|id| self.service.record(id).is_ok());
        if !ai.enabled || ai.libraries.is_empty() {
            return Err(Refusal::Closed);
        }
        // Whoever can write in a library has to be able to read it.
        let writable = |id: &String| ai.libraries.contains(id) && self.service.takes_ai_writing(id);
        ai.write_to = ai.write_to.clone().filter(writable);
        Ok(ai)
    }

    /// The item of an `id`, only if its library is open. A closed one answers the same as one that does not exist.
    fn item(&self, ai: &AiAccess, id: &str) -> Answer<ItemRef> {
        let (library, path) = id.trim().split_once('/').ok_or(Refusal::NotFound)?;
        let path = place_of(path).ok_or(Refusal::NotFound)?;
        if !ai.libraries.iter().any(|l| l == library) {
            return Err(Refusal::NotFound);
        }
        // As it is now: another AI, or the person, can have changed it a second ago.
        self.service.snapshot(library, true).map_err(refusal)?;
        Ok(ItemRef {
            library: library.to_owned(),
            path,
        })
    }

    fn line(&self, card: ItemCard, warnings: Vec<String>, by_ai: bool) -> Answer<Line> {
        let info = self
            .service
            .record(&card.item.library)
            .map(|r| self.service.info(&r))
            .map_err(refusal)?;
        Ok(Line {
            id: id_of(&card.item),
            kind: card.item.path.kind,
            title: card.title,
            description: card.description,
            category: card.category,
            level: card.level,
            country: card.country,
            lang: card.lang,
            langs: card.langs,
            library: info.said_name(),
            trusted: info.trusted && !by_ai,
            by_ai,
            warnings,
        })
    }

    fn reading(&self, d: ItemDetail) -> Answer<Reading> {
        Ok(Reading {
            fingerprint: given::mark(&d),
            reviewed: self.reviewed(&d)?,
            files: self.files(&d),
            help: text::split_help(&d.body).1.to_owned(),
            blanks: d.blanks.into_iter().map(|b| b.name).collect(),
            text: d.text,
            license: d.meta.said_license(),
            author: d.meta.author,
            origin: d.meta.origin,
            link: d.meta.link,
            trigger: d.meta.trigger,
            based_on: d.meta.based_on,
            permissions: d.meta.permissions,
            ai_generated: d.meta.ai_generated,
            searches: d.meta.searches,
            tags: d.meta.tags,
            version: d.version,
            line: self.line(d.card, warnings(&d.checks.safety), d.written_by_ai)?,
        })
    }

    fn saved(&self, d: ItemDetail) -> Answer<Saved> {
        Ok(Saved {
            fingerprint: given::mark(&d),
            version: d.version,
            line: self.line(d.card, warnings(&d.checks.safety), d.written_by_ai)?,
        })
    }

    /// Checks and saves something written by an AI.
    fn save(&self, save: SaveItem, ai: &str) -> Answer<Saved> {
        // What an AI can write by mistake and is not to be kept in a file that is shared later.
        if let Some(found) = checks::check(&crate::items::text_of(save.draft.clone()))
            .safety
            .iter()
            .find(|f| f.severity == Severity::Serious)
        {
            return Err(Refusal::Invalid {
                field: found.field.clone().unwrap_or_else(|| "text".into()),
                code: found.code.clone(),
            });
        }
        let _one = lock(&self.writing);
        let at = now();
        let home = &self.service.home;
        // Counted before: if it cannot be counted, it is not written.
        let there_is_room = home.count_ai_writes(|writes| {
            // A clock that was put back does not leave the AIs without writing for days.
            writes.retain(|w| (at - 3_600..=at).contains(w));
            let room = writes.len() < MAX_WRITES;
            if room {
                writes.push(at);
            }
            room
        });
        if !there_is_room.map_err(refusal)? {
            return Err(Refusal::TooMany(MAX_WRITES as u32));
        }
        match self.service.save(save, Some(ai)) {
            Ok(detail) => self.saved(detail),
            Err(e) => {
                let _ = home.count_ai_writes(|writes| {
                    if let Some(this) = writes.iter().rposition(|w| *w == at) {
                        writes.remove(this);
                    }
                });
                Err(refusal(e))
            }
        }
    }

    /// Strangers can write it of their own text: it only counts where the person trusts who says it.
    fn reviewed(&self, d: &ItemDetail) -> Answer<bool> {
        let record = self.service.record(&d.card.item.library);
        Ok(d.reviewed && record.map_err(refusal)?.trusted)
    }

    /// The support files that an AI can ask for: the ones that are a text.
    fn files(&self, d: &ItemDetail) -> Vec<String> {
        let Ok(library) = self.service.library(&d.card.item.library) else {
            return Vec::new();
        };
        let is_text = |f: &&String| support::text_of(&library, &d.card.item, f).is_some();
        d.files.iter().filter(is_text).cloned().collect()
    }
}

/// Refuses what would make the person lose something: a field that changes and that the AI did not receive as it is.
fn seen_whole(c: &Correction, now: &ItemDetail) -> Answer<()> {
    let same = |text: &str| handed(text) == text;
    let maybe = |text: &Option<String>| text.as_deref().is_none_or(same);
    let each = |texts: &[String]| texts.iter().all(|t| same(t));
    let meta = &now.meta;
    for (field, changes, whole) in [
        ("body", c.text.is_some(), same(&now.body)),
        ("title", c.title.is_some(), same(&meta.title)),
        (
            "description",
            c.description.is_some(),
            same(&meta.description),
        ),
        ("category", c.category.is_some(), maybe(&meta.category)),
        ("country", c.country.is_some(), maybe(&meta.country)),
        ("link", c.link.is_some(), maybe(&meta.link)),
        ("trigger", c.trigger.is_some(), maybe(&meta.trigger)),
        ("tags", c.tags.is_some(), each(&meta.tags)),
        ("searches", c.searches.is_some(), each(&meta.searches)),
        (
            "permissions",
            c.permissions.is_some(),
            meta.permissions
                .iter()
                .flatten()
                .all(|p| given::permission(p) == *p),
        ),
    ] {
        if changes && !whole {
            let field = field.into();
            return Err(Refusal::NotSeenWhole { field });
        }
    }
    Ok(())
}

fn warnings<'a>(found: impl IntoIterator<Item = &'a Finding>) -> Vec<String> {
    let mut codes: Vec<String> = Vec::new();
    for f in found
        .into_iter()
        .filter(|f| f.severity >= Severity::Warning)
    {
        if !codes.contains(&f.code) {
            codes.push(f.code.clone());
        }
    }
    codes
}

/// Nobody has read or tried this text yet, whatever was said of the one before.
fn unproved(meta: &mut Meta) {
    meta.ai_generated = true;
    meta.score = None;
    meta.tested_with.clear();
    meta.tested_on = None;
    meta.tested_hash = None;
    meta.reviewed = false;
    meta.reviewed_hash = None;
}

/// What each order answers, before it goes out through [`given`].
impl OpenShelf {
    fn access(&self) -> Answer<Access> {
        let ai = self.open()?;
        let libraries = ai
            .libraries
            .iter()
            .filter_map(|id| self.service.record(id).ok())
            .map(|r| self.service.info(&r))
            .map(|i| OpenLibrary {
                name: i.said_name(),
                id: i.id,
                description: i.description,
                items: i.items,
                trusted: i.trusted,
            })
            .collect();
        Ok(Access {
            libraries,
            write_to: ai.write_to,
            language: self.service.language(),
        })
    }

    fn search(&self, s: &Search) -> Answer<Page> {
        let ai = self.open()?;
        let libraries = match &s.library {
            Some(id) if ai.libraries.contains(id) => vec![id.clone()],
            Some(_) => return Err(Refusal::NotFound),
            None => ai.libraries,
        };
        let page = self
            .service
            .items(&ItemsQuery {
                text: s.text.clone(),
                libraries,
                kinds: s.kinds.clone(),
                categories: s.category.iter().cloned().collect(),
                lang: s.lang,
                offset: s.offset,
                limit: s.limit.clamp(1, 50),
                ..ItemsQuery::default()
            })
            .map_err(refusal)?;
        let mut items = Vec::new();
        for card in page.items {
            let codes = if card.has_warnings {
                warnings(&self.service.safety_of(&card).map_err(refusal)?)
            } else {
                Vec::new()
            };
            let by_ai = card.written_by_ai;
            items.push(self.line(card, codes, by_ai)?);
        }
        Ok(Page {
            items,
            total: page.total,
        })
    }

    fn read(&self, id: &str, lang: Option<Lang>) -> Answer<Reading> {
        let ai = self.open()?;
        let item = self.item(&ai, id)?;
        self.reading(self.service.item(&item, lang).map_err(refusal)?)
    }

    fn read_file(&self, id: &str, file: &str) -> Answer<SupportFile> {
        let ai = self.open()?;
        let item = self.item(&ai, id)?;
        let now = self.service.item(&item, None).map_err(refusal)?;
        let library = self.service.library(&item.library).map_err(refusal)?;
        // By the name that it was given, which can have something covered.
        let asked = |f: &&String| *f == file || handed(f) == file;
        let name = now.files.iter().find(asked).ok_or(Refusal::NotFound)?;
        let text = support::text_of(&library, &item, name).ok_or(Refusal::NotFound)?;
        let of_it = |f: &&Finding| f.field.as_ref() == Some(name);
        Ok(SupportFile {
            text,
            warnings: warnings(now.checks.safety.iter().filter(of_it)),
        })
    }

    fn create(&self, new: NewItem, ai_name: &str) -> Answer<Saved> {
        let ai = self.open()?;
        let library = ai.write_to.clone().ok_or(Refusal::ReadOnly)?;
        let mut meta = Meta::new(new.kind, new.title);
        if let Some(id) = &new.based_on {
            let from = self.item(&ai, id)?;
            let original = self.service.item(&from, Some(new.lang)).map_err(refusal)?;
            let manifest = self
                .service
                .snapshot(&from.library, false)
                .map_err(refusal)?
                .manifest
                .id
                .clone();
            meta.other_license = original.meta.other_license.clone();
            meta.based_on = Some(BasedOn {
                license: original.meta.said_license(),
                title: original.meta.title,
                author: original.meta.author.unwrap_or_default(),
                library: manifest,
                path: from.path.to_string(),
                fingerprint: original.fingerprint,
            });
        }
        meta.description = new.description;
        meta.category = new.category;
        meta.level = new.level;
        meta.tags = new.tags;
        meta.searches = new.searches;
        meta.country = new.country;
        meta.link = new.link;
        meta.trigger = new.trigger.filter(|_| new.kind == ItemKind::Skill);
        meta.permissions = new.permissions;
        unproved(&mut meta);
        let draft = ItemDraft {
            lang: new.lang,
            meta,
            body: new.text,
        };
        self.save(
            SaveItem {
                library,
                path: None,
                draft,
                expected: None,
            },
            ai_name,
        )
    }

    fn correct(&self, c: Correction, ai_name: &str) -> Answer<Saved> {
        let ai = self.open()?;
        let item = self.item(&ai, &c.id)?;
        if ai.write_to.as_ref() != Some(&item.library) {
            return Err(Refusal::ReadOnly);
        }
        let now = self.service.item(&item, c.lang).map_err(refusal)?;
        if c.lang.is_some_and(|l| l != now.card.lang) {
            return Err(Refusal::NotFound);
        }
        if !fingerprint::same(&c.fingerprint, &given::mark(&now)) {
            return Err(Refusal::ChangedMeanwhile);
        }
        seen_whole(&c, &now)?;
        let mut meta = now.meta;
        let set = |to: &mut Option<String>, new: Option<String>| {
            if new.is_some() {
                *to = new;
            }
        };
        set(&mut meta.category, c.category);
        set(&mut meta.country, c.country);
        set(&mut meta.link, c.link);
        set(&mut meta.trigger, c.trigger);
        meta.title = c.title.unwrap_or(meta.title);
        meta.description = c.description.unwrap_or(meta.description);
        meta.level = c.level.or(meta.level);
        meta.tags = c.tags.unwrap_or(meta.tags);
        meta.searches = c.searches.unwrap_or(meta.searches);
        meta.permissions = c.permissions.or(meta.permissions);
        unproved(&mut meta);
        let draft = ItemDraft {
            lang: now.card.lang,
            meta,
            body: c.text.unwrap_or(now.body),
        };
        let save = SaveItem {
            library: item.library,
            path: Some(item.path),
            draft,
            expected: Some(now.fingerprint),
        };
        self.save(save, ai_name)
    }
}

impl Shelf for OpenShelf {
    fn access(&self) -> Answer<Access> {
        self.access().map(given::access).map_err(given::refusal)
    }
    fn search(&self, search: &Search) -> Answer<Page> {
        self.search(search).map(given::page).map_err(given::refusal)
    }
    fn read(&self, id: &str, lang: Option<Lang>) -> Answer<Reading> {
        self.read(id, lang)
            .map(given::reading)
            .map_err(given::refusal)
    }
    fn read_file(&self, id: &str, file: &str) -> Answer<SupportFile> {
        self.read_file(id, file)
            .map(given::support)
            .map_err(given::refusal)
    }
    fn create(&self, item: NewItem, ai: &str) -> Answer<Saved> {
        self.create(item, ai)
            .map(given::saved)
            .map_err(given::refusal)
    }
    fn correct(&self, correction: Correction, ai: &str) -> Answer<Saved> {
        self.correct(correction, ai)
            .map(given::saved)
            .map_err(given::refusal)
    }
}
