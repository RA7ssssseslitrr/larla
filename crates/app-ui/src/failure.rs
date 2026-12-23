//! Every reason that the program can give for a failure, and the way out that each one has.
//!
//! The program answers a code and, when that is not enough, a `field` that says which case it is. The sentences are in
//! `errors.json`: `field.<field>` for what is wrong in what somebody wrote and `why.<code>.<field>` for the rest.

use app_shared::{ApiError, ErrorCode};

use crate::i18n::{self, t};

/// The folder of a library cannot be opened. It can come with any code, and what the person has to know is this.
const FOLDER: &str = "folder";

/// Things that nobody writes or chooses. If one is wrong, the mistake belongs to the program: «look over what you
/// wrote» would send the person after something that is not there.
pub const OF_THE_PROGRAM: &[&str] = &[
    "branch", "color", "commit", "file", "format", "owner", "path", "text", "type", "version",
];

/// What happened and what to do about it.
pub fn sentence(error: &ApiError) -> String {
    let field = error.field.as_deref();
    if field == Some(FOLDER) {
        return t("errors.folder");
    }
    if is_a_library(error) {
        return t("errors.left_library");
    }
    if let Some(text) = field.and_then(|field| i18n::maybe(&key(error.code, field))) {
        return text;
    }
    if error.code == ErrorCode::Invalid && field.is_some_and(|f| OF_THE_PROGRAM.contains(&f)) {
        return t("errors.internal");
    }
    t(&format!("errors.{}", word(error.code)))
}

fn key(code: ErrorCode, field: &str) -> String {
    match code {
        ErrorCode::Invalid => format!("errors.field.{field}"),
        _ => format!("errors.why.{}.{field}", word(code)),
    }
}

/// The name of the code, as `serde` writes it: the key of its sentence.
pub(crate) fn word(code: ErrorCode) -> String {
    serde_json::to_value(code)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// What the person can do about a failure from where they are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Remedy {
    Retry,
    SignIn,
    GoOnline,
    /// A newer version of the program can do it.
    Update,
    /// A text that should not be there can still be at this address, and it is deleted there.
    Open(String),
    /// A library that was being shared for the first time may be at this address. Nobody has to delete it: its page in
    /// the program tries again.
    See(String),
    /// Trying the same again would end the same way: the sentence says what to do.
    Nothing,
}

pub fn remedy(error: &ApiError) -> Remedy {
    use ErrorCode::*;
    let field = error.field.as_deref();
    match error.code {
        NotSignedIn | SignInAgain => Remedy::SignIn,
        // Adding the permission is done where the person signs in.
        NoAccess if field == Some("permission") => Remedy::SignIn,
        // It will not be there the next time.
        NotFound if matches!(field, Some("library" | "invitation")) => Remedy::Nothing,
        Offline => Remedy::GoOnline,
        BadLibrary if field == Some("newer") => Remedy::Update,
        _ if field == Some("left_behind") => match left_behind(error) {
            Some(page) if is_a_library(error) => Remedy::See(page),
            Some(page) => Remedy::Open(page),
            None => Remedy::Nothing,
        },
        _ if field == Some(FOLDER) => Remedy::Nothing,
        BadAddress if field == Some("link") => Remedy::Nothing,
        NoAccess | Unsupported | NotAllowed | AlreadyExists | SecretFound | TooBig => {
            Remedy::Nothing
        }
        _ => Remedy::Retry,
    }
}

/// Between the address of a copy and the name of a proposal in it.
const PROPOSAL: &str = "/tree/proposal/";

/// What can still be there is a whole library that was being shared, and not the text of a proposal: only the address
/// tells them apart.
fn is_a_library(error: &ApiError) -> bool {
    error.field.as_deref() == Some("left_behind")
        && (error.detail.as_deref())
            .is_some_and(|place| place.starts_with("https://") && !place.contains(PROPOSAL))
}

