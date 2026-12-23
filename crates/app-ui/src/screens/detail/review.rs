//! Whether a person has reviewed the text, where a mistake hurts.

use app_shared::{ItemDetail, LibraryKind};
use leptos::prelude::*;
use library_core::categories::NEED_REVIEW;

use crate::i18n::t;
use crate::icons::Icon;
use crate::state::app;
use crate::ui::{Mood, Notice};

/// It is of others and about something where a mistake hurts: that nobody reviewed it has to be known.
fn needs_review(detail: &ItemDetail) -> bool {
    let library = untrack(|| app().library(&detail.card.item.library));
    let of_others =
        library.is_some_and(|l| matches!(l.kind, LibraryKind::Community | LibraryKind::Shared));
    let category = detail.card.category.as_deref();
    of_others && category.is_some_and(|c| NEED_REVIEW.contains(&c))
}

/// Over the text, because it has to be known before using it.
#[component]
pub fn NotReviewed(detail: ItemDetail, #[prop(into)] reviewed: Signal<bool>) -> impl IntoView {
    let needs_review = needs_review(&detail);
    move || {
        (needs_review && !reviewed.get()).then(|| {
            view! {
                <Notice mood=Mood::Warn icon=Icon::Person title=t("item.not_reviewed")>
                    <p>{t("item.not_reviewed_do")}</p>
                </Notice>
            }
        })
    }
}
