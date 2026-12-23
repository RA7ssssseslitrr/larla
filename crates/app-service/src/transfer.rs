//! Taking items out as files, and bringing them from files or from GitHub. Nothing that is brought is saved until the
//! person has seen it.

use std::collections::{BTreeMap, HashSet, VecDeque};
use std::fs;
use std::path::Path;

use app_shared::*;
use library_core::place::{self, Names, Place};
use library_core::{
    ItemKind, ItemPath, ItemText, Lang, Meta, checks, file, fingerprint, skill, text,
};
use library_forge::Address;
use library_forge::detect::{
    self, Entry, EntryKind, Format, LicenseFiles, LicenseFound, LicenseSource,
};
use library_forge::import;
use library_store::{Draft, Reason, StoredItem, add_apart, raw_files};

use crate::community::is_ready;
use crate::error::{disk, forge as failed, invalid, store};
use crate::libraries::{COMMUNITY, random_id};
use crate::pack::{self, Limits};
use crate::system::FileKind;
use crate::{Service, known_place, lock};

const LIMITS: Limits = Limits {
    files: 20_000,
    each: file::MAX_FILE as u64,
    total: 100 * 1024 * 1024,
};
/// Things offered at once, and files named among those left out.
const MAX_ENTRIES: usize = 2_000;
const MAX_SKIPPED: usize = 300;
const MAX_DEPTH: usize = 12;
/// Previews that wait for the person.
const MAX_WAITING: usize = 5;

/// Something ready to be saved.
#[derive(Clone)]
struct Found {
    source: String,
    /// Texts with the same place are the same item in several languages.
    place: Option<ItemPath>,
    text: ItemText,
    support: Vec<(String, String)>,
}

#[derive(Default)]
pub struct Imports {
    waiting: VecDeque<(String, Vec<Found>)>,
}

/// What somebody else says about a text (that a person reviewed it, its score) is worth nothing here.
fn without_marks(meta: &mut Meta) {
    meta.score = None;
    meta.tested_with.clear();
    meta.tested_on = None;
    meta.tested_hash = None;
    meta.reviewed = false;
    meta.reviewed_hash = None;
}

/// The text below the front matter that other programs write.
fn without_header(s: &str) -> &str {
    let s = s.strip_prefix('\u{feff}').unwrap_or(s);
    let Some(rest) = s
        .strip_prefix("---\n")
        .or_else(|| s.strip_prefix("---\r\n"))
    else {
        return s;
    };
    let mut at = 0;
    for line in rest.split_inclusive('\n') {
        at += line.len();
        if line.trim_end() == "---" {
            return &rest[at..];
        }
    }
    s
}

/// `my-prompt.prompt.md` → `My prompt`.
fn title_of(path: &str) -> String {
    let mut parts = path.rsplit('/');
    let name = parts.next().unwrap_or(path);
    let stem = name.split('.').next().unwrap_or(name);
    // `SKILL.md` or `en.md` say nothing: the folder does.
    let stem = if stem.eq_ignore_ascii_case("skill") || Lang::ALL.iter().any(|l| l.as_str() == stem)
    {
        parts.next().unwrap_or(stem)
    } else {
        stem
    };
    let words = stem.replace(['-', '_'], " ");
    let words = words.trim();
    let mut letters = words.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).take(120).collect(),
        None => String::new(),
    }
}

/// The title that the text gives itself, if it starts with one.
fn heading(body: &str) -> Option<String> {
    let line = body.lines().find(|l| !l.trim().is_empty())?;
    let title = line.strip_prefix("# ")?.trim().trim_end_matches('#').trim();
    (!title.is_empty()).then(|| title.chars().take(120).collect())
}

/// The language that the name of a file says: `minutes.es.md`.
fn lang_in_name(path: &str) -> Option<Lang> {
    let name = path.rsplit('/').next()?;
    let (stem, _) = name.rsplit_once('.')?;
    let (_, lang) = stem.rsplit_once('.')?;
    Lang::ALL
        .iter()
        .find(|l| l.as_str().eq_ignore_ascii_case(lang))
        .copied()
}

