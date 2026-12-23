//! What is decided about each text that two people changed. Nothing here touches the library: it only gathers the choices.

use app_shared::{Choice, Conflict, Decision, DiffKind};
use library_core::Lang;
use library_core::place::{Place, understand};

/// Whether both texts exist or one of the two people deleted theirs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    BothChanged,
    TheyDeleted,
    IDeleted,
}

pub fn case(conflict: &Conflict) -> Case {
    match (&conflict.mine, &conflict.theirs) {
        (_, None) => Case::TheyDeleted,
        (None, _) => Case::IDeleted,
        _ => Case::BothChanged,
    }
}

/// What can be chosen. With only one text left there are not two to keep.
pub fn choices(case: Case) -> &'static [Choice] {
    match case {
        Case::BothChanged => &[Choice::Mine, Choice::Theirs, Choice::Both],
        Case::TheyDeleted | Case::IDeleted => &[Choice::Mine, Choice::Theirs],
    }
}

/// A choice made for one text, said for another: «keep both» where one of the two was deleted is keeping the one that is
/// left, never deleting it.
pub fn fit(choice: Choice, case: Case) -> Choice {
    match (choice, case) {
        (Choice::Both, Case::TheyDeleted) => Choice::Mine,
        (Choice::Both, Case::IDeleted) => Choice::Theirs,
        _ => choice,
    }
}

/// The texts are the same letter by letter: what is different is something that goes with them, or their details.
pub fn same_text(conflict: &Conflict) -> bool {
    case(conflict) == Case::BothChanged && conflict.diff.iter().all(|l| l.kind == DiffKind::Same)
}

/// What is different besides the text that is shown: the same text in other languages, and the files that go with it.
pub fn goes_along(conflict: &Conflict) -> (Vec<Option<Lang>>, Vec<String>) {
    let (mut languages, mut files) = (Vec::new(), Vec::new());
    for path in &conflict.files {
        match understand(path) {
            Some(Place::Text { lang, .. }) => languages.push(lang),
            _ => files.push(path.clone()),
        }
    }
    (languages, files)
}

/// What a text has of new with respect to the last time that the person saw the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum News {
    #[default]
    Nothing,
    /// It was already chosen, and the others changed theirs again.
    Again,
    /// It was not there.
    Added,
}

/// A text to decide.
#[derive(Clone, Debug, PartialEq)]
pub struct One {
    pub conflict: Conflict,
    pub choice: Option<Choice>,
    pub news: News,
}

/// The texts to decide, each one with what was chosen for it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Round {
    pub all: Vec<One>,
}

impl Round {
    /// The texts that wait now. What was already chosen for one that has not changed since then is kept.
    pub fn with(&self, conflicts: Vec<Conflict>) -> Round {
        let one = |conflict: Conflict| {
            let before = self.all.iter().find(|o| o.conflict.path == conflict.path);
            let (choice, news) = match before {
                Some(old) if old.conflict == conflict => (old.choice, News::Nothing),
                Some(old) if old.choice.is_some() => (None, News::Again),
                Some(_) => (None, News::Nothing),
                None if self.all.is_empty() => (None, News::Nothing),
                None => (None, News::Added),
            };
            One {
                conflict,
                choice,
                news,
            }
        };
        Round {
            all: conflicts.into_iter().map(one).collect(),
        }
    }

    pub fn added(&self) -> usize {
        self.all.iter().filter(|o| o.news == News::Added).count()
    }

    /// Whether somebody has chosen anything: it is worth keeping.
    pub fn begun(&self) -> bool {
        self.all.iter().any(|o| o.choice.is_some())
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn choice(&self, at: usize) -> Option<Choice> {
        self.all.get(at)?.choice
    }

    pub fn choose(&mut self, at: usize, choice: Choice) {
        if let Some(one) = self.all.get_mut(at) {
            one.choice = Some(choice);
        }
    }

    /// What was chosen here is also for every one that comes after.
    pub fn same_for_the_rest(&mut self, at: usize) {
        let Some(choice) = self.choice(at) else {
            return;
        };
        for one in self.all.iter_mut().skip(at + 1) {
            one.choice = Some(fit(choice, case(&one.conflict)));
        }
    }

    /// The first one without a choice.
    pub fn open(&self) -> Option<usize> {
        self.all.iter().position(|one| one.choice.is_none())
    }

    pub fn decisions(&self) -> Vec<Decision> {
        self.all
            .iter()
            .filter_map(|one| {
                Some(Decision {
                    path: one.conflict.path.clone(),
                    choice: one.choice?,
                    seen: one.conflict.seen.clone(),
                })
            })
            .collect()
    }
}

/// What will happen with a text, to say it before it happens (a key of `proposals.json`).
pub fn outcome(choice: Choice, case: Case) -> &'static str {
    match (fit(choice, case), case) {
        (Choice::Mine, Case::IDeleted) | (Choice::Theirs, Case::TheyDeleted) => {
            "proposals.outcome_deleted"
        }
        (Choice::Mine, _) => "proposals.outcome_mine",
        (Choice::Theirs, _) => "proposals.outcome_theirs",
        (Choice::Both, _) => "proposals.outcome_both",
    }
}

/// Where what is not chosen is found (a key of `proposals.json`): a text that was deleted has no versions in sight.
pub fn nothing_lost<'a>(all: impl IntoIterator<Item = &'a Conflict>) -> &'static str {
    if all.into_iter().all(|c| case(c) == Case::BothChanged) {
        "proposals.nothing_lost"
    } else {
        "proposals.nothing_lost_deleted"
    }
}

