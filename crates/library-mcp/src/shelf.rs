//! What the connector needs from whoever keeps the libraries. The program implements it over the real ones; the tests of
//! this crate, over a list in memory. The connector itself never touches a file.

use library_core::{BasedOn, ItemKind, Lang, Level, Permission};

/// Which libraries the person opened to the AIs. It is asked again each time: they can change it at any moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Access {
    pub libraries: Vec<OpenLibrary>,
    /// The identifier of the only library in which AIs can write.
    pub write_to: Option<String>,
    /// The language of the person.
    pub language: Lang,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpenLibrary {
    pub id: String,
    pub name: String,
    pub description: String,
    pub items: u32,
    /// The person trusts who writes in it.
    pub trusted: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Search {
    pub text: String,
    /// Empty means «any».
    pub kinds: Vec<ItemKind>,
    pub category: Option<String>,
    pub library: Option<String>,
    pub lang: Option<Lang>,
    pub offset: u32,
    pub limit: u32,
}

/// An item in a list. `id` is what the other orders take: `<library>/<folder>/<name>`.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub id: String,
    pub kind: ItemKind,
    pub title: String,
    pub description: String,
    pub category: Option<String>,
    pub level: Option<Level>,
    pub country: Option<String>,
    pub lang: Lang,
    pub langs: Vec<Lang>,
    pub library: String,
    /// The person trusts its library, and no AI wrote it without them saying that it is fine.
    pub trusted: bool,
    /// An AI wrote this text and the person has not said yet that it is fine: whatever the library, it is not their voice.
    pub by_ai: bool,
    /// Codes of what there is to look at before using it (`checks::CODES`).
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub items: Vec<Line>,
    pub total: u32,
}

/// A whole item. The texts come without hidden letters.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub line: Line,
    /// The prompt or the instructions.
    pub text: String,
    /// How to use it, for the person.
    pub help: String,
    pub blanks: Vec<String>,
    pub author: Option<String>,
    pub license: Option<String>,
    pub origin: Option<String>,
    pub link: Option<String>,
    /// Only in skills: when an AI should use it.
    pub trigger: Option<String>,
    pub based_on: Option<BasedOn>,
    pub permissions: Option<Vec<Permission>>,
    pub ai_generated: bool,
    pub reviewed: bool,
    pub searches: Vec<String>,
    pub tags: Vec<String>,
    /// Identifies this exact text: it is needed to correct it.
    pub fingerprint: String,
    pub version: u32,
    /// Support files of a skill.
    pub files: Vec<String>,
}

/// The text of a support file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SupportFile {
    pub text: String,
    /// Codes of what there is to look at in this file.
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NewItem {
    pub kind: ItemKind,
    pub title: String,
    pub description: String,
    pub lang: Lang,
    pub text: String,
    pub category: Option<String>,
    pub level: Option<Level>,
    pub tags: Vec<String>,
    pub searches: Vec<String>,
    pub country: Option<String>,
    pub link: Option<String>,
    /// Only in skills: when an AI should use it.
    pub trigger: Option<String>,
    pub permissions: Option<Vec<Permission>>,
    /// The `id` of the item it is a version of.
    pub based_on: Option<String>,
}

/// What changes in an item. `None` leaves it as it is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Correction {
    pub id: String,
    pub lang: Option<Lang>,
    /// The one that [`Reading`] gave: if somebody changed the text meanwhile, nothing is saved.
    pub fingerprint: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub text: Option<String>,
    pub category: Option<String>,
    pub level: Option<Level>,
    pub tags: Option<Vec<String>>,
    pub searches: Option<Vec<String>>,
    pub country: Option<String>,
    pub link: Option<String>,
    pub trigger: Option<String>,
    pub permissions: Option<Vec<Permission>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub line: Line,
    pub fingerprint: String,
    pub version: u32,
}

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum Refusal {
    /// The person has not opened the library to the AIs, or has closed it.
    #[error("closed")]
    Closed,
    /// The person did not say that AIs can write, or not there, or that library is no longer only on their computer.
    #[error("read only")]
    ReadOnly,
    #[error("not found")]
    NotFound,
    /// A field is wrong; `code` is one of `checks::CODES` when it is known.
    #[error("`{field}` is not valid ({code})")]
    Invalid { field: String, code: String },
    /// Somebody changed it since it was read.
    #[error("changed meanwhile")]
    ChangedMeanwhile,
    /// The AI did not receive this field as it is, so what it writes would make the person lose the rest.
    #[error("`{field}` was not seen whole")]
    NotSeenWhole { field: String },
    /// AIs have already saved this many items in the last hour.
    #[error("{0} items in an hour")]
    TooMany(u32),
    /// Without texts or paths of the person.
    #[error("{0}")]
    Failed(String),
}

pub type Answer<T> = Result<T, Refusal>;

pub trait Shelf: Send + Sync + 'static {
    fn access(&self) -> Answer<Access>;
    /// Only in open libraries.
    fn search(&self, search: &Search) -> Answer<Page>;
    fn read(&self, id: &str, lang: Option<Lang>) -> Answer<Reading>;
    /// A support file of a skill: only the ones that [`Reading`] names.
    fn read_file(&self, id: &str, file: &str) -> Answer<SupportFile>;
    /// `ai` is the name of the program that asks, for the history of versions.
    fn create(&self, item: NewItem, ai: &str) -> Answer<Saved>;
    /// Only what is in the library where AIs can write.
    fn correct(&self, correction: Correction, ai: &str) -> Answer<Saved>;
}