/// A file that this program wrote, wherever it is now: nobody else writes the kind and the title.
fn ours(format: Format, path: &str, content: &str, doubt: Lang) -> Option<ItemText> {
    let lang = lang_in_name(path);
    let mut item = file::read(content, lang).ok()?;
    let is_skill = item.meta.kind == ItemKind::Skill;
    // A `SKILL.md` can have files with it, and only a skill keeps them.
    if item.meta.title.trim().is_empty() || (format == Format::Skill && !is_skill) {
        return None;
    }
    if format != Format::Library && lang.or(item.meta.lang).is_none() {
        item.lang = text::guess_lang(&item.body, doubt);
    }
    Some(item)
}

/// Turns the text of a file into an item. `doubt`: the language of a text that does not show its own, nor its name says it.
pub(crate) fn item_from(
    format: Format,
    kind: ItemKind,
    path: &str,
    content: &str,
    doubt: Lang,
) -> ItemText {
    let doubt = lang_in_name(path).unwrap_or(doubt);
    if let Some(mut item) = ours(format, path, content, doubt) {
        without_marks(&mut item.meta);
        return item;
    }
    let of_others =
        skill::from_standard(content, doubt).or_else(|| skill::from_note(content, doubt));
    if let Some(mut item) = of_others {
        if kind != ItemKind::Skill {
            item.meta.kind = kind;
            item.meta.name = None;
            item.meta.trigger = None;
            item.meta.lang = None;
        }
        if item.meta.title.trim().is_empty() {
            item.meta.title = title_of(path);
        }
        without_marks(&mut item.meta);
        return item;
    }
    let body = text::tidy(without_header(content));
    let mut meta = Meta::new(kind, heading(&body).unwrap_or_else(|| title_of(path)));
    if meta.title.is_empty() {
        meta.title = "?".into();
    }
    ItemText {
        lang: text::guess_lang(&body, doubt),
        meta,
        body,
    }
}

/// The text of a file. The old Notepad saved some in UTF-16, with a mark at the start that says it. Any other way of
/// writing letters could only be guessed, and a wrong guess gives nonsense.
fn decoded(bytes: &[u8]) -> Option<String> {
    let units = |of: fn([u8; 2]) -> u16, bytes: &[u8]| -> Vec<u16> {
        let pairs = bytes.chunks_exact(2);
        pairs.map(|pair| of([pair[0], pair[1]])).collect()
    };
    let text = match bytes {
        [0xff, 0xfe, rest @ ..] => String::from_utf16(&units(u16::from_le_bytes, rest)).ok()?,
        [0xfe, 0xff, rest @ ..] => String::from_utf16(&units(u16::from_be_bytes, rest)).ok()?,
        _ => std::str::from_utf8(bytes).ok()?.to_owned(),
    };
    (!text.contains('\0')).then_some(text)
}

/// There is nothing in it to bring.
fn is_empty(text: &ItemText) -> bool {
    text.body.is_empty() && text.meta.description.is_empty() && text.meta.link.is_none()
}

/// Writes in a text the license that was found for it, also when it is not one of the library. What the text says of
/// itself goes before, except when there is a license in its folder.
fn its_license(meta: &mut Meta, found: &LicenseFound) {
    if matches!(found.source, LicenseSource::Folder(_)) || meta.said_license().is_none() {
        meta.say_license(found.name.as_deref());
    }
}

/// Files that are left out. Only some are named, but all of them count.
#[derive(Default)]
struct Skipped {
    named: Vec<SkippedFile>,
    more: usize,
}

impl Skipped {
    fn add(&mut self, path: impl Into<String>, reason: &str) {
        if self.named.len() < MAX_SKIPPED {
            self.named.push(SkippedFile {
                path: path.into(),
                reason: reason.into(),
            });
        } else {
            self.more += 1;
        }
    }

    fn add_all(&mut self, others: Skipped) {
        for f in others.named {
            self.add(f.path, &f.reason);
        }
        self.more += others.more;
    }

    /// The last line, which is always there if it is needed, says how many are not named.
    fn finish(mut self) -> Vec<SkippedFile> {
        if self.more > 0 {
            self.named.push(SkippedFile {
                path: self.more.to_string(),
                reason: "too_many".into(),
            });
        }
        self.named
    }
}

/// Whether the library can keep a text: written again it can be longer than it came. The name and the language are the
/// longest that a skill can get.
fn fits(text: &ItemText) -> bool {
    let mut text = text.clone();
    if text.meta.kind == ItemKind::Skill {
        text.meta.name = Some("a".repeat(place::MAX_SLUG));
        text.meta.lang = Some(text.lang);
    }
    let content = file::write(&text);
    content.len() <= file::MAX_FILE && file::read(&content, Some(text.lang)).is_ok()
}