/// The page on the internet where the text of a proposal that failed can still be. The program answers the address of
/// the text; the page with the button to delete it is the one that lists them, and there it asks only for this one: the
/// others can be proposals that still wait.
fn left_behind(error: &ApiError) -> Option<String> {
    let place = error.detail.as_deref()?;
    if !place.starts_with("https://") {
        return None;
    }
    Some(match place.split_once(PROPOSAL) {
        Some((copy, name)) => format!("{copy}/branches/all?query=proposal%2F{name}"),
        None => place.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    use app_shared::TOLD_APART;
    use library_core::Lang;

    use super::*;

    /// The ones that have their own sentence, besides [`TOLD_APART`]: the fields of the forms, and what only the
    /// interface knows because it knows what was being done. A new one in the program does not pass the tests until it is
    /// in one of the two lists.
    const REASONS: &[(ErrorCode, &str)] = &[
        (ErrorCode::NoAccess, "library"),
        (ErrorCode::NoAccess, "elsewhere"),
        (ErrorCode::ChangedMeanwhile, "sync"),
        (ErrorCode::BadAddress, "link"),
        (ErrorCode::TooBig, "library"),
        (ErrorCode::Invalid, "title"),
        (ErrorCode::Invalid, "body"),
        (ErrorCode::Invalid, "details"),
        (ErrorCode::Invalid, "country"),
        (ErrorCode::Invalid, "link"),
        (ErrorCode::Invalid, "permissions"),
        (ErrorCode::Invalid, "name"),
        (ErrorCode::Invalid, "description"),
        (ErrorCode::Invalid, "items"),
        (ErrorCode::Invalid, "entries"),
        (ErrorCode::Invalid, "login"),
        (ErrorCode::Invalid, "token"),
        (ErrorCode::Invalid, "password"),
        (ErrorCode::Invalid, "role"),
        (ErrorCode::Invalid, "repository"),
        (ErrorCode::Invalid, "organization"),
        (ErrorCode::Invalid, "ai"),
        (ErrorCode::Invalid, "theme"),
        (ErrorCode::Invalid, "picture"),
        (ErrorCode::Invalid, "shortcuts.quick_window"),
    ];

    fn reasons() -> impl Iterator<Item = &'static (ErrorCode, &'static str)> {
        TOLD_APART.iter().chain(REASONS)
    }

    fn failure(code: ErrorCode, field: &str) -> ApiError {
        ApiError::new(code).field(field)
    }

    #[test]
    fn every_reason_has_a_sentence_in_the_four_languages() {
        for lang in Lang::ALL {
            for (code, field) in reasons() {
                let key = key(*code, field);
                let text = i18n::exactly(*lang, &key).unwrap_or_default();
                assert!(!text.trim().is_empty(), "{lang}: {key}");
                assert_ne!(
                    i18n::exactly(*lang, &format!("errors.{}", word(*code))),
                    Some(text),
                    "{lang}: {key} says nothing more than the general one"
                );
            }
        }
    }

    #[test]
    fn a_reason_is_said_and_an_unknown_one_says_the_general() {
        i18n::use_lang(Lang::Es);
        let general = sentence(&ErrorCode::NotAllowed.into());
        assert_ne!(sentence(&failure(ErrorCode::NotAllowed, "by_ai")), general);
        assert_eq!(sentence(&failure(ErrorCode::NotAllowed, "new")), general);
        // Nobody wrote it: they are not told to look over what they wrote.
        assert_eq!(
            sentence(&failure(ErrorCode::Invalid, "branch")),
            t("errors.internal")
        );
    }

    #[test]
    fn each_failure_has_the_way_out_that_helps() {
        assert_eq!(remedy(&ErrorCode::SignInAgain.into()), Remedy::SignIn);
        assert_eq!(remedy(&ErrorCode::Offline.into()), Remedy::GoOnline);
        assert_eq!(remedy(&ErrorCode::NoConnection.into()), Remedy::Retry);
        assert_eq!(remedy(&ErrorCode::NoAccess.into()), Remedy::Nothing);
        let lacks = failure(ErrorCode::NoAccess, "permission");
        assert_eq!(remedy(&lacks), Remedy::SignIn);
        for field in ["library", "invitation"] {
            let gone = failure(ErrorCode::NotFound, field);
            assert_eq!(remedy(&gone), Remedy::Nothing);
        }
        assert_eq!(remedy(&ErrorCode::SecretFound.into()), Remedy::Nothing);
        let of = |field| remedy(&failure(ErrorCode::BadLibrary, field));
        assert_eq!(
            (of("newer"), of("folder")),
            (Remedy::Update, Remedy::Nothing)
        );
    }

    #[test]
    fn what_was_left_behind_leads_to_where_it_is_deleted() {
        let left =
            |detail: &str| remedy(&failure(ErrorCode::RemoteFailed, "left_behind").detail(detail));
        assert_eq!(
            left("https://github.com/ana/prompts/tree/proposal/1f2e3d4c5b6a"),
            Remedy::Open(
                "https://github.com/ana/prompts/branches/all?query=proposal%2F1f2e3d4c5b6a".into()
            )
        );
        // A library is not deleted, and it has its own words.
        let library = "https://github.com/ana/recetas";
        assert_eq!(left(library), Remedy::See(library.into()));
        let said = |detail: &str| {
            sentence(&failure(ErrorCode::RemoteFailed, "left_behind").detail(detail))
        };
        assert_ne!(
            said(library),
            said("https://github.com/ana/prompts/tree/proposal/1f2e")
        );
        // Only an address is something to open.
        assert_eq!(left("proposal/1f2e3d4c5b6a"), Remedy::Nothing);
        assert_eq!(remedy(&ErrorCode::RemoteFailed.into()), Remedy::Retry);
    }

    // ── What the sources of the program say ──

    /// Files where the field comes in a variable, with how many times. Their values are in calls that are also searched
    /// here (`invalid("…")`, `without_keys("…"`) or in [`IN_VARIABLES`].
    const COMPUTED: &[(&str, usize)] = &[
        ("app-service/src/error.rs", 1),
        ("app-service/src/leaving.rs", 1),
        ("app-service/src/look.rs", 1),
        ("app-service/src/sharing.rs", 1),
    ];

    /// The ones that the interface itself adds, because only it knows what was being done.
    const OF_THE_INTERFACE: &[(ErrorCode, &str)] = &[
        (ErrorCode::NoAccess, "library"),
        (ErrorCode::NoAccess, "elsewhere"),
        (ErrorCode::ChangedMeanwhile, "sync"),
        (ErrorCode::BadAddress, "link"),
        (ErrorCode::TooBig, "library"),
    ];

    /// `same_place` of sharing.rs and `change_settings` of look.rs.
    const IN_VARIABLES: &[(ErrorCode, &str)] = &[
        (ErrorCode::NotAllowed, "another_library"),
        (ErrorCode::NotAllowed, "now_public"),
        (ErrorCode::NotAllowed, "now_organization"),
        (ErrorCode::DiskFailed, "offline"),
        (ErrorCode::Internal, "offline"),
    ];

    fn sources() -> Vec<(String, String)> {
        fn visit(folder: &Path, out: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    visit(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    out.push(path);
                }
            }
        }
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut files = Vec::new();
        for entry in std::fs::read_dir(crates).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            if name.starts_with("library-") || name == "app-service" || name == "app-desktop" {
                visit(&crates.join(name).join("src"), &mut files);
            }
        }
        files
            .into_iter()
            .map(|path| {
                let text = std::fs::read_to_string(&path).unwrap();
                let text = text.split("#[cfg(test)]").next().unwrap_or_default();
                let name = path.strip_prefix(crates).unwrap().display().to_string();
                (name.replace('\\', "/"), text.to_owned())
            })
            .collect()
    }

    /// The word after each `mark` up to the quote, with where the mark is. Only if `end` comes right after.
    fn quoted<'a>(text: &'a str, mark: &str, end: &str) -> Vec<(usize, &'a str)> {
        text.match_indices(mark)
            .filter_map(|(at, _)| {
                let (word, rest) = text[at + mark.len()..].split_once('"')?;
                rest.starts_with(end).then_some((at, word))
            })
            .collect()
    }

    #[test]
    fn every_reason_that_the_program_gives_is_in_the_list() {
        let mut given: BTreeSet<(String, String, String)> = BTreeSet::new();
        let mut computed = Vec::new();
        for (file, text) in sources() {
            let mut add = |code: &str, field: &str| {
                given.insert((code.to_owned(), field.to_owned(), file.clone()));
            };
            for (at, field) in quoted(&text, ".field(\"", ")") {
                let code = text[..at].rsplit("ErrorCode::").next().unwrap_or_default();
                let end = code
                    .find(|c: char| !c.is_ascii_alphanumeric())
                    .unwrap_or(code.len());
                add(&code[..end], field);
            }
            for mark in ["invalid(\"", "Invalid(\""] {
                quoted(&text, mark, ")")
                    .iter()
                    .for_each(|(_, field)| add("Invalid", field));
            }
            quoted(&text, "without_keys(\"", ",")
                .iter()
                .for_each(|(_, field)| add("SecretFound", field));
            // What a text has wrong: `error("title_empty", "title")`.
            if file == "library-core/src/checks.rs" {
                for (_, rest) in text
                    .match_indices("error(\"")
                    .map(|(at, m)| (at, &text[at + m.len()..]))
                {
                    if let Some(field) = rest.split('"').nth(2) {
                        add("Invalid", field);
                    }
                }
            }
            let unknown = text
                .match_indices(".field(")
                .filter(|(at, mark)| !text[at + mark.len()..].starts_with('"'))
                .count();
            if unknown > 0 {
                computed.push((file, unknown));
            }
        }
        computed.sort();
        let expected: Vec<_> = COMPUTED
            .iter()
            .map(|(f, n)| ((*f).to_owned(), *n))
            .collect();
        assert_eq!(computed, expected, "a field in a variable: add its values");
        assert!(given.len() > 40, "the search found almost nothing");

        let known = |code: &str, field: &str| {
            let is = |(c, f): &(ErrorCode, &str)| format!("{c:?}") == code && *f == field;
            reasons().any(is)
                || field == FOLDER
                || (code == "Invalid" && OF_THE_PROGRAM.contains(&field))
        };
        let missing: Vec<_> = given.iter().filter(|(c, f, _)| !known(c, f)).collect();
        assert!(
            missing.is_empty(),
            "reasons without a sentence: {missing:#?}"
        );

        // And the other way round: a sentence that nobody gives any more goes away.
        let is_given = |code: &str, field: &str| {
            given.iter().any(|(c, f, _)| c == code && f == field)
                || [IN_VARIABLES, OF_THE_INTERFACE]
                    .concat()
                    .iter()
                    .any(|(c, f)| format!("{c:?}") == code && *f == field)
        };
        let old: Vec<_> = reasons()
            .filter(|(c, f)| !is_given(&format!("{c:?}"), f))
            .collect();
        assert!(old.is_empty(), "nobody gives these reasons: {old:?}");
        let old: Vec<_> = OF_THE_PROGRAM
            .iter()
            .filter(|f| !is_given("Invalid", f))
            .collect();
        assert!(old.is_empty(), "nobody gives these reasons: {old:?}");
    }
}
