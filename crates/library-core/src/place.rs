//! Where each thing lives inside a library, and which paths a library may have. It is the first barrier against a
//! library written to trick the program: what is not a known place is never read or written.

use std::collections::{BTreeSet, HashMap};
use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::safety::pattern;
use crate::safety::secrets::covered_text;
use crate::{ItemKind, ItemPath, Lang, fingerprint};

/// Extensions of the support files of a skill: only text.
pub const SUPPORT_EXTENSIONS: &[&str] = &["md", "txt", "json", "yaml", "yml", "csv"];

pub const MAX_SLUG: usize = 64;
/// The longest path, in characters.
pub const MAX_PATH: usize = 200;
/// Folders and file: `skills/<slug>/references/file.md`.
pub const MAX_LEVELS: usize = 4;
/// The longest name of a file or folder in bytes, below the 255 of every disk: a name in Japanese takes three per letter.
const MAX_NAME_BYTES: usize = 200;

/// A path that belongs to the format.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    Manifest,
    Collection(String),
    /// The text of an item. `lang` is `None` in `SKILL.md`.
    Text {
        path: ItemPath,
        lang: Option<Lang>,
    },
    /// `skills/<slug>/<file>`: the rest of the path, with `/`.
    Support {
        path: ItemPath,
        file: String,
    },
}

/// Understands a path relative to the library, with `/`. `None`: it is not part of the format or it is not safe
/// (`..`, absolute paths, hidden files, names that Windows reserves, final dots or blanks, letters that are not
/// allowed in Windows, control or hidden letters, more than 4 levels, more than 200 characters).
///
/// Every place has a single spelling: what this gives back always writes the same path with [`Place::file`].
pub fn understand(path: &str) -> Option<Place> {
    if path.chars().count() > MAX_PATH {
        return None;
    }
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() > MAX_LEVELS || !parts.iter().all(|name| is_safe_name(name)) {
        return None;
    }
    match *parts.as_slice() {
        ["library.yaml"] => Some(Place::Manifest),
        ["collections", file] => {
            let slug = file.strip_suffix(".yaml").filter(|s| is_slug(s))?;
            Some(Place::Collection(slug.to_owned()))
        }
        ["skills", slug, ref rest @ ..] if !rest.is_empty() => {
            let path = item(ItemKind::Skill, slug)?;
            if let [file] = rest
                && looks_like_skill_text(file)
            {
                let lang = match *file {
                    "SKILL.md" => None,
                    _ => Some(
                        file.strip_prefix("SKILL.")?
                            .strip_suffix(".md")?
                            .parse()
                            .ok()?,
                    ),
                };
                return Some(Place::Text { path, lang });
            }
            let (_, extension) = rest.last()?.rsplit_once('.')?;
            SUPPORT_EXTENSIONS
                .iter()
                .any(|e| extension.eq_ignore_ascii_case(e))
                .then(|| Place::Support {
                    path,
                    file: rest.join("/"),
                })
        }
        [folder, file] => {
            let kind = ItemKind::from_folder(folder).filter(|k| *k != ItemKind::Skill)?;
            let (slug, lang) = file.strip_suffix(".md")?.split_once('.')?;
            Some(Place::Text {
                path: item(kind, slug)?,
                lang: Some(lang.parse().ok()?),
            })
        }
        _ => None,
    }
}

impl Place {
    /// The path relative to the library, with `/`. Outside of the skills there is always a language, English if it is
    /// not said. A place made by hand from something that was not checked has to go
    /// through [`understand`] before it is used.
    pub fn file(&self) -> String {
        match self {
            Place::Manifest => "library.yaml".into(),
            Place::Collection(slug) => format!("collections/{slug}.yaml"),
            Place::Text { path, lang } => match (path.kind, lang) {
                (ItemKind::Skill, None) => format!("{path}/SKILL.md"),
                (ItemKind::Skill, Some(lang)) => format!("{path}/SKILL.{lang}.md"),
                (_, lang) => format!("{path}.{}.md", lang.unwrap_or(Lang::En)),
            },
            Place::Support { path, file } => format!("{path}/{file}"),
        }
    }
}

/// Reads the place of an item (`prompts/meeting-minutes`), as collections and `based_on` write it.
pub fn item_path(path: &str) -> Option<ItemPath> {
    let (folder, slug) = path.split_once('/')?;
    item(ItemKind::from_folder(folder)?, slug)
}

