//! What is wrong in a library, and what is not ready to be handed out.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use library_core::checks::{self, Finding, Severity, SupportFiles};
use library_core::file::{self, FileError};
use library_core::manifest::{CollectionFile, Manifest};
use library_core::place::{Names, Place, disk_key, item_path, understand};
use library_core::safety::{hidden, orders, personal, secrets};
use library_core::text::blanks;
use library_core::{ItemKind, ItemPath, ItemText, Lang};
use serde::Serialize;

use crate::folder::{self, Contents, Found, MAX_TOTAL, Refusal};

/// How much something matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// It has to be fixed.
    Error,
    /// A person has to look at it.
    Warning,
    /// Advice.
    Note,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Notice {
    pub level: Level,
    pub code: String,
    /// Relative to the library, with `/`. Letters that are not valid come changed.
    pub file: String,
    pub line: Option<usize>,
    pub values: Vec<String>,
    /// A piece of the text. Keys and personal data come covered.
    pub excerpt: Option<String>,
    /// How many more of the same there are below in the file.
    pub more: usize,
    /// It is about the whole item, not only about this file.
    #[serde(skip)]
    about: Option<ItemPath>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ItemReport {
    pub path: String,
    pub title: String,
    pub languages: Vec<Lang>,
    /// Empty: it can be handed out. Codes of `library_core::checks::NOT_READY`.
    pub not_ready: Vec<&'static str>,
    /// The value for `reviewed_hash` once a person has read the item.
    pub review_hash: String,
}

#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub library: Option<String>,
    pub notices: Vec<Notice>,
    /// Only with the rules of the community: the items that were looked at.
    pub items: Vec<ItemReport>,
    pub item_count: usize,
    pub text_count: usize,
}

impl Report {
    pub fn count(&self, level: Level) -> usize {
        self.notices.iter().filter(|n| n.level == level).count()
    }
    pub fn ready(&self) -> usize {
        self.items.iter().filter(|i| i.not_ready.is_empty()).count()
    }
}

/// What to look for.
#[derive(Debug, Default)]
pub struct Options {
    /// The rules of the community library; without it, only what would not work.
    pub community: bool,
    /// Only what these files change; `None`, everything.
    pub changed: Option<BTreeSet<String>>,
}

/// Without it nothing else works, so it is said whatever changed.
const MANIFEST_MISSING: &str = "manifest_missing";

fn notice(level: Level, code: impl Into<String>, file: impl Into<String>) -> Notice {
    Notice {
        level,
        code: code.into(),
        file: file.into(),
        line: None,
        values: Vec::new(),
        excerpt: None,
        more: 0,
        about: None,
    }
}

impl Notice {
    fn values(mut self, values: impl IntoIterator<Item = String>) -> Self {
        self.values.extend(values);
        self
    }
    fn excerpt(mut self, excerpt: Option<String>) -> Self {
        self.excerpt = excerpt;
        self
    }
    fn more(mut self, more: usize) -> Self {
        self.more = more;
        self
    }
    fn about(mut self, item: &ItemPath) -> Self {
        self.about = Some(item.clone());
        self
    }
}

/// The texts of an item and the files they came from.
#[derive(Default)]
struct Texts {
    texts: Vec<ItemText>,
    files: Vec<String>,
    support: SupportFiles,
    /// Some of its files could not be used.
    broken: bool,
}

pub fn check(root: &Path, options: &Options) -> Result<Report, Refusal> {
    let contents = folder::look(root, options.community)?;
    if contents.files.iter().map(|f| f.len).sum::<u64>() > MAX_TOTAL {
        return Err(Refusal::TooMuchText);
    }
    let mut checker = Checker {
        options,
        touched: touched(options),
        report: Report::default(),
        items: BTreeMap::new(),
    };
    checker.places(&contents);
    checker.files(&contents);
    checker.items();
    let mut report = checker.report;
    for n in &mut report.notices {
        n.values = std::mem::take(&mut n.values)
            .into_iter()
            .map(without_keys)
            .collect();
        n.excerpt = n.excerpt.take().map(without_keys);
    }
    report.notices.retain(|n| {
        options
            .changed
            .as_ref()
            .is_none_or(|c| is_of_the_change(n, c, &checker.touched))
    });
    report
        .notices
        .sort_by(|a, b| (a.level, &a.file, a.line).cmp(&(b.level, &b.file, b.line)));
    Ok(report)
}

