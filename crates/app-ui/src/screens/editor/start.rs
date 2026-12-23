//! What there is before anybody writes: in something new, in a translation and in the next step of a process.

use app_shared::ItemDraft;
use library_core::{ItemKind, Lang, Meta, TranslatedFrom, fingerprint, process};

use super::form::Form;

/// What a new item starts with: nothing or, in a process, its fixed parts.
pub fn blank_draft(kind: ItemKind, lang: Lang) -> ItemDraft {
    ItemDraft {
        lang,
        meta: Meta::new(kind, ""),
        body: match kind {
            ItemKind::Process => process::missing_sections("", lang).join("\n\n\n"),
            _ => String::new(),
        },
    }
}

/// A translation that starts: what is the same in every language comes from the original, and the words are to be
/// written.
pub fn translation_of(original: &ItemDraft, lang: Lang) -> ItemDraft {
    let from = &original.meta;
    let mut permissions = from.permissions.clone();
    for one in permissions.iter_mut().flatten() {
        one.purpose = String::new();
    }
    ItemDraft {
        lang,
        meta: Meta {
            category: from.category.clone(),
            level: from.level,
            license: from.license,
            other_license: from.other_license.clone(),
            author: from.author.clone(),
            country: from.country.clone(),
            origin: from.origin.clone(),
            link: from.link.clone(),
            permissions,
            based_on: from.based_on.clone(),
            translated_from: Some(TranslatedFrom {
                lang: original.lang,
                hash: original_hash(original),
            }),
            ..Meta::new(from.kind, "")
        },
        body: String::new(),
    }
}

/// What a translation keeps of its original, to know later whether it changed.
pub fn original_hash(original: &ItemDraft) -> String {
    fingerprint::of_text(&original.body)
}

/// The words of the original, to write over them.
pub fn copy_words(form: &mut Form, original: &Form) {
    form.title.clone_from(&original.title);
    form.description.clone_from(&original.description);
    form.trigger.clone_from(&original.trigger);
    form.compatibility.clone_from(&original.compatibility);
    form.text.clone_from(&original.text);
    form.help.clone_from(&original.help);
    for need in &mut form.needs.all {
        if let Some(said) = original.needs.all.iter().find(|n| n.id == need.id) {
            need.purpose.clone_from(&said.purpose);
        }
    }
}

/// A process that nobody has written yet changes its parts with the language; anything else stays.
pub fn change_lang(form: &mut Form, kind: ItemKind, lang: Lang) {
    if form.text == blank_draft(kind, form.lang).body {
        form.text = blank_draft(kind, lang).body;
    }
    form.lang = lang;
}

/// Where the next step of a process goes —after the last one— and its heading: the place in UTF-16, as the text fields
/// of the browser count, and what is written there.
pub fn next_step(body: &str, lang: Lang) -> (u32, String) {
    let heading = process::missing_sections("", lang)
        .get(2)
        .copied()
        .unwrap_or("## 1");
    let is_step = |line: &str| !process::missing_sections(line, lang).contains(&heading);
    let (mut at, mut steps, mut after, mut place) = (0, 0, false, None);
    for line in body.split_inclusive('\n') {
        if line.starts_with("## ") {
            if is_step(line) {
                (steps, after, place) = (steps + 1, true, None);
            } else if after && place.is_none() {
                place = Some(at);
            }
        }
        at += line.len();
    }
    let title = heading.trim_end_matches(|c: char| c.is_ascii_digit());
    let units = |text: &str| text.encode_utf16().count() as u32;
    match place {
        Some(at) => (units(&body[..at]), format!("{title}{}\n\n\n", steps + 1)),
        None => {
            let kept = body.trim_end();
            let gap = if kept.is_empty() { "" } else { "\n\n" };
            (units(kept), format!("{gap}{title}{}\n\n", steps + 1))
        }
    }
}

#[cfg(test)]
mod tests {
    use library_core::{Permission, PermissionId};

    use super::*;

    #[test]
    fn a_new_process_has_its_parts_and_they_follow_the_language() {
        for lang in Lang::ALL {
            let new = blank_draft(ItemKind::Process, *lang);
            assert!(process::missing_sections(&new.body, *lang).is_empty());
        }
        let mut form = Form::of(&blank_draft(ItemKind::Process, Lang::Es));
        change_lang(&mut form, ItemKind::Process, Lang::Ja);
        assert!(form.text.contains("目的"));
        form.text = "Lo mío".into();
        change_lang(&mut form, ItemKind::Process, Lang::En);
        assert_eq!((form.text.as_str(), form.lang), ("Lo mío", Lang::En));
    }

    #[test]
    fn the_next_step_goes_after_the_last_one() {
        let body = blank_draft(ItemKind::Process, Lang::Es).body;
        let (at, text) = next_step(&body, Lang::Es);
        let at = String::from_utf16(&body.encode_utf16().take(at as usize).collect::<Vec<_>>())
            .unwrap()
            .len();
        let after = format!("{}{text}{}", &body[..at], &body[at..]);
        assert!(process::missing_sections(&after, Lang::Es).is_empty());
        let one = after.find("## Paso 1").unwrap();
        let two = after.find("## Paso 2").unwrap();
        assert!(one < two && two < after.find("## Cómo saber").unwrap());
        assert!(next_step(&after, Lang::Es).1.starts_with("## Paso 3"));
        assert_eq!(next_step("", Lang::Ja), (0, "## ステップ1\n\n".into()));
        assert_eq!(next_step("Hola", Lang::En), (4, "\n\n## Step 1\n\n".into()));
    }

    #[test]
    fn a_translation_keeps_what_is_the_same_and_asks_for_the_words() {
        let mut original = ItemDraft {
            lang: Lang::Es,
            meta: Meta::new(ItemKind::Agent, "Uno"),
            body: "Eres…".into(),
        };
        original.meta.category = Some("work".into());
        original.meta.reviewed = true;
        original.meta.tags = vec!["correo".into()];
        original.meta.permissions = Some(vec![Permission {
            id: PermissionId::ReadFiles,
            purpose: "Leer".into(),
            sites: vec![],
        }]);
        let new = translation_of(&original, Lang::En);
        assert_eq!((new.lang, new.meta.title.as_str()), (Lang::En, ""));
        assert_eq!(new.meta.category.as_deref(), Some("work"));
        assert!(!new.meta.reviewed && new.meta.tags.is_empty() && new.body.is_empty());
        let needs = new.meta.permissions.as_ref().unwrap();
        assert_eq!(
            (needs[0].id, needs[0].purpose.as_str()),
            (PermissionId::ReadFiles, "")
        );
        let from = new.meta.translated_from.as_ref().unwrap();
        assert_eq!(
            (from.lang, from.hash.clone()),
            (Lang::Es, fingerprint::of_text("Eres…"))
        );
        let mut form = Form::of(&new);
        copy_words(&mut form, &Form::of(&original));
        assert_eq!(form.text, "Eres…");
        assert_eq!(form.needs.all[0].purpose, "Leer");
        form.follows = Some("abc".into());
        assert_eq!(form.draft(&new).meta.translated_from.unwrap().hash, "abc");
    }
}
