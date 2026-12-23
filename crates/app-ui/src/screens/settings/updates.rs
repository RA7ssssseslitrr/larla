//! New versions of the program: the question of every day, which nobody notices unless there is something new, and the
//! part of «About» where one is looked for and installed, or downloaded where the program cannot do it. Nothing is ever
//! installed by itself.

use std::cell::Cell;

use app_shared::{ApiError, CheckUpdate, InstallUpdate, OpenLink, PROJECT_URL, UpdateInfo};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};

use crate::dom;
use crate::i18n::{t, tf};
use crate::icons::Icon;
use crate::nav::{Route, Section};
use crate::state::app;
use crate::transport::call;
use crate::ui::{Button, ErrorNotice, Go, Group, Row, Tone};

/// Where the last answer is kept.
const KEPT: &str = "update-asked";
/// The program first shows what the person came for.
const AFTER: u64 = 5_000;
/// Programs stay open for days: every hour it looks whether the day has changed.
const AGAIN: u64 = 60 * 60 * 1_000;

/// What the program answered the last time that it was asked.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Asked {
    /// Days since 1970, in the time of the person.
    day: i64,
    /// The version that asked. A newer one has nothing to do with that answer.
    version: String,
    found: Option<UpdateInfo>,
}

impl Asked {
    fn read() -> Option<Asked> {
        serde_json::from_str(&dom::remembered(KEPT)?).ok()
    }

    fn keep(version: String, found: Option<UpdateInfo>) {
        let asked = Asked {
            day: today(),
            version,
            found,
        };
        if let Ok(text) = serde_json::to_string(&asked) {
            dom::remember(KEPT, &text);
        }
    }
}

fn today() -> i64 {
    let now = js_sys::Date::new_0();
    let minutes = now.get_time() / 60_000.0 - now.get_timezone_offset();
    (minutes / (24.0 * 60.0)).floor() as i64
}

/// What to show without asking, and whether it is time to ask.
fn due(last: Option<Asked>, today: i64, version: &str) -> (Option<UpdateInfo>, bool) {
    match last {
        Some(asked) if asked.version == version => (asked.found, asked.day != today),
        _ => (None, true),
    }
}

/// Asks once a day, some seconds after starting. If it fails nobody is told: tomorrow will do.
pub fn ask_every_day() {
    thread_local! {
        static STARTED: Cell<bool> = const { Cell::new(false) };
    }
    // Changing the language draws the window again, and with it comes here again.
    if !STARTED.replace(true) {
        dom::after(AFTER, turn);
    }
}

