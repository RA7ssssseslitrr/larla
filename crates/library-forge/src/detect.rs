//! What a repository of somebody else has that can be brought to a library, and with which license. The formats that
//! people use most are recognized:
//! - skills in the standard format: a folder with `SKILL.md` and, maybe, more files;
//! - prompts of Copilot (`*.prompt.md`, `.github/prompts/`) and commands of Claude Code (`.claude/commands/`);
//! - agents of Claude Code (`.claude/agents/`) and of Copilot (`*.agent.md`, `*.chatmode.md`, `.github/agents/`);
//! - the libraries of this program (`library.yaml` at the root);
//! - any other Markdown, but only if there is nothing of the above.
//!
//! Nothing here reads the network or trusts the names: a path is only text to compare.

use std::collections::{BTreeMap, HashSet};

use library_core::place::{self, Place};
use library_core::{ItemKind, License};

/// Things that are offered at once.
pub const MAX_CANDIDATES: usize = 200;
/// The biggest text that is brought.
pub const MAX_FILE: u64 = 200 * 1024;

/// Hidden folders are skipped, except the ones where these programs keep their things.
const KNOWN_HIDDEN: &[&str] = &[".claude", ".github", ".agents"];
const SKIPPED_FOLDERS: &[&str] = &[
    "node_modules",
    "vendor",
    "dist",
    "build",
    "target",
    "__pycache__",
    "venv",
    ".venv",
];
const TEXT_EXTENSIONS: &[&str] = &["md", "markdown", "mdx", "mdc", "txt"];
/// Files that talk about the repository and are not content. They can still be brought with their exact address.
const ABOUT_THE_REPOSITORY: &[&str] = &[
    "readme",
    "changelog",
    "changes",
    "history",
    "license",
    "licence",
    "copying",
    "contributing",
    "code_of_conduct",
    "security",
    "support",
    "codeowners",
    "authors",
    "notice",
    "governance",
    "maintainers",
];

/// One thing of the tree of a repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    pub kind: EntryKind,
    /// In bytes. Only files have it.
    pub size: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Folder,
    /// Symbolic links and other repositories inside this one: they are never followed.
    Other,
}

/// How a file was recognized. The order is the one in which they are offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Format {
    /// An item of a library of this program.
    Library,
    Skill,
    ClaudeAgent,
    CopilotAgent,
    CopilotPrompt,
    ClaudeCommand,
    Markdown,
}

impl Format {
    /// The kind of item that is proposed; the person can choose another one.
    pub const fn kind(self) -> ItemKind {
        match self {
            Format::Skill => ItemKind::Skill,
            Format::ClaudeAgent | Format::CopilotAgent => ItemKind::Agent,
            Format::Library | Format::CopilotPrompt | Format::ClaudeCommand | Format::Markdown => {
                ItemKind::Prompt
            }
        }
    }
}

/// Something that can be brought.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub path: String,
    pub format: Format,
    pub kind: ItemKind,
    pub size: Option<u64>,
    /// Only in skills: the paths of the texts that go with it.
    pub support: Vec<String>,
    /// Only in skills: the files that stay out, because the program does not keep code or pictures.
    pub left_out: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Candidates {
    pub found: Vec<Candidate>,
    /// How many more there were.
    pub more: usize,
}

fn name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn folder_of(path: &str) -> &str {
    path.rsplit_once('/')
        .map(|(folder, _)| folder)
        .unwrap_or_default()
}

fn extension_of(path: &str) -> String {
    name_of(path)
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default()
}