/// Leaves the support files that a library can keep, with the usual spelling of their names, and says the others. A disk
/// can have at once two names that another one takes for the same: the first one stays.
fn keep_good_names(found: &mut Found, skipped: &mut Skipped) {
    let folder = found.source.rfind('/').map_or(0, |end| end + 1);
    let folder = &found.source[..folder];
    let mut names = Names::default();
    names.take("skills/a/SKILL.md");
    found.support.sort();
    found.support.retain_mut(|(name, _)| {
        let usual = place::usual_spelling(name);
        let path = format!("skills/a/{usual}");
        let reason = if !matches!(place::understand(&path), Some(Place::Support { .. })) {
            "not_known"
        } else if !names.take(&path) {
            "same_name"
        } else {
            *name = usual;
            return true;
        };
        skipped.add(format!("{folder}{name}"), reason);
        false
    });
}

/// A set of files that arrived together: a folder, a ZIP or some loose files.
#[derive(Default)]
struct Bundle {
    /// What the person chose one by one is already understood.
    found: Vec<Found>,
    files: BTreeMap<String, Vec<u8>>,
    skipped: Skipped,
}

impl Bundle {
    fn skip(&mut self, path: impl Into<String>, reason: &str) {
        self.skipped.add(path, reason);
    }

    fn add_zip(&mut self, bytes: &[u8]) -> ApiResult<()> {
        for packed in pack::read(bytes, LIMITS, is_text)? {
            match packed.content {
                Ok(content) => {
                    self.files.insert(packed.name, content);
                }
                Err(reason) => self.skip(packed.name, reason),
            }
        }
        // A ZIP made by GitHub, or by hand, puts everything inside one folder.
        let mut tops: HashSet<&str> = HashSet::new();
        tops.extend(
            self.files
                .keys()
                .map(|p| p.split_once('/').map_or("", |(top, _)| top)),
        );
        if let (1, Some(top)) = (
            tops.len(),
            tops.iter()
                .next()
                .filter(|t| !t.is_empty())
                .map(|t| format!("{t}/")),
        ) && self.files.contains_key(&format!("{top}library.yaml"))
        {
            self.files = std::mem::take(&mut self.files)
                .into_iter()
                .filter_map(|(p, c)| Some((p.strip_prefix(&top)?.to_owned(), c)))
                .collect();
        }
        Ok(())
    }

    /// Reads the texts of a folder. It never follows links, which could lead anywhere.
    fn add_folder(&mut self, root: &Path) -> ApiResult<()> {
        let mut left = LIMITS.total;
        let mut seen = 0usize;
        let mut pending = vec![(root.to_path_buf(), String::new(), 0usize)];
        while let Some((dir, name, depth)) = pending.pop() {
            let entries = match fs::read_dir(&dir) {
                Ok(entries) => entries,
                Err(e) if name.is_empty() => return Err(disk(e)),
                // A folder of another person of the computer does not spoil the rest.
                Err(_) => {
                    self.skip(name, "unreadable");
                    continue;
                }
            };
            for entry in entries {
                let Ok((entry, kind)) = entry.and_then(|e| e.file_type().map(|kind| (e, kind)))
                else {
                    self.skip(name.clone(), "unreadable");
                    continue;
                };
                seen += 1;
                if seen > LIMITS.files {
                    return Err(ErrorCode::TooBig.into());
                }
                let Ok(own) = entry.file_name().into_string() else {
                    self.skip(entry.path().display().to_string(), "unreadable");
                    continue;
                };
                let path = if name.is_empty() {
                    own.clone()
                } else {
                    format!("{name}/{own}")
                };
                if kind.is_dir() {
                    // They can have thousands of files of programs, and somebody can call a folder of theirs `target`.
                    let of_programs = matches!(
                        own.as_str(),
                        "node_modules" | "target" | ".venv" | "__pycache__"
                    );
                    if own == ".git" {
                        continue;
                    }
                    if depth < MAX_DEPTH && !of_programs {
                        pending.push((entry.path(), path, depth + 1));
                    } else {
                        self.skip(format!("{path}/"), "not_used");
                    }
                } else if !kind.is_file() {
                    self.skip(path, "link");
                } else if !is_text(&path) {
                    self.skip(path, "code_file");
                } else {
                    let Ok(size) = entry.metadata().map(|m| m.len()) else {
                        self.skip(path, "unreadable");
                        continue;
                    };
                    if size > LIMITS.each {
                        self.skip(path, "too_big");
                        continue;
                    }
                    left = left.checked_sub(size).ok_or(ErrorCode::TooBig)?;
                    match fs::read(entry.path()) {
                        Ok(content) => {
                            self.files.insert(path, content);
                        }
                        Err(_) => self.skip(path, "unreadable"),
                    }
                }
            }
        }
        Ok(())
    }

