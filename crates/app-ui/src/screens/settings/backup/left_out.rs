//! What a backup could not keep or bring back: by library, each file with its reason.

use app_shared::LeftOut;
use leptos::prelude::*;

use crate::i18n::{self, t, tn};
use crate::parts::Fold;

/// A library and what is missing of it.
#[derive(Clone, Debug, Default, PartialEq)]
struct Shelf {
    /// Empty: it is of the program itself.
    library: String,
    /// The path and the reason.
    files: Vec<(String, String)>,
}

/// How many are not named one by one: the last line of the list, whose path is a number.
fn more(one: &LeftOut) -> Option<u32> {
    (one.library.is_empty() && one.file.reason == "too_many")
        .then(|| one.file.path.parse().ok())
        .flatten()
}

pub fn amount(left_out: &[LeftOut]) -> u32 {
    left_out.iter().map(|one| more(one).unwrap_or(1)).sum()
}

fn by_library(left_out: Vec<LeftOut>) -> (Vec<Shelf>, u32) {
    let mut shelves: Vec<Shelf> = Vec::new();
    let mut unnamed = 0;
    for one in left_out {
        if let Some(n) = more(&one) {
            unnamed += n;
            continue;
        }
        let file = (one.file.path, one.file.reason);
        match shelves.iter_mut().find(|s| s.library == one.library) {
            Some(shelf) => shelf.files.push(file),
            None => shelves.push(Shelf {
                library: one.library,
                files: vec![file],
            }),
        }
    }
    (shelves, unnamed)
}

// In two pieces: whole, it would look like the key of a sentence.
const SETTINGS: &str = concat!("settings", ".json");

/// What to call it: the program says the folder of a library when it is all of it, and its own files by their names.
fn name(library: &str, path: &str) -> Option<&'static str> {
    let folder = path == "personal" || path.starts_with("lib-");
    match path {
        SETTINGS if library.is_empty() => Some("settings.backup_settings"),
        "background.jpg" if library.is_empty() => Some("settings.backup_picture"),
        _ if folder && !path.contains(['/', '.']) => Some("settings.backup_whole"),
        _ => None,
    }
}

/// Folded: whoever wants to know more opens it.
#[component]
pub fn LeftOutList(
    left_out: Vec<LeftOut>,
    /// The keys of its title, with an amount, and of what is said before the list.
    title: &'static str,
    text: &'static str,
) -> impl IntoView {
    let all = amount(&left_out);
    let (shelves, unnamed) = by_library(left_out);
    (all > 0).then(|| {
        view! {
            <Fold title=tn(title, all)>
                <p class="muted">{t(text)}</p>
                {shelves
                    .into_iter()
                    .map(|shelf| {
                        let library = if shelf.library.is_empty() {
                            t("settings.backup_of_program")
                        } else {
                            shelf.library.clone()
                        };
                        let files = shelf.files.into_iter().map(|(path, reason)| {
                            let known = name(&shelf.library, &path);
                            let translate = if known.is_some() { "yes" } else { "no" };
                            view! {
                                <li>
                                    <span class="backup-file" translate=translate>
                                        {known.map_or(path, t)}
                                    </span>
                                    <span class="muted">{i18n::skip_reason(&reason)}</span>
                                </li>
                            }
                        }).collect_view();
                        view! {
                            <section class="backup-left">
                                <h3>{library}</h3>
                                <ul>{files}</ul>
                            </section>
                        }
                    })
                    .collect_view()}
                {(unnamed > 0).then(|| view! { <p class="muted">{tn("settings.backup_more", unnamed)}</p> })}
            </Fold>
        }
    })
}

#[cfg(test)]
mod tests {
    use app_shared::SkippedFile;

    use super::*;

    fn left(library: &str, path: &str, reason: &str) -> LeftOut {
        LeftOut {
            library: library.into(),
            file: SkippedFile {
                path: path.into(),
                reason: reason.into(),
            },
        }
    }

    #[test]
    fn they_are_told_by_library_and_the_last_line_is_an_amount() {
        let all = vec![
            left("Work", "a.md", "not_text"),
            left("", "background.jpg", "too_big"),
            left("Work", "b.md", "link"),
            // In a library, the number is of its files: it is one more line.
            left("Work", "50000", "too_many"),
            left("", "7", "too_many"),
        ];
        assert_eq!(amount(&all), 11);
        let (shelves, unnamed) = by_library(all);
        assert_eq!(unnamed, 7);
        let shape: Vec<(&str, usize)> = shelves
            .iter()
            .map(|s| (s.library.as_str(), s.files.len()))
            .collect();
        assert_eq!(shape, [("Work", 3), ("", 1)]);
    }

    #[test]
    fn a_whole_library_and_what_is_of_the_program_have_names_for_people() {
        assert_eq!(
            name("Work", "lib-0123456789abcdef"),
            Some("settings.backup_whole")
        );
        assert_eq!(name("Mía", "personal"), Some("settings.backup_whole"));
        assert_eq!(name("Work", "lib-notes/a.md"), None);
        assert_eq!(name("Work", SETTINGS), None);
        assert_eq!(name("", SETTINGS), Some("settings.backup_settings"));
    }
}
