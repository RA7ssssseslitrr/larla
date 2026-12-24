//! What is on the screen of the editor, as plain values, and how it becomes the draft that is saved. What the form does
//! not show (a score, a field of a newer version…) stays as it was.

use app_shared::ItemDraft;
use library_core::categories::NEED_COUNTRY;
use library_core::{ItemKind, Lang, Level, skill, text};
use serde::{Deserialize, Serialize};

use super::needs::Needs;
use super::start::change_lang;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Form {
    pub lang: Lang,
    pub title: String,
    pub description: String,
    /// Skills: when the AI has to use it.
    pub trigger: String,
    /// Skills: what the one of another program says that it needs.
    #[serde(default)]
    pub compatibility: String,
    /// Plugins and flows: their page.
    pub link: String,
    pub text: String,
    /// «How to use it», without its usual heading.
    pub help: String,
    pub category: Option<String>,
    pub level: Option<Level>,
    pub tags: Vec<String>,
    pub searches: Vec<String>,
    pub country: Option<String>,
    pub author: String,
    /// One of the library, or what its author wrote.
    pub license: Option<String>,
    pub origin: String,
    pub needs: Needs,
    /// Translations: the hash of the original that the person says that this text already follows.
    pub follows: Option<String>,
}

/// Kinds with a place of their own for the help that is not copied.
pub const fn has_help(kind: ItemKind) -> bool {
    matches!(kind, ItemKind::Prompt | ItemKind::Agent)
}

/// Kinds that live in another place, and need the address of that page.
pub const fn has_link(kind: ItemKind) -> bool {
    matches!(kind, ItemKind::Plugin | ItemKind::Flow)
}

/// Laws and taxes change from country to country. One that is already written is always shown, to be able to take it off.
pub fn asks_country(category: Option<&str>, before: Option<&str>) -> bool {
    category.is_some_and(|c| NEED_COUNTRY.contains(&c)) || before.is_some()
}

/// The heading that the program knows as «the help starts here».
fn help_heading(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "## How to use it",
        Lang::Es => "## Cómo usarlo",
        Lang::PtBr => "## Como usar",
        Lang::Ja => "## 使い方",
    }
}

/// The text and the help below it, as the two fields show them.
fn split(kind: ItemKind, lang: Lang, body: &str) -> (String, String) {
    if !has_help(kind) {
        return (body.to_owned(), String::new());
    }
    let (text, help) = text::split_help(body);
    let (first, rest) = help.split_once('\n').unwrap_or((help, ""));
    let help = if first.trim_end() == help_heading(lang) {
        rest.trim()
    } else {
        help
    };
    (text.to_owned(), help.to_owned())
}

fn join(lang: Lang, text: &str, help: &str) -> String {
    let (text, help) = (text::tidy(text), text::tidy(help));
    if help.is_empty() {
        return text;
    }
    // Whoever wrote a heading that already says that it is help does not get another one.
    let (before, _) = text::split_help(&help);
    if before.is_empty() {
        format!("{text}\n\n{help}")
    } else {
        format!("{text}\n\n{}\n\n{help}", help_heading(lang))
    }
}

/// The text with the heading that keeps the rest out of what is copied one level lower, where it is one more part of it.
pub fn copied_too(text: &str) -> String {
    let help = text::split_help(text).1;
    let (before, rest) = text.split_at(text.trim_end().len() - help.len());
    if help.is_empty() {
        text.to_owned()
    } else {
        format!("{before}#{rest}")
    }
}

