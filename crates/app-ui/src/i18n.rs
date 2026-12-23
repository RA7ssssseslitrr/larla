//! The sentences of the interface in English, Spanish, Brazilian Portuguese and Japanese.
//!
//! `t("area.key")` gives the sentence in the language in use. Changing the language rebuilds the whole page
//! (see `lib.rs`), so a sentence does not need to be inside a closure to change with it.

use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::OnceLock;

use app_shared::{ApiError, Finding, LibraryKind, Role, Visibility};
use library_core::{ItemKind, Lang, Level, PermissionId};
use serde_json::Value;

type Table = HashMap<String, String>;

macro_rules! areas {
    ($($area:literal),+ $(,)?) => {
        const AREAS: &[(&str, [&str; 4])] = &[$((
            $area,
            [
                include_str!(concat!("../locales/en/", $area, ".json")),
                include_str!(concat!("../locales/es/", $area, ".json")),
                include_str!(concat!("../locales/pt-BR/", $area, ".json")),
                include_str!(concat!("../locales/ja/", $area, ".json")),
            ],
        )),+];
    };
}

areas!(
    "common",
    "home",
    "welcome",
    "library",
    "collections",
    "item",
    "editor",
    "settings",
    "sharing",
    "proposals",
    "import",
    "ai",
    "quick",
    "checks",
    "errors",
);

thread_local! {
    static NOW: Cell<Lang> = const { Cell::new(Lang::En) };
}

/// The language of the interface.
pub fn lang() -> Lang {
    NOW.get()
}

/// Only `lib.rs` calls it: whoever wants to change the language changes the settings.
pub(crate) fn use_lang(lang: Lang) {
    NOW.set(lang);
}

fn at(lang: Lang) -> usize {
    match lang {
        Lang::En => 0,
        Lang::Es => 1,
        Lang::PtBr => 2,
        Lang::Ja => 3,
    }
}

fn table(lang: Lang) -> &'static Table {
    static TABLES: [OnceLock<Table>; 4] = [const { OnceLock::new() }; 4];
    TABLES[at(lang)].get_or_init(|| {
        let mut table = Table::new();
        for (area, texts) in AREAS {
            // A file that does not parse leaves its area empty; the tests of this module do not let that pass.
            let value: Value = serde_json::from_str(texts[at(lang)]).unwrap_or_default();
            flatten(area, &value, &mut table);
        }
        table
    })
}

fn flatten(path: &str, value: &Value, into: &mut Table) {
    match value {
        Value::String(text) => {
            into.insert(path.to_owned(), text.clone());
        }
        Value::Object(map) => map
            .iter()
            .for_each(|(key, value)| flatten(&format!("{path}.{key}"), value, into)),
        _ => {}
    }
}

fn find(lang: Lang, key: &str) -> Option<&'static str> {
    table(lang)
        .get(key)
        .or_else(|| table(Lang::En).get(key))
        .map(String::as_str)
}

/// Puts the values in `{name}`, in one pass: a value that looks like a placeholder stays as it is.
fn put(text: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('}').and_then(|close| {
            Some((
                close,
                args.iter().find(|(name, _)| *name == &after[..close])?,
            ))
        }) {
            Some((close, (_, value))) => {
                out.push_str(&value.to_string());
                rest = &after[close + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The sentence of a key in that language and in no other.
#[cfg(test)]
pub(crate) fn exactly(lang: Lang, key: &str) -> Option<&'static str> {
    table(lang).get(key).map(String::as_str)
}

/// The sentence of a key. A key that does not exist shows itself, so that it is seen while developing.
pub fn t(key: &str) -> String {
    maybe(key).unwrap_or_else(|| key.to_owned())
}

/// The sentence of a key that may not exist: codes that come from the program or from files.
pub fn maybe(key: &str) -> Option<String> {
    find(lang(), key).map(str::to_owned)
}

/// A sentence with values: `tf("item.copied_missing", &[("blanks", &list)])` fills `{blanks}`.
pub fn tf(key: &str, args: &[(&str, &dyn Display)]) -> String {
    put(&t(key), args)
}

/// A sentence with an amount. The key holds `one` and `other`; `{n}` is the amount, written as in that language.
pub fn tn(key: &str, n: u32) -> String {
    tnf(key, n, &[])
}

pub fn tnf(key: &str, n: u32, args: &[(&str, &dyn Display)]) -> String {
    let form = plural(lang(), n);
    let text = maybe(&format!("{key}.{form}")).unwrap_or_else(|| t(&format!("{key}.other")));
    let amount = number(n);
    let mut all: Vec<(&str, &dyn Display)> = vec![("n", &amount)];
    all.extend_from_slice(args);
    put(&text, &all)
}

/// The two plural forms these languages need; Japanese has only one.
fn plural(lang: Lang, n: u32) -> &'static str {
    match (lang, n) {
        (Lang::Ja, _) => "other",
        (Lang::PtBr, 0 | 1) | (_, 1) => "one",
        _ => "other",
    }
}

// ── Numbers, dates and lists ────────────────────────────────────────────────────────────────────────────

/// Thousands are separated from five digits on, as Spanish asks and the other three accept.
pub fn number(n: u32) -> String {
    let digits = n.to_string();
    if digits.len() < 5 {
        return digits;
    }
    let mark = match lang() {
        Lang::En | Lang::Ja => ',',
        Lang::Es => '\u{a0}',
        Lang::PtBr => '.',
    };
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(mark);
        }
        out.push(digit);
    }
    out
}