    fn text(&mut self, path: &str) -> Option<String> {
        let text = decoded(self.files.get(path)?);
        if text.is_none() {
            self.skip(path, "not_text");
        }
        text
    }

    /// The items there are, in the order in which people see them. `doubt`: see [`item_from`].
    fn items(&mut self, doubt: Lang) -> Vec<Found> {
        if self.files.contains_key("library.yaml") {
            return self.library_items();
        }
        let entries: Vec<Entry> = self
            .files
            .iter()
            .map(|(path, content)| Entry {
                path: path.clone(),
                kind: EntryKind::File,
                size: Some(content.len() as u64),
            })
            .collect();
        let licenses = LicenseFiles::new(&entries);
        let mut found = std::mem::take(&mut self.found);
        let candidates = detect::in_own_folder(&entries);
        // Of a file about which nothing is said, the person believes that it was brought.
        let named: HashSet<&str> = candidates
            .iter()
            .flat_map(|c| [&c.path].into_iter().chain(&c.support).chain(&c.left_out))
            .map(String::as_str)
            .collect();
        for entry in entries.iter().filter(|e| !named.contains(&*e.path)) {
            let is_text = detect::format_of(&entry.path).is_some();
            self.skip(&*entry.path, if is_text { "not_used" } else { "code_file" });
        }
        for c in candidates {
            for path in &c.left_out {
                self.skip(path.clone(), "code_file");
            }
            let Some(content) = self.text(&c.path) else {
                for path in c.support {
                    self.skip(path, "not_used");
                }
                continue;
            };
            let folder = c
                .path
                .rsplit_once('/')
                .map(|(f, _)| format!("{f}/"))
                .unwrap_or_default();
            let mut support = Vec::new();
            for path in &c.support {
                if let (Some(name), Some(content)) = (path.strip_prefix(&folder), self.text(path)) {
                    support.push((name.to_owned(), content));
                }
            }
            let mut text = item_from(c.format, c.kind, &c.path, &content, doubt);
            if is_empty(&text) && support.is_empty() {
                self.skip(c.path, "empty");
                continue;
            }
            if let Some(path) = licenses.nearest(&c.path).or(licenses.at_the_root()) {
                let said = self.files.get(path).map(|f| String::from_utf8_lossy(f));
                its_license(
                    &mut text.meta,
                    &LicenseFound::of_file(path, said.as_deref()),
                );
            }
            found.push(Found {
                text,
                source: c.path,
                place: None,
                support,
            });
        }
        found
    }

    fn library_items(&mut self) -> Vec<Found> {
        let paths: Vec<String> = self.files.keys().cloned().collect();
        let mut support: BTreeMap<ItemPath, Vec<(String, String)>> = BTreeMap::new();
        let mut found = Vec::new();
        for path in paths {
            match place::understand(&path) {
                Some(Place::Support { path: item, file }) => {
                    if let Some(content) = self.text(&path) {
                        support.entry(item).or_default().push((file, content));
                    }
                }
                Some(Place::Text { path: item, lang }) => {
                    let Some(content) = self.text(&path) else {
                        continue;
                    };
                    match file::read(&content, lang) {
                        Ok(mut text) if text.meta.kind == item.kind => {
                            without_marks(&mut text.meta);
                            found.push(Found {
                                source: path,
                                place: Some(item),
                                text,
                                support: Vec::new(),
                            });
                        }
                        _ => self.skip(path, "unreadable"),
                    }
                }
                Some(Place::Collection(_)) => self.skip(path, "collection"),
                Some(Place::Manifest) => {}
                None => self.skip(path, "not_known"),
            }
        }
        for f in &mut found {
            if let Some(files) = f.place.as_ref().and_then(|p| support.remove(p)) {
                f.support = files;
            }
        }
        // The files of a skill whose text could not be read.
        for (path, files) in support {
            for (file, _) in files {
                let path = path.clone();
                self.skip(Place::Support { path, file }.file(), "not_used");
            }
        }
        found
    }
}