fn item(kind: ItemKind, slug: &str) -> Option<ItemPath> {
    is_slug(slug).then(|| ItemPath {
        kind,
        slug: slug.to_owned(),
    })
}

/// `SKILL.md`, `SKILL.en.md`… whatever the capitals: a disk that does not tell them apart would put `skill.md` in the
/// place of the real one, so only the exact spelling is good.
fn looks_like_skill_text(file: &str) -> bool {
    let file = file.to_ascii_lowercase();
    file == "skill.md" || (file.starts_with("skill.") && file.ends_with(".md"))
}

/// Letters and digits of any language that can be seen, and a few signs.
static NAME: LazyLock<Regex> = LazyLock::new(|| {
    pattern(r"\A[[\p{L}\p{M}\p{N}\x20_.,()+&'\-]--\p{Default_Ignorable_Code_Point}]+\z")
});

/// Whether a name of a file or folder means the same in every system. Letters and digits of any language are fine; the
/// rest is a short list, so that nobody has to think of every sign that some disk or terminal treats in a special way
/// (`:` opens hidden streams in Windows, `~` opens `GIT~1`, which is `.git`).
fn is_safe_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME_BYTES
        && NAME.is_match(name)
        && !name.starts_with(['.', ' ', '-'])
        && !name.ends_with(['.', ' '])
        // One spelling for each name. It also refuses letters that some systems turn into others («．．», «ＣＯＮ», «COM¹»).
        && name.nfkc().eq(name.chars())
        // Three marks on a letter exist; a tower of them is a trick to cover what is next to it.
        && !has_tower_of_marks(name)
        && !is_reserved(name)
}

fn has_tower_of_marks(name: &str) -> bool {
    let mut marks = 0;
    name.chars().any(|c| {
        marks = if is_combining_mark(c) { marks + 1 } else { 0 };
        marks > 3
    })
}

/// The names of devices in Windows, which are not files even with an extension: `con`, `aux.en.md`, `NUL .txt`.
fn is_reserved(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_lowercase();
    match stem.as_str() {
        "con" | "prn" | "aux" | "nul" => true,
        _ => ["com", "lpt"]
            .iter()
            .filter_map(|device| stem.strip_prefix(device))
            .any(|number| number.len() == 1 && number.bytes().all(|b| b.is_ascii_digit())),
    }
}