/// Out of ten, with a decimal only if it has one: `9,8` in Spanish, `9.8` in English.
pub fn score(score: f32) -> String {
    let said = format!("{score:.1}");
    let said = said.strip_suffix(".0").unwrap_or(&said);
    match lang() {
        Lang::En | Lang::Ja => said.to_owned(),
        Lang::Es | Lang::PtBr => said.replace('.', ","),
    }
}

/// A day, as people of that language write it: «22 dic 2026».
pub fn date(unix_seconds: i64) -> String {
    format_date(unix_seconds, &[("dateStyle", "medium")])
}

pub fn date_time(unix_seconds: i64) -> String {
    format_date(
        unix_seconds,
        &[("dateStyle", "medium"), ("timeStyle", "short")],
    )
}

fn format_date(unix_seconds: i64, options: &[(&str, &str)]) -> String {
    let settings = js_sys::Object::new();
    for (name, value) in options {
        let _ = js_sys::Reflect::set(&settings, &(*name).into(), &(*value).into());
    }
    let when = js_sys::Date::new(&(unix_seconds as f64 * 1000.0).into());
    // `Intl` throws with a date that does not exist, and the number may come from a file.
    if when.get_time().is_nan() {
        return String::new();
    }
    let format =
        js_sys::Intl::DateTimeFormat::new(&js_sys::Array::of1(&lang().as_str().into()), &settings);
    format
        .format()
        .call1(&format, &when)
        .ok()
        .and_then(|text| text.as_string())
        .unwrap_or_default()
}

/// «Yesterday», «3 days ago»… and the date from a month on.
pub fn ago(unix_seconds: i64) -> String {
    let seconds = (js_sys::Date::now() / 1000.0) as i64 - unix_seconds;
    let (amount, unit) = match seconds {
        i64::MIN..60 => return t("common.just_now"),
        60..3_600 => (seconds / 60, "minute"),
        3_600..86_400 => (seconds / 3_600, "hour"),
        86_400..2_592_000 => (seconds / 86_400, "day"),
        _ => return date(unix_seconds),
    };
    let options = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&options, &"numeric".into(), &"auto".into());
    let format = js_sys::Intl::RelativeTimeFormat::new(
        &js_sys::Array::of1(&lang().as_str().into()),
        &options,
    );
    format.format(-(amount as f64), unit).into()
}

/// `a, b and c`.
pub fn list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => tf(
            "common.list_and",
            &[
                ("first", &first.join(&t("common.list_comma"))),
                ("last", last),
            ],
        ),
    }
}

// ── Names of things ─────────────────────────────────────────────────────────────────────────────────────

pub fn kind(kind: ItemKind) -> String {
    t(&format!("common.kind.{kind}"))
}

pub fn kinds(kind: ItemKind) -> String {
    t(&format!("common.kinds.{kind}"))
}

/// What a kind is, in one line, for people who see the word for the first time.
pub fn kind_help(kind: ItemKind) -> String {
    t(&format!("common.kind_help.{kind}"))
}

pub fn level(level: Level) -> String {
    t(&format!("common.level.{level}"))
}

/// The name of a category. One that the program does not know is shown as it is written, without hyphens.
pub fn category(id: &str) -> String {
    maybe(&format!("common.category.{id}")).unwrap_or_else(|| {
        let text = id.replace(['-', '_'], " ");
        let mut letters = text.chars();
        letters
            .next()
            .map(|first| first.to_uppercase().chain(letters).collect())
            .unwrap_or_default()
    })
}

