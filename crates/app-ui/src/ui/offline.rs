//! «Work offline»: what cannot be done meanwhile, and going back online without leaving the place.

use app_shared::SaveSettings;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::button::{Button, Tone};
use super::feedback::Notice;
use crate::i18n::t;
use crate::icons::Icon;
use crate::state::app;
use crate::transport::call;

pub fn is_offline() -> bool {
    app().settings.with(|s| s.privacy.offline)
}

/// Only while the person works offline: why something here cannot be done now.
#[component]
pub fn OfflineNote(#[prop(into)] text: String) -> impl IntoView {
    let offline = Memo::new(|_| is_offline());
    move || {
        let text = text.clone();
        offline.get().then(|| {
            view! {
                <Notice icon=Icon::Offline title=t("errors.offline_title")>
                    <p>{text}</p>
                    <GoOnline />
                </Notice>
            }
        })
    }
}

/// Turns «Work offline» off. It is for the whole program, so it says it and can be undone.
#[component]
pub fn GoOnline(#[prop(optional)] tone: Tone) -> impl IntoView {
    let busy = RwSignal::new(false);
    let press = move || {
        busy.set(true);
        go_online(move || {
            let _ = busy.try_set(false);
        });
    };
    view! {
        <Button tone icon=Icon::Globe busy on_press=press>
            {t("errors.go_online")}
        </Button>
    }
}

/// It is saved at once and seen after: whatever waits for the connection asks again when the setting changes, and by
/// then the program has to be online.
pub(crate) fn go_online(then: impl FnOnce() + 'static) {
    let app = app();
    let mut settings = app.settings.get_untracked();
    settings.privacy.offline = false;
    spawn_local(async move {
        match call(SaveSettings { settings }).await {
            Ok(_) => {
                app.settings.update(|s| s.privacy.offline = false);
                let said = t("errors.online_again");
                // Nothing outside an open dialog can be pressed: a button there would be a dead one.
                let inside = document().query_selector("dialog[open]");
                if inside.is_ok_and(|d| d.is_some()) {
                    app.toasts.done(said);
                } else {
                    app.toasts.done_with(said, t("common.undo"), move || {
                        app.change_settings(|s| s.privacy.offline = true)
                    });
                }
            }
            Err(error) => app.toasts.error(&error),
        }
        then();
    });
}
