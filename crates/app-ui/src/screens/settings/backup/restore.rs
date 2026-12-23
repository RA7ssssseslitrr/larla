//! Bringing a backup back, and telling apart what came of it: everything went well, something was put beside what is here
//! or something could not come back.

use app_shared::{ApiError, BackupRestore, BackupRestored, ErrorCode, GetSettings};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::left_out::{LeftOutList, amount};
use super::{Password, SAID, focus_done};
use crate::i18n::{self, t, tn};
use crate::icons::{Glyph, Icon};
use crate::state::app;
use crate::transport::call;
use crate::ui::{Button, Dialog, DialogActions, DialogBody, ErrorNotice, Mood, Notice, Tone};

/// Also in the welcome, for whoever comes from another computer.
#[component]
pub fn RestoreDialog(#[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let app = app();
    let password = RwSignal::new(String::new());
    let shown = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let failed = RwSignal::new(None::<ApiError>);
    let brought = RwSignal::new(None::<BackupRestored>);
    let field = NodeRef::<html::Input>::new();
    let focus = move || {
        if let Some(Some(field)) = field.try_get_untracked() {
            let _ = field.focus();
        }
    };
    let restore = move || {
        if busy.get_untracked() {
            return;
        }
        failed.set(None);
        if password.with_untracked(String::is_empty) {
            failed.set(Some(ApiError::new(ErrorCode::Invalid).field("password")));
            return focus();
        }
        busy.set(true);
        let order = BackupRestore {
            password: password.get_untracked(),
        };
        spawn_local(async move {
            let done = call(order).await;
            let _ = busy.try_set(false);
            match done {
                Ok(Some(done)) => {
                    // On a new computer it also brings the settings and the picture.
                    if let Ok(settings) = call(GetSettings {}).await {
                        app.settings.set(settings);
                        app.picture_changed();
                    }
                    let _ = brought.try_set(Some(done));
                    focus_done();
                }
                Ok(None) => {}
                Err(error) => {
                    let _ = failed.try_set(Some(error));
                    focus();
                }
            }
        });
    };
    // What is wrong with the password goes beside it, and the rest below.
    let is_about_password = |error: &ApiError| {
        error.code == ErrorCode::WrongPassword || error.field.as_deref() == Some("password")
    };
    let beside =
        move || failed.with(|f| f.as_ref().filter(|e| is_about_password(e)).map(i18n::error));
    let below = move || failed.get().filter(|e| !is_about_password(e));

    view! {
        <Dialog title=t("settings.backup_restore") on_close>
            {move || match brought.get() {
                Some(done) => {
                    view! {
                        <DialogBody>
                            <Outcome done />
                        </DialogBody>
                        <DialogActions>
                            <Button tone=Tone::Primary class="backup-done" on_press=on_close attr:aria-describedby=SAID>
                                {t("common.done")}
                            </Button>
                        </DialogActions>
                    }
                        .into_any()
                }
                None => {
                    view! {
                        <DialogBody>
                            <p>{t("settings.backup_restore_what")}</p>
                            <Password
                                label=t("settings.password_of_backup")
                                value=password
                                shown
                                error=Signal::derive(beside)
                                node=field
                                on_enter=restore
                            />
                            {move || below().map(|error| view! { <ErrorNotice error /> })}
                        </DialogBody>
                        <DialogActions>
                            <Button on_press=on_close>{t("common.cancel")}</Button>
                            <Button tone=Tone::Primary busy on_press=restore>
                                {t("settings.backup_choose_file")}
                            </Button>
                        </DialogActions>
                    }
                        .into_any()
                }
            }}
        </Dialog>
    }
}

/// What came back, in one line for each thing that happened: the colour and the drawing tell them apart at a glance.
fn told(done: &BackupRestored) -> Vec<(Mood, Icon, String)> {
    let left = amount(&done.left_out);
    [
        (done.added, Mood::Good, Icon::Check, "settings.backup_added"),
        (
            done.beside,
            Mood::Info,
            Icon::Copy,
            "settings.backup_beside",
        ),
        (left, Mood::Warn, Icon::Warning, "settings.backup_left"),
    ]
    .into_iter()
    .filter(|(n, ..)| *n > 0)
    .map(|(n, mood, icon, text)| (mood, icon, tn(text, n)))
    .collect()
}

#[component]
fn Outcome(done: BackupRestored) -> impl IntoView {
    let told = told(&done);
    let (mood, title) = if !done.left_out.is_empty() {
        (Mood::Warn, "settings.backup_restored_some")
    } else if done.beside > 0 {
        (Mood::Info, "settings.backup_restored")
    } else {
        (Mood::Good, "settings.backup_restored")
    };
    let nothing = told.is_empty();
    view! {
        <div id=SAID>
            <Notice mood title=t(title)>
                {nothing.then(|| view! { <p>{t("settings.backup_restored_nothing")}</p> })}
                {(!nothing)
                    .then(|| {
                        view! {
                            <ul class="backup-told">
                                {told
                                    .into_iter()
                                    .map(|(mood, icon, text)| {
                                        view! {
                                            <li class=mood.class()>
                                                <Glyph icon />
                                                <span>{text}</span>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        }
                    })}
            </Notice>
        </div>
        <LeftOutList left_out=done.left_out title="settings.backup_left_see" text="settings.backup_left_text" />
        {(!done.libraries.is_empty())
            .then(|| {
                view! {
                    <section class="backup-where">
                        <h3>{t("settings.backup_where")}</h3>
                        <ul class="backup-brought">
                            {done
                                .libraries
                                .iter()
                                .map(|l| {
                                    view! { <li>{i18n::library_name(l)}</li> }
                                })
                                .collect_view()}
                        </ul>
                    </section>
                    {done.was_shared.then(|| view! { <p class="muted">{t("settings.backup_restored_shared")}</p> })}
                    <p class="muted">{t("settings.backup_restored_text")}</p>
                }
            })}
    }
}

#[cfg(test)]
mod tests {
    use app_shared::{LeftOut, SkippedFile};

    use super::*;

    #[test]
    fn each_thing_that_happened_has_its_line_and_what_did_not_happen_has_none() {
        let moods = |done: &BackupRestored| told(done).iter().map(|t| t.0).collect::<Vec<_>>();
        let mut done = BackupRestored::default();
        assert!(moods(&done).is_empty());
        done.added = 3;
        assert_eq!(moods(&done), [Mood::Good]);
        done.beside = 1;
        done.left_out = vec![LeftOut {
            library: "Work".into(),
            file: SkippedFile {
                path: "a.md".into(),
                reason: "damaged".into(),
            },
        }];
        assert_eq!(moods(&done), [Mood::Good, Mood::Info, Mood::Warn]);
    }
}