/// A report is read by many people: whatever a key was written in, it is not repeated.
fn without_keys(text: String) -> String {
    match secrets::find(&text).first() {
        Some(key) => format!("{}{}", text.get(..key.at).unwrap_or_default(), key.covered),
        None => text,
    }
}

/// The items that a change touches, also when it only takes away one of their files.
fn touched(options: &Options) -> Option<BTreeSet<ItemPath>> {
    let changed = options.changed.as_ref()?;
    let item = |path: &String| match understand(path)? {
        Place::Text { path, .. } | Place::Support { path, .. } => Some(path),
        _ => None,
    };
    Some(changed.iter().filter_map(item).collect())
}

fn is_of_the_change(
    notice: &Notice,
    changed: &BTreeSet<String>,
    touched: &Option<BTreeSet<ItemPath>>,
) -> bool {
    let inside = format!("{}/", notice.file);
    notice.code == MANIFEST_MISSING
        || changed.contains(&notice.file)
        || changed
            .range(inside.clone()..)
            .next()
            .is_some_and(|c| c.starts_with(&inside))
        || notice
            .about
            .as_ref()
            .is_some_and(|i| touched.as_ref().is_some_and(|t| t.contains(i)))
}

struct Checker<'a> {
    options: &'a Options,
    /// `None`: every item.
    touched: Option<BTreeSet<ItemPath>>,
    report: Report,
    items: BTreeMap<ItemPath, Texts>,
}

