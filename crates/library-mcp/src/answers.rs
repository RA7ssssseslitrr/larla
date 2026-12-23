//! What a tool gives back: JSON where what the library says is always inside a field, and our own words in others.

use library_core::{ItemKind, Lang, Level, Permission, fingerprint, safety};
use serde::Serialize;

use crate::words::{self, one_line};
use crate::{Line, Reading, Saved};

/// How much text goes in one answer, in bytes. It is some 12 000 to 17 000 tokens: programs cut or refuse answers of
/// more than 25 000.
pub const MAX_PART: usize = 50_000;
/// Longer lists are not something that a person wrote for others to use.
const MAX_LIST: usize = 100;

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// One item in a search.
#[derive(Serialize)]
pub struct Card {
    id: String,
    r#type: ItemKind,
    title: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    level: Option<Level>,
    #[serde(skip_serializing_if = "Option::is_none")]
    country: Option<String>,
    lang: Lang,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    other_langs: Vec<Lang>,
    library: String,
    trusted: bool,
    /// Only said when it is so.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    by_ai: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
}

impl Card {
    pub fn new(line: Line) -> Card {
        let lang = line.lang;
        Card {
            id: line.id,
            r#type: line.kind,
            title: one_line(&line.title, 200),
            description: one_line(&line.description, 300),
            category: line.category.map(|c| one_line(&c, 60)),
            level: line.level,
            country: line.country.map(|c| one_line(&c, 60)),
            lang,
            other_langs: line.langs.into_iter().filter(|l| *l != lang).collect(),
            library: one_line(&line.library, 100),
            trusted: line.trusted,
            by_ai: line.by_ai,
            warnings: explained(&line.warnings),
        }
    }
}

fn explained(codes: &[String]) -> Vec<String> {
    let mut sentences: Vec<String> = Vec::new();
    for sentence in codes.iter().map(|c| words::explain(c)) {
        if !sentences.contains(&sentence) {
            sentences.push(sentence);
        }
    }
    sentences
}

#[derive(Serialize)]
pub struct Results {
    #[serde(skip_serializing_if = "Option::is_none")]
    notice: Option<String>,
    total: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_offset: Option<u32>,
    items: Vec<Card>,
}

impl Results {
    pub fn new(items: Vec<Line>, total: u32, offset: u32) -> Results {
        let next = offset.saturating_add(items.len() as u32);
        let of_others = items.iter().any(|i| !i.trusted && !i.by_ai);
        let by_ai = items.iter().any(|i| i.by_ai);
        let warned = items.iter().any(|i| !i.warnings.is_empty());
        let nothing = if offset == 0 {
            "Nothing was found. Try other words, fewer words or no filters."
        } else {
            "There are no more."
        };
        Results {
            notice: together([
                items.is_empty().then_some(nothing),
                of_others.then_some(words::SOME_NOT_TRUSTED),
                by_ai.then_some(words::SOME_BY_AI),
                warned.then_some(words::WARNED),
            ]),
            total,
            next_offset: (next < total && !items.is_empty()).then_some(next),
            items: items.into_iter().map(Card::new).collect(),
        }
    }
}

fn together<const N: usize>(sentences: [Option<&str>; N]) -> Option<String> {
    let said: Vec<&str> = sentences.into_iter().flatten().collect();
    (!said.is_empty()).then(|| said.join(" "))
}