fn turn() {
    dom::after(AGAIN, turn);
    let app = app();
    let Some(info) = app.info.get_untracked().filter(|i| i.updates) else {
        return;
    };
    let wanted = app
        .settings
        .with_untracked(|s| s.privacy.check_updates && !s.privacy.offline);
    if !wanted {
        return;
    }
    let (found, ask) = due(Asked::read(), today(), &info.version);
    if found.is_some() {
        app.update.set(found);
    }
    if ask {
        spawn_local(async move {
            if let Ok(found) = call(CheckUpdate {}).await {
                Asked::keep(info.version, found.clone());
                app.update.set(found);
            }
        });
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Step {
    /// Nobody has asked, or what was found is in `App::update`.
    Quiet,
    Asking,
    Latest,
    Installing,
    Failed(ApiError),
}

/// Look for a new version, read what it brings and install it.
#[component]
pub fn Updates(#[prop(into)] version: String) -> impl IntoView {
    let app = app();
    let step = RwSignal::new(Step::Quiet);
    let offline = Memo::new(move |_| app.settings.with(|s| s.privacy.offline));
    let look = {
        let version = version.clone();
        move || {
            let version = version.clone();
            step.set(Step::Asking);
            spawn_local(async move {
                let next = match call(CheckUpdate {}).await {
                    Ok(found) => {
                        Asked::keep(version, found.clone());
                        let next = if found.is_some() {
                            Step::Quiet
                        } else {
                            Step::Latest
                        };
                        app.update.set(found);
                        next
                    }
                    Err(error) => Step::Failed(error),
                };
                let _ = step.try_set(next);
            });
        }
    };
    let install = move || {
        step.set(Step::Installing);
        spawn_local(async move {
            // If it goes well the program closes, and there is nobody left to read the answer.
            if let Err(error) = call(InstallUpdate {}).await {
                let _ = step.try_set(Step::Failed(error));
            }
        });
    };
    let text = move || match step.get() {
        _ if offline.get() => t("settings.update_offline"),
        Step::Asking => t("settings.update_asking"),
        Step::Latest => t("settings.update_latest"),
        _ if app.update.with(Option::is_some) => t("settings.update_found"),
        _ if app.settings.with(|s| s.privacy.check_updates) => t("settings.update_by_itself"),
        _ => t("settings.update_by_hand"),
    };
    view! {
        <Group>
            <div class="row" data-setting="version">
                <span class="row-text">
                    <span class="row-title">{tf("settings.version_now", &[("version", &version)])}</span>
                    <span class="row-sub" role="status">
                        {text}
                    </span>
                </span>
                <span class="row-end">
                    // There is nothing to press without internet, but there is a way out.
                    <Show
                        when=move || !offline.get()
                        fallback=|| {
                            view! {
                                <Go to=Route::Settings(Section::Privacy) class="btn">
                                    {t("common.offline_change")}
                                </Go>
                            }
                        }
                    >
                        <Button
                            busy=move || step.with(|s| *s == Step::Asking)
                            disabled=move || step.with(|s| *s == Step::Installing)
                            on_press=look.clone()
                        >
                            {t("settings.update_look")}
                        </Button>
                    </Show>
                </span>
            </div>
            {move || {
                app.update
                    .get()
                    .map(|found| {
                        let notes = found.notes.trim().to_owned();
                        let title = if notes.is_empty() { "settings.version_now" } else { "settings.update_version" };
                        view! {
                            <div class="row update">
                                <h3>{tf(title, &[("version", &found.version)])}</h3>
                                // Written by whoever publishes the program: only as text.
                                {(!notes.is_empty())
                                    .then(|| view! { <p class="update-notes" tabindex="0">{notes}</p> })}
                                <div class="update-do">
                                    {if found.by_hand {
                                        view! {
                                            <Button
                                                tone=Tone::Primary
                                                icon=Icon::External
                                                on_press=move || {
                                                    app.run(OpenLink { url: format!("{PROJECT_URL}/releases/latest") })
                                                }
                                            >
                                                {t("settings.update_download")}
                                            </Button>
                                            <span class="hint">{t("settings.update_download_text")}</span>
                                        }
                                            .into_any()
                                    } else {
                                        view! {
                                            <Button
                                                tone=Tone::Primary
                                                icon=Icon::Install
                                                busy=move || step.with(|s| *s == Step::Installing)
                                                disabled=offline
                                                on_press=install
                                            >
                                                {t("settings.update_install")}
                                            </Button>
                                            <span class="hint">{t("settings.update_closes")}</span>
                                        }
                                            .into_any()
                                    }}
                                </div>
                            </div>
                        }
                    })
            }}
            {move || match step.get() {
                Step::Failed(error) => Some(view! { <div class="group-notice"><ErrorNotice error /></div> }),
                _ => None,
            }}
        </Group>
    }
}

/// The version alone, in a copy that does not bring its own new versions.
#[component]
pub fn OnlyVersion(#[prop(into)] version: String) -> impl IntoView {
    view! {
        <Group attr:data-setting="version">
            <Row title=tf("settings.version_now", &[("version", &version)]) text=t("settings.update_elsewhere") />
        </Group>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(day: i64, version: &str, found: Option<&str>) -> Option<Asked> {
        Some(Asked {
            day,
            version: version.into(),
            found: found.map(|version| UpdateInfo {
                version: version.into(),
                notes: String::new(),
                by_hand: false,
            }),
        })
    }

    #[test]
    fn it_asks_once_a_day() {
        assert_eq!(due(None, 10, "1.0.0"), (None, true));
        assert_eq!(due(asked(10, "1.0.0", None), 10, "1.0.0"), (None, false));
        assert_eq!(due(asked(9, "1.0.0", None), 10, "1.0.0"), (None, true));
        assert!(
            due(asked(11, "1.0.0", None), 10, "1.0.0").1,
            "the clock was put right"
        );
    }

    #[test]
    fn what_was_found_is_said_all_day_and_forgotten_once_installed() {
        let (found, ask) = due(asked(10, "1.0.0", Some("1.1.0")), 10, "1.0.0");
        assert_eq!(
            (found.map(|f| f.version).as_deref(), ask),
            (Some("1.1.0"), false)
        );
        assert_eq!(
            due(asked(10, "1.0.0", Some("1.1.0")), 10, "1.1.0"),
            (None, true)
        );
    }
}