/// Whether a file can be a text of a library. The rest is not even opened.
fn is_text(path: &str) -> bool {
    let extension = path
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    detect::format_of(path).is_some() || place::SUPPORT_EXTENSIONS.contains(&extension.as_str())
}

impl Service {
    pub(crate) fn item_out(
        &self,
        item: &ItemRef,
        lang: Option<Lang>,
        format: ExportFormat,
    ) -> ApiResult<Option<SavedFile>> {
        known_place(&item.path)?;
        let snapshot = self.snapshot(&item.library, true)?;
        let stored = snapshot.items.get(&item.path).ok_or(ErrorCode::NotFound)?;
        let shown = &stored.best(lang.or(Some(self.language()))).item;
        let slug = &item.path.slug;
        match format {
            ExportFormat::Markdown => self.write_where_asked(
                &format!("{slug}.{}.md", shown.lang),
                FileKind::Markdown,
                file::write(shown).as_bytes(),
            ),
            ExportFormat::PlainText => {
                let text = library_core::safety::for_ai(text::split_help(&shown.body).0);
                self.write_where_asked(&format!("{slug}.txt"), FileKind::Text, text.as_bytes())
            }
            ExportFormat::SkillZip => {
                if item.path.kind != ItemKind::Skill {
                    return Err(invalid("format"));
                }
                let files = self.skill_files(item, stored, shown)?;
                let files = files
                    .into_iter()
                    .map(|(name, content)| (format!("{slug}/{name}"), content));
                self.write_where_asked(&format!("{slug}.zip"), FileKind::Zip, &pack::write(files)?)
            }
        }
    }

    /// The files of a skill in the standard format, relative to its folder.
    pub(crate) fn skill_files(
        &self,
        item: &ItemRef,
        stored: &StoredItem,
        shown: &ItemText,
    ) -> ApiResult<Vec<(String, String)>> {
        let from = skill::Provenance {
            version: Some(self.history(item, shown.lang)?.len() as u32),
            fingerprint: Some(fingerprint::of(shown)),
            source: self.record(&item.library)?.remote.map(|r| r.url),
        };
        let mut files = vec![(
            "SKILL.md".to_owned(),
            skill::standard(&item.path.slug, shown, &from).skill_md,
        )];
        files.extend(self.support_to_install(item, stored)?);
        Ok(files)
    }

    /// Every file of a library exactly as it is, also the ones that the program cannot use, without its old versions.
    pub(crate) fn library_out(&self, id: &str) -> ApiResult<Option<SavedFile>> {
        self.record(id)?;
        let name = place::slug_from(&self.name_of(id));
        let dir = self.home.library(id);
        let mut raw = raw_files(&dir, LIMITS.total).map_err(store)?;
        if id == COMMUNITY {
            let shown = self.snapshot(id, true)?;
            raw.files.retain(|file, _| is_ready(file, &shown));
        }
        // After this the folder may go away.
        let left_out = add_apart(&dir, &mut raw, LIMITS.total);
        let bytes = pack::write(raw.files)?;
        let saved = self.write_where_asked(&format!("{name}.zip"), FileKind::Zip, &bytes)?;
        Ok(saved.map(|file| SavedFile { left_out, ..file }))
    }

    pub(crate) fn look_at_files(
        &self,
        from: ImportFrom,
        library: &str,
    ) -> ApiResult<Option<ImportPreview>> {
        self.editable(library)?;
        let mut bundles = Vec::new();
        let name = match from {
            ImportFrom::Folder => {
                let Some(folder) = self.system.pick_folder()? else {
                    return Ok(None);
                };
                let mut bundle = Bundle::default();
                bundle.add_folder(&folder)?;
                bundles.push(bundle);
                folder.display().to_string()
            }
            ImportFrom::Files => {
                let paths = self.system.pick_files(FileKind::Items, true)?;
                if paths.is_empty() {
                    return Ok(None);
                }
                let mut loose = Bundle::default();
                for path in &paths {
                    self.add_file(path, &mut loose, &mut bundles)?;
                }
                bundles.push(loose);
                match paths.as_slice() {
                    [one] => one
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    several => several[0]
                        .parent()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default(),
                }
            }
        };
        let (mut found, mut skipped) = (Vec::new(), Skipped::default());
        for mut bundle in bundles {
            found.extend(bundle.items(self.language()));
            skipped.add_all(bundle.skipped);
        }
        self.preview_of(name, None, found, 0, skipped, library)
            .map(Some)
    }