/// The name without what comes after the first dot, in lower case.
fn stem_of(path: &str) -> String {
    name_of(path)
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn is_skipped(path: &str) -> bool {
    folder_of(path).split('/').any(|part| {
        let part = part.to_ascii_lowercase();
        SKIPPED_FOLDERS.contains(&part.as_str())
            || (part.starts_with('.') && !KNOWN_HIDDEN.contains(&part.as_str()))
    })
}

/// The format of a file by its path. `None` if it is not a text that can be brought.
pub fn format_of(path: &str) -> Option<Format> {
    let whole = format!("/{}", path.to_ascii_lowercase());
    let name = name_of(&whole);
    if name == "skill.md" {
        return Some(Format::Skill);
    }
    if !TEXT_EXTENSIONS.contains(&extension_of(name).as_str()) {
        return None;
    }
    Some(if whole.contains("/.claude/agents/") {
        Format::ClaudeAgent
    } else if name.ends_with(".agent.md")
        || name.ends_with(".chatmode.md")
        || whole.contains("/.github/agents/")
    {
        Format::CopilotAgent
    } else if whole.contains("/.claude/commands/") {
        Format::ClaudeCommand
    } else if name.ends_with(".prompt.md") || whole.contains("/.github/prompts/") {
        Format::CopilotPrompt
    } else {
        Format::Markdown
    })
}

/// What can be brought from a repository, inside `inside` (a folder, or `""` for everything). When something there is of
/// a known program, the rest of its texts are its documentation.
pub fn in_folder(entries: &[Entry], inside: &str) -> Candidates {
    let (known, loose) = look(entries, inside);
    cut(if known.is_empty() { loose } else { known })
}

/// What can be brought from a folder of the person, where any text can be one of theirs.
pub fn in_own_folder(entries: &[Entry]) -> Vec<Candidate> {
    let (mut found, loose) = look(entries, "");
    found.extend(loose);
    sort(&mut found);
    found
}

/// What is of a known program, and the other texts.
fn look(entries: &[Entry], inside: &str) -> (Vec<Candidate>, Vec<Candidate>) {
    let files = files_inside(entries, inside);
    let is_library = entries
        .iter()
        .any(|e| e.kind == EntryKind::File && e.path == "library.yaml");
    if is_library {
        let found = of_library(&files);
        if !found.is_empty() {
            return (found, Vec::new());
        }
    }
    let skills = Skills::new(&files);
    let mut known = Vec::new();
    let mut loose = Vec::new();
    for file in &files {
        match format_of(&file.path) {
            Some(Format::Skill) => known.push(skills.candidate(file)),
            // The texts inside a skill are part of it.
            Some(_) if skills.owner_of(&file.path).is_some() => {}
            Some(Format::Markdown)
                if ABOUT_THE_REPOSITORY.contains(&stem_of(&file.path).as_str()) => {}
            Some(Format::Markdown) => loose.push(simple(file, Format::Markdown)),
            Some(format) => known.push(simple(file, format)),
            None => {}
        }
    }
    (known, loose)
}

/// One file that the person chose by its address. `None` if it is not there or it cannot be brought.
pub fn one_file(entries: &[Entry], path: &str) -> Option<Candidate> {
    let file = entries
        .iter()
        .find(|e| e.kind == EntryKind::File && e.path == path)?;
    match format_of(path)? {
        Format::Skill => {
            let files = files_inside(entries, folder_of(path));
            Some(Skills::new(&files).candidate(file))
        }
        format => Some(simple(file, format)),
    }
}

fn files_inside<'a>(entries: &'a [Entry], inside: &str) -> Vec<&'a Entry> {
    let prefix = if inside.is_empty() {
        String::new()
    } else {
        format!("{inside}/")
    };
    entries
        .iter()
        .filter(|e| {
            e.kind == EntryKind::File
                && e.path
                    .strip_prefix(prefix.as_str())
                    .is_some_and(|rest| !is_skipped(rest))
        })
        .collect()
}

fn simple(file: &Entry, format: Format) -> Candidate {
    Candidate {
        path: file.path.clone(),
        format,
        kind: format.kind(),
        size: file.size,
        support: Vec::new(),
        left_out: Vec::new(),
    }
}

fn sort(found: &mut [Candidate]) {
    found.sort_by(|a, b| a.format.cmp(&b.format).then_with(|| a.path.cmp(&b.path)));
}

