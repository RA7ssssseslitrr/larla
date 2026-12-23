//! Reading and writing the file of an item: YAML front matter between `---` and Markdown below.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_saphyr::options::{DuplicateKeyPolicy, MergeKeyPolicy, NonFiniteFloatPolicy};

use crate::text::tidy;
use crate::{ItemText, Lang, Meta};

/// The biggest item file the program reads (1 MiB): a text, not a book.
pub const MAX_FILE: usize = 1024 * 1024;
/// The biggest front matter (64 KiB).
pub const MAX_FRONT_MATTER: usize = 64 * 1024;

/// The names of the front matter that this version knows: a field of `extra` can never take one of them.
const KNOWN_FIELDS: &[&str] = &[
    "name",
    "lang",
    "type",
    "title",
    "description",
    "trigger",
    "category",
    "tags",
    "level",
    "license",
    "other_license",
    "author",
    "ai_generated",
    "country",
    "origin",
    "link",
    "permissions",
    "variables",
    "searches",
    "score",
    "tested_with",
    "tested_on",
    "tested_hash",
    "reviewed",
    "reviewed_hash",
    "translated_from",
    "based_on",
];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FileError {
    #[error("the file is too big")]
    TooBig,
    #[error("the file has no front matter")]
    NoFrontMatter,
    #[error("the front matter cannot be read: {0}")]
    BadFrontMatter(String),
}

/// Reads a file. `lang` is the language its name says; without it, the `lang` of the front matter, or English.
/// Windows line endings and the mark at the start of the file (BOM) are fine.
pub fn read(text: &str, lang: Option<Lang>) -> Result<ItemText, FileError> {
    if text.len() > MAX_FILE {
        return Err(FileError::TooBig);
    }
    let (front, body) = split(text).ok_or(FileError::NoFrontMatter)?;
    if front.len() > MAX_FRONT_MATTER {
        return Err(FileError::TooBig);
    }
    let meta: Meta = from_yaml(front).map_err(FileError::BadFrontMatter)?;
    if meta.score.is_some_and(|s| !s.is_finite()) {
        return Err(FileError::BadFrontMatter(
            "the score is not a number".into(),
        ));
    }
    Ok(ItemText {
        lang: lang.or(meta.lang).unwrap_or(Lang::En),
        meta,
        body: tidy(body),
    })
}

/// Writes a file that [`read`] gives back equal, as long as it fits in [`MAX_FILE`] and [`MAX_FRONT_MATTER`].
/// The body is written tidy (see [`tidy`]).
pub fn write(item: &ItemText) -> String {
    let mut meta = item.meta.clone();
    // Either of these would make a file that cannot be read again.
    meta.score = meta.score.filter(|s| s.is_finite());
    meta.extra
        .retain(|name, _| !KNOWN_FIELDS.contains(&name.as_str()));

    let body = tidy(&item.body);
    let mut out = format!("---\n{}---\n", to_yaml(&meta));
    if !body.is_empty() {
        out.push('\n');
        out.push_str(&body);
        out.push('\n');
    }
    out
}

/// Cuts a file into its front matter and what is below, without changing anything. `None`: it has no front matter.
pub(crate) fn split(text: &str) -> Option<(&str, &str)> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = text.split_inclusive('\n');
    let first = lines.next()?;
    if !is_fence(first) {
        return None;
    }
    let start = first.len();
    let mut end = start;
    for line in lines {
        if is_fence(line) {
            return Some((&text[start..end], &text[end + line.len()..]));
        }
        end += line.len();
    }
    None
}

fn is_fence(line: &str) -> bool {
    line.strip_prefix("---")
        .is_some_and(|rest| rest.trim_matches([' ', '\t', '\r', '\n']).is_empty())
}

/// Reads YAML written by anybody. The limits are far above what a real file needs and far below what hurts: there are no
/// anchors (so there is no way to make a small file grow), and lists inside lists stop soon.
pub(crate) fn from_yaml<T: DeserializeOwned>(yaml: &str) -> Result<T, String> {
    let options = serde_saphyr::options! {
        budget: serde_saphyr::budget! {
            max_anchors: 0,
            max_aliases: 0,
            max_depth: 16,
            flow_nesting_limit: 16,
            max_documents: 1,
            max_nodes: 50_000,
            max_events: 200_000,
            max_total_scalar_bytes: MAX_FILE,
        },
        duplicate_keys: DuplicateKeyPolicy::Error,
        merge_keys: MergeKeyPolicy::Error,
        // `description:` with nothing behind is an empty text, not a mistake.
        null_as_string: true,
        // Infinity has no place in JSON: inside a field of a newer version it is kept as text.
        non_finite_float_policy: NonFiniteFloatPolicy::AsString,
        emit_comments: false,
        with_snippet: false,
    };
    serde_saphyr::from_str_with_options(yaml, options).map_err(|e| {
        let message = e.to_string();
        message
            .lines()
            .next()
            .unwrap_or_default()
            .chars()
            .take(200)
            .collect()
    })
}