    fn add_file(
        &self,
        path: &Path,
        loose: &mut Bundle,
        bundles: &mut Vec<Bundle>,
    ) -> ApiResult<()> {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let zip = name.to_ascii_lowercase().ends_with(".zip");
        let most = if zip { LIMITS.total } else { LIMITS.each };
        if fs::metadata(path).map_err(disk)?.len() > most {
            loose.skip(name, "too_big");
            return Ok(());
        }
        let bytes = fs::read(path).map_err(disk)?;
        if zip {
            let mut bundle = Bundle::default();
            bundle.add_zip(&bytes)?;
            bundles.push(bundle);
        } else {
            // The person chose this file: a `README.md`, which is skipped inside a folder, is what they want here.
            let Some(text) = decoded(&bytes) else {
                loose.skip(name, "not_text");
                return Ok(());
            };
            let format = detect::format_of(&name).unwrap_or(Format::Markdown);
            let text = item_from(format, format.kind(), &name, &text, self.language());
            if is_empty(&text) {
                loose.skip(name, "empty");
                return Ok(());
            }
            loose.found.push(Found {
                source: name,
                place: None,
                text,
                support: Vec::new(),
            });
        }
        Ok(())
    }

    pub(crate) fn look_at_address(&self, url: &str, library: &str) -> ApiResult<ImportPreview> {
        self.editable(library)?;
        let Address::GitHub(address) = Address::parse(url).map_err(failed)? else {
            return Err(ErrorCode::BadAddress.into());
        };
        let (github, there) = self.look(|github| github.look(&address))?;
        let there = there.map_err(failed)?;
        let chosen: Vec<&detect::Candidate> = there.candidates.iter().collect();
        let bag = github
            .bring(&there, &chosen, import::Limits::default())
            .map_err(failed)?;
        let mut skipped = Skipped::default();
        for (path, reason) in bag.skipped {
            skipped.add(path, reason.as_str());
        }
        let is_library = |f: Format| f == Format::Library;
        let doubt = self.language();
        let found = bag
            .items
            .into_iter()
            .map(|b| {
                let mut text = item_from(b.format, b.kind, &b.path, &b.text, doubt);
                text.meta.origin = Some(b.url);
                its_license(&mut text.meta, &b.license);
                let place = match place::understand(&b.path) {
                    Some(Place::Text { path, .. }) if is_library(b.format) => Some(path),
                    _ => None,
                };
                Found {
                    source: b.path,
                    place,
                    text,
                    support: b.support,
                }
            })
            .collect();
        self.preview_of(
            there.repo.web_url(),
            there.license.name,
            found,
            there.more,
            skipped,
            library,
        )
    }

    /// Keeps what was found until the person decides, and tells what it is.
    fn preview_of(
        &self,
        from: String,
        license: Option<String>,
        mut found: Vec<Found>,
        mut more: usize,
        mut skipped: Skipped,
        library: &str,
    ) -> ApiResult<ImportPreview> {
        // Said now, and not when the person has already chosen.
        found.retain(|f| {
            let good = fits(&f.text);
            if !good {
                skipped.add(f.source.clone(), "too_big");
            }
            good
        });
        let here: HashSet<String> = self
            .snapshot(library, true)?
            .items
            .values()
            .flat_map(|i| i.texts.iter())
            .map(|t| fingerprint::of_text(&t.item.body))
            .collect();
        let is_here = |f: &Found| here.contains(&fingerprint::of_text(&f.text.body));
        if found.len() > MAX_ENTRIES {
            // What is new goes first: choosing the same again brings the rest.
            found.sort_by_cached_key(is_here);
            more += found.len() - MAX_ENTRIES;
            found.truncate(MAX_ENTRIES);
        }
        for f in &mut found {
            keep_good_names(f, &mut skipped);
        }
        let entries = found
            .iter()
            .enumerate()
            .map(|(n, f)| ImportEntry {
                index: n as u32,
                source: f.source.clone(),
                checks: checks::check(&f.text),
                already_have: is_here(f),
                draft: crate::items::draft_of(f.text.clone()),
            })
            .collect();
        let id = random_id()?;
        let mut imports = lock(&self.imports);
        imports.waiting.push_back((id.clone(), found));
        while imports.waiting.len() > MAX_WAITING {
            imports.waiting.pop_front();
        }
        Ok(ImportPreview {
            id,
            from,
            license,
            entries,
            more: more as u32,
            skipped: skipped.finish(),
        })
    }