#[cfg(test)]
mod tests {
    use app_shared::ItemDraft;
    use library_core::{ItemKind, ItemPath, Lang, Meta};

    use super::*;

    fn conflict(slug: &str, mine: Option<&str>, theirs: Option<&str>) -> Conflict {
        let draft = |body: &str| ItemDraft {
            lang: Lang::En,
            meta: Meta::new(ItemKind::Prompt, slug),
            body: body.into(),
        };
        Conflict {
            path: ItemPath {
                kind: ItemKind::Prompt,
                slug: slug.into(),
            },
            title: slug.into(),
            diff: library_core::diff::compare(mine.unwrap_or(""), theirs.unwrap_or("")),
            mine: mine.map(draft),
            theirs: theirs.map(draft),
            their_author: None,
            their_at: None,
            seen: theirs.unwrap_or("deleted").into(),
            files: Vec::new(),
        }
    }

    fn three() -> Round {
        Round::default().with(vec![
            conflict("a", Some("one"), Some("two")),
            conflict("b", Some("one"), None),
            conflict("c", None, Some("two")),
        ])
    }

    #[test]
    fn what_was_deleted_is_not_looked_for_only_in_the_versions() {
        let round = three();
        let said = |at: usize| nothing_lost([&round.all[at].conflict]);
        assert_eq!(
            [said(0), said(1), said(2)],
            [
                "proposals.nothing_lost",
                "proposals.nothing_lost_deleted",
                "proposals.nothing_lost_deleted"
            ]
        );
        let all = nothing_lost(round.all.iter().map(|o| &o.conflict));
        assert_eq!(all, "proposals.nothing_lost_deleted");
    }

    #[test]
    fn with_a_deleted_text_there_are_not_two_to_keep() {
        let round = three();
        let cases: Vec<Case> = round.all.iter().map(|o| case(&o.conflict)).collect();
        assert_eq!(
            cases,
            [Case::BothChanged, Case::TheyDeleted, Case::IDeleted]
        );
        assert_eq!(choices(cases[0]).len(), 3);
        assert!(!choices(cases[1]).contains(&Choice::Both));
        assert!(!choices(cases[2]).contains(&Choice::Both));
    }

    #[test]
    fn keeping_both_never_deletes_anything() {
        let mut round = three();
        round.choose(0, Choice::Both);
        round.same_for_the_rest(0);
        assert_eq!(round.open(), None);
        for one in &round.all {
            let choice = one.choice.expect("every one has a choice");
            assert_ne!(
                outcome(choice, case(&one.conflict)),
                "proposals.outcome_deleted"
            );
        }
    }

    #[test]
    fn the_same_for_the_rest_leaves_what_was_already_decided_before_it() {
        let mut round = three();
        round.choose(0, Choice::Theirs);
        round.choose(1, Choice::Mine);
        round.same_for_the_rest(1);
        let chosen: Vec<Option<Choice>> = round.all.iter().map(|o| o.choice).collect();
        assert_eq!(
            chosen,
            [Some(Choice::Theirs), Some(Choice::Mine), Some(Choice::Mine)]
        );
        // Mine is that I deleted it: it has to be said.
        assert_eq!(
            outcome(Choice::Mine, Case::IDeleted),
            "proposals.outcome_deleted"
        );
        // Without a choice there is nothing to repeat.
        let mut empty = three();
        empty.same_for_the_rest(0);
        assert_eq!(empty, three());
    }

    #[test]
    fn a_text_that_changed_again_is_asked_again() {
        let mut round = three();
        round.choose(0, Choice::Mine);
        round.choose(1, Choice::Mine);
        let again = round.with(vec![
            conflict("a", Some("one"), Some("three")),
            conflict("b", Some("one"), None),
            conflict("d", Some("one"), Some("two")),
        ]);
        assert_eq!(again.choice(0), None);
        assert_eq!(again.choice(1), Some(Choice::Mine));
        assert_eq!(again.open(), Some(0));
        assert_eq!(again.decisions().len(), 1);
        assert_eq!(again.decisions()[0].path.slug, "b");
        assert_eq!(again.choice(9), None);
        let news: Vec<News> = again.all.iter().map(|o| o.news).collect();
        assert_eq!(news, [News::Again, News::Nothing, News::Added]);
        assert_eq!(again.added(), 1);
        // Nobody had chosen for it: that it changed is no news.
        let first = three().with(vec![conflict("a", Some("one"), Some("three"))]);
        assert_eq!(first.all[0].news, News::Nothing);
        assert!(again.begun() && !first.begun());
        // The first time, everything is new and nothing is said.
        assert_eq!(three().added(), 0);
    }

    #[test]
    fn what_goes_along_is_said_by_its_language_or_by_its_name() {
        let mut one = conflict("a", Some("x"), Some("x"));
        one.files = vec![
            "prompts/a.pt-BR.md".into(),
            "skills/a/SKILL.md".into(),
            "tabla de precios.csv".into(),
        ];
        let (languages, files) = goes_along(&one);
        assert_eq!(languages, [Some(Lang::PtBr), None]);
        assert_eq!(files, ["tabla de precios.csv"]);
    }

    #[test]
    fn the_same_text_is_told_apart() {
        assert!(same_text(&conflict("a", Some("x"), Some("x"))));
        assert!(!same_text(&conflict("a", Some("x"), Some("y"))));
        assert!(!same_text(&conflict("a", None, Some(""))));
    }
}
