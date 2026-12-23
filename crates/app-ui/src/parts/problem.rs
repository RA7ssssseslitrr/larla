use app_shared::ApiError;
use leptos::prelude::*;

use crate::ui::failure_notice;

/// A failure said with words of the place where it happens, because there the person can do something more precise than
/// what [`crate::i18n::error`] says for every screen. Inside go the buttons that help, instead of the usual way out.
#[component]
pub fn Problem(
    #[prop(into)] text: String,
    error: ApiError,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    failure_notice(error, Some(text), children, None)
}