/// A language, by the name its speakers give it.
pub fn lang_name(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "English",
        Lang::Es => "Español",
        Lang::PtBr => "Português (Brasil)",
        Lang::Ja => "日本語",
    }
}

pub fn permission(id: PermissionId) -> String {
    t(&format!("item.permission.{id}"))
}

pub fn library_kind(kind: LibraryKind) -> String {
    t(match kind {
        LibraryKind::Personal => "library.kind_personal",
        LibraryKind::Local => "library.kind_local",
        LibraryKind::Community => "library.kind_community",
        LibraryKind::Shared => "library.kind_shared",
    })
}

/// «My library» and «Community» are called as the language says; the rest, as their owner did, with who that is if the
/// person has not said that they trust them.
pub fn library_name(library: &app_shared::LibraryInfo) -> String {
    match library.kind {
        LibraryKind::Personal => t("library.mine"),
        LibraryKind::Community => t("library.community"),
        _ => library.said_name(),
    }
}

/// Each language has its own words for the one of the community. The rest say what their owner wrote.
pub fn library_description(library: &app_shared::LibraryInfo) -> String {
    match library.kind {
        LibraryKind::Community => t("library.community_text"),
        _ => library.description.clone(),
    }
}

pub fn role(role: Role) -> String {
    t(match role {
        Role::Read => "sharing.role_read",
        Role::Write => "sharing.role_write",
        Role::Admin => "sharing.role_admin",
    })
}

pub fn visibility(visibility: Visibility) -> String {
    t(match visibility {
        Visibility::Private => "sharing.private",
        Visibility::Public => "sharing.public",
    })
}

/// A country by its ISO code, as the system calls it in that language. What is not a code is shown as it is.
pub fn country(code: &str) -> String {
    // `Intl` throws with a code of another shape, and the code comes from a file.
    if !library_core::categories::is_country(code) {
        return code.to_owned();
    }
    let options = js_sys::Intl::DisplayNamesOptions::new();
    options.set_type(js_sys::Intl::DisplayNamesType::Region);
    let names =
        js_sys::Intl::DisplayNames::new(&js_sys::Array::of1(&lang().as_str().into()), &options);
    names.of(code).map_or_else(|| code.to_owned(), String::from)
}

/// What happened and what to do, for a failure of the program: the general sentence of its code or, if it has one, that
/// of its reason (see [`crate::failure`]).
pub fn error(error: &ApiError) -> String {
    crate::failure::sentence(error)
}

/// What the automatic checks found, in one sentence. Its values are `{a}`, `{b}`, all of them (`{values}`) or all but
/// the first (`{rest}`); those that are a word of the program are said in the language of the interface.
pub fn finding(finding: &Finding) -> String {
    let said: Vec<String> = finding
        .values
        .iter()
        .map(|value| check_value(value))
        .collect();
    let at = |place: usize| said.get(place).cloned().unwrap_or_default();
    let (first, second, values) = (at(0), at(1), list(&said));
    let rest = list(said.get(1..).unwrap_or_default());
    let args: [(&str, &dyn Display); 4] = [
        ("a", &first),
        ("b", &second),
        ("values", &values),
        ("rest", &rest),
    ];
    match maybe(&format!("checks.{}", finding.code)) {
        Some(text) => put(&text, &args),
        None => tf("checks.unknown", &[("code", &finding.code)]),
    }
}

/// Where in the item a check found it: «In the title», «In the file “notes.md”». `None` if it is about all of it.
pub fn place(field: &str) -> Option<String> {
    // The files that go with a skill are named as they are.
    if field.contains('.') || field.contains('/') {
        return Some(tf("checks.place.file", &[("file", &field)]));
    }
    let name = match field {
        "file" => return None,
        "country" | "category" | "level" | "license" | "type" => "details",
        other => other,
    };
    maybe(&format!("checks.place.{name}"))
}

/// Two sentences, one after the other.
pub fn both(first: &str, second: &str) -> String {
    format!("{first}{}{second}", gap())
}

/// What goes between a sentence and the next one, or the link that goes on with it. Japanese leaves no space there.
pub fn gap() -> &'static str {
    if lang() == Lang::Ja { "" } else { " " }
}

/// Something and what is said of it: «You: beginner».
pub fn pair(name: &str, value: &str) -> String {
    let colon = if lang() == Lang::Ja { "：" } else { ": " };
    format!("{name}{colon}{value}")
}

