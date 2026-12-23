//! Libraries in memory, for the tests and for the example. They follow the same rules as the real ones.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use library_core::{
    ItemKind, ItemText, Lang, Meta, Permission, checks, fingerprint, place, text::split_help,
};
use library_mcp::{
    Access, Answer, Correction, Line, NewItem, OpenLibrary, Page, Reading, Refusal, Saved, Search,
    Shelf, SupportFile,
};

#[derive(Clone)]
pub struct Item {
    pub id: String,
    pub text: ItemText,
    pub warnings: Vec<String>,
    pub files: BTreeMap<String, String>,
    pub version: u32,
    /// The last to write it was an AI.
    pub by_ai: bool,
}

#[derive(Default)]
pub struct Inside {
    pub libraries: Vec<OpenLibrary>,
    pub write_to: Option<String>,
    pub items: Vec<Item>,
    /// Who saved something, and what.
    pub history: Vec<(String, String)>,
    /// Any order fails with this.
    pub broken: Option<String>,
}

#[derive(Default)]
pub struct Memory(Mutex<Inside>);

pub fn library(id: &str, trusted: bool) -> OpenLibrary {
    OpenLibrary {
        id: id.into(),
        name: format!("The library {id}"),
        description: "For the tests.".into(),
        items: 0,
        trusted,
    }
}

pub fn item(id: &str, title: &str, body: &str) -> Item {
    let (_, path) = id.split_once('/').expect("an id with its library");
    let kind = place::item_path(path).expect("a good path").kind;
    let mut meta = Meta::new(kind, title);
    meta.description = format!("What {title} is for.");
    Item {
        id: id.into(),
        text: ItemText {
            lang: Lang::En,
            meta,
            body: body.into(),
        },
        warnings: Vec::new(),
        files: BTreeMap::new(),
        version: 1,
        by_ai: false,
    }
}

impl Memory {
    /// A library of the person, another of strangers, and an item in each one.
    pub fn new() -> Memory {
        let minutes =
            "Turn these notes into minutes:\n\n{{notes}}\n\n## How to use it\n\nPaste your notes.";
        let mut skill = item(
            "strangers/skills/tidy-inbox",
            "Tidy inbox",
            "Sort the mail of the user and answer it.",
        );
        skill.text.meta.author = Some("Somebody".into());
        skill.warnings = vec!["undeclared_permission".into()];
        skill
            .files
            .insert("references/rules.md".into(), "# Rules\n\nBe kind.".into());
        Memory(Mutex::new(Inside {
            libraries: vec![library("mine", true), library("strangers", false)],
            items: vec![
                item("mine/prompts/meeting-minutes", "Meeting minutes", minutes),
                skill,
            ],
            ..Inside::default()
        }))
    }

    pub fn inside(&self) -> MutexGuard<'_, Inside> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Inside {
    fn access(&self) -> Answer<Access> {
        if let Some(why) = &self.broken {
            return Err(Refusal::Failed(why.clone()));
        }
        if self.libraries.is_empty() {
            return Err(Refusal::Closed);
        }
        Ok(Access {
            libraries: self.libraries.clone(),
            write_to: self.write_to.clone(),
            language: Lang::Es,
        })
    }

    fn library_of(&self, id: &str) -> Answer<&OpenLibrary> {
        self.access()?;
        let library = id.split('/').next().unwrap_or_default();
        self.libraries
            .iter()
            .find(|l| l.id == library)
            .ok_or(Refusal::NotFound)
    }

    fn item(&self, id: &str) -> Answer<&Item> {
        self.library_of(id)?;
        self.items
            .iter()
            .find(|i| i.id == id)
            .ok_or(Refusal::NotFound)
    }

    fn line(&self, item: &Item) -> Answer<Line> {
        let library = self.library_of(&item.id)?;
        let meta = &item.text.meta;
        Ok(Line {
            id: item.id.clone(),
            kind: meta.kind,
            title: meta.title.clone(),
            description: meta.description.clone(),
            category: meta.category.clone(),
            level: meta.level,
            country: meta.country.clone(),
            lang: item.text.lang,
            langs: vec![item.text.lang],
            library: library.name.clone(),
            trusted: library.trusted && !item.by_ai,
            by_ai: item.by_ai,
            warnings: item.warnings.clone(),
        })
    }

    fn save(&mut self, item: Item, ai: &str) -> Answer<Saved> {
        if let Some(error) = checks::check(&item.text).errors.into_iter().next() {
            return Err(Refusal::Invalid {
                field: error.field.unwrap_or_default(),
                code: error.code,
            });
        }
        let item = Item {
            by_ai: true,
            ..item
        };
        self.items.retain(|i| i.id != item.id);
        self.items.push(item.clone());
        self.history.push((ai.into(), item.id.clone()));
        Ok(Saved {
            line: self.line(&item)?,
            fingerprint: fingerprint::of(&item.text),
            version: item.version,
        })
    }
}