    pub(crate) fn bring(&self, choice: ImportChoice) -> ApiResult<Vec<ItemRef>> {
        let library = self.editable(&choice.library)?;
        let found = lock(&self.imports)
            .waiting
            .iter()
            .find(|(id, _)| *id == choice.preview)
            .map(|(_, f)| f.clone())
            .ok_or(ErrorCode::NotFound)?;
        let mut chosen = Vec::new();
        for n in choice
            .entries
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<u32>>()
        {
            chosen.push(found.get(n as usize).ok_or(ErrorCode::BadRequest)?);
        }
        if chosen.is_empty() {
            return Err(invalid("entries"));
        }
        for f in &chosen {
            crate::items::sound(&f.text).map_err(|e| {
                let detail = e.detail.clone().unwrap_or_default();
                ApiError {
                    detail: Some(format!("{}: {detail}", f.source)),
                    ..e
                }
            })?;
        }
        let places = library
            .edit(&self.writer(), Reason::Imported, |d: &mut Draft| {
                // Where each item of the other library ends up here.
                let mut moved: BTreeMap<&ItemPath, ItemPath> = BTreeMap::new();
                let mut places = Vec::new();
                for f in &chosen {
                    let kind = f.text.meta.kind;
                    let files: Vec<&str> = f.support.iter().map(|(name, _)| &**name).collect();
                    let path = match &f.place {
                        Some(there) => match moved.get(there) {
                            Some(path) => path.clone(),
                            None => {
                                let path = d.free_place_with(kind, &there.slug, &files);
                                moved.insert(there, path.clone());
                                path
                            }
                        },
                        None => {
                            let name = f.text.meta.name.clone().filter(|_| kind == ItemKind::Skill);
                            let name = name.as_deref().unwrap_or(&f.text.meta.title);
                            d.free_place_with(kind, name, &files)
                        }
                    };
                    d.put(&path, &f.text)?;
                    for (name, content) in &f.support {
                        d.put_support(&path, name, content)?;
                    }
                    if !places.contains(&path) {
                        places.push(path);
                    }
                }
                Ok(places)
            })
            .map_err(store)?;
        lock(&self.imports)
            .waiting
            .retain(|(id, _)| *id != choice.preview);
        self.after_change(&choice.library)?;
        Ok(places
            .into_iter()
            .map(|path| ItemRef {
                library: choice.library.clone(),
                path,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_closest_license_counts_also_when_the_library_does_not_know_it() {
        let its = |own: Option<&str>, name: Option<&str>, source: LicenseSource| {
            let mut meta = Meta::new(ItemKind::Skill, "x");
            meta.say_license(own);
            its_license(&mut meta, &LicenseFound::new(name, source));
            let known = meta.license.map(|l| l.as_str());
            (known, meta.other_license)
        };
        let of_repository = |name| its(None, Some(name), LicenseSource::Repository);
        let of_folder = |own, name| {
            let folder = LicenseSource::Folder("a/LICENSE".into());
            its(Some(own), Some(name), folder)
        };
        let of_header = |own, name| its(own, Some(name), LicenseSource::Header);
        let known = (Some("MIT"), None);
        let other = |name: &str| (None, Some(name.to_owned()));
        assert_eq!(of_repository("MIT"), known);
        assert_eq!(of_repository("GPL-3.0"), other("GPL-3.0"));
        // GitHub says that there is one, and not which.
        assert_eq!(of_repository("NOASSERTION"), (None, None));
        // What a text says of itself is closer than what there is for everything.
        let of_all = |name| its(Some("MIT"), Some(name), LicenseSource::Repository);
        assert_eq!(
            (of_all("GPL-3.0"), of_all("NOASSERTION")),
            (known.clone(), known.clone())
        );
        assert_eq!(of_folder("MIT", "© Acme"), other("© Acme"));
        assert_eq!(of_folder("GPL-3.0", "MIT"), known);
        let whole = "Ask me, and wait for my answer";
        assert_eq!(of_header(Some(whole), "Ask me"), other(whole));
        assert_eq!(of_header(None, "MIT License"), known);
        assert_eq!(its(None, None, LicenseSource::Nothing), (None, None));
    }
}