/// Shortens what is too long to be what it says it is, and remembers it to say so.
#[derive(Default)]
struct Cutter(Vec<&'static str>);

impl Cutter {
    fn line(&mut self, name: &'static str, text: &str, most: usize) -> String {
        let (line, cut) = words::shorten(text, most);
        if cut {
            self.note(name);
        }
        line
    }

    fn maybe(&mut self, name: &'static str, text: Option<String>, most: usize) -> Option<String> {
        text.map(|t| self.line(name, &t, most))
            .filter(|t| !t.is_empty())
    }

    fn list(
        &mut self,
        name: &'static str,
        all: &[String],
        most: usize,
        each: usize,
    ) -> Vec<String> {
        if all.len() > most {
            self.note(name);
        }
        all.iter()
            .take(most)
            .map(|t| self.line(name, t, each))
            .collect()
    }

    fn note(&mut self, name: &'static str) {
        if !self.0.contains(&name) {
            self.0.push(name);
        }
    }
}

#[derive(Serialize)]
#[serde(untagged)]
enum Needs {
    Words(&'static str),
    List(Vec<Need>),
}

#[derive(Serialize)]
struct Need {
    needs: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    purpose: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    sites: Vec<String>,
}

fn needs(kind: ItemKind, declared: Option<Vec<Permission>>, cut: &mut Cutter) -> Option<Needs> {
    let Some(list) = declared else {
        return kind
            .declares_permissions()
            .then_some(Needs::Words(words::NOT_DECLARED));
    };
    if list.is_empty() {
        return Some(Needs::Words(words::NEEDS_NOTHING));
    }
    if list.len() > MAX_LIST {
        cut.note("permissions");
    }
    let need = |p: Permission| Need {
        needs: words::permission(p.id),
        purpose: cut.line("permissions", &p.purpose, 200),
        sites: cut.list("permissions", &p.sites, 20, 260),
    };
    Some(Needs::List(
        list.into_iter().take(MAX_LIST).map(need).collect(),
    ))
}

/// What the item says of itself. Nobody has checked it.
#[derive(Serialize)]
struct Provenance {
    library: String,
    trusted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    author: Option<String>,
    license: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    origin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    based_on: Option<Original>,
    made_with_ai: bool,
    reviewed_by_a_person: bool,
}

#[derive(Serialize)]
struct Original {
    title: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    author: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    license: Option<String>,
}

#[derive(Serialize)]
pub struct Item {
    #[serde(skip_serializing_if = "Option::is_none")]
    notice: Option<String>,
    id: String,
    r#type: ItemKind,
    title: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    description: String,
    lang: Lang,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    other_langs: Vec<Lang>,
    #[serde(skip_serializing_if = "Option::is_none")]
    category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    level: Option<Level>,
    #[serde(skip_serializing_if = "Option::is_none")]
    country: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    permissions: Option<Needs>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    ask_the_user_for: Vec<String>,
    #[serde(flatten)]
    part: Part,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    files: Vec<String>,
    /// Where a plugin or a flow lives.
    #[serde(skip_serializing_if = "Option::is_none")]
    link: Option<String>,
    /// When an AI should use a skill.
    #[serde(skip_serializing_if = "Option::is_none")]
    trigger: Option<String>,
    provenance: Provenance,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,
    /// Only for who can correct it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    searches: Vec<String>,
    version: u32,
    fingerprint: String,
    you_can_correct_it: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    cut_because_too_long: Vec<&'static str>,
}

/// What there is to say about who wrote a text, before anything else.
fn whose(line: &Line) -> Option<&'static str> {
    if line.by_ai {
        return Some(words::BY_AI);
    }
    (!line.trusted).then_some(words::NOT_TRUSTED)
}

impl Item {
    pub fn new(reading: Reading, can_correct: bool) -> Item {
        let line = reading.line;
        let mut cut = Cutter::default();
        let permissions = needs(line.kind, reading.permissions, &mut cut);
        Item {
            notice: together([
                whose(&line),
                (!line.warnings.is_empty()).then_some(words::WARNED),
            ]),
            id: line.id,
            r#type: line.kind,
            title: cut.line("title", &line.title, 200),
            description: cut.line("description", &line.description, 2_000),
            other_langs: line.langs.into_iter().filter(|l| *l != line.lang).collect(),
            lang: line.lang,
            category: cut.maybe("category", line.category, 60),
            level: line.level,
            country: cut.maybe("country", line.country, 60),
            warnings: explained(&line.warnings),
            permissions,
            ask_the_user_for: cut.list("ask_the_user_for", &reading.blanks, MAX_LIST, 100),
            part: Part::new(
                &safety::for_ai(&reading.text),
                &safety::for_ai(&reading.help),
                0,
            ),
            files: cut.list("files", &reading.files, MAX_LIST, 200),
            link: cut.maybe("link", reading.link, 2_000),
            trigger: cut.maybe("trigger", reading.trigger, 2_000),
            provenance: Provenance {
                library: cut.line("library", &line.library, 100),
                trusted: line.trusted,
                author: cut.maybe("author", reading.author, 200),
                license: cut
                    .maybe("license", reading.license, 200)
                    .unwrap_or_else(|| "not stated".to_owned()),
                origin: cut.maybe("origin", reading.origin, 2_000),
                based_on: reading.based_on.map(|o| Original {
                    title: cut.line("based_on", &o.title, 200),
                    author: cut.line("based_on", &o.author, 200),
                    license: cut.maybe("based_on", o.license, 60),
                }),
                made_with_ai: reading.ai_generated,
                reviewed_by_a_person: reading.reviewed,
            },
            tags: cut.list("tags", &reading.tags, 20, 60),
            searches: if can_correct {
                cut.list("searches", &reading.searches, 20, 200)
            } else {
                Vec::new()
            },
            version: reading.version,
            fingerprint: fingerprint::short(&reading.fingerprint).to_owned(),
            you_can_correct_it: can_correct,
            cut_because_too_long: cut.0,
        }
    }

    /// The details that are given only in part. The text is not one of them: it comes in several answers.
    pub fn cut(&self) -> &[&'static str] {
        &self.cut_because_too_long
    }
}

/// A piece of the text and of the help below it, which are read one after the other.
#[derive(Serialize)]
pub struct Part {
    #[serde(skip_serializing_if = "String::is_empty")]
    text: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    how_to_use: String,
    /// It is not whole: this is where the next part starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    next_offset: Option<usize>,
    /// The size of everything, when it does not fit in one answer.
    #[serde(skip_serializing_if = "is_zero")]
    size: usize,
}

impl Part {
    pub fn new(text: &str, help: &str, offset: usize) -> Part {
        let size = text.len() + help.len();
        // Never in the middle of a letter.
        let place = |at: usize| match at.checked_sub(text.len()) {
            Some(in_help) => (text.len(), help.floor_char_boundary(in_help)),
            None => (text.floor_char_boundary(at), 0),
        };
        let (from, to) = (place(offset), place(offset.saturating_add(MAX_PART)));
        let end = to.0 + to.1;
        Part {
            text: text.get(from.0..to.0).unwrap_or_default().to_owned(),
            how_to_use: help.get(from.1..to.1).unwrap_or_default().to_owned(),
            next_offset: (end < size).then_some(end),
            size: if size > MAX_PART { size } else { 0 },
        }
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty() && self.how_to_use.is_empty()
    }
}

/// The parts after the first one, without repeating the rest.
#[derive(Serialize)]
pub struct NextPart {
    #[serde(skip_serializing_if = "Option::is_none")]
    notice: Option<String>,
    id: String,
    lang: Lang,
    #[serde(flatten)]
    part: Part,
    /// If it is not the one of the first part, the text has changed meanwhile.
    fingerprint: String,
}

impl NextPart {
    pub fn new(reading: &Reading, part: Part) -> NextPart {
        NextPart {
            notice: together([whose(&reading.line)]),
            id: reading.line.id.clone(),
            lang: reading.line.lang,
            part,
            fingerprint: fingerprint::short(&reading.fingerprint).to_owned(),
        }
    }
}

#[derive(Serialize)]
pub struct File {
    #[serde(skip_serializing_if = "Option::is_none")]
    notice: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
    #[serde(flatten)]
    part: Part,
}

impl File {
    pub fn new(part: Part, warnings: &[String], trusted: bool) -> File {
        File {
            notice: together([
                (!trusted).then_some(words::NOT_TRUSTED),
                (!warnings.is_empty()).then_some(words::WARNED),
            ]),
            warnings: explained(warnings),
            part,
        }
    }
}

#[derive(Serialize)]
pub struct Categories {
    pub total: u32,
    pub categories: Vec<Category>,
    /// Without a category, or with one that this version does not know.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub without_category: Option<u32>,
}

#[derive(Serialize)]
pub struct Category {
    pub id: &'static str,
    pub items: u32,
}

#[derive(Serialize)]
pub struct Libraries {
    pub user_language: Lang,
    pub total: usize,
    pub libraries: Vec<OneLibrary>,
}

#[derive(Serialize)]
pub struct OneLibrary {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    pub items: u32,
    pub trusted: bool,
    pub you_can_write: bool,
}

#[derive(Serialize)]
pub struct Done {
    saved: bool,
    note: &'static str,
    id: String,
    title: String,
    library: String,
    version: u32,
    fingerprint: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
}

impl Done {
    pub fn new(saved: Saved) -> Done {
        Done {
            saved: true,
            note: words::SAVED,
            id: saved.line.id,
            title: one_line(&saved.line.title, 200),
            library: one_line(&saved.line.library, 100),
            version: saved.version,
            fingerprint: fingerprint::short(&saved.fingerprint).to_owned(),
            warnings: explained(&saved.line.warnings),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads everything as an AI would: from one `next_offset` to the next.
    fn all_parts(text: &str, help: &str) -> (String, String, usize) {
        let (mut whole, mut whole_help, mut offset, mut parts) =
            (String::new(), String::new(), 0, 0);
        loop {
            let part = Part::new(text, help, offset);
            assert!(part.text.len() + part.how_to_use.len() <= MAX_PART);
            whole += &part.text;
            whole_help += &part.how_to_use;
            parts += 1;
            match part.next_offset {
                Some(next) => {
                    assert!(next > offset);
                    offset = next;
                }
                None => return (whole, whole_help, parts),
            }
        }
    }

    #[test]
    fn a_short_text_is_whole() {
        let part = Part::new("text", "help", 0);
        assert_eq!(
            (part.text.as_str(), part.how_to_use.as_str()),
            ("text", "help")
        );
        assert_eq!((part.next_offset, part.size), (None, 0));
        assert!(Part::new("", "", 0).is_empty());
    }

    #[test]
    fn a_long_text_comes_in_parts_and_nothing_is_lost() {
        let japanese = "日本語".repeat(20_000);
        for (text, help, expected) in [
            ("a".repeat(MAX_PART), String::new(), 1),
            ("a".repeat(MAX_PART + 1), String::new(), 2),
            ("a".repeat(MAX_PART - 10), "b".repeat(100), 2),
            ("a".into(), "é".repeat(MAX_PART), 3),
            (japanese.clone(), japanese, 8),
        ] {
            let (whole, whole_help, parts) = all_parts(&text, &help);
            assert_eq!(parts, expected);
            assert!(whole == text && whole_help == help);
        }
    }

    #[test]
    fn an_offset_that_nobody_gave_breaks_nothing() {
        let text = "日本語";
        assert_eq!(Part::new(text, "", 1).text, text);
        assert_eq!(Part::new(text, "", 4).text, "本語");
        assert_eq!(Part::new(text, "é", 10).how_to_use, "é");
        for offset in [11, 12, usize::MAX] {
            assert!(Part::new(text, "é", offset).is_empty());
        }
    }

    #[test]
    fn what_was_cut_is_said() {
        let mut cut = Cutter::default();
        assert_eq!(cut.line("title", "a b", 3), "a b");
        assert_eq!(cut.line("title", " a  b ", 3), "a b");
        assert!(cut.0.is_empty());
        assert_eq!(cut.line("title", "a bc", 3), "a…");
        assert_eq!(cut.list("tags", &["a".into(), "b".into()], 1, 5), ["a"]);
        assert_eq!(cut.maybe("author", Some("\u{200b}".into()), 5), None);
        assert_eq!(cut.0, ["title", "tags"]);
    }
}