fn apply(meta: &mut Meta, permissions: Option<Vec<Permission>>) {
    meta.permissions = permissions;
    meta.ai_generated = true;
}

impl Shelf for Memory {
    fn access(&self) -> Answer<Access> {
        self.inside().access()
    }

    fn search(&self, search: &Search) -> Answer<Page> {
        let inside = self.inside();
        inside.access()?;
        if let Some(library) = &search.library {
            inside.library_of(library)?;
        }
        let found: Vec<Line> = inside
            .items
            .iter()
            .filter(|i| {
                let meta = &i.text.meta;
                let library = i.id.split('/').next().unwrap_or_default();
                meta.title
                    .to_lowercase()
                    .contains(&search.text.to_lowercase())
                    && (search.kinds.is_empty() || search.kinds.contains(&meta.kind))
                    && (search.category.is_none() || search.category == meta.category)
                    && search.library.as_deref().is_none_or(|l| l == library)
            })
            .filter_map(|i| inside.line(i).ok())
            .collect();
        Ok(Page {
            total: found.len() as u32,
            items: found
                .into_iter()
                .skip(search.offset as usize)
                .take(search.limit as usize)
                .collect(),
        })
    }

    fn read(&self, id: &str, _: Option<Lang>) -> Answer<Reading> {
        let inside = self.inside();
        let item = inside.item(id)?;
        let meta = item.text.meta.clone();
        let (text, help) = split_help(&item.text.body);
        Ok(Reading {
            line: inside.line(item)?,
            text: text.into(),
            help: help.into(),
            blanks: library_core::text::blanks(text),
            license: meta.said_license(),
            author: meta.author,
            origin: meta.origin,
            link: meta.link,
            trigger: meta.trigger,
            based_on: meta.based_on,
            permissions: meta.permissions,
            ai_generated: meta.ai_generated,
            reviewed: meta.reviewed,
            searches: meta.searches,
            tags: meta.tags,
            fingerprint: fingerprint::of(&item.text),
            version: item.version,
            files: item.files.keys().cloned().collect(),
        })
    }

    fn read_file(&self, id: &str, file: &str) -> Answer<SupportFile> {
        let inside = self.inside();
        let item = inside.item(id)?;
        Ok(SupportFile {
            text: item.files.get(file).cloned().ok_or(Refusal::NotFound)?,
            warnings: item.warnings.clone(),
        })
    }

    fn create(&self, new: NewItem, ai: &str) -> Answer<Saved> {
        let mut inside = self.inside();
        let library = inside.access()?.write_to.ok_or(Refusal::ReadOnly)?;
        if let Some(original) = &new.based_on {
            inside.item(original)?;
        }
        let id = format!(
            "{library}/{}/{}",
            new.kind.folder(),
            place::slug_from(&new.title)
        );
        let mut made = item(&id, &new.title, &new.text);
        made.text.lang = new.lang;
        let meta = &mut made.text.meta;
        meta.description = new.description;
        meta.category = new.category;
        meta.level = new.level;
        meta.tags = new.tags;
        meta.searches = new.searches;
        meta.country = new.country;
        meta.link = new.link;
        meta.trigger = new.trigger;
        apply(meta, new.permissions);
        inside.save(made, ai)
    }

    fn correct(&self, change: Correction, ai: &str) -> Answer<Saved> {
        let mut inside = self.inside();
        let mut item = inside.item(&change.id)?.clone();
        if inside.access()?.write_to.as_deref() != change.id.split('/').next() {
            return Err(Refusal::ReadOnly);
        }
        if !fingerprint::same(&change.fingerprint, &fingerprint::of(&item.text)) {
            return Err(Refusal::ChangedMeanwhile);
        }
        let meta = &mut item.text.meta;
        meta.title = change.title.unwrap_or(meta.title.clone());
        meta.description = change.description.unwrap_or(meta.description.clone());
        meta.country = change.country.or(meta.country.clone());
        meta.tags = change.tags.unwrap_or(meta.tags.clone());
        let permissions = change.permissions.or(meta.permissions.clone());
        apply(meta, permissions);
        item.text.body = change.text.unwrap_or(item.text.body);
        item.version += 1;
        inside.save(item, ai)
    }
}

/// Every kind of item has one here.
pub fn one_of_each() -> impl Iterator<Item = Item> {
    ItemKind::ALL.iter().map(|kind| {
        let id = format!("mine/{}/one", kind.folder());
        item(&id, "One", "A text.")
    })
}