/// Why a file was left out: one of [`app_shared::SKIP_REASONS`].
pub fn skip_reason(reason: &str) -> String {
    maybe(&format!("common.skip_{reason}")).unwrap_or_else(|| t("common.skip_unreadable"))
}

fn check_value(value: &str) -> String {
    maybe(&format!("checks.value.{value}"))
        .or_else(|| maybe(&format!("item.permission.{value}")))
        .unwrap_or_else(|| value.to_owned())
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::Path;

    use app_shared::ErrorCode;

    use super::*;

    /// The key of a plural and its form. `checks.value.other` is one of the kinds of hidden letters.
    fn plural_form(key: &str) -> Option<(&str, &str)> {
        key.rsplit_once('.')
            .filter(|(stem, form)| ["one", "other"].contains(form) && *stem != "checks.value")
    }

    /// The keys of a language with their placeholders. The forms of a plural count as one key.
    fn shape(lang: Lang) -> BTreeMap<String, BTreeSet<String>> {
        let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (key, text) in table(lang) {
            let plural = plural_form(key);
            let key = plural.map_or(key.as_str(), |(stem, _)| stem);
            let mut holes: BTreeSet<String> = text
                .split('{')
                .skip(1)
                .filter_map(|rest| rest.split_once('}'))
                .map(|(name, _)| name.to_owned())
                .collect();
            if plural.is_some() {
                holes.insert("n".into()); // «one item» may leave the number out
            }
            out.entry(key.to_owned()).or_default().extend(holes);
        }
        out
    }

    fn error_codes() -> Vec<ErrorCode> {
        use ErrorCode::*;
        let all = vec![
            BadRequest,
            NotAllowed,
            NotFound,
            AlreadyExists,
            Invalid,
            SecretFound,
            ChangedMeanwhile,
            ReadOnlyLibrary,
            Offline,
            NoConnection,
            RemoteFailed,
            NotSignedIn,
            SignInAgain,
            NoAccess,
            RateLimited,
            BadAddress,
            BadLibrary,
            TooBig,
            WrongPassword,
            NoKeychain,
            DiskFailed,
            Unsupported,
            Internal,
        ];
        // A new code does not compile here until somebody adds it to the list above.
        for code in &all {
            match code {
                BadRequest | NotAllowed | NotFound | AlreadyExists | Invalid | SecretFound
                | ChangedMeanwhile | ReadOnlyLibrary | Offline | NoConnection | RemoteFailed
                | NotSignedIn | SignInAgain | NoAccess | RateLimited | BadAddress | BadLibrary
                | TooBig | WrongPassword | NoKeychain | DiskFailed | Unsupported | Internal => {}
            }
        }
        all
    }

    #[test]
    fn every_file_is_valid_and_not_empty() {
        for (area, texts) in AREAS {
            for (lang, text) in Lang::ALL.iter().zip(texts) {
                let value: Value = serde_json::from_str(text)
                    .unwrap_or_else(|e| panic!("{lang}/{area}.json: {e}"));
                assert!(
                    value.as_object().is_some_and(|o| !o.is_empty()),
                    "{lang}/{area}.json is empty"
                );
            }
        }
        assert_eq!(
            Lang::ALL.iter().map(|l| at(*l)).collect::<Vec<_>>(),
            [0, 1, 2, 3]
        );
    }

    #[test]
    fn japanese_joins_without_spaces() {
        assert_eq!(both("One.", "Two."), "One. Two.");
        assert_eq!(pair("You", "beginner"), "You: beginner");
        use_lang(Lang::Ja);
        assert_eq!(both("一。", "二。"), "一。二。");
        assert_eq!(pair("あなた", "初級"), "あなた：初級");
        use_lang(Lang::En);
    }

    /// The second one would take the place of the first without a word.
    #[test]
    fn no_key_is_written_twice() {
        for (area, texts) in AREAS {
            for (lang, text) in Lang::ALL.iter().zip(texts) {
                let mut inside: Vec<&str> = Vec::new();
                let mut seen = std::collections::HashSet::new();
                for line in text.lines() {
                    let key = line.trim_start();
                    let depth = (line.len() - key.len()) / 2;
                    let Some((key, _)) = key.strip_prefix('"').and_then(|k| k.split_once("\": "))
                    else {
                        continue;
                    };
                    inside.truncate(depth.saturating_sub(1));
                    inside.push(key);
                    assert!(
                        seen.insert(inside.join(".")),
                        "{lang}/{area}.json: «{}» is there twice",
                        inside.join(".")
                    );
                }
            }
        }
    }

    #[test]
    fn the_four_languages_have_the_same_keys_and_placeholders() {
        let english = shape(Lang::En);
        for lang in Lang::ALL {
            let other = shape(*lang);
            let missing: Vec<_> = english.keys().filter(|k| !other.contains_key(*k)).collect();
            let extra: Vec<_> = other.keys().filter(|k| !english.contains_key(*k)).collect();
            assert!(
                missing.is_empty() && extra.is_empty(),
                "{lang}: missing {missing:?}, not in English {extra:?}"
            );
            for (key, holes) in &english {
                assert_eq!(holes, &other[key], "{lang}: placeholders of {key}");
            }
        }
    }

    #[test]
    fn plurals_have_the_forms_their_language_needs() {
        for lang in Lang::ALL {
            for (stem, _) in table(*lang).keys().filter_map(|key| plural_form(key)) {
                let has = |form: &str| table(*lang).contains_key(&format!("{stem}.{form}"));
                assert_eq!(
                    (has("one"), has("other")),
                    (*lang != Lang::Ja, true),
                    "{lang}: «one» and «other» of {stem}"
                );
            }
        }
        assert_eq!(
            (
                plural(Lang::PtBr, 0),
                plural(Lang::Es, 0),
                plural(Lang::Ja, 1)
            ),
            ("one", "other", "other")
        );
    }

    #[test]
    fn every_code_of_the_program_has_a_sentence() {
        for lang in Lang::ALL {
            let has = |key: String| {
                assert!(
                    table(*lang).get(&key).is_some_and(|t| !t.trim().is_empty()),
                    "{lang}: {key}"
                )
            };
            error_codes()
                .into_iter()
                .for_each(|c| has(format!("errors.{}", crate::failure::word(c))));
            library_core::checks::CODES
                .iter()
                .for_each(|c| has(format!("checks.{c}")));
            let kinds = [
                library_core::safety::hidden::KINDS,
                library_core::safety::personal::KINDS,
            ]
            .concat();
            kinds.iter().for_each(|k| has(format!("checks.value.{k}")));
            app_shared::SKIP_REASONS
                .iter()
                .for_each(|r| has(format!("common.skip_{r}")));
            library_core::categories::CATEGORIES
                .iter()
                .for_each(|c| has(format!("common.category.{c}")));
            for kind in ItemKind::ALL {
                has(format!("common.kind.{kind}"));
                has(format!("common.kinds.{kind}"));
                has(format!("common.kind_help.{kind}"));
            }
            Level::ALL
                .iter()
                .for_each(|l| has(format!("common.level.{l}")));
            PermissionId::ALL
                .iter()
                .for_each(|p| has(format!("item.permission.{p}")));
            crate::theme::built_in_themes()
                .iter()
                .for_each(|t| has(format!("settings.theme_{}", t.id)));
            crate::theme::BACKGROUNDS
                .iter()
                .for_each(|b| has(format!("settings.background_{b}")));
            crate::theme::ACCENTS
                .iter()
                .for_each(|(a, _)| has(format!("settings.accent_{a}")));
        }
    }

    /// Words of Git that nobody has to know, unless they are inside «Technical details» (keys with `technical`).
    #[test]
    fn no_word_of_git_reaches_the_interface() {
        let forbidden = [
            "repositor",
            "commit",
            "push",
            "pull request",
            " pull ",
            "merge",
            "fork",
            "リポジトリ",
            "コミット",
            "プッシュ",
            "プルリク",
            "マージ",
            "フォーク",
        ];
        for lang in Lang::ALL {
            for (key, text) in table(*lang) {
                let text = format!(" {} ", text.to_lowercase());
                let found = forbidden.iter().find(|w| text.contains(*w));
                assert!(
                    found.is_none() || key.contains("technical"),
                    "{lang}: {key} says {found:?}: {text}"
                );
            }
        }
    }

    #[test]
    fn sentences_use_real_typography() {
        for lang in Lang::ALL {
            for (key, text) in table(*lang) {
                assert!(
                    !text.contains("..."),
                    "{lang}: {key}: use … instead of three dots"
                );
                assert!(!text.contains('"'), "{lang}: {key}: use « », “ ” or 「 」");
                assert!(
                    text.trim() == text || key == "common.list_comma",
                    "{lang}: {key} has blank space around it"
                );
            }
        }
    }

    /// Every key written in the code exists. Keys made with `format!` are covered by the test of the codes.
    #[test]
    fn every_key_used_in_the_code_exists() {
        fn visit(folder: &Path, seen: &mut Vec<(String, String)>) {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    visit(&path, seen);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    let text = text.split("#[cfg(test)]").next().unwrap_or_default();
                    // Any literal that looks like a key: also those chosen with `match` and passed on later.
                    for literal in text.split('"').skip(1).step_by(2) {
                        let area = literal.split('.').next().unwrap_or_default();
                        let plain = literal
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b));
                        if plain
                            && literal.contains('.')
                            && AREAS.iter().any(|(name, _)| *name == area)
                        {
                            seen.push((literal.to_owned(), path.display().to_string()));
                        }
                    }
                }
            }
        }
        let mut seen = Vec::new();
        visit(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut seen,
        );
        assert!(seen.len() > 50, "the search for keys found almost nothing");
        let english = shape(Lang::En);
        let missing: BTreeSet<_> = seen
            .iter()
            .filter(|(key, _)| !english.contains_key(key))
            .collect();
        assert!(missing.is_empty(), "keys without a sentence: {missing:#?}");
    }

    #[test]
    fn values_are_put_once_and_unknown_braces_stay() {
        let name = "{b}";
        assert_eq!(
            put("{a} and {b}, {c} {", &[("a", &name), ("b", &2)]),
            "{b} and 2, {c} {"
        );
        assert_eq!(put("日本{a}語", &[("a", &"x")]), "日本x語");
    }

    #[test]
    fn lists_and_numbers_follow_the_language() {
        use_lang(Lang::Es);
        assert_eq!(list(&["a".into(), "b".into(), "c".into()]), "a, b y c");
        assert_eq!(number(1234), "1234");
        assert_eq!(number(1_234_567), "1\u{a0}234\u{a0}567");
        assert_eq!(category("algo-raro"), "Algo raro");
        use_lang(Lang::Ja);
        assert_eq!(list(&["a".into(), "b".into()]), "aとb");
        assert_eq!(number(12_345), "12,345");
        use_lang(Lang::En);
        assert_eq!(list(&["a".into()]), "a");
    }

    #[test]
    fn what_the_checks_found_is_said_in_the_language() {
        use_lang(Lang::Es);
        let found = |code: &str, values: &[&str]| {
            finding(&Finding {
                code: code.into(),
                severity: app_shared::Severity::Warning,
                field: None,
                excerpt: None,
                values: values.iter().map(|v| (*v).to_owned()).collect(),
                blocks_sharing: false,
                more: 0,
            })
        };
        assert!(found("hidden_letters", &["12", "tags", "zero_width"]).contains("lee: 12 ("));
        assert!(
            found("hidden_letters", &["12", "tags", "zero_width"])
                .contains("marcas que no se dibujan y letras sin ancho")
        );
        assert!(found("undeclared_permission", &["internet"]).ends_with("Entra en internet."));
        // Whatever comes from a file is only text.
        assert!(found("category_unknown", &["{b}"]).contains("«{b}»"));
        assert!(found("nobody_knows", &[]).contains("nobody_knows"));
    }

    #[test]
    fn the_place_of_a_finding_is_said() {
        use_lang(Lang::Es);
        assert_eq!(place("title").as_deref(), Some("En el título"));
        assert_eq!(
            place("notas/ayuda.md").as_deref(),
            Some("En el archivo «notas/ayuda.md»")
        );
        assert_eq!(
            place("file_name").as_deref(),
            Some("En el nombre de un archivo")
        );
        assert_eq!(place("score"), None);
        assert_eq!(place("file"), None);
    }

    /// A check that no longer exists does not leave its sentence behind.
    #[test]
    fn no_sentence_of_the_checks_is_left_over() {
        let left: Vec<_> = table(Lang::En)
            .keys()
            .filter_map(|key| key.strip_prefix("checks."))
            .filter(|key| !["value.", "place."].iter().any(|p| key.starts_with(p)))
            .filter(|key| *key != "unknown" && !library_core::checks::CODES.contains(key))
            .collect();
        assert!(left.is_empty(), "checks that do not exist: {left:?}");
    }

    #[test]
    fn a_wrong_field_says_which_one() {
        use_lang(Lang::En);
        let general = error(&ErrorCode::Invalid.into());
        let title = error(&ApiError::new(ErrorCode::Invalid).field("title"));
        assert_ne!(general, title);
        assert_eq!(
            error(&ApiError::new(ErrorCode::Invalid).field("nobody_knows")),
            general
        );
    }
}
