//! Why a library was not shared: said in the window, or wherever the person is if they closed it.

use app_shared::*;
use leptos::prelude::*;

use super::super::super::libraries::problem::Problem;
use super::super::super::libraries::words::why;
use super::Work;
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::state::app;
use crate::ui::*;

/// GitHub made the place with other doors than the ones that were asked for: nothing was sent, and it has to be removed
/// there.
fn opened(error: &ApiError) -> Option<&'static str> {
    match (error.code, error.field.as_deref()) {
        (ErrorCode::NotAllowed, Some("now_public")) => Some("sharing.share_opened_title"),
        (ErrorCode::NotAllowed, Some("now_organization")) => Some("sharing.share_opened_org"),
        _ => None,
    }
}

fn settings_of(address: &str) -> String {
    format!("https://{address}/settings")
}

#[component]
pub fn Failed(work: Work) -> impl IntoView {
    move || {
        let error = work.error.get()?;
        let Some(title) = opened(&error) else {
            return Some(view! { <Problem error retry=move || work.share() /> }.into_any());
        };
        let page = settings_of(&untrack(|| work.address()));
        Some(
            view! {
                <Notice mood=Mood::Bad icon=Icon::Globe title=t(title)>
                    <p>{t("sharing.share_opened_text")}</p>
                    <Button icon=Icon::External on_press=move || app().ask_to_open(page.clone())>
                        {t("sharing.stop_everywhere_open")}
                    </Button>
                </Notice>
            }
            .into_any(),
        )
    }
}

/// The window was closed while it was being sent: the end is said wherever the person is, and of which library.
pub fn ended_alone(library: &str, address: &str, answer: ApiResult<LibraryInfo>) {
    let toasts = app().toasts;
    let error = match answer {
        Ok(shared) => {
            let name = i18n::library_name(&shared);
            return toasts.done(tf("sharing.shared_title", &[("name", &name)]));
        }
        Err(error) => error,
    };
    // Its page says it, with what can be done.
    if error.field.as_deref() == Some("left_behind") {
        return toasts.error(&error);
    }
    let name = untrack(|| app().library(library))
        .map(|l| i18n::library_name(&l))
        .unwrap_or_default();
    let of_it = |why: String| tf("sharing.not_shared_why", &[("name", &name), ("why", &why)]);
    if opened(&error).is_some() {
        let page = settings_of(address);
        return toasts.info_with(
            of_it(t("sharing.share_opened_text")),
            t("sharing.stop_everywhere_open"),
            move || app().ask_to_open(page.clone()),
        );
    }
    let why = match error.field.as_deref() {
        Some("by_ai") => t("sharing.ai_more"),
        _ => why(&error),
    };
    toasts.error_saying(of_it(why), &error);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_with_other_doors_is_not_a_library_to_synchronize() {
        let refused = |field: &str| ApiError::new(ErrorCode::NotAllowed).field(field);
        assert!(opened(&refused("now_public")).is_some());
        assert!(opened(&refused("now_organization")).is_some());
        assert!(opened(&refused("by_ai")).is_none());
        assert!(opened(&ErrorCode::NoConnection.into()).is_none());
        assert_eq!(
            settings_of("github.com/ana/recetas"),
            "https://github.com/ana/recetas/settings"
        );
    }
}
