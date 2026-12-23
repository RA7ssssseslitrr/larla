//! What each notice says: what happened, whether something was lost and what can be done.

use app_shared::{LibraryInfo, Notice, NoticeKind};

use crate::i18n::{self, t, tf, tn, tnf};
use crate::icons::Icon;
use crate::keys;
use crate::nav::{Route, Section};

/// What is told in one notice.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub ids: Vec<String>,
    pub what: NoticeKind,
    library: Option<String>,
    /// The name of the library, the title, the amount or the keys that the program says.
    value: String,
    /// The folder, the file or the address that some of them also say.
    place: Option<String>,
    pub files: Vec<String>,
}

/// The files of the same library go in one notice. What needs the person goes first; the rest, as it happened.
pub fn together(notices: &[Notice]) -> Vec<Told> {
    let mut all: Vec<Told> = Vec::new();
    for notice in notices {
        let value = notice.values.first().cloned().unwrap_or_default();
        let second = notice.values.get(1).cloned();
        let (file, place) = match notice.what {
            NoticeKind::FileKeptBeside => (second, None),
            _ => (None, second),
        };
        let same = all.iter_mut().find(|t| {
            let of_the_same = t.library == notice.library && t.value == value;
            t.what == notice.what && of_the_same && file.is_some()
        });
        match same {
            Some(told) => {
                told.ids.push(notice.id.clone());
                told.files.extend(file);
            }
            None => all.push(Told {
                ids: vec![notice.id.clone()],
                what: notice.what,
                library: notice.library.clone(),
                value,
                place,
                files: file.into_iter().collect(),
            }),
        }
    }
    all.sort_by_key(|t| match t.what {
        NoticeKind::LibraryClosed | NoticeKind::LibraryEmptied => 0,
        NoticeKind::SettingsDamaged => 1,
        NoticeKind::ListDamaged => 2,
        NoticeKind::SessionNotErased => 3,
        NoticeKind::FileKeptBeside => 4,
        NoticeKind::NotUnderstood => 5,
        NoticeKind::LibraryRepaired => 6,
        NoticeKind::PageNotChanged => 7,
        NoticeKind::DescriptionNotChanged => 8,
        NoticeKind::QuickKeysDoNotWork => 9,
    });
    all
}

/// How many there are to read.
pub fn waiting(notices: &[Notice]) -> u32 {
    together(notices).len() as u32
}

/// The library that a notice is about. The ones of an earlier version only have its name, or its folder: if two have
/// that name, nobody knows which one it is.
fn library_of(told: &Told, all: &[LibraryInfo]) -> Option<LibraryInfo> {
    let id = told.library.as_ref().unwrap_or(&told.value);
    if let Some(one) = all.iter().find(|l| l.id == *id) {
        return Some(one.clone());
    }
    let mut named = all.iter().filter(|l| l.name == told.value);
    let one = named.next().filter(|_| told.library.is_none())?;
    named.next().is_none().then(|| one.clone())
}

#[derive(Clone, Debug, PartialEq)]
pub enum Next {
    See(Route, String),
    /// The folder of a library, by its id.
    Folder(String),
    /// A page on the internet.
    Page(String),
    /// The page of GitHub where the permission is taken away.
    Permission,
    Nothing,
}

/// What a notice says and what can be done about it.
pub struct Said {
    pub icon: Icon,
    pub title: String,
    pub text: String,
    pub next: Next,
}

