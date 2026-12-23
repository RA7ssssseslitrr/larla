//! The AI programs of this computer: connect the library to them and see what is installed in each one.

mod access;
mod installed;
mod programs;
pub(super) mod words;

use app_shared::{ApiError, ListAiTools, ListInstalled};
use leptos::prelude::*;

use crate::i18n::t;
use crate::parts::Page;
use crate::state::{Load, app, ask};
use crate::ui::{ErrorNotice, Skeleton};

/// What could not be installed or taken away, when the place where it was asked for is gone.
pub(super) fn tell_failure(error: &ApiError) {
    let toasts = app().toasts;
    match words::install_words(error) {
        Some(key) => toasts.careful(t(key), None),
        None => toasts.error(error),
    }
}

#[component]
pub fn AiPrograms() -> impl IntoView {
    let app = app();
    // Asked again after installing a program, without leaving the screen.
    let again = RwSignal::new(0u32);
    let tools = ask(move || {
        again.track();
        Some(ListAiTools {})
    });
    let installed = ask(move || {
        again.track();
        app.follow_content();
        Some(ListInstalled {})
    });
    let look_again = Callback::from(move || again.update(|n| *n += 1));
    // Only these two change what is drawn: what the person is doing in a program is not drawn again with each answer.
    let failure = Memo::new(move |_| {
        tools.with(|t| match t {
            Load::Failed(error) => Some(error.clone()),
            _ => None,
        })
    });
    let waiting = Memo::new(move |_| tools.with(|t| *t == Load::Waiting));
    view! {
        <Page title=t("ai.title") text=t("ai.text")>
            <access::Access />
            {move || {
                if let Some(error) = failure.get() {
                    return view! { <ErrorNotice error retry=look_again /> }.into_any();
                }
                if waiting.get() {
                    return view! { <Skeleton rows=3 /> }.into_any();
                }
                view! {
                    <programs::Programs tools look_again />
                    <installed::Installed installed tools look_again />
                }
                    .into_any()
            }}
        </Page>
    }
}