impl Checker<'_> {
    fn add(&mut self, notice: Notice) {
        self.report.notices.push(notice);
    }

    fn error(&mut self, code: &str, file: &str) {
        self.add(notice(Level::Error, code, file));
    }

    fn break_item(&mut self, item: &ItemPath) {
        self.items.entry(item.clone()).or_default().broken = true;
    }

    fn is_changed(&self, file: &str) -> bool {
        self.options
            .changed
            .as_ref()
            .is_none_or(|c| c.contains(file))
    }

    fn is_touched(&self, item: &ItemPath) -> bool {
        self.touched.as_ref().is_none_or(|t| t.contains(item))
    }

    /// What can be said without opening anything.
    fn places(&mut self, contents: &Contents) {
        for p in &contents.problems {
            let folder = match p.path.split_once('/') {
                Some((folder, _)) => folder,
                None => "top",
            };
            let values = (p.code == "not_in_format").then(|| folder.to_owned());
            self.add(notice(Level::Error, p.code, &p.path).values(values));
            if let Some(Place::Text { path, .. } | Place::Support { path, .. }) =
                understand(&p.path)
            {
                self.break_item(&path);
            }
        }
        let mut names: HashMap<String, &str> = HashMap::new();
        let mut taken = Names::default();
        for file in &contents.files {
            let there = taken.spelling(&file.path);
            let fits = taken.take(&file.path);
            if let Some(other) = names.insert(disk_key(&file.path), &file.path) {
                for (one, two) in [(other, &*file.path), (&*file.path, other)] {
                    self.add(notice(Level::Error, "same_file", one).values([two.to_owned()]));
                }
            } else if !fits {
                // One folder written in two ways: the program leaves this file out (`place::same_names`).
                let clash = notice(Level::Error, "same_file", &file.path).values([there]);
                self.add(match understand(&file.path) {
                    Some(Place::Text { path, .. } | Place::Support { path, .. }) => {
                        clash.about(&path)
                    }
                    _ => clash,
                });
            }
        }
        // Also what was taken away: without its checks a library accepts anything.
        if let (true, Some(changed)) = (self.options.community, &self.options.changed) {
            for file in changed.iter().filter(|f| folder::is_housekeeping(f)) {
                self.add(notice(Level::Warning, "not_of_the_library", file));
            }
            let there: HashSet<&str> = (contents.files.iter().map(|f| &*f.path))
                .chain(contents.problems.iter().map(|p| &*p.path))
                .collect();
            for file in changed.iter().filter(|f| !there.contains(&***f)) {
                // Without the manifest there is an error.
                if understand(file).is_some_and(|place| place != Place::Manifest) {
                    self.add(notice(Level::Warning, "taken_away", file));
                }
            }
        }
        // One that is there but is a link or too big was already said.
        let has = |path: &str| {
            contents.files.iter().any(|f| f.path == path)
                || contents.problems.iter().any(|p| p.path == path)
        };
        if !has("library.yaml") {
            self.error(MANIFEST_MISSING, "library.yaml");
        }
    }

    fn files(&mut self, contents: &Contents) {
        let mut items = BTreeSet::new();
        for file in &contents.files {
            match &file.place {
                Place::Text { path, .. } => {
                    self.report.text_count += 1;
                    items.insert(path.clone());
                }
                Place::Support { path, file: name } if self.is_touched(path) => {
                    let text = file.read();
                    let item = self.items.entry(path.clone()).or_default();
                    if let Ok(text) = text {
                        item.support.insert(name.clone(), text);
                    } else {
                        item.broken = true;
                    }
                }
                _ => {}
            }
        }
        self.report.item_count = items.len();
        for file in &contents.files {
            match &file.place {
                Place::Manifest => self.manifest(file),
                Place::Collection(_) => self.collection(file, &items),
                Place::Text { path, lang } if self.is_touched(path) => self.text(file, path, *lang),
                Place::Support { path, .. } if self.is_changed(&file.path) => {
                    self.support(file, path)
                }
                _ => {}
            }
        }
    }

    /// The text of a file, or `None` after saying what is wrong with it.
    fn read(&mut self, file: &Found) -> Option<String> {
        match file.read() {
            Ok(text) => Some(text),
            Err(code) => {
                self.error(code, &file.path);
                None
            }
        }
    }

    fn manifest(&mut self, file: &Found) {
        let Some(text) = self.read(file) else { return };
        self.loose_text(file, &text, false);
        match Manifest::read(&text) {
            Ok(m) if m.is_newer() => {
                self.add(
                    notice(Level::Error, "manifest_newer", &file.path)
                        .values([m.format.to_string()]),
                );
            }
            Ok(m) => self.report.library = Some(m.name),
            Err(why) => {
                self.add(notice(Level::Error, "manifest_invalid", &file.path).values([why]))
            }
        }
    }

    fn collection(&mut self, file: &Found, items: &BTreeSet<ItemPath>) {
        let Some(text) = self.read(file) else { return };
        self.loose_text(file, &text, false);
        match CollectionFile::read(&text) {
            // The program jumps over them, so in a library of one's own they do no harm.
            Ok(c) if self.options.community => {
                for path in c
                    .items
                    .iter()
                    .filter_map(|i| item_path(i))
                    .filter(|i| !items.contains(i))
                {
                    self.add(
                        notice(Level::Warning, "collection_item_missing", &file.path)
                            .values([path.to_string()])
                            .about(&path),
                    );
                }
            }
            Ok(_) => {}
            Err(why) => {
                self.add(notice(Level::Error, "collection_invalid", &file.path).values([why]))
            }
        }
    }

    fn support(&mut self, file: &Found, item: &ItemPath) {
        match self.read(file) {
            Some(text) => self.loose_text(file, &text, true),
            None => self.break_item(item),
        }
    }

    /// The checks of a file that is not an item: a key or a hidden order can be in any of them.
    fn loose_text(&mut self, file: &Found, text: &str, is_for_ai: bool) {
        let keys = secrets::find(text);
        for key in &keys {
            let mut found = notice(Level::Error, "secret_key", &file.path)
                .values([key.provider.to_owned(), key.id.clone()])
                .excerpt(Some(key.covered.clone()));
            found.line = Some(line_at(text, key.at));
            self.add(found);
        }
        if !self.options.community {
            return;
        }
        if let Some(h) = hidden::find(text) {
            let values =
                std::iter::once(h.count.to_string()).chain(h.kinds.iter().map(|k| (*k).to_owned()));
            self.add(notice(Level::Error, "hidden_letters", &file.path).values(values));
        }
        if !is_for_ai {
            return;
        }
        // A piece of a text with keys could show one of them.
        let shown = |excerpt: String| keys.is_empty().then_some(excerpt);
        let mut seen = BTreeSet::new();
        for order in orders::find(text) {
            if seen.insert(order.rule) {
                let code = format!("orders_{}", order.rule);
                let level = match checks::FORBIDDEN.contains(&code.as_str()) {
                    true => Level::Error,
                    false => Level::Warning,
                };
                self.add(
                    notice(level, code, &file.path)
                        .excerpt(shown(order.excerpt))
                        .more(order.more),
                );
            }
        }
        for data in personal::find(text) {
            if seen.insert(data.kind) {
                self.add(
                    notice(Level::Warning, "personal_data", &file.path)
                        .values([data.kind.to_owned()])
                        .excerpt(shown(data.covered)),
                );
            }
        }
    }

    fn text(&mut self, file: &Found, path: &ItemPath, lang: Option<Lang>) {
        let Some(text) = self.read(file) else {
            return self.break_item(path);
        };
        let item = match file::read(&text, lang) {
            Ok(item) => item,
            Err(e) => {
                self.break_item(path);
                // A key does the same harm in a file that cannot be read.
                self.loose_text(file, &text, false);
                let error = |code: &str| notice(Level::Error, code, &file.path);
                self.add(match e {
                    FileError::TooBig => error("details_too_long"),
                    FileError::NoFrontMatter => error("header_missing"),
                    FileError::BadFrontMatter(why) => error("header_invalid").values([why]),
                });
                return;
            }
        };
        if item.meta.kind != path.kind {
            let values = [item.meta.kind.to_string(), path.kind.to_string()];
            self.add(notice(Level::Error, "wrong_folder", &file.path).values(values));
            return self.break_item(path);
        }
        let entry = self.items.entry(path.clone()).or_default();
        if entry.texts.iter().any(|t| t.lang == item.lang) {
            let values = [item.lang.to_string()];
            self.add(notice(Level::Error, "language_repeated", &file.path).values(values));
            return self.break_item(path);
        }
        entry.texts.push(item.clone());
        entry.files.push(file.path.clone());

        let report = checks::check(&item);
        let lines = Lines::of(&text);
        let mut keys: BTreeSet<String> = BTreeSet::new();
        for (list, found) in [
            (0, report.errors),
            (1, report.safety),
            (2, report.community),
        ] {
            for f in found {
                if f.code == "secret_key" {
                    keys.extend(f.values.get(1).cloned());
                }
                if let Some(level) = self.level(list, &f) {
                    self.add(Notice {
                        line: f.field.as_deref().and_then(|field| lines.of_field(field)),
                        ..notice(level, f.code, &file.path)
                            .values(f.values)
                            .excerpt(f.excerpt)
                            .more(f.more as usize)
                    });
                }
            }
        }
        // One in a comment of the header is not in any field, and it would be sent with the file.
        for key in secrets::find(&text)
            .into_iter()
            .filter(|k| !keys.contains(&k.id))
        {
            self.add(Notice {
                line: Some(line_at(&text, key.at)),
                ..notice(Level::Error, "secret_key", &file.path)
                    .values([key.provider.to_owned(), key.id])
                    .excerpt(Some(key.covered))
            });
        }
        if self.options.community {
            let meta = &item.meta;
            if path.kind == ItemKind::Skill && meta.name.as_deref().is_some_and(|n| n != path.slug)
            {
                let found =
                    notice(Level::Error, "skill_name", &file.path).values([path.slug.clone()]);
                self.add(Notice {
                    line: lines.of_field("name"),
                    ..found
                });
            }
            let marks = meta.score.is_some() || meta.tested_hash.is_some() || meta.reviewed;
            if marks && self.options.changed.is_some() {
                let line = lines
                    .of_field("score")
                    .or_else(|| lines.of_field("reviewed"));
                self.add(Notice {
                    line,
                    ..notice(Level::Warning, "marks_by_hand", &file.path)
                });
            }
        }
    }

    /// `None`: with these rules it does not matter. `list`: errors, safety or community.
    fn level(&self, list: u8, f: &Finding) -> Option<Level> {
        let forbidden = checks::FORBIDDEN.contains(&f.code.as_str());
        match list {
            0 => Some(Level::Error),
            _ if f.blocks_sharing => Some(Level::Error),
            _ if !self.options.community => None,
            1 if forbidden => Some(Level::Error),
            // They are not proof of anything: a guide about safety has some. The person who reviews decides.
            1 => Some(Level::Warning),
            _ if f.severity > Severity::Info => Some(Level::Error),
            _ => Some(Level::Note),
        }
    }

    /// What can only be said when every language is there.
    fn items(&mut self) {
        for (path, item) in std::mem::take(&mut self.items) {
            if !self.is_touched(&path) {
                continue;
            }
            let has_main = item.files.iter().any(|f| f.ends_with("/SKILL.md"));
            // Something that is wrong with `SKILL.md` itself was already said.
            let exists = !item.files.is_empty() || !item.support.is_empty();
            if path.kind == ItemKind::Skill && exists && !has_main && !item.broken {
                self.add(
                    notice(
                        Level::Error,
                        "skill_text_missing",
                        format!("{path}/SKILL.md"),
                    )
                    .about(&path),
                );
            }
            if !self.options.community || (item.texts.is_empty() && !item.broken) {
                continue;
            }
            let mut not_ready = checks::not_ready(&item.texts, &item.support);
            if item.broken
                && !not_ready
                    .iter()
                    .any(|r| ["incomplete", "no_text"].contains(r))
            {
                not_ready.insert(0, "incomplete");
            }
            let handed_out = checks::handed_out(&item.texts);
            for (text, file) in item.texts.iter().zip(&item.files) {
                let has_errors = self
                    .report
                    .notices
                    .iter()
                    .any(|n| n.level == Level::Error && n.file == *file);
                if !has_errors && !handed_out.iter().any(|h| h.lang == text.lang) {
                    self.add(notice(Level::Note, "translation_outdated", file).about(&path));
                }
                let same = blanks_of_the_original(text, &item.texts);
                if !same.is_empty() {
                    self.add(
                        notice(Level::Note, "blanks_not_translated", file)
                            .values([same.join(", ")])
                            .about(&path),
                    );
                }
            }
            let mut languages: Vec<Lang> = item.texts.iter().map(|t| t.lang).collect();
            languages.sort();
            self.report.items.push(ItemReport {
                title: item
                    .texts
                    .iter()
                    .min_by_key(|t| t.lang)
                    .map(|t| without_keys(t.meta.title.clone()))
                    .unwrap_or_default(),
                path: path.to_string(),
                languages,
                not_ready,
                review_hash: checks::review_hash(&item.texts, &item.support),
            });
        }
    }
}

