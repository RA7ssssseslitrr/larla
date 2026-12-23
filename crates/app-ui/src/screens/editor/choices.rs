//! What the answers of the questions do (`dialogs.rs`), and going back to what is saved. Whatever throws something away
//! can be undone.

use app_shared::ItemDetail;
use leptos::prelude::*;

use super::form::Form;
use super::kept::{self, Half, Kept};
use super::model::{After, Base, Writing, draft_of};
use crate::i18n::t;
use crate::nav::Leaving;
use crate::state::app;

impl Writing {
    /// Over what somebody else saved, which stays among its versions.
    pub fn keep_mine(self, theirs: &ItemDetail, after: After) {
        self.question.set(None);
        let mine = self.base.get_untracked();
        let mut base = Base {
            fresh: mine.fresh,
            ..Base::of(theirs)
        };
        if mine.adding {
            // The original that I translated can be another one than theirs.
            let from = mine.draft.meta.translated_from;
            base.draft.meta.translated_from = from;
        }
        self.base.set(base);
        self.save(after);
    }

    /// Somebody took this language out of the item: what is written puts it back.
    pub fn put_back(self, after: After) {
        self.question.set(None);
        self.base.update(|b| {
            b.fingerprint = None;
            b.expected = None;
            b.adding = true;
        });
        self.save(after);
    }

    pub fn keep_theirs(self, theirs: &ItemDetail) {
        let mine = untrack(|| self.fields.form());
        self.question.set(None);
        self.base.set(Base::of(theirs));
        self.fields.write(Form::of(&draft_of(theirs)));
        self.restored.set(None);
        self.offer_undo(t("editor.kept_theirs"), mine, None);
    }

    /// Mine, as another item: nothing is lost.
    pub fn save_as_new(self, title: Option<String>, after: After) {
        self.question.set(None);
        let lang = untrack(|| self.fields.lang.get());
        self.library.set(self.new_place());
        self.base.update(|b| b.make_new(lang));
        if let Some(title) = title {
            self.fields.title.set(title);
        }
        self.save(after);
    }

    /// A library where it can be written: the same one, if it is still possible.
    fn new_place(self) -> String {
        let now = untrack(|| self.place());
        let editable = untrack(|| app().editable());
        editable
            .iter()
            .find(|l| l.id == now)
            .or(editable.first())
            .map_or(now, |l| l.id.clone())
    }

    /// Back to what is saved.
    pub fn discard(self) {
        let mine = untrack(|| self.fields.form());
        let Base {
            draft, expected, ..
        } = self.base.get_untracked();
        self.fields.write(Form::of(&draft));
        self.base.update(|b| b.expected.clone_from(&b.fingerprint));
        self.restored.set(None);
        self.offer_undo(t("editor.discarded"), mine, expected);
    }

    /// Brings back what was written, also when the editor is no longer open: the notice outlives it.
    fn offer_undo(self, said: String, mine: Form, expected: Option<String>) {
        let before = self.base.with_untracked(|b| b.expected.clone());
        let key = self.key.get_value();
        let library = untrack(|| self.place());
        app().toasts.done_with(said, t("common.undo"), move || {
            if self.fields.title.try_get_untracked().is_some() {
                self.fields.write(mine.clone());
                if expected.is_some() {
                    self.base.update(|b| b.expected.clone_from(&expected));
                }
                return;
            }
            let kept = Kept {
                at: kept::now(),
                library: library.clone(),
                expected: expected.clone().or(before.clone()),
                form: mine.clone(),
            };
            kept::write(&key, &kept);
            if let Some(half) = Half::read(&key) {
                app().nav.go(half.route());
            }
        });
    }

    pub fn discard_and_leave(self, to: Leaving) {
        self.dropped.set_value(true);
        self.keep();
        self.question.set(None);
        app().nav.leave(to);
    }
}
