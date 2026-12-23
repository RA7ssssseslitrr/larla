//! Why an order about the people of a library was not done, said where it was given.

use app_shared::ApiError;
use leptos::prelude::*;

use super::super::libraries::problem::Problem;
use super::super::libraries::words;
use super::Here;
use crate::i18n::t;
use crate::icons::Icon;
use crate::ui::*;

/// Beside what was pressed. When it is not the library of before, or more people
/// see it now, synchronizing asks about that.
#[component]
pub fn NotDone(
    here: Here,
    error: RwSignal<Option<ApiError>>,
    /// Before synchronizing: what is over the page is closed, because the question comes in the page.
    #[prop(optional_no_strip)]
    on_update: Option<Callback<()>>,
) -> impl IntoView {
    move || {
        let failure = error.get()?;
        let Some(why) = words::asks_first(&failure) else {
            return Some(view! { <Problem error=failure /> }.into_any());
        };
        let update = move || {
            error.set(None);
            if let Some(close) = on_update {
                close.run(());
            }
            here.update.update(|n| *n += 1);
        };
        Some(
            view! {
                <Notice mood=Mood::Warn icon=Icon::Decide title=t(why) urgent=true>
                    <p>{t("sharing.people_stopped")}</p>
                    <Button icon=Icon::Sync on_press=update>
                        {t("sharing.update_now")}
                    </Button>
                </Notice>
            }
            .into_any(),
        )
    }
}

/// The failure of a row, under all of it.
#[component]
pub fn Below(here: Here, failed: RwSignal<Option<ApiError>>) -> impl IntoView {
    move || {
        failed.with(Option::is_some).then(|| {
            view! {
                <div class="row-below">
                    <NotDone here error=failed on_update=None />
                </div>
            }
        })
    }
}