/// The blanks of a translation, if they are called as in its original. One alone can be the same word in both languages.
fn blanks_of_the_original(text: &ItemText, all: &[ItemText]) -> Vec<String> {
    let from = text.meta.translated_from.as_ref().map(|from| from.lang);
    let original = all.iter().find(|t| Some(t.lang) == from);
    let names = |text: &ItemText| -> BTreeSet<String> { blanks(&text.body).into_iter().collect() };
    match original {
        Some(original) if original.lang != text.lang => {
            let here = names(text);
            if here.len() > 1 && here == names(original) {
                here.into_iter().collect()
            } else {
                Vec::new()
            }
        }
        _ => Vec::new(),
    }
}

fn line_at(text: &str, at: usize) -> usize {
    text.as_bytes()
        .iter()
        .take(at)
        .filter(|b| **b == b'\n')
        .count()
        + 1
}

/// Where each field is in a file, to point at it. It only has to be right in tidy files: in the rest, the first line.
struct Lines<'a> {
    header: Vec<&'a str>,
}

impl<'a> Lines<'a> {
    fn of(text: &'a str) -> Self {
        let mut lines = text.lines();
        lines.next();
        Lines {
            header: lines.take_while(|l| l.trim_end() != "---").collect(),
        }
    }

    fn of_field(&self, field: &str) -> Option<usize> {
        // The first line is `---`.
        if field == "body" {
            return Some(self.header.len() + 3);
        }
        let starts = |l: &&str| {
            l.strip_prefix(field)
                .is_some_and(|rest| rest.starts_with(':'))
        };
        self.header.iter().position(starts).map(|n| n + 2)
    }
}
