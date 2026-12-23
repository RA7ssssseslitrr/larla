//! Saving what is written, and what is done after it or when it cannot be done.

use app_shared::*;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::form::Form;
use super::kept;
use super::model::{After, Base, Beside, Question, Then, Writing};
use crate::i18n::tf;
use crate::nav::{Leaving, Route};
use crate::state::{Load, app};
use crate::transport::call;

impl Writing {
    pub fn library_name(self) -> String {
        app().library_name(&self.place())
    }

    /// The library of the item or, if it is new, the one chosen.
    pub fn place(self) -> String {
        self.base
            .with(|b| b.item.as_ref().map(|i| i.library.clone()))
            .unwrap_or_else(|| self.library.get())
    }

    /// What is asked for while it is being saved is done when that ends.
    pub fn save(self, after: After) {
        if self.saving.get_untracked() {
            return self.then.update(|then| {
                then.again = true;
                if after != After::Stay {
                    then.after = after;
                }
            });
        }
        let base = self.base.get_untracked();
        if base.exists() && !base.by_ai && !self.dirty.get_untracked() {
            return self.finish(after);
        }
        let form = untrack(|| self.fields.form());
        let draft = form.draft(&base.draft);
        let library = self.library.get_untracked();
        let key = self.key.get_value();
        self.then.set(Then {
            after,
            again: false,
        });
        self.saving.set(true);
        self.failure.set(None);
        spawn_local(async move {
            let done = self.send(base, library, draft).await;
            if self.saving.try_set(false).is_some() {
                return closed_meanwhile(done, &key);
            }
            let Then { after, again } = self.then.get_untracked();
            match done {
                Ok(detail) => {
                    self.saved(&detail, &form);
                    if again {
                        self.save(after);
                    } else {
                        self.finish(after);
                    }
                }
                Err(error) => self.failed(error, after).await,
            }
        });
    }

    async fn send(self, base: Base, library: String, draft: ItemDraft) -> ApiResult<ItemDetail> {
        // The program checks it again; asking first lets each thing be said beside its field.
        let report = call(CheckItem {
            draft: draft.clone(),
        })
        .await?;
        let wrong = report.errors.first().cloned();
        let _ = self.checks.try_set(Load::Ready(report));
        if let Some(wrong) = wrong {
            let field = wrong.field.unwrap_or_default();
            return Err(ApiError::new(ErrorCode::Invalid).field(field));
        }
        let (library, path) = match base.item {
            Some(item) => (item.library, Some(item.path)),
            None => (library, None),
        };
        call(SaveItemOrder {
            save: SaveItem {
                library,
                path,
                draft,
                expected: base.expected,
            },
        })
        .await
    }

    /// What was sent is now what is saved. What was written meanwhile is still to be saved.
    fn saved(self, detail: &ItemDetail, sent: &Form) {
        kept::forget(&self.key.get_value());
        let fresh = self.base.with_untracked(|b| b.fresh || b.item.is_none());
        // Another title can have given it another name.
        let before = self.base.with_untracked(|b| b.item.clone());
        if let Some(before) = before.filter(|before| *before != detail.card.item) {
            app().item_renamed(&before, &detail.card.item);
        }
        let item = &detail.card.item;
        self.key
            .set_value(kept::key(Some(item), item.path.kind, detail.card.lang));
        self.beside
            .update_value(|b| *b = Beside::of(detail, b.original.take()));
        self.base.set(Base {
            fresh,
            ..Base::of(detail)
        });
        // The program signs what nobody signed.
        if sent.author.trim().is_empty() && self.fields.author.with_untracked(String::is_empty) {
            let author = detail.meta.author.clone().unwrap_or_default();
            self.fields.author.set(author);
        }
        self.tried.set(false);
        self.restored.set(None);
        self.question.set(None);
    }

    fn finish(self, after: After) {
        let nav = app().nav;
        let base = self.base.get_untracked();
        let Some(item) = base.item.clone() else {
            return;
        };
        let name = untrack(|| app().library_name(&item.library));
        let still = self.dirty.get_untracked();
        if after != After::Stay && !still {
            nav.let_go();
            app()
                .toasts
                .done(tf("editor.saved_in", &[("library", &name)]));
        }
        match after {
            After::Stay => {}
            // Something was written while it was being saved: that is not left behind.
            _ if still => {
                let to = match after {
                    After::Go(to) => to,
                    _ => self.way_out(),
                };
                self.question.set(Some(Question::Leave(to)));
            }
            After::Go(to) => return nav.leave(to),
            After::Close => return nav.leave(self.way_out()),
        }
        self.saved_in.set((!still).then_some(name));
        let here =
            matches!(nav.route_untracked(), Route::EditItem { item: open, .. } if open == item);
        if !here {
            let lang = base.draft.lang;
            self.hand_over();
            nav.replace(Route::EditItem {
                item,
                lang: Some(lang),
                field: None,
            });
        }
    }

    async fn failed(self, error: ApiError, after: After) {
        let item = self.base.with_untracked(|b| b.item.clone());
        match (error.code, item) {
            (ErrorCode::Invalid, _) if error.field.is_some() => {
                self.question.set(None);
                self.tried.set(true);
                self.show_field(&error.field.unwrap_or_default());
            }
            (ErrorCode::ChangedMeanwhile, Some(item)) => {
                let lang = self.base.with_untracked(|b| b.draft.lang);
                let now = call(GetItem {
                    item,
                    lang: Some(lang),
                })
                .await;
                let question = match now {
                    // Without a text in this language, the program answers with another one.
                    Ok(now) if now.card.lang != lang => Some(Question::LangGone(after)),
                    Ok(now) => Some(Question::Changed(Box::new(now), after)),
                    Err(e) if e.code == ErrorCode::NotFound => Some(Question::Gone(after)),
                    Err(e) => {
                        let _ = self.failure.try_set(Some((e, after)));
                        None
                    }
                };
                let _ = self.question.try_set(question);
            }
            (ErrorCode::NotFound, Some(_)) => self.question.set(Some(Question::Gone(after))),
            _ => {
                self.question.set(None);
                self.failure.set(Some((error, after)));
            }
        }
    }

    pub fn close(self) {
        if self.saving.get_untracked() {
            return self.then.update(|then| then.after = After::Close);
        }
        self.leave_for(self.way_out());
    }

    /// Where closing leads: back, or to the item if it was written here and nothing behind shows it.
    fn way_out(self) -> Leaving {
        let base = self.base.get_untracked();
        match base.item {
            Some(item) if base.fresh => Leaving::Instead(Route::item(item)),
            item => app().nav.behind(item.map_or(Route::Home, Route::item)),
        }
    }

    /// Goes to another place, after asking if there is something to save. If it is being saved, it waits.
    pub fn leave_for(self, to: Leaving) {
        if self.saving.get_untracked() {
            self.then.update(|then| then.after = After::Go(to));
        } else if self.dirty.get_untracked() {
            self.question.set(Some(Question::Leave(to)));
        } else {
            app().nav.leave(to);
        }
    }

    /// The person goes on writing, also if they had asked to leave when it was saved.
    pub fn stay(self) {
        self.question.set(None);
        self.then.update(|then| then.after = After::Stay);
    }
}

/// The screen is gone, and there is nowhere else to say it. What could not be saved is kept (`kept.rs`).
fn closed_meanwhile(done: ApiResult<ItemDetail>, key: &str) {
    match done {
        Ok(_) => kept::forget(key),
        Err(error) => app().toasts.error(&error),
    }
}
