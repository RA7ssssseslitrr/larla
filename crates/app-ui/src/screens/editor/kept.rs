//! What is being written survives the program closing: it is kept in this computer, apart from the libraries, until it is
//! saved or thrown away.

use app_shared::{ItemDetail, ItemRef};
use leptos::prelude::window;
use library_core::{ItemKind, ItemPath, Lang};
use serde::{Deserialize, Serialize};

use super::form::Form;
use super::model::draft_of;
use crate::dom;
use crate::nav::Route;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    /// Unix seconds.
    pub at: i64,
    pub library: String,
    /// The fingerprint of what was open: if it is another one now, somebody changed it in between.
    pub expected: Option<String>,
    pub form: Form,
}

/// The place of each text: one for each item and language, and one for each kind of new item.
pub fn key(item: Option<&ItemRef>, kind: ItemKind, lang: Lang) -> String {
    match item {
        // The path of an item has no spaces, so the parts cannot be confused.
        Some(item) => format!("draft {} {} {lang}", item.library, item.path),
        None => format!("draft new {kind}"),
    }
}

/// What a text was being written for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Of {
    New(ItemKind),
    /// An item, in the language that it was opened in. It may have been deleted since then.
    Item(ItemRef, Lang),
}

impl Of {
    /// Reads what [`key`] wrote.
    fn read(key: &str) -> Option<Of> {
        let parts: Vec<&str> = key.split(' ').collect();
        match parts.as_slice() {
            ["draft", "new", kind] => Some(Of::New(kind.parse().ok()?)),
            ["draft", library, path, lang] => {
                let (folder, slug) = path.split_once('/')?;
                let path = ItemPath {
                    kind: ItemKind::from_folder(folder)?,
                    slug: slug.into(),
                };
                let library = (*library).into();
                Some(Of::Item(ItemRef { library, path }, lang.parse().ok()?))
            }
            _ => None,
        }
    }

    pub fn kind(&self) -> ItemKind {
        match self {
            Of::New(kind) => *kind,
            Of::Item(item, _) => item.path.kind,
        }
    }
}

/// A text half written, with its place.
#[derive(Clone, Debug, PartialEq)]
pub struct Half {
    pub key: String,
    pub of: Of,
    pub kept: Kept,
}

impl Half {
    pub fn read(key: &str) -> Option<Half> {
        Some(Half {
            key: key.to_owned(),
            of: Of::read(key)?,
            kept: read(key)?,
        })
    }

    /// The editor, where it was left.
    pub fn route(&self) -> Route {
        match &self.of {
            Of::New(kind) => Route::NewItem {
                kind: Some(*kind),
                library: Some(self.kept.library.clone()),
            },
            Of::Item(item, lang) => Route::EditItem {
                item: item.clone(),
                lang: Some(*lang),
                field: None,
            },
        }
    }
}

/// Everything that is half written, the last one first.
pub fn all() -> Vec<Half> {
    let mut all: Vec<Half> = dom::all_remembered()
        .iter()
        .filter_map(|key| Half::read(key))
        .collect();
    all.sort_by(|a, b| (b.kept.at, &a.key).cmp(&(a.kept.at, &b.key)));
    all
}

/// What was written of an item and is not in it: in the language that is open or, without that, in another one.
pub fn of_detail(detail: &ItemDetail) -> Option<Half> {
    let card = &detail.card;
    let here = Half::read(&key(Some(&card.item), card.item.path.kind, card.lang));
    here.filter(|half| half.kept.form.differs(&draft_of(detail), false))
        .or_else(|| {
            all().into_iter().find(
                |half| matches!(&half.of, Of::Item(of, lang) if *of == card.item && *lang != card.lang),
            )
        })
}

/// What was written of an item that cannot be opened: in that language or, if nobody said which one, in the last one.
pub fn of_item(item: &ItemRef, lang: Option<Lang>) -> Option<Half> {
    all().into_iter().find(|half| match &half.of {
        Of::Item(of, in_lang) => of == item && lang.is_none_or(|l| l == *in_lang),
        Of::New(_) => false,
    })
}

/// An item has another name since now: what is half written of it in other languages goes with it.
pub fn item_renamed(from: &ItemRef, to: &ItemRef) {
    for half in all() {
        if let Of::Item(item, lang) = &half.of
            && item == from
        {
            write(&key(Some(to), to.path.kind, *lang), &half.kept);
            forget(&half.key);
        }
    }
}

pub fn now() -> i64 {
    (js_sys::Date::now() / 1000.0) as i64
}

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

/// What cannot be read (it is from another version) is as if it were not there.
pub fn read(key: &str) -> Option<Kept> {
    let text = storage()?.get_item(key).ok().flatten()?;
    serde_json::from_str(&text).ok()
}

pub fn write(key: &str, kept: &Kept) {
    if let (Some(storage), Ok(text)) = (storage(), serde_json::to_string(kept)) {
        let _ = storage.set_item(key, &text);
    }
}

pub fn forget(key: &str) {
    if let Some(storage) = storage() {
        let _ = storage.remove_item(key);
    }
}

#[cfg(test)]
mod tests {
    use super::super::start::blank_draft;
    use super::*;

    #[test]
    fn each_text_has_its_place() {
        let item = |library: &str, slug: &str| ItemRef {
            library: library.into(),
            path: ItemPath {
                kind: ItemKind::Prompt,
                slug: slug.into(),
            },
        };
        let all = [
            key(Some(&item("a", "b")), ItemKind::Prompt, Lang::Es),
            key(Some(&item("a", "b")), ItemKind::Prompt, Lang::Ja),
            key(Some(&item("a", "c")), ItemKind::Prompt, Lang::Es),
            key(Some(&item("c", "b")), ItemKind::Prompt, Lang::Es),
            key(None, ItemKind::Prompt, Lang::Es),
            key(None, ItemKind::Skill, Lang::Es),
        ];
        let different: std::collections::HashSet<&String> = all.iter().collect();
        assert_eq!(different.len(), all.len());
        // The language of something new can still change: it is the same text.
        assert_eq!(all[4], key(None, ItemKind::Prompt, Lang::En));
    }

    #[test]
    fn from_its_place_it_is_known_what_it_is_of() {
        let item = ItemRef {
            library: "l-8a1".into(),
            path: ItemPath {
                kind: ItemKind::Skill,
                slug: "write-in-your-voice".into(),
            },
        };
        assert_eq!(
            Of::read(&key(Some(&item), ItemKind::Skill, Lang::PtBr)),
            Some(Of::Item(item, Lang::PtBr))
        );
        assert_eq!(
            Of::read(&key(None, ItemKind::Flow, Lang::Es)),
            Some(Of::New(ItemKind::Flow))
        );
        for other in [
            "backup-last",
            "draft",
            "draft new poem",
            "draft a prompts es",
            "draft a poems/b es",
            "draft a prompts/b xx",
            "draft a prompts/b es more",
        ] {
            assert_eq!(Of::read(other), None, "{other}");
        }
    }

    #[test]
    fn what_is_kept_comes_back_the_same() {
        let kept = Kept {
            at: 5,
            library: "personal".into(),
            expected: Some("abc".into()),
            form: Form::of(&blank_draft(ItemKind::Agent, Lang::PtBr)),
        };
        let text = serde_json::to_string(&kept).unwrap();
        assert_eq!(serde_json::from_str::<Kept>(&text).unwrap(), kept);
    }
}