/// Tidy block YAML, with a line break at the end and quotes only where they are needed.
pub(crate) fn to_yaml<T: Serialize>(value: &T) -> String {
    let options = serde_saphyr::ser_options! {
        compact_list_indent: false,
        // A text with line breaks goes in one line between quotes: nothing it says can look like the closing `---`.
        prefer_block_scalars: false,
    };
    // Writing to a string only fails with options or types that are not used here; if it ever did, JSON is YAML too, and
    // nothing would be lost.
    let mut yaml = serde_saphyr::to_string_with_options(value, options)
        .or_else(|_| serde_json::to_string(value))
        .unwrap_or_default();
    if !yaml.ends_with('\n') {
        yaml.push('\n');
    }
    yaml
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{BasedOn, ItemKind, Level, License, Permission, PermissionId, TranslatedFrom};

    fn whole() -> ItemText {
        let mut meta = Meta::new(ItemKind::Skill, "Write: «in your voice» #1");
        meta.name = Some("write-in-your-voice".into());
        meta.lang = Some(Lang::PtBr);
        meta.description = "Two\nlines".into();
        meta.trigger = Some("Use it when…".into());
        meta.category = Some("writing".into());
        meta.tags = vec!["voice".into(), "no".into(), "1.0".into()];
        meta.level = Some(Level::Advanced);
        meta.license = Some(License::CcBy4);
        meta.other_license = Some("Ask me: # first".into());
        meta.author = Some("Ana".into());
        meta.ai_generated = true;
        meta.country = Some("NO".into());
        meta.origin = Some("https://example.com/a#b".into());
        meta.link = Some("https://example.com/?a=b&c".into());
        meta.permissions = Some(vec![
            Permission {
                id: PermissionId::Internet,
                purpose: "Prices: today".into(),
                sites: vec!["*.example.com".into()],
            },
            Permission {
                id: PermissionId::ReadFiles,
                purpose: String::new(),
                sites: vec![],
            },
        ]);
        meta.variables = vec!["client name".into(), "日付".into()];
        meta.searches = vec!["- how to".into()];
        meta.score = Some(9.3);
        meta.tested_with = vec!["x".into()];
        meta.tested_on = Some("2026-11-28".into());
        meta.tested_hash = Some("900729222980".into());
        meta.reviewed = true;
        meta.reviewed_hash = Some("90072e922980".into());
        meta.translated_from = Some(TranslatedFrom {
            lang: Lang::Es,
            hash: "123456789012".into(),
        });
        meta.based_on = Some(BasedOn {
            title: "T".into(),
            author: "A".into(),
            library: "0123".into(),
            path: "prompts/a".into(),
            fingerprint: "sha256:00".into(),
            license: Some("MIT".into()),
        });
        meta.extra.insert(
            "new_field".into(),
            json!({"a": [1, 1.5, null, true, "2026-01-01", {"b": []}], "c": {}}),
        );
        ItemText {
            lang: Lang::PtBr,
            meta,
            body: "# Title\n\n---\n\nText".into(),
        }
    }

    #[test]
    fn every_field_goes_and_comes_back() {
        let item = whole();
        assert_eq!(read(&write(&item), None), Ok(item.clone()));
        // The list of known fields is the real one.
        let written = serde_json::to_value(&item.meta).unwrap();
        let mut names: Vec<&str> = written
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        names.retain(|n| *n != "new_field");
        let mut known = KNOWN_FIELDS.to_vec();
        names.sort_unstable();
        known.sort_unstable();
        assert_eq!(names, known);
    }

    #[test]
    fn the_file_is_tidy() {
        let mut meta = Meta::new(ItemKind::Prompt, "Redactar una invitación 🎉");
        meta.description = "Escribe: el texto".into();
        meta.tags = vec!["boda".into(), "yes".into()];
        meta.permissions = Some(vec![]);
        meta.tested_on = Some("2026-11-28".into());
        meta.translated_from = Some(TranslatedFrom {
            lang: Lang::Es,
            hash: "6aac1226424c".into(),
        });
        let item = ItemText {
            lang: Lang::Es,
            meta,
            body: "\r\nHola\r\n{{x}}  \r\n\r\n".into(),
        };
        assert_eq!(
            write(&item),
            "---\ntype: prompt\ntitle: Redactar una invitación 🎉\ndescription: \"Escribe: el texto\"\ntags:\n  - boda\n  - \"yes\"\npermissions: []\ntested_on: \"2026-11-28\"\ntranslated_from:\n  lang: es\n  hash: 6aac1226424c\n---\n\nHola\n{{x}}\n"
        );
    }

    const NASTY: &[&str] = &[
        "",
        " ",
        "a",
        " a",
        "a ",
        "\ta\t",
        "a: b",
        "a:b",
        ": a",
        "a:",
        "a #b",
        "a#b",
        "#a",
        "- a",
        "-a",
        "-",
        "--",
        "---",
        "--- a",
        "...",
        "? a",
        "?",
        "'",
        "''",
        "\"",
        "\"a\"",
        "'a' b",
        "a 'b' \"c\"",
        "\\",
        "\\n",
        "a\\",
        "yes",
        "No",
        "on",
        "y",
        "true",
        "False",
        "null",
        "Null",
        "~",
        "nan",
        ".nan",
        ".inf",
        "-.INF",
        "0",
        "1",
        "-1",
        "+1",
        "01",
        "1.0",
        "1.",
        ".5",
        "1e3",
        "1_000",
        "0x1F",
        "0o7",
        "0b1",
        "12:30",
        "1:20:30",
        "2026-01-01",
        "2026-01-01T10:00:00Z",
        "2026-1-1 1:1:1",
        "[a]",
        "[",
        "]",
        "{a: b}",
        "{",
        "}",
        "{{name}}",
        "a, b",
        ",",
        "&a",
        "*a",
        "!a",
        "!!str a",
        "|",
        ">",
        "|-",
        "%a",
        "%YAML 1.2",
        "@a",
        "`a`",
        "<<",
        "=",
        "a\nb",
        "\na",
        "a\n",
        "a\n\n",
        "\n",
        "a\n---\nb",
        "---\na",
        "a\r\nb",
        "\r",
        "a\n  b\n c",
        "a\tb",
        "\0",
        "\u{1}",
        "\u{7f}",
        "\u{85}",
        "a\u{85}b",
        "\u{a0}",
        "\u{a0}a\u{a0}",
        "\u{3000}",
        "\u{2028}",
        "a\u{2029}b",
        "\u{feff}",
        "\u{feff}a",
        "a\u{feff}",
        "\u{200b}",
        "\u{202e}abc",
        "\u{e0041}",
        "\u{fffd}",
        "\u{fffe}",
        "\u{ffff}",
        "\u{10ffff}",
        "é",
        "e\u{301}",
        "日本語",
        "🎉",
        "👩‍👩‍👧",
        "«¿Qué?»",
        "a  b",
        "a # b: c 'd' \"e\" \\ \n - f",
        "title: x\ntype: skill",
        "a\u{0}\n---\n",
        "key: |\n  x",
        "\u{1b}[31m",
        "x: [",
    ];

    fn holds(item: &ItemText) {
        let file = write(item);
        assert_eq!(read(&file, Some(item.lang)).as_ref(), Ok(item), "{file}");
    }

    #[test]
    fn any_text_goes_and_comes_back_in_any_field() {
        for text in NASTY {
            let mut item = whole();
            item.meta.title = text.to_string();
            item.meta.author = Some(text.to_string());
            item.meta.category = Some(text.to_string());
            item.meta.tags = vec![text.to_string(), "x".into(), text.to_string()];
            item.meta.permissions = Some(vec![Permission {
                id: PermissionId::Internet,
                purpose: text.to_string(),
                sites: vec![text.to_string()],
            }]);
            item.meta.based_on.as_mut().unwrap().license = Some(text.to_string());
            item.meta.extra.insert(
                "deep".into(),
                json!({"a": {"b": [text, [text], {"c": text}]}}),
            );
            item.meta.extra.insert(format!("x{text}"), json!(text));
            if !KNOWN_FIELDS.contains(text) {
                item.meta
                    .extra
                    .insert(text.to_string(), json!({*text: text}));
            }
            item.body = tidy(&format!("a{text}b\n\n{text}"));
            holds(&item);
            // An empty description is not written, and it comes back empty.
            item.meta.description = text.to_string();
            holds(&item);
        }
    }

    /// Numbers that look random and are the same in every run.
    struct Dice(u64);
    impl Dice {
        fn roll(&mut self, sides: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % sides as u64) as usize
        }
        fn text(&mut self) -> String {
            (0..self.roll(5))
                .map(|_| NASTY[self.roll(NASTY.len())])
                .collect::<Vec<_>>()
                .join(["", " ", "\n", ": "][self.roll(4)])
        }
        fn value(&mut self, depth: usize) -> serde_json::Value {
            match self.roll(if depth == 0 { 6 } else { 8 }) {
                0 => json!(null),
                1 => json!(self.roll(2) == 0),
                2 => json!(self.0 as i64),
                3 => json!(self.0),
                4 => json!(f64::from_bits(self.0 & !(1 << 62))),
                5 => json!(self.text()),
                6 => (0..self.roll(4)).map(|_| self.value(depth - 1)).collect(),
                _ => (0..self.roll(4))
                    .map(|_| (self.text(), self.value(depth - 1)))
                    .collect::<serde_json::Map<_, _>>()
                    .into(),
            }
        }
    }

    #[test]
    fn thousands_of_strange_items_go_and_come_back() {
        let mut dice = Dice(0x2f6f_5e2f_6f5e_2f6f);
        for _ in 0..3000 {
            let mut meta = Meta::new(ItemKind::ALL[dice.roll(ItemKind::ALL.len())], dice.text());
            meta.description = dice.text();
            meta.trigger = (dice.roll(2) == 0).then(|| dice.text());
            meta.tags = (0..dice.roll(4)).map(|_| dice.text()).collect();
            meta.score = (dice.roll(2) == 0).then(|| dice.roll(1001) as f32 / 100.0);
            meta.permissions = (dice.roll(2) == 0).then(|| {
                (0..dice.roll(3))
                    .map(|i| Permission {
                        id: PermissionId::ALL[i],
                        purpose: dice.text(),
                        sites: vec![dice.text()],
                    })
                    .collect()
            });
            for _ in 0..dice.roll(4) {
                let name = dice.text();
                if !KNOWN_FIELDS.contains(&name.as_str()) {
                    let value = dice.value(3);
                    meta.extra.insert(name, value);
                }
            }
            let body = tidy(&dice.text());
            holds(&ItemText {
                lang: Lang::ALL[dice.roll(4)],
                meta,
                body,
            });
        }
    }

    #[test]
    fn the_language_is_the_one_of_the_name() {
        let file = "---\ntype: skill\nlang: es\ntitle: x\n---\n";
        assert_eq!(read(file, None).unwrap().lang, Lang::Es);
        assert_eq!(read(file, Some(Lang::Ja)).unwrap().lang, Lang::Ja);
        assert_eq!(
            read("---\ntype: prompt\ntitle: x\n---\n", None)
                .unwrap()
                .lang,
            Lang::En
        );
    }

    #[test]
    fn what_people_write_by_hand() {
        let file = "\u{feff}--- \r\n# a comment\r\ntype: prompt\r\ntitle: 2026\r\ndescription:\r\ncategory:\r\ntags: [a, 'b']\r\nsearches:\r\nauthor: null\r\ntested_on: 2026-11-28\r\nscore: 9\r\n---\t\r\n\r\n\r\nHi\r\nyou\r\n\r\n---\r\nend\r\n";
        let item = read(file, None).unwrap();
        assert_eq!(
            (item.meta.title.as_str(), item.meta.description.as_str()),
            ("2026", "")
        );
        assert_eq!((item.meta.category, item.meta.author), (None, None));
        assert_eq!(item.meta.tags, ["a", "b"]);
        assert_eq!(
            (item.meta.tested_on.as_deref(), item.meta.score),
            (Some("2026-11-28"), Some(9.0))
        );
        assert_eq!(item.body, "Hi\nyou\n\n---\nend");
        let long = read(
            "---\ntype: guide\ntitle: >\n  one\n  two\ndescription: |\n  a\n   ---\n  b\n---",
            None,
        )
        .unwrap();
        assert_eq!(
            (long.meta.title.trim(), long.meta.description.as_str()),
            ("one two", "a\n ---\nb\n")
        );
        assert_eq!(long.body, "");
    }

    #[test]
    fn fields_of_a_newer_version_are_kept() {
        let file = "---\ntype: prompt\ntitle: x\nmood: happy\nstars: 5\nratio: .inf\nwhen: 2026-01-01\nbig: 18446744073709551615\nmap: {a: b, c: }\n---\nHi";
        let item = read(file, None).unwrap();
        assert_eq!(
            (&item.meta.extra["mood"], &item.meta.extra["stars"]),
            (&json!("happy"), &json!(5))
        );
        assert_eq!(item.meta.extra["when"], "2026-01-01");
        assert_eq!(item.meta.extra.len(), 6);
        assert_eq!(read(&write(&item), None), Ok(item));
    }

    #[test]
    fn a_field_kept_apart_cannot_change_a_known_one() {
        let mut item = whole();
        item.meta.extra.insert("title".into(), json!("Other"));
        item.meta.extra.insert("license".into(), json!("MIT"));
        assert_eq!(read(&write(&item), None), Ok(whole()));
    }

    #[test]
    fn a_score_that_is_not_a_number() {
        assert!(matches!(
            read("---\ntype: prompt\ntitle: x\nscore: .nan\n---\n", None),
            Err(FileError::BadFrontMatter(_))
        ));
        let mut item = whole();
        item.meta.score = Some(f32::NAN);
        assert_eq!(read(&write(&item), None).unwrap().meta.score, None);
    }

    #[test]
    fn files_without_front_matter() {
        for file in [
            "",
            "Hi",
            "# Hi\n\n---\n\nx",
            "\n---\ntype: prompt\n---\n",
            "---",
            "---\n",
            "---\ntype: prompt\ntitle: x\n",
            "----\na: b\n----\n",
            "--- a\n---\n",
        ] {
            assert_eq!(read(file, None), Err(FileError::NoFrontMatter), "{file:?}");
        }
    }

    #[test]
    fn front_matter_that_cannot_be_read() {
        for yaml in [
            "",
            "title: x",
            "type: prompt",
            "type: nothing\ntitle: x",
            "type: prompt\ntitle: x\nlevel: expert",
            "type: prompt\ntitle: x\ntitle: y",
            "type: prompt\ntitle: [x]",
            "type: prompt\ntitle: x\ntags: a",
            "type: prompt\ntitle: x: y",
            "type: prompt\n title: x",
            "- type: prompt",
            "just text",
            "type: prompt\ntitle: x\n<<: {author: y}",
            "type: prompt\ntitle: 'x",
            // JSON has no place for these, and it is better to say so than to keep something else.
            "type: prompt\ntitle: x\nnew: 123456789012345678901234567890",
            "type: prompt\ntitle: x\nnew: {1: a}",
        ] {
            let result = read(&format!("---\n{yaml}\n---\nHi"), None);
            assert!(
                matches!(result, Err(FileError::BadFrontMatter(_))),
                "{yaml:?}: {result:?}"
            );
        }
    }

    #[test]
    fn hostile_files_are_refused_quickly() {
        let start = std::time::Instant::now();
        let file = |yaml: &str| format!("---\ntype: prompt\ntitle: x\n{yaml}\n---\nHi");
        let bomb: String = (1..30)
            .map(|i| {
                format!(
                    "a{i}: &a{i} [{}]\n",
                    vec![format!("*a{}", i - 1); 10].join(",")
                )
            })
            .collect();
        for yaml in [
            format!("a0: &a0 [x]\n{bomb}"),
            "a: &a [*a]".into(),
            "a: &a x\nb: *a".into(),
            format!("a: {}", "[".repeat(30_000)),
            format!("a: {}{}", "[".repeat(30_000), "]".repeat(30_000)),
            format!("a: {}x{}", "{a: ".repeat(10_000), "}".repeat(10_000)),
            format!(
                "a:\n{}",
                (1..300)
                    .map(|i| format!("{}- \n", " ".repeat(i)))
                    .collect::<String>()
            ),
            format!("a: {}x", "- ".repeat(30_000)),
            format!("a: {}x", "? ".repeat(30_000)),
            "a: !!binary =====".into(),
            "a: 1\n...\n--- b".into(),
        ] {
            let result = read(&file(&yaml), None);
            assert!(
                result.is_err(),
                "{}: {result:?}",
                &yaml[..yaml.len().min(60)]
            );
            if let Err(FileError::BadFrontMatter(message)) = result {
                assert!(message.chars().count() <= 200 && !message.contains('\n'));
            }
        }
        assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
    }

    #[test]
    fn files_that_are_too_big() {
        let body = |n: usize| format!("---\ntype: prompt\ntitle: x\n---\n{}", "a".repeat(n));
        assert!(read(&body(MAX_FILE - 100), None).is_ok());
        assert_eq!(read(&body(MAX_FILE), None), Err(FileError::TooBig));
        let front = |n: usize| format!("---\ntype: prompt\ntitle: {}\n---\n", "a".repeat(n));
        assert!(read(&front(MAX_FRONT_MATTER - 100), None).is_ok());
        assert_eq!(read(&front(MAX_FRONT_MATTER), None), Err(FileError::TooBig));
    }
}
