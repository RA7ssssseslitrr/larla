//! Finds an option of the settings by its name or by another word that people use for it («wallpaper», «font»).

use leptos::prelude::*;

use crate::i18n::{maybe, t};
use crate::nav::Section;
use crate::state::app;

/// An option and where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    pub section: Section,
    /// The `data-setting` of its group or of its row. Its other words are in `settings.words.<id>`.
    pub id: &'static str,
    /// The key of its name, the same that is read beside it.
    pub label: &'static str,
}

const fn option(section: Section, id: &'static str, label: &'static str) -> Found {
    Found { section, id, label }
}

const OPTIONS: &[Found] = &[
    option(Section::Look, "mode", "settings.mode"),
    option(Section::Look, "theme", "settings.theme"),
    option(Section::Look, "own_theme", "settings.own_theme"),
    option(Section::Look, "accent", "settings.accent"),
    option(Section::Look, "background", "settings.background"),
    option(Section::Look, "font", "settings.font"),
    option(Section::Look, "text_size", "settings.text_size"),
    option(Section::Look, "density", "settings.density"),
    option(Section::Look, "corners", "settings.corners"),
    option(Section::Look, "motion", "settings.motion"),
    option(Section::Look, "look_reset", "settings.look_reset"),
    option(Section::Layout, "sidebar", "settings.sidebar"),
    option(Section::Layout, "home", "settings.home"),
    option(Section::Layout, "view", "settings.view"),
    option(Section::Layout, "kinds", "settings.kinds"),
    option(
        Section::Layout,
        "other_languages",
        "settings.other_languages",
    ),
    option(Section::General, "language", "settings.language"),
    option(Section::General, "author_name", "settings.author_name"),
    option(
        Section::General,
        "keep_in_background",
        "settings.keep_in_background",
    ),
    option(Section::General, "open_at_login", "settings.open_at_login"),
    option(
        Section::Shortcuts,
        "quick_window",
        "settings.shortcut_quick_window",
    ),
    option(Section::Shortcuts, "search", "settings.shortcut_search"),
    option(Section::Shortcuts, "new_item", "settings.shortcut_new_item"),
    option(Section::Shortcuts, "copy", "settings.shortcut_copy"),
    option(Section::Privacy, "offline", "settings.offline"),
    option(Section::Privacy, "sync", "settings.sync"),
    option(Section::Privacy, "check_updates", "settings.check_updates"),
    option(Section::Privacy, "remember", "settings.remember"),
    option(Section::Privacy, "forget", "settings.forget"),
    option(Section::Privacy, "leaves", "settings.leaves"),
    option(Section::Privacy, "folder", "settings.folder"),
    option(Section::Backup, "backup_save", "settings.backup_save"),
    option(Section::Backup, "backup_restore", "settings.backup_restore"),
    option(Section::About, "version", "settings.version"),
    option(Section::About, "help", "settings.help"),
    option(Section::About, "license", "settings.license"),
    option(Section::About, "see_welcome", "settings.see_welcome"),
    option(Section::About, "technical", "common.technical_details"),
];

/// The options for what the person wrote, the closest first. Those that this copy of the program does not have are not
/// offered.
pub fn find(wanted: &str) -> Vec<Found> {
    let updates = app()
        .info
        .with_untracked(|i| i.as_ref().is_some_and(|i| i.updates));
    let mut found: Vec<(u8, Found)> = OPTIONS
        .iter()
        .filter(|o| updates || o.id != "check_updates")
        .filter_map(|o| {
            let words = maybe(&format!("settings.words.{}", o.id)).unwrap_or_default();
            Some((closeness(wanted, &t(o.label), &words)?, *o))
        })
        .collect();
    found.sort_by_key(|(far, _)| *far);
    found.into_iter().map(|(_, o)| o).collect()
}

/// 0, its name starts like that; 1, its name says it; 2, its other words do. `None`: it is something else.
pub(crate) fn closeness(wanted: &str, name: &str, words: &str) -> Option<u8> {
    let (wanted, name, words) = (plain(wanted), plain(name), plain(words));
    let wanted = wanted.trim();
    if wanted.is_empty() {
        return None;
    }
    if name.starts_with(wanted) {
        return Some(0);
    }
    if wanted.split_whitespace().all(|w| name.contains(w)) {
        return Some(1);
    }
    let all = format!("{name} {words}");
    wanted
        .split_whitespace()
        .all(|w| all.contains(w))
        .then_some(2)
}

/// Without capitals or accents: «tamano» finds «Tamaño».
fn plain(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            '\u{3000}' => ' ',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use library_core::Lang;

    use super::*;
    use crate::i18n::use_lang;

    #[test]
    fn capitals_and_accents_do_not_matter() {
        assert_eq!(closeness("tamano", "Tamaño del texto", ""), Some(0));
        assert_eq!(closeness("TEXTO", "Tamaño del texto", ""), Some(1));
        assert_eq!(closeness("texto tamaño", "Tamaño del texto", ""), Some(1));
        assert_eq!(closeness("fuente", "Letra", "fuente, tipografía"), Some(2));
        assert_eq!(closeness("文字", "文字の大きさ", ""), Some(0));
    }

    #[test]
    fn what_is_something_else_is_not_found() {
        assert_eq!(closeness("", "Letra", ""), None);
        assert_eq!(closeness("   ", "Letra", ""), None);
        assert_eq!(closeness("letra roja", "Letra", "fuente"), None);
    }

    #[test]
    fn every_option_has_a_name_and_other_words_in_every_language() {
        for lang in Lang::ALL {
            use_lang(*lang);
            for option in OPTIONS {
                assert!(maybe(option.label).is_some(), "{lang}: {}", option.label);
                let words = maybe(&format!("settings.words.{}", option.id));
                assert!(
                    words.is_some_and(|w| !w.is_empty()),
                    "{lang}: {}",
                    option.id
                );
            }
        }
    }

    #[test]
    fn two_options_are_not_called_the_same() {
        for (n, one) in OPTIONS.iter().enumerate() {
            assert!(OPTIONS[n + 1..].iter().all(|o| o.id != one.id), "{one:?}");
        }
    }
}