/// Lower case letters without accents, digits and single hyphens, up to 64. The names that Windows reserves (`con`,
/// `aux`…) are not slugs.
pub fn is_slug(s: &str) -> bool {
    s.len() <= MAX_SLUG
        && s.split('-').all(|w| {
            !w.is_empty()
                && w.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
        && !is_reserved(s)
}

/// A slug from a title: `Redactar un acta` → `redactar-un-acta`. Titles without Latin letters give a short stable code
/// made from the text (`item-3f9a2c`), and those with only a few keep them before the code (`ai-3f9a2c`). Never gives a
/// name that Windows reserves.
///
/// A secret key of the title does not go in it: the name is said where the title is given covered, and it can stay when
/// the title is corrected.
pub fn slug_from(title: &str) -> String {
    let title = &covered_text(title);
    let mut slug = String::new();
    let (mut kept, mut lost) = (0usize, 0usize);
    for c in title.nfkd().flat_map(char::to_lowercase) {
        let plain = match c {
            'a'..='z' | '0'..='9' => {
                kept += 1;
                slug.push(c);
                continue;
            }
            'ß' => "ss",
            'æ' => "ae",
            'œ' => "oe",
            'ø' => "o",
            'ł' => "l",
            'đ' | 'ð' => "d",
            'þ' => "th",
            'ı' => "i",
            // «l'eau» and «don't» are single words, and the accents are already apart from their letters.
            '\'' | '’' => continue,
            c if is_combining_mark(c) => continue,
            c => {
                lost += usize::from(c.is_alphabetic());
                if !slug.is_empty() && !slug.ends_with('-') {
                    slug.push('-');
                }
                continue;
            }
        };
        kept += 1;
        slug.push_str(plain);
    }

    let mut slug = cut(slug.trim_end_matches('-'), MAX_SLUG).to_owned();
    if kept == 0 || lost > kept {
        let code = fingerprint::of_text(&title.nfc().collect::<String>());
        let code = &code[..6];
        let start = if slug.is_empty() {
            "item"
        } else {
            cut(&slug, MAX_SLUG - 1 - code.len())
        };
        slug = format!("{start}-{code}");
    }
    if is_reserved(&slug) {
        format!("item-{slug}")
    } else {
        slug
    }
}

/// The start of a slug, up to `max` letters, without leaving half a word when it can be avoided.
fn cut(slug: &str, max: usize) -> &str {
    if slug.len() <= max {
        return slug;
    }
    // A slug is ASCII, so any byte is a good place to cut.
    let whole_words = if slug.as_bytes()[max] == b'-' {
        Some(max)
    } else {
        slug[..max].rfind('-')
    };
    match whole_words {
        Some(at) if at > max / 2 => slug[..at].trim_end_matches('-'),
        _ => slug[..max].trim_end_matches('-'),
    }
}

/// The same text for all the paths that some disk would take for the same file. Windows and macOS do not tell capitals
/// apart, and macOS does not tell apart the ways of writing an accent.
pub fn disk_key(path: &str) -> String {
    if path.is_ascii() {
        return path.to_ascii_lowercase();
    }
    path.nfkc()
        .flat_map(char::to_uppercase)
        .flat_map(char::to_lowercase)
        .nfkc()
        .collect()
}

/// A name with each accent together with its letter, which is how the format writes them.
pub fn usual_spelling(name: &str) -> String {
    name.nfc().collect()
}

/// Whether two different paths would be the same file in some disk.
pub fn collide(a: &str, b: &str) -> bool {
    a != b && disk_key(a) == disk_key(b)
}

/// The names that are taken in a folder, as the disk that tells the fewest apart sees them.
#[derive(Clone, Debug, Default)]
pub struct Names {
    /// By [`disk_key`], how each one is written and whether it is a file.
    taken: HashMap<String, (String, bool)>,
}

impl Names {
    /// Takes the name of a file and those of its folders. `false`, and nothing is taken: some disk would put it in the
    /// place of one that was here before, or in a folder that is written in another way.
    pub fn take(&mut self, path: &str) -> bool {
        let key = disk_key(path);
        let steps: Vec<(&str, &str)> = steps(&key).zip(steps(path)).collect();
        let Some(((file_key, _), folders)) = steps.split_last() else {
            return false;
        };
        let same_folder = |(key, name): &(&str, &str)| {
            self.taken
                .get(*key)
                .is_none_or(|(there, is_file)| there == name && !is_file)
        };
        if self.taken.contains_key(*file_key) || !folders.iter().all(same_folder) {
            return false;
        }
        for (key, name) in folders {
            if !self.taken.contains_key(*key) {
                self.taken.insert((*key).into(), ((*name).into(), false));
            }
        }
        self.taken.insert((*file_key).into(), (path.into(), true));
        true
    }

    /// The path as it is already written here, as far as it is: to change `Notes.md` with what somebody else has in
    /// `notes.md`.
    pub fn spelling(&self, path: &str) -> String {
        let key = disk_key(path);
        steps(&key)
            .zip(steps(path))
            .filter_map(|(key, step)| {
                let (there, _) = self.taken.get(key)?;
                Some(format!("{there}{}", &path[step.len()..]))
            })
            .last()
            .unwrap_or_else(|| path.to_owned())
    }
}

/// The folders of a path and the path: `a`, `a/b` and `a/b/c.md` for `a/b/c.md`.
pub fn steps(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/')
        .map(|(at, _)| at)
        .chain([path.len()])
        .map(|at| &path[..at])
}

/// The paths that have to be left out because some disk would mix them with another one. Of each group stays the first
/// one, in the same order in every computer; before them go those that were `known`, so that a file that arrives later
/// never takes the place of one that was here.
pub fn same_names<'a>(
    paths: impl IntoIterator<Item = &'a str>,
    known: impl Fn(&str) -> bool,
) -> BTreeSet<String> {
    // Outside of the skills every path is made of slugs, which have a single spelling.
    let mut paths: Vec<&str> = paths
        .into_iter()
        .filter(|p| p.starts_with("skills/"))
        .collect();
    paths.sort_by_key(|p| (!known(p), *p));
    let mut names = Names::default();
    paths
        .into_iter()
        .filter(|p| !names.take(p))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(kind: ItemKind, slug: &str, lang: Option<Lang>) -> Place {
        Place::Text {
            path: ItemPath {
                kind,
                slug: slug.into(),
            },
            lang,
        }
    }
    fn support(slug: &str, file: &str) -> Place {
        Place::Support {
            path: ItemPath {
                kind: ItemKind::Skill,
                slug: slug.into(),
            },
            file: file.into(),
        }
    }

    #[test]
    fn a_path_can_be_written_as_the_one_that_is_there() {
        let mut names = Names::default();
        assert_eq!(names.spelling("skills/s/a.md"), "skills/s/a.md");
        assert!(names.take("skills/s/Refs/Notes.md"));
        for (path, there) in [
            ("skills/s/refs/notes.md", "skills/s/Refs/Notes.md"),
            ("skills/s/refs/More.md", "skills/s/Refs/More.md"),
            ("skills/s/notes.md", "skills/s/notes.md"),
        ] {
            assert_eq!(names.spelling(path), there);
        }
    }

    #[test]
    fn the_places_of_the_format() {
        for (path, place) in [
            ("library.yaml", Place::Manifest),
            (
                "collections/for-work.yaml",
                Place::Collection("for-work".into()),
            ),
            (
                "prompts/meeting-minutes.en.md",
                text(ItemKind::Prompt, "meeting-minutes", Some(Lang::En)),
            ),
            (
                "agents/a.pt-BR.md",
                text(ItemKind::Agent, "a", Some(Lang::PtBr)),
            ),
            ("guides/a.es.md", text(ItemKind::Guide, "a", Some(Lang::Es))),
            (
                "processes/a.ja.md",
                text(ItemKind::Process, "a", Some(Lang::Ja)),
            ),
            (
                "plugins/a.en.md",
                text(ItemKind::Plugin, "a", Some(Lang::En)),
            ),
            (
                "flows/2-steps.en.md",
                text(ItemKind::Flow, "2-steps", Some(Lang::En)),
            ),
            ("skills/s/SKILL.md", text(ItemKind::Skill, "s", None)),
            (
                "skills/s/SKILL.pt-BR.md",
                text(ItemKind::Skill, "s", Some(Lang::PtBr)),
            ),
            ("skills/s/prices.csv", support("s", "prices.csv")),
            (
                "skills/s/references/Guía de estilo (2).md",
                support("s", "references/Guía de estilo (2).md"),
            ),
            ("skills/s/参考/資料.txt", support("s", "参考/資料.txt")),
            (
                "skills/s/references/SKILL.md",
                support("s", "references/SKILL.md"),
            ),
        ] {
            assert_eq!(understand(path), Some(place.clone()), "{path}");
            assert_eq!(place.file(), path);
        }
    }

    #[test]
    fn what_is_not_in_the_format() {
        for path in [
            "",
            "library.yml",
            "Library.yaml",
            "LIBRARY.YAML",
            "README.md",
            "prompts",
            "prompts/",
            "prompts/a.md",
            "prompts/a.fr.md",
            "prompts/a.EN.md",
            "prompts/a.pt-br.md",
            "prompts/a.en.txt",
            "prompts/a.en.md.md",
            "prompts/a.b.en.md",
            "prompts/A.en.md",
            "prompts/a--b.en.md",
            "prompts/-a.en.md",
            "prompts/a-.en.md",
            "prompts/a b.en.md",
            "prompts/x/a.en.md",
            "Prompts/a.en.md",
            "prompt/a.en.md",
            "skills/a.en.md",
            "skills/s",
            "skills/S/SKILL.md",
            "collections/a.yml",
            "collections/A.yaml",
            "collections/x/a.yaml",
            "scripts/a.en.md",
        ] {
            assert_eq!(understand(path), None, "{path:?}");
        }
    }

    #[test]
    fn a_skill_only_has_text_and_a_single_skill_md() {
        for file in [
            "run.sh",
            "run.py",
            "run.exe",
            "run.md.exe",
            "logo.svg",
            "page.html",
            "LICENSE",
            "x",
            "md",
            // On Windows and macOS each of these would take the place of the real one.
            "skill.md",
            "Skill.md",
            "SKILL.MD",
            "skill.en.md",
            "SKILL.EN.md",
            "SKILL.fr.md",
            "SKILL..md",
        ] {
            assert_eq!(understand(&format!("skills/s/{file}")), None, "{file}");
        }
    }

    #[test]
    fn paths_that_try_to_leave_or_to_hide() {
        for path in [
            "..",
            ".",
            "/library.yaml",
            "//server/share/a.md",
            "./library.yaml",
            "../library.yaml",
            "prompts/../library.yaml",
            "skills/s/../../x.md",
            "skills/s/..",
            "skills/s/./a.md",
            "skills/s//a.md",
            "skills/s/a.md/",
            "skills/../a.md",
            "skills/s/... /a.md",
            "skills\\s\\SKILL.md",
            "skills/s/..\\..\\a.md",
            "skills/s/a\\b.md",
            "C:/a.md",
            "C:a.md",
            "skills/s/C:a.md",
            "skills/s/a.exe:b.md",
            "skills/s/a.md::$DATA",
            "skills/s/%2e%2e/a.md",
            "skills/s/~/a.md",
            "skills/s/$HOME/a.md",
            "skills/s/.git/config.md",
            "skills/s/.GIT/config.txt",
            "skills/s/git~1/config.txt",
            "skills/s/GIT~1/config.txt",
            "skills/s/.g\u{200c}it/config.txt",
            "skills/s/g\u{200b}it.md",
            "skills/s/.claude/settings.json",
            "skills/s/.mcp.json",
            "skills/s/.md",
            "skills/s/-rf.md",
            "skills/s/a.md.",
            "skills/s/a.md ",
            "skills/s/ a.md",
            "skills/s/a./b.md",
            "skills/s/a /b.md",
            "skills/s/a\0.md",
            "skills/s/a\n.md",
            "skills/s/a\u{7f}.md",
            "skills/s/a\u{85}.md",
            "skills/s/a\u{a0}b.md",
            "skills/s/a?.md",
            "skills/s/a*.md",
            "skills/s/a|b.md",
            "skills/s/a<b>.md",
            "skills/s/a\"b.md",
        ] {
            assert_eq!(understand(path), None, "{path:?}");
        }
    }

    #[test]
    fn letters_that_turn_into_others() {
        for name in [
            "．．/a.md",
            "\u{2025}/a.md",
            "a\u{ff0f}b.md",
            "a\u{2215}b.md",
            "a\u{ff3c}b.md",
            "a\u{202e}dm.exe.md",
            "a\u{feff}.md",
            "a\u{ad}b.md",
            "a\u{e0041}.md",
            "a\u{fe0f}.md",
            "語\u{e0100}.md",
            "a\u{34f}.md",
            "\u{3164}.md",
            "a\u{1160}.md",
            "a\u{2800}.md",
            "ａ.md",
            "\u{212a}elvin.md",
            // The same name with the accent apart: a second spelling of «guía.md».
            "gui\u{301}a.md",
            "z\u{334}\u{335}\u{336}\u{337}\u{338}.md",
        ] {
            assert_eq!(understand(&format!("skills/s/{name}")), None, "{name:?}");
        }
    }

    #[test]
    fn the_devices_of_windows() {
        for path in [
            "prompts/con.en.md",
            "prompts/aux.en.md",
            "guides/nul.es.md",
            "skills/prn/SKILL.md",
            "skills/com1/SKILL.md",
            "collections/lpt9.yaml",
            "skills/s/CON",
            "skills/s/con.md",
            "skills/s/Aux.txt",
            "skills/s/nul .txt",
            "skills/s/NUL.tar.md",
            "skills/s/COM1/a.md",
            "skills/s/COM\u{b9}.md",
            "skills/s/LPT0.csv",
        ] {
            assert_eq!(understand(path), None, "{path:?}");
        }
        for path in [
            "prompts/console.en.md",
            "prompts/com10.en.md",
            "prompts/con-calma.en.md",
            "skills/s/auxiliar.md",
        ] {
            assert!(understand(path).is_some(), "{path}");
        }
    }

    #[test]
    fn very_long_or_deep_paths() {
        let slug = "a".repeat(64);
        assert!(understand(&format!("prompts/{slug}.en.md")).is_some());
        assert_eq!(understand(&format!("prompts/{slug}a.en.md")), None);
        assert!(understand("skills/s/a/b.md").is_some());
        assert_eq!(understand("skills/s/a/b/c.md"), None);
        let of_length = |n: usize| format!("skills/s/{}.md", "a".repeat(n - "skills/s/.md".len()));
        assert!(understand(&of_length(200)).is_some());
        assert_eq!(understand(&of_length(201)), None);
        // 100 letters, but 300 bytes: no disk takes that name.
        assert_eq!(
            understand(&format!("skills/s/{}.md", "語".repeat(100))),
            None
        );
        assert_eq!(understand(&"a/".repeat(500_000)), None);
    }

    #[test]
    fn what_is_understood_is_written_the_same() {
        // Every path made of these pieces is either refused or has a single spelling, and stays below the library.
        let pieces = [
            "library.yaml",
            "collections",
            "prompts",
            "skills",
            "s",
            "a.en.md",
            "SKILL.md",
            "SKILL.es.md",
            "x.md",
            "..",
            ".",
            "",
            "con",
            "a.yaml",
            "é.md",
            "X.JSON",
            "a:b.md",
            "b.txt",
        ];
        let mut paths: Vec<String> = pieces.iter().map(|p| p.to_string()).collect();
        for _ in 0..3 {
            let longer: Vec<String> = paths
                .iter()
                .filter(|p| p.matches('/').count() < 3)
                .flat_map(|p| pieces.map(|q| format!("{p}/{q}")))
                .collect();
            paths = longer;
            for path in &paths {
                if let Some(place) = understand(path) {
                    assert_eq!(&place.file(), path);
                    assert!(
                        !path.contains("..") && !path.starts_with('/') && !path.contains("//"),
                        "{path}"
                    );
                }
            }
        }
    }

    #[test]
    fn slugs() {
        for good in [
            "a",
            "1",
            "meeting-minutes",
            "a-1-b",
            "x".repeat(64).as_str(),
        ] {
            assert!(is_slug(good), "{good}");
        }
        for bad in [
            "",
            "-",
            "a-",
            "-a",
            "a--b",
            "A",
            "á",
            "a b",
            "a_b",
            "a.b",
            "a/b",
            "а",
            "a\n",
            "con",
            "nul",
            "com1",
            "x".repeat(65).as_str(),
        ] {
            assert!(!is_slug(bad), "{bad:?}");
        }
    }

    #[test]
    fn slugs_from_titles() {
        for (title, slug) in [
            ("Redactar un acta", "redactar-un-acta"),
            ("¿Qué me pongo?", "que-me-pongo"),
            ("Facturación__Rápida--2", "facturacion-rapida-2"),
            ("  -x-  ", "x"),
            ("ñññ", "nnn"),
            ("Informação & ação", "informacao-acao"),
            ("Straße Øl Œuvre Łódź", "strasse-ol-oeuvre-lodz"),
            ("Don’t say 'no'", "dont-say-no"),
            ("ＡＩ 2.0", "ai-2-0"),
            ("2024", "2024"),
            ("Con", "item-con"),
            ("AUX", "item-aux"),
            ("com¹", "item-com1"),
            ("../../etc/passwd", "etc-passwd"),
        ] {
            assert_eq!(slug_from(title), slug, "{title}");
        }
    }

    #[test]
    fn a_key_of_a_title_does_not_go_in_the_name() {
        let key = "ghp_".to_owned() + "aB3dE5fG7hJ9kL2mN4pQ6rS8tU1vW3xY5zA7";
        assert_eq!(
            slug_from(&format!("Deploy with {key} now")),
            "deploy-with-ghp-ab3d-now"
        );
    }

    #[test]
    fn titles_in_other_alphabets_give_a_stable_code() {
        let minutes = slug_from("議事録を作る");
        assert!(
            minutes.starts_with("item-") && minutes.len() == 11,
            "{minutes}"
        );
        assert_eq!(minutes, slug_from("議事録を作る"));
        assert_ne!(minutes, slug_from("議事録を読む"));
        // The accent apart or together, the same title.
        assert_eq!(slug_from("ガイド"), slug_from("カ\u{3099}イト\u{3099}"));
        assert!(slug_from("AIで議事録を作る").starts_with("ai-"));
        assert_ne!(slug_from("AIで議事録を作る"), slug_from("AIで議事録を読む"));
        assert!(slug_from("🎉").starts_with("item-") && slug_from("").starts_with("item-"));
        assert_eq!(slug_from("Resumen 要約"), "resumen");
    }

    #[test]
    fn every_title_gives_a_good_slug() {
        let long = "palabra ".repeat(300);
        assert!(slug_from(&long).ends_with("palabra") && slug_from(&long).len() <= MAX_SLUG);
        assert_eq!(slug_from(&"a".repeat(300)).len(), MAX_SLUG);
        assert_eq!(slug_from(&"a-".repeat(40)).len(), MAX_SLUG - 1);
        for title in [
            "",
            "???",
            "con",
            "nul.txt",
            "ß",
            "日本 a",
            "a\0b",
            "\u{202e}abc",
            "İstanbul",
            "½",
            "ﬁn",
            "é".repeat(500).as_str(),
            &long,
        ] {
            let slug = slug_from(title);
            assert!(is_slug(&slug), "{title:?} → {slug:?}");
        }
    }

    #[test]
    fn places_of_items() {
        let path = item_path("skills/write-in-your-voice").unwrap();
        assert_eq!(
            (path.kind, path.slug.as_str()),
            (ItemKind::Skill, "write-in-your-voice")
        );
        assert_eq!(path.to_string(), "skills/write-in-your-voice");
        for bad in [
            "",
            "skills",
            "skills/",
            "skill/a",
            "skills/a/b",
            "skills/../a",
            "prompts/A",
            "/a",
            "prompts/con",
        ] {
            assert_eq!(item_path(bad), None, "{bad}");
        }
    }

    #[test]
    fn paths_that_are_the_same_file_in_some_disk() {
        assert!(collide("skills/s/README.md", "skills/s/readme.md"));
        assert!(collide("skills/s/Guía.md", "skills/s/GUI\u{301}A.md"));
        assert!(collide("skills/s/straße.md", "skills/s/STRASSE.md"));
        assert!(collide("skills/s/ΟΔΟΣ.md", "skills/s/οδος.md"));
        assert!(
            !collide("skills/s/a.md", "skills/s/a.md"),
            "the same path is not a collision"
        );
        assert!(!collide("skills/s/guia.md", "skills/s/guía.md"));
    }

    #[test]
    fn the_shortcut_for_plain_letters_gives_the_same_key() {
        let slow = |p: &str| -> String {
            p.nfkc()
                .flat_map(char::to_uppercase)
                .flat_map(char::to_lowercase)
                .nfkc()
                .collect()
        };
        let every: String = (0u8..128).map(char::from).collect();
        assert_eq!(disk_key(&every), slow(&every));
    }

    #[test]
    fn of_the_names_that_some_disk_mixes_only_one_stays() {
        let left = |paths: &[&str], known: &[&str]| -> Vec<String> {
            same_names(paths.iter().copied(), |p| known.contains(&p))
                .into_iter()
                .collect()
        };
        let both = [
            "skills/s/notes.md",
            "skills/s/Notes.md",
            "skills/s/SKILL.md",
        ];
        assert_eq!(left(&both, &[]), ["skills/s/notes.md"]);
        // The order in which a disk gives them does not matter, and what was here goes first.
        assert_eq!(
            left(&["skills/s/Notes.md", "skills/s/notes.md"], &[]),
            ["skills/s/notes.md"]
        );
        assert_eq!(left(&both, &["skills/s/notes.md"]), ["skills/s/Notes.md"]);
        // A name that is a file for one and a folder for the other.
        assert_eq!(
            left(&["skills/s/A.md", "skills/s/a.md/b.md"], &[]),
            ["skills/s/a.md/b.md"]
        );
        assert_eq!(
            left(&["skills/s/a.md", "skills/s/a.md/b.md"], &[]),
            ["skills/s/a.md/b.md"]
        );
        // One folder written in two ways would come back from the disk with a single name.
        assert_eq!(
            left(&["skills/s/Ref/a.md", "skills/s/ref/b.md"], &[]),
            ["skills/s/ref/b.md"]
        );
        // Accents are letters; two ways of writing the same one are not.
        assert!(left(&["skills/s/guia.md", "skills/s/guía.md"], &[]).is_empty());
        assert!(
            left(
                &[
                    "skills/s/ref/a.md",
                    "skills/s/ref/b.md",
                    "skills/t/ref/a.md"
                ],
                &[]
            )
            .is_empty()
        );
    }
}