/// `mac`: to name the keys as they are on the keyboard.
pub fn say(told: &Told, libraries: &[LibraryInfo], offline: bool, mac: bool) -> Said {
    let library = library_of(told, libraries);
    let name = library
        .as_ref()
        .map_or_else(|| told.value.clone(), i18n::library_name);
    let of_library = |key: &str| tf(key, &[("library", &name)]);
    let see = match &library {
        Some(l) => Next::See(Route::Library(l.id.clone()), t("home.notice.library_go")),
        None => Next::See(Route::Libraries, t("home.notice.list_go")),
    };
    let page = match told.place.as_ref().filter(|p| p.starts_with("https://")) {
        Some(address) => Next::Page(address.clone()),
        None => Next::Nothing,
    };
    match told.what {
        NoticeKind::SettingsDamaged => Said {
            icon: Icon::Settings,
            title: t("home.notice.settings_damaged"),
            text: t(if offline {
                "home.notice.settings_damaged_offline"
            } else {
                "home.notice.settings_damaged_text"
            }),
            next: Next::See(
                Route::Settings(Section::Privacy),
                t("home.notice.settings_damaged_go"),
            ),
        },
        NoticeKind::ListDamaged => {
            let next = Next::See(Route::Libraries, t("home.notice.list_go"));
            let (title, text) = match told.value.parse::<u32>() {
                Ok(n @ 1..) => (
                    tn("home.notice.list_found", n),
                    tn("home.notice.list_found_text", n),
                ),
                _ => (
                    t("home.notice.list_damaged"),
                    t("home.notice.list_damaged_text"),
                ),
            };
            Said {
                icon: Icon::Library,
                title,
                text,
                next,
            }
        }
        NoticeKind::LibraryRepaired => Said {
            icon: Icon::Versions,
            title: of_library("home.notice.repaired"),
            text: match &told.place {
                Some(folder) => i18n::both(
                    &t("home.notice.repaired_text"),
                    &tf("home.notice.repaired_kept", &[("folder", folder)]),
                ),
                None => t("home.notice.repaired_text"),
            },
            next: match (&told.place, library) {
                (Some(_), Some(library)) => Next::Folder(library.id),
                _ => see,
            },
        },
        NoticeKind::PageNotChanged => Said {
            icon: Icon::File,
            title: of_library("home.notice.page"),
            text: t("home.notice.page_text"),
            next: page,
        },
        NoticeKind::DescriptionNotChanged => Said {
            icon: Icon::File,
            title: of_library("home.notice.about"),
            text: t("home.notice.about_text"),
            next: page,
        },
        NoticeKind::LibraryClosed => Said {
            icon: Icon::Warning,
            title: of_library("home.notice.closed"),
            text: t("home.notice.closed_text"),
            next: see,
        },
        NoticeKind::LibraryEmptied => Said {
            icon: Icon::Warning,
            title: of_library("home.notice.emptied"),
            text: t("home.notice.emptied_text"),
            next: Next::See(
                Route::Settings(Section::Backup),
                t("home.notice.emptied_go"),
            ),
        },
        NoticeKind::FileKeptBeside => {
            let n = told.files.len() as u32;
            Said {
                icon: Icon::File,
                title: tnf("home.notice.beside", n, &[("library", &name)]),
                text: tn("home.notice.beside_text", n),
                next: library.map_or(Next::Nothing, |l| Next::Folder(l.id)),
            }
        }
        NoticeKind::NotUnderstood => Said {
            icon: Icon::File,
            title: tf("home.notice.broken", &[("title", &told.value)]),
            text: tf(
                "home.notice.broken_text",
                &[("file", &told.place.as_deref().unwrap_or_default())],
            ),
            next: library.map_or(Next::Nothing, |l| Next::Folder(l.id)),
        },
        NoticeKind::SessionNotErased => Said {
            icon: Icon::Key,
            title: t("home.notice.session"),
            text: t("home.notice.session_text"),
            next: Next::Permission,
        },
        NoticeKind::QuickKeysDoNotWork => Said {
            icon: Icon::Keyboard,
            title: tf(
                "home.notice.keys",
                &[("keys", &keys::said(&told.value, mac))],
            ),
            text: t("home.notice.keys_text"),
            next: Next::See(
                Route::Settings(Section::Shortcuts),
                t("settings.quick_keys_choose"),
            ),
        },
    }
}

#[cfg(test)]
mod tests {
    use app_shared::{LibraryKind, SyncState};

    use super::*;

    fn notice(id: &str, what: NoticeKind, values: &[&str]) -> Notice {
        Notice {
            id: id.into(),
            what,
            library: None,
            values: values.iter().map(|v| (*v).to_owned()).collect(),
        }
    }

    fn library(id: &str, name: &str) -> LibraryInfo {
        LibraryInfo {
            id: id.into(),
            name: name.into(),
            description: String::new(),
            kind: LibraryKind::Local,
            color: "#3b6fd4".into(),
            items: 0,
            can_edit: true,
            remote: None,
            sync: SyncState::LocalOnly,
            trusted: true,
            unsent: 0,
            shut: false,
            apart: 0,
        }
    }

