//! From the quick window to the clipboard: whoever copies from here does not pass by the page of the text, so what is
//! said there is said here first.

use std::future::Future;

use app_shared::{
    ApiResult, CloseQuick, CopyText, ErrorCode, Finding, ItemDetail, ItemRef, LibraryInfo,
    MarkUsed, Severity,
};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::dom;
use crate::i18n::{self, t, tf};
use crate::parts::{Gap, fill, untrusted_title};
use crate::state::app;
use crate::transport::call;

/// In less than this nobody has read why. Whoever presses twice out of habit did not answer anything.
const TIME_TO_READ: f64 = 500.0;

/// Why a text was not copied yet.
#[derive(Clone, Debug, PartialEq)]
pub struct Doubt {
    pub item: ItemRef,
    /// If the text changes meanwhile, it is said again.
    fingerprint: String,
    pub why: String,
}

impl Doubt {
    fn about(detail: &ItemDetail, library: &LibraryInfo) -> Option<Doubt> {
        let is_serious = |f: &Finding| f.severity == Severity::Serious;
        let why = if detail.checks.safety.iter().any(is_serious) {
            t("quick.serious")
        } else if detail.written_by_ai {
            t("item.by_ai_title")
        } else {
            untrusted_title(library)?
        };
        Some(Doubt {
            item: detail.card.item.clone(),
            fingerprint: detail.fingerprint.clone(),
            why,
        })
    }
}

#[derive(Clone, Copy)]
pub struct Copying {
    /// What has to be known before copying, and since when it is on the screen.
    doubt: RwSignal<Option<(Doubt, f64)>>,
    /// What was done, just before closing.
    pub done: RwSignal<Option<String>>,
    /// It is done, and the key that did it has already gone through the whole page.
    can_leave: StoredValue<bool>,
    busy: StoredValue<bool>,
    /// The window comes back many times: what was going on the time before is not of this one.
    turn: StoredValue<u32>,
}

impl Copying {
    pub fn new() -> Copying {
        Copying {
            doubt: RwSignal::new(None),
            done: RwSignal::new(None),
            can_leave: StoredValue::new(false),
            busy: StoredValue::new(false),
            turn: StoredValue::new(0),
        }
    }

    /// What was said of one text is not worth for another one.
    pub fn forget(self) {
        self.doubt.set(None);
    }

    pub fn start_again(self) {
        self.forget();
        self.done.set(None);
        self.can_leave.set_value(false);
        self.busy.set_value(false);
        self.turn.update_value(|n| *n = n.wrapping_add(1));
    }

    /// It is copied, and the window only waits for somebody to read what it says.
    pub fn is_done(self) -> bool {
        self.can_leave.get_value()
    }

    /// Closes without waiting any more.
    pub fn leave(self) {
        self.turn.update_value(|n| *n = n.wrapping_add(1));
        app().run(CloseQuick {});
    }

    /// Why this one was not copied.
    pub fn why_not(self, item: &ItemRef) -> Option<String> {
        self.doubt.with(|doubt| {
            let (doubt, _) = doubt.as_ref().filter(|(d, _)| d.item == *item)?;
            Some(doubt.why.clone())
        })
    }

    /// Copies it, says so and leaves the person where they were. If there is something to know first, it says that and
    /// nothing else until it is asked again.
    pub fn copy(
        self,
        detail: impl Future<Output = ApiResult<ItemDetail>> + 'static,
        gaps: Vec<Gap>,
    ) {
        let now = js_sys::Date::now();
        let too_soon = |doubt: &Option<(Doubt, f64)>| matches!(doubt, Some((_, at)) if now - at < TIME_TO_READ);
        if self.busy.get_value() || self.doubt.with_untracked(too_soon) {
            return;
        }
        self.busy.set_value(true);
        let turn = self.turn.get_value();
        spawn_local(async move {
            let copied = self.try_to_copy(detail, &gaps, turn).await;
            if self.turn.try_get_value() != Some(turn) {
                return;
            }
            self.busy.set_value(false);
            match copied {
                Ok(true) => app().run(CloseQuick {}),
                Ok(false) => {}
                Err(error) => app().toasts.error(&error),
            }
        });
    }

    /// Whether it was copied.
    async fn try_to_copy(
        self,
        detail: impl Future<Output = ApiResult<ItemDetail>>,
        gaps: &[Gap],
        turn: u32,
    ) -> ApiResult<bool> {
        let detail = detail.await?;
        let library = library_of(&detail.card.item).await?;
        if self.turn.try_get_value() != Some(turn) {
            return Ok(false);
        }
        let doubt = untrack(|| Doubt::about(&detail, &library));
        let was_said =
            (self.doubt).with_untracked(|said| said.as_ref().map(|(d, _)| d) == doubt.as_ref());
        if let Some(doubt) = doubt.filter(|_| !was_said) {
            self.doubt.set(Some((doubt, js_sys::Date::now())));
            return Ok(false);
        }
        self.doubt.set(None);
        let (text, missing) = if gaps.is_empty() {
            let missing: Vec<String> = detail.blanks.iter().map(|b| b.label.clone()).collect();
            (detail.text.clone(), missing)
        } else {
            untrack(|| fill(&detail.text, gaps))
        };
        let blanks: Vec<(String, String)> = gaps
            .iter()
            .filter(|g| !untrack(|| g.is_empty()))
            .map(|g| (g.name(), g.value.get_untracked()))
            .collect();
        call(CopyText { text }).await?;
        self.done.set(Some(if missing.is_empty() {
            t("item.copied_ready")
        } else {
            tf("item.copied_missing", &[("blanks", &i18n::list(&missing))])
        }));
        dom::after(0, move || {
            if self.turn.try_get_value() == Some(turn) {
                self.can_leave.set_value(true);
            }
        });
        let _ = call(MarkUsed {
            item: detail.card.item.clone(),
            blanks,
        })
        .await;
        // Time to read it: more if there is something to complete.
        dom::sleep(if missing.is_empty() { 650 } else { 1_800 }).await;
        Ok(true)
    }
}

/// The library of a text. The program tells of a new one, but a moment later.
async fn library_of(item: &ItemRef) -> ApiResult<LibraryInfo> {
    let known = || untrack(|| app().library(&item.library));
    if known().is_none() {
        app().load_libraries().await;
    }
    known().ok_or_else(|| ErrorCode::NotFound.into())
}