fn cut(mut found: Vec<Candidate>) -> Candidates {
    sort(&mut found);
    let more = found.len().saturating_sub(MAX_CANDIDATES);
    found.truncate(MAX_CANDIDATES);
    Candidates { found, more }
}

/// The items of a library of this program, each language on its own.
fn of_library(files: &[&Entry]) -> Vec<Candidate> {
    let mut support: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut found = Vec::new();
    for file in files {
        match place::understand(&file.path) {
            Some(Place::Text { path, .. }) => found.push(Candidate {
                kind: path.kind,
                ..simple(file, Format::Library)
            }),
            Some(Place::Support { path, .. }) => support
                .entry(format!("{path}/SKILL.md"))
                .or_default()
                .push(file.path.clone()),
            _ => {}
        }
    }
    for candidate in &mut found {
        candidate.support = support.remove(&candidate.path).unwrap_or_default();
    }
    found
}

/// The folders that are skills and what each one has. Each file belongs to the closest one.
struct Skills<'a> {
    folders: HashSet<&'a str>,
    /// What each folder has besides its `SKILL.md`.
    rest: BTreeMap<&'a str, Vec<&'a str>>,
}

impl<'a> Skills<'a> {
    fn new(files: &[&'a Entry]) -> Self {
        let is_skill = |e: &Entry| format_of(&e.path) == Some(Format::Skill);
        let folders = files
            .iter()
            .filter(|e| is_skill(e))
            .map(|e| folder_of(&e.path))
            .collect();
        let mut skills = Skills {
            folders,
            rest: BTreeMap::new(),
        };
        for file in files.iter().filter(|e| !is_skill(e)) {
            if let Some(owner) = skills.owner_of(&file.path) {
                skills.rest.entry(owner).or_default().push(&file.path);
            }
        }
        skills
    }

    fn owner_of(&self, path: &'a str) -> Option<&'a str> {
        let mut folder = folder_of(path);
        loop {
            if self.folders.contains(folder) {
                return Some(folder);
            }
            if folder.is_empty() {
                return None;
            }
            folder = folder_of(folder);
        }
    }

    fn candidate(&self, file: &Entry) -> Candidate {
        let rest = self
            .rest
            .get(folder_of(&file.path))
            .map(Vec::as_slice)
            .unwrap_or_default();
        let (texts, others): (Vec<&str>, Vec<&str>) = rest
            .iter()
            .partition(|p| place::SUPPORT_EXTENSIONS.contains(&extension_of(p).as_str()));
        let owned = |list: Vec<&str>| list.into_iter().map(str::to_owned).collect();
        Candidate {
            support: owned(texts),
            left_out: owned(others),
            ..simple(file, Format::Skill)
        }
    }
}

// ── Licenses ────────────────────────────────────────────────────────────────────────────────────────────

/// Where the license of something was found. The closest one is the one that counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LicenseSource {
    /// There is none: its author has not given permission to share it.
    Nothing,
    /// The file says it itself.
    Header,
    /// A license file in its folder, or in one above it.
    Folder(String),
    Repository,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LicenseFound {
    /// Its identifier (`MIT`…), or what it says of itself. `None` with a source: there is one, but nobody recognized it.
    pub name: Option<String>,
    pub source: LicenseSource,
}

impl LicenseFound {
    pub fn new(name: Option<&str>, source: LicenseSource) -> Self {
        let name = name
            .map(str::trim)
            .filter(|n| !n.is_empty() && !n.eq_ignore_ascii_case("NOASSERTION"));
        let name = name.map(|n| match License::known(n) {
            Some(known) => known.to_string(),
            None => n.chars().filter(|c| !c.is_control()).take(80).collect(),
        });
        LicenseFound { name, source }
    }

    /// What a license file says: one that is known, how it starts or, at least, its name. One that cannot be read is
    /// still a license, and it does not allow sharing.
    pub fn of_file(path: &str, text: Option<&str>) -> Self {
        let known = text.and_then(recognize_license).map(|l| l.as_str());
        let said = known.or_else(|| first_line(text?));
        let source = if path.contains('/') {
            LicenseSource::Folder(path.to_owned())
        } else {
            LicenseSource::Repository
        };
        Self::new(said.or(Some(name_of(path))), source)
    }

    pub(crate) fn of_repository(name: Option<&str>) -> Self {
        Self::new(
            name,
            if name.is_some() {
                LicenseSource::Repository
            } else {
                LicenseSource::Nothing
            },
        )
    }
}

/// How a license starts that [`recognize_license`] does not know: `GNU GENERAL PUBLIC LICENSE`, `© 2025 Acme. All rights
/// reserved.` `None` when that line has the name of a known one: something was changed in its text.
pub fn first_line(license: &str) -> Option<&str> {
    let mut lines = license
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim);
    lines
        .find(|l| l.chars().any(char::is_alphanumeric))
        .map(|l| l.trim_matches(['#', '*', '=', ' ']))
        .filter(|l| License::known(l).is_none())
}

/// Recognizes the text of a license, if it is one of the accepted ones.
pub fn recognize_license(text: &str) -> Option<License> {
    let text = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    let has = |words: &str| text.contains(words);
    if has("permission is hereby granted, free of charge, to any person obtaining a copy")
        && (has("the software is provided \"as is\"") || has("the software is provided as is"))
    {
        Some(License::Mit)
    } else if (has("apache license version 2.0") || has("apache license, version 2.0"))
        && has("terms and conditions for use, reproduction, and distribution")
    {
        Some(License::Apache2)
    } else if has("cc0 1.0 universal") {
        Some(License::Cc0)
    } else if has("attribution 4.0 international")
        && !["sharealike", "noncommercial", "noderivatives"]
            .iter()
            .any(|w| has(w))
    {
        Some(License::CcBy4)
    } else {
        None
    }
}

/// `license` in the front matter of a file. It is read line by line, because the front matter of others is often badly
/// written and this one field is worth it.
pub fn license_in_header(text: &str) -> Option<&str> {
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    let mut found = None;
    for line in lines.take(500) {
        if line.trim_end() == "---" {
            return found;
        }
        if let Some(value) = line.strip_prefix("license:") {
            found = Some(value.trim().trim_matches(['"', '\'']).trim()).filter(|v| !v.is_empty());
        }
    }
    None
}

/// Finds the license file that is closest to each file.
pub struct LicenseFiles<'a>(BTreeMap<&'a str, &'a str>);

impl<'a> LicenseFiles<'a> {
    pub fn new(entries: &'a [Entry]) -> Self {
        let mut by_folder: BTreeMap<&str, &str> = BTreeMap::new();
        for entry in entries
            .iter()
            .filter(|e| e.kind == EntryKind::File && is_license_file(name_of(&e.path)))
        {
            let folder = folder_of(&entry.path);
            let first = by_folder.entry(folder).or_insert(&entry.path);
            if entry.path.as_str() < *first {
                *first = &entry.path;
            }
        }
        LicenseFiles(by_folder)
    }

    /// The one of everything. What a text says of itself goes before.
    pub fn at_the_root(&self) -> Option<&'a str> {
        self.0.get("").copied()
    }

    /// The one of its folder, or of one above it. The one at the root is apart.
    pub fn nearest(&self, path: &str) -> Option<&'a str> {
        let mut folder = folder_of(path);
        while !folder.is_empty() {
            if let Some(file) = self.0.get(folder) {
                return Some(file);
            }
            folder = folder_of(folder);
        }
        None
    }
}

/// `LICENSE`, `LICENCE.txt`, `COPYING`, `LICENSE-MIT`…
fn is_license_file(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    ["license", "licence", "copying"].iter().any(|word| {
        name.strip_prefix(word).is_some_and(|rest| {
            rest.is_empty()
                || (rest.starts_with(['.', '-'])
                    && rest
                        .split(['.', '-'])
                        .skip(1)
                        .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric())))
        })
    })
}
