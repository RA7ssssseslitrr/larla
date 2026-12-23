//! The interface of the program. `README.md` explains how to add a screen, a sentence or a component.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]

pub mod dom;
pub mod failure;
pub mod i18n;
pub mod icons;
pub mod keys;
mod look;
pub mod nav;
pub mod parts;
mod saving;
pub mod screens;
pub mod state;
#[cfg(test)]
mod styles;
pub mod theme;
pub mod transport;
pub mod ui;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::i18n::t;
use crate::nav::Route;
use crate::parts::LinkGuard;
use crate::state::{App, Start, app};
use crate::ui::toast::ToastLayer;
use crate::ui::tooltip::TooltipLayer;
use crate::ui::{Button, ErrorNotice, Tone};

/// Draws the window. `?window=quick` is the small one that opens with the global shortcut.
pub fn start() {
    std::panic::set_hook(Box::new(|info| {
        dom::log_error(&info.to_string());
        // The page can no longer answer: `index.html` keeps a notice for this.
        let _ = document()
            .document_element()
            .map(|root| root.set_attribute("data-broken", ""));
    }));
    #[cfg(any(feature = "demo", feature = "dev-bridge"))]
    transport::say_it_is_for_trying();
    let quick = dom::page_parameter("window").as_deref() == Some("quick")
        || window().location().hash().is_ok_and(|h| h == "#quick");
    // «Reload» or «Back», in the menu of the webview, would take away what the person is doing.
    let menu = window_event_listener(leptos::ev::contextmenu, |event| {
        let over = event
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        if !over.is_some_and(|e| dom::menu_is_useful(&e)) {
            event.prevent_default();
        }
    });
    // Like the window, it lives as long as the program.
    std::mem::forget(menu);
    ui::keyboard::keep();
    mount_to_body(move || view! { <Root quick /> });
}

#[component]
fn Root(quick: bool) -> impl IntoView {
    let app = App::new(quick);
    look::follow(app);
    app.nav.start();
    app.start();
    if let Some(root) = dom::root() {
        let _ = root.set_attribute("data-window", if quick { "quick" } else { "main" });
    }

    // Changing the language draws everything again: every `t(…)` is asked for once more.
    let lang = Memo::new(move |_| app.lang());
    let started = app.started();
    if quick {
        // Nobody looks at the hidden window while the other one tries again: each time it is shown, it tries by itself.
        let shown = window_event_listener(leptos::ev::focus, move |event| {
            let this = event.target().is_some_and(|t| t == window().into());
            if this && matches!(started.get_untracked(), Start::Failed(_)) {
                app.load();
            }
        });
        on_cleanup(move || shown.remove());
    }
    move || {
        let lang = lang.get();
        i18n::use_lang(lang);
        if let Some(root) = dom::root() {
            let _ = root.set_attribute("lang", lang.as_str());
        }
        match started.get() {
            Start::Loading => ().into_any(),
            Start::Failed(error) => view! { <CannotStart error /> }.into_any(),
            Start::Ready => view! {
                <div class="wallpaper" aria-hidden="true"></div>
                {if quick {
                    view! { <screens::quick::Quick /> }.into_any()
                } else {
                    view! { <Main /> }.into_any()
                }}
                <LinkGuard />
                <ToastLayer toasts=app.toasts />
                <TooltipLayer />
            }
            .into_any(),
        }
    }
}

#[component]
fn Main() -> impl IntoView {
    let nav = app().nav;
    if !app().settings.with_untracked(|s| s.onboarded) && nav.route_untracked() == Route::Home {
        nav.replace(Route::Welcome);
    }
    screens::settings::updates::ask_every_day();
    // The first steps go alone: the rest of the window would only distract from them.
    let welcome = Memo::new(move |_| nav.route() == Route::Welcome);
    move || {
        if welcome.get() {
            view! {
                <main class="content welcome-window" id="content" tabindex="-1">
                    <screens::Outlet />
                </main>
            }
            .into_any()
        } else {
            view! { <screens::shell::Shell /> }.into_any()
        }
    }
}

#[component]
fn CannotStart(error: app_shared::ApiError) -> impl IntoView {
    view! {
        <main class="content cannot-start">
            <h1>{t("errors.cannot_start")}</h1>
            <ErrorNotice error />
            <Button tone=Tone::Primary on_press=|| app().load()>
                {t("common.retry")}
            </Button>
        </main>
    }
}