    #[test]
    fn the_files_of_a_library_are_one_notice_and_what_is_serious_goes_first() {
        use NoticeKind::*;
        let told = together(&[
            notice("1", FileKeptBeside, &["Work", "prompts/a.en (2).md"]),
            notice("2", LibraryRepaired, &["Work"]),
            notice("3", FileKeptBeside, &["Home", "prompts/a.en (2).md"]),
            notice("4", FileKeptBeside, &["Work", "prompts/b.en (2).md"]),
            notice("5", LibraryClosed, &["Old"]),
            // Of another version of the program, or broken: it is still said.
            notice("6", FileKeptBeside, &[]),
        ]);
        let ids: Vec<Vec<&str>> = told
            .iter()
            .map(|t| t.ids.iter().map(String::as_str).collect())
            .collect();
        assert_eq!(
            ids,
            [vec!["5"], vec!["1", "4"], vec!["3"], vec!["6"], vec!["2"]]
        );
        assert_eq!(told[1].files.len(), 2);
    }

    #[test]
    fn its_id_leads_to_a_library_and_its_name_only_if_there_is_no_doubt() {
        let all = [
            library("personal", "Mi biblioteca"),
            library("lib-1", "Work"),
            library("lib-2", "Work"),
            library("lib-3", "Home"),
        ];
        let of = |notice: Notice| library_of(&together(&[notice])[0], &all).map(|l| l.id);
        let known = |id: &str, what| Notice {
            library: Some(id.into()),
            ..notice("1", what, &["Work"])
        };
        use NoticeKind::*;
        assert_eq!(of(known("lib-1", LibraryClosed)).as_deref(), Some("lib-1"));
        assert_eq!(of(known("lib-2", PageNotChanged)).as_deref(), Some("lib-2"));
        assert_eq!(of(known("lib-9", LibraryRepaired)), None);
        // Of an earlier version.
        let named = |name: &str, what| of(notice("1", what, &[name]));
        assert_eq!(
            named("personal", LibraryEmptied).as_deref(),
            Some("personal")
        );
        assert_eq!(named("Home", FileKeptBeside).as_deref(), Some("lib-3"));
        assert_eq!(named("Work", LibraryRepaired), None);
        assert_eq!(named("Gone", LibraryRepaired), None);
    }

    #[test]
    fn what_was_damaged_is_one_press_away() {
        let all = [library("lib-1", "Work")];
        let next = |values: &[&str]| {
            let repaired = Notice {
                library: Some("lib-1".into()),
                ..notice("1", NoticeKind::LibraryRepaired, values)
            };
            say(&together(&[repaired])[0], &all, false, false).next
        };
        let folder = next(&["Work", "versions.damaged"]);
        assert_eq!(folder, Next::Folder("lib-1".into()));
        assert!(matches!(next(&["Work"]), Next::See(Route::Library(_), _)));
    }

    #[test]
    fn every_kind_says_something_in_every_language() {
        use NoticeKind::*;
        for lang in library_core::Lang::ALL {
            i18n::use_lang(*lang);
            for (what, values) in [
                (SettingsDamaged, vec![]),
                (ListDamaged, vec!["0"]),
                (ListDamaged, vec!["2"]),
                (LibraryRepaired, vec!["Work"]),
                (LibraryRepaired, vec!["Work", "damaged-1"]),
                (PageNotChanged, vec!["Work", "https://a.example/b"]),
                (DescriptionNotChanged, vec!["Work"]),
                (LibraryClosed, vec!["Work"]),
                (LibraryEmptied, vec!["Work"]),
                (FileKeptBeside, vec!["Work", "a.md"]),
                (NotUnderstood, vec!["Bread", "prompts/bread.en.md"]),
                (SessionNotErased, vec![]),
                (QuickKeysDoNotWork, vec!["CmdOrCtrl+Shift+Space"]),
            ] {
                let told = together(&[notice("1", what, &values)]);
                for offline in [true, false] {
                    let said = say(&told[0], &[], offline, false);
                    for text in [said.title, said.text] {
                        assert!(!text.contains("home.") && !text.contains('{'), "{text}");
                    }
                }
            }
        }
    }
}