fn written(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

impl Form {
    pub fn of(draft: &ItemDraft) -> Form {
        let meta = draft.meta.clone();
        let (text, help) = split(meta.kind, draft.lang, &draft.body);
        let (compatibility, license) = (skill::compatibility_of(&meta), meta.said_license());
        Form {
            lang: draft.lang,
            title: meta.title,
            description: meta.description,
            trigger: meta.trigger.unwrap_or_default(),
            compatibility,
            link: meta.link.unwrap_or_default(),
            text,
            help,
            category: meta.category,
            level: meta.level,
            tags: meta.tags,
            searches: meta.searches,
            country: meta.country,
            author: meta.author.unwrap_or_default(),
            license,
            origin: meta.origin.unwrap_or_default(),
            needs: Needs::of(meta.permissions.as_deref()),
            follows: None,
        }
    }

    /// What would be saved. `base` is what was opened.
    pub fn draft(&self, base: &ItemDraft) -> ItemDraft {
        let kind = base.meta.kind;
        let same = base.lang == self.lang
            && split(kind, base.lang, &base.body) == (self.text.clone(), self.help.clone());
        let body = if same {
            base.body.clone()
        } else {
            join(self.lang, &self.text, &self.help)
        };
        let mut meta = base.meta.clone();
        meta.title = self.title.trim().to_owned();
        meta.description = self.description.trim().to_owned();
        if kind == ItemKind::Skill {
            meta.trigger = written(&self.trigger);
        }
        // Something that is there and is not a text is not shown, so it stays.
        if self.compatibility != skill::compatibility_of(&base.meta) {
            let name = skill::COMPATIBILITY;
            match written(&self.compatibility) {
                Some(said) => meta.extra.insert(name.into(), said.into()),
                None => meta.extra.remove(name),
            };
        }
        meta.link = written(&self.link);
        meta.category.clone_from(&self.category);
        meta.level = self.level;
        meta.tags.clone_from(&self.tags);
        meta.searches.clone_from(&self.searches);
        // The one of a topic that no longer asks for it is not saved, but it comes back with the topic.
        let country = asks_country(self.category.as_deref(), base.meta.country.as_deref());
        meta.country = self.country.clone().filter(|_| country);
        meta.author = written(&self.author);
        if self.license != base.meta.said_license() {
            meta.say_license(self.license.as_deref());
        }
        meta.origin = written(&self.origin);
        if kind.declares_permissions() {
            meta.permissions = self.needs.declared();
        }
        if !same {
            let used = text::blanks(&body);
            meta.variables.retain(|v| used.contains(v));
        }
        if let (Some(from), Some(hash)) = (&mut meta.translated_from, &self.follows) {
            from.hash.clone_from(hash);
        }
        ItemDraft {
            lang: self.lang,
            meta,
            body,
        }
    }

    /// There is something that would be lost. In something new, having chosen a language is not having written.
    pub fn differs(&self, base: &ItemDraft, new: bool) -> bool {
        let mut start = Form::of(base);
        if new {
            change_lang(&mut start, base.meta.kind, self.lang);
        }
        start != *self && start.draft(base) != self.draft(base)
    }
}

#[cfg(test)]
mod tests {
    use library_core::{Meta, file};

    use super::super::start::blank_draft;
    use super::*;

    fn draft(kind: ItemKind, body: &str) -> ItemDraft {
        ItemDraft {
            lang: Lang::Es,
            meta: Meta::new(kind, "Uno"),
            body: body.into(),
        }
    }

    /// Opening an item and saving it without touching anything saves the same, letter by letter.
    #[test]
    fn what_is_not_touched_does_not_change() {
        let here = env!("CARGO_MANIFEST_DIR");
        let samples = "src/transport/demo/samples";
        let mut seen = 0;
        for folder in [
            "../../library/prompts".to_owned(),
            format!("{samples}/prompts"),
            format!("{samples}/agents"),
            format!("{samples}/guides"),
            format!("{samples}/skills/escribir-con-tu-voz"),
        ] {
            for entry in std::fs::read_dir(format!("{here}/{folder}")).unwrap() {
                let path = entry.unwrap().path();
                let name = path.file_name().unwrap().to_str().unwrap().to_owned();
                let lang = name.split('.').rev().nth(1).and_then(|l| l.parse().ok());
                let Ok(item) = file::read(&std::fs::read_to_string(&path).unwrap(), lang) else {
                    continue;
                };
                let draft = ItemDraft {
                    lang: item.lang,
                    meta: item.meta,
                    body: item.body,
                };
                assert_eq!(Form::of(&draft).draft(&draft), draft, "{name}");
                seen += 1;
            }
        }
        assert!(seen > 150, "only {seen}");
    }

    #[test]
    fn the_help_has_its_own_place_and_its_heading_is_not_seen() {
        let base = draft(
            ItemKind::Prompt,
            "Haz esto.\n\n## Cómo usarlo\n\n1. Pégalo.",
        );
        let mut form = Form::of(&base);
        assert_eq!(
            (form.text.as_str(), form.help.as_str()),
            ("Haz esto.", "1. Pégalo.")
        );
        form.help = "1. Cópialo.\n".into();
        assert_eq!(
            form.draft(&base).body,
            "Haz esto.\n\n## Cómo usarlo\n\n1. Cópialo."
        );
        form.help = " ".into();
        assert_eq!(form.draft(&base).body, "Haz esto.");
        // Another heading of help is kept, and does not get one more on top.
        let example = draft(
            ItemKind::Agent,
            "Eres…\n\n## Ejemplo de conversación\n\nHola",
        );
        let mut form = Form::of(&example);
        assert!(form.help.starts_with("## Ejemplo"));
        form.text = "Eres tú".into();
        assert_eq!(
            form.draft(&example).body,
            "Eres tú\n\n## Ejemplo de conversación\n\nHola"
        );
        // In a guide it is one more part of the text.
        let guide = draft(ItemKind::Guide, "Lee\n\n## Cómo usarlo\n\nx");
        assert_eq!(Form::of(&guide).text, guide.body);
    }

    #[test]
    fn what_is_taken_as_help_can_be_copied_too() {
        let body = "Haz esto.\n\n## Ejemplo de resultado\n\nx\n\n## Cómo usarlo\n\ny \n";
        assert_eq!(text::help_heading(body), Some("Ejemplo de resultado"));
        let once = copied_too(body);
        assert_eq!(text::help_heading(&once), Some("Cómo usarlo"));
        let twice = copied_too(&once);
        assert_eq!(text::help_heading(&twice), None);
        assert_eq!(twice, body.replace("## ", "### "));
        assert_eq!(copied_too(&twice), twice);
    }

    #[test]
    fn every_language_has_a_heading_that_the_program_knows() {
        for lang in Lang::ALL {
            let body = join(*lang, "a", "b");
            assert_eq!(text::split_help(&body).0, "a", "{lang}");
            assert_eq!(
                split(ItemKind::Prompt, *lang, &body),
                ("a".into(), "b".into())
            );
        }
    }

    /// A key pasted there stops the library from being shared: the person has to be able to take it out.
    #[test]
    fn what_a_skill_says_that_it_needs_can_be_changed_and_taken_out() {
        let mut base = draft(ItemKind::Skill, "x");
        base.meta
            .extra
            .insert("compatibility".into(), "Needs internet ".into());
        let mut form = Form::of(&base);
        assert_eq!(form.compatibility, "Needs internet ");
        assert_eq!(form.draft(&base), base);
        form.compatibility = " Necesita internet".into();
        assert!(form.differs(&base, false));
        let changed = form.draft(&base).meta.extra;
        assert_eq!(changed["compatibility"], "Necesita internet");
        form.compatibility = " ".into();
        assert!(form.draft(&base).meta.extra.is_empty());

        base.meta
            .extra
            .insert("compatibility".into(), vec!["a", "b"].into());
        let mut form = Form::of(&base);
        form.title = "Dos".into();
        assert_eq!(form.draft(&base).meta.extra, base.meta.extra);
    }

    #[test]
    fn the_country_goes_with_the_topic() {
        let base = draft(ItemKind::Prompt, "x");
        let mut form = Form::of(&base);
        form.category = Some("tax".into());
        form.country = Some("ES".into());
        assert_eq!(form.draft(&base).meta.country.as_deref(), Some("ES"));
        form.category = Some("work".into());
        assert_eq!(form.draft(&base).meta.country, None);
        assert_eq!(form.country.as_deref(), Some("ES"));
    }

    #[test]
    fn only_what_would_be_lost_is_a_change() {
        let base = draft(ItemKind::Prompt, "Haz esto.");
        let mut form = Form::of(&base);
        assert!(!form.differs(&base, false));
        form.text = "Haz esto.\n\n".into();
        form.title = "Uno ".into();
        assert!(
            !form.differs(&base, false),
            "the spaces around are not saved"
        );
        form.tags = vec!["correo".into()];
        assert!(form.differs(&base, false));

        let new = blank_draft(ItemKind::Process, Lang::Es);
        let mut form = Form::of(&new);
        change_lang(&mut form, ItemKind::Process, Lang::En);
        assert!(!form.differs(&new, true));
        form.title = "One".into();
        assert!(form.differs(&new, true));
    }

    #[test]
    fn the_license_of_its_author_stays_until_another_one_is_chosen() {
        let mut base = draft(ItemKind::Prompt, "x");
        base.meta.say_license(Some("GPL-3.0"));
        let mut form = Form::of(&base);
        assert_eq!(form.license.as_deref(), Some("GPL-3.0"));
        assert_eq!(form.draft(&base), base);
        form.license = Some("MIT".into());
        let meta = form.draft(&base).meta;
        assert_eq!(meta.license, Some(library_core::License::Mit));
        assert_eq!(meta.other_license, None);
    }
}
