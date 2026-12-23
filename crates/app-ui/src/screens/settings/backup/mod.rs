//! A copy of everything, encrypted with a password, and bringing it back.

mod left_out;
mod restore;

use app_shared::{ApiError, BackupSave, BackupSaved, CopyText};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use self::left_out::LeftOutList;
pub use self::restore::RestoreDialog;
use super::SectionHead;
use super::passphrase::{SHORTEST, is_easy, suggest};
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::state::app;
use crate::transport::call;
use crate::ui::{
    Button, Dialog, DialogActions, DialogBody, ErrorNotice, Field, Group, IconButton, Mood, Notice,
    Row, Tone,
};

/// When the last one was saved from here, in seconds since 1970.
const LAST: &str = "backup-last";

fn last_saved() -> Option<i64> {
    dom::remembered(LAST)?.parse().ok()
}

#[component]
pub fn BackupSection() -> impl IntoView {
    let saving = RwSignal::new(false);
    let restoring = RwSignal::new(false);
    let last = RwSignal::new(last_saved());
    let when = move || match last.get() {
        Some(at) => tf("settings.backup_last", &[("when", &i18n::ago(at))]),
        None => t("settings.backup_never"),
    };
    view! {
        <SectionHead title=t("settings.section_backup") />
        <p class="settings-lead">{t("settings.backup_lead")}</p>
        <Group note=t("settings.backup_note")>
            <div class="row" data-setting="backup_save">
                <span class="row-text">
                    <span class="row-title">{t("settings.backup_save")}</span>
                    <span class="row-sub">{when}</span>
                </span>
                <span class="row-end">
                    <Button tone=Tone::Primary icon=Icon::Backup on_press=move || saving.set(true)>
                        {t("settings.backup_save_do")}
                    </Button>
                </span>
            </div>
        </Group>
        <Group>
            <Row
                title=t("settings.backup_restore")
                text=t("settings.backup_restore_text")
                attr:data-setting="backup_restore"
            >
                <Button on_press=move || restoring.set(true)>{t("settings.backup_restore_do")}</Button>
            </Row>
        </Group>
        <Show when=move || saving.get()>
            <SaveDialog
                on_saved=move || last.set(last_saved())
                on_close=move || saving.set(false)
            />
        </Show>
        <Show when=move || restoring.get()>
            <RestoreDialog on_close=move || restoring.set(false) />
        </Show>
    }
}

/// What is wrong with the two passwords, if there is something: which field, and the sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wrong {
    TooShort { missing: usize },
    NotTheSame,
}

fn wrong_with(password: &str, again: &str) -> Option<Wrong> {
    let long = password.chars().count();
    if long < SHORTEST {
        Some(Wrong::TooShort {
            missing: SHORTEST - long,
        })
    } else if password != again {
        Some(Wrong::NotTheSame)
    } else {
        None
    }
}

/// What came of it: whoever listens hears it with the button that takes the keyboard.
const SAID: &str = "backup-said";

/// The field with the keyboard is gone, and what is left to press is «Done».
fn focus_done() {
    dom::next_frame(|| {
        if let Some(root) = dom::root() {
            dom::focus_first(&root, ".backup-done");
        }
    });
}

/// A password, hidden until somebody wants to see it.
#[component]
fn Password(
    #[prop(into)] label: String,
    value: RwSignal<String>,
    shown: RwSignal<bool>,
    #[prop(optional, into)] error: Signal<Option<String>>,
    #[prop(optional, into)] hint: Option<String>,
    #[prop(optional)] node: NodeRef<html::Input>,
    #[prop(into)] on_enter: Callback<()>,
) -> impl IntoView {
    let id = dom::uid("password");
    let help = format!("{id}-help");
    view! {
        <Field label control=id.clone() hint error>
            <span class="input-box password-box">
                <input
                    class="input"
                    id=id
                    node_ref=node
                    type=move || if shown.get() { "text" } else { "password" }
                    autocomplete="off"
                    autocapitalize="off"
                    spellcheck="false"
                    aria-describedby=help
                    aria-invalid=move || error.with(Option::is_some).then_some("true")
                    prop:value=move || value.get()
                    on:input=move |event| value.set(event_target_value(&event))
                    on:keydown=move |event| {
                        if event.key() == "Enter" && !dom::composing(&event) {
                            event.prevent_default();
                            on_enter.run(());
                        }
                    }
                />
                <IconButton
                    icon=Signal::derive(move || if shown.get() { Icon::EyeOff } else { Icon::Eye })
                    label=Signal::derive(move || {
                        t(if shown.get() { "settings.password_hide" } else { "settings.password_show" })
                    })
                    on_press=move || shown.update(|s| *s = !*s)
                />
            </span>
        </Field>
    }
}

#[component]
fn SaveDialog(
    #[prop(into)] on_saved: Callback<()>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let password = RwSignal::new(String::new());
    let again = RwSignal::new(String::new());
    let shown = RwSignal::new(false);
    // Nobody is told off before they have finished: the errors appear when they press the button.
    let tried = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let failed = RwSignal::new(None::<ApiError>);
    let saved = RwSignal::new(None::<BackupSaved>);
    let (first, second) = (NodeRef::<html::Input>::new(), NodeRef::<html::Input>::new());

    let wrong = Memo::new(move |_| password.with(|p| again.with(|a| wrong_with(p, a))));
    let first_error = move || match wrong.get() {
        Some(Wrong::TooShort { missing }) if tried.get() => {
            Some(i18n::tn("settings.password_short", missing as u32))
        }
        _ => None,
    };
    let second_error = move || {
        (tried.get() && wrong.get() == Some(Wrong::NotTheSame))
            .then(|| t("settings.password_other"))
    };
    let easy = Memo::new(move |_| password.with(|p| p.chars().count() >= SHORTEST && is_easy(p)));

    let save = move || {
        if busy.get_untracked() {
            return;
        }
        tried.set(true);
        failed.set(None);
        let field = match wrong.get_untracked() {
            Some(Wrong::TooShort { .. }) => first,
            Some(Wrong::NotTheSame) => second,
            None => {
                busy.set(true);
                let password = password.get_untracked();
                spawn_local(async move {
                    let done = call(BackupSave { password }).await;
                    let _ = busy.try_set(false);
                    match done {
                        Ok(Some(done)) => {
                            let now = (js_sys::Date::now() / 1_000.0) as i64;
                            dom::remember(LAST, &now.to_string());
                            let _ = saved.try_set(Some(done));
                            focus_done();
                            on_saved.try_run(());
                        }
                        // They closed the window where the place is chosen: what they wrote is still here.
                        Ok(None) => {}
                        Err(error) => {
                            let _ = failed.try_set(Some(error));
                        }
                    }
                });
                return;
            }
        };
        if let Some(field) = field.get_untracked() {
            let _ = field.focus();
        }
    };
    let help = move || {
        if let Some(new) = suggest() {
            password.set(new.clone());
            again.set(new);
            shown.set(true);
            tried.set(false);
        }
    };
    let copy = move || {
        let text = password.get_untracked();
        app().run_then(CopyText { text }, |()| {
            app().toasts.done(t("settings.password_copied"))
        });
    };

    view! {
        <Dialog title=t("settings.backup_save") on_close>
            {move || match saved.get() {
                Some(done) => {
                    let whole = done.left_out.is_empty();
                    let title = t(if whole { "settings.backup_saved" } else { "settings.backup_saved_some" });
                    view! {
                        <DialogBody>
                            <div id=SAID>
                                <Notice mood=if whole { Mood::Good } else { Mood::Warn } title>
                                    <p class="address">{done.path}</p>
                                    <p>{i18n::tn("settings.backup_with", done.libraries)}</p>
                                </Notice>
                            </div>
                            <LeftOutList
                                left_out=done.left_out
                                title="settings.backup_left_saved"
                                text="settings.backup_left_saved_text"
                            />
                            <p>{t("settings.backup_saved_text")}</p>
                        </DialogBody>
                        <DialogActions>
                            <Button icon=Icon::Copy on_press=copy>
                                {t("settings.password_copy")}
                            </Button>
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
                            <p>{t("settings.backup_what")}</p>
                            <Password
                                label=t("settings.password")
                                value=password
                                shown
                                error=Signal::derive(first_error)
                                hint=t("settings.password_hint")
                                node=first
                                on_enter=move || {
                                    if let Some(second) = second.get_untracked() {
                                        let _ = second.focus();
                                    }
                                }
                            />
                            <Show when=move || easy.get()>
                                <p class="password-easy" role="status">
                                    {t("settings.password_easy")}
                                </p>
                            </Show>
                            <Password
                                label=t("settings.password_again")
                                value=again
                                shown
                                error=Signal::derive(second_error)
                                node=second
                                on_enter=save
                            />
                            <button type="button" class="link-btn password-suggest" on:click=move |_| help()>
                                {t("settings.password_suggest")}
                            </button>
                            <Notice mood=Mood::Warn title=t("settings.password_warning")>
                                <p>{t("settings.password_warning_text")}</p>
                            </Notice>
                            {move || failed.get().map(|error| view! { <ErrorNotice error /> })}
                        </DialogBody>
                        <DialogActions>
                            <Button on_press=on_close>{t("common.cancel")}</Button>
                            <Button tone=Tone::Primary busy on_press=save>
                                {t("settings.backup_choose_place")}
                            </Button>
                        </DialogActions>
                    }
                        .into_any()
                }
            }}
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_password_is_long_and_written_twice() {
        assert_eq!(wrong_with("", ""), Some(Wrong::TooShort { missing: 10 }));
        assert_eq!(
            wrong_with("ñandú tr", "ñandú tr"),
            Some(Wrong::TooShort { missing: 2 })
        );
        assert_eq!(
            wrong_with("three brown cows", "three brown cow"),
            Some(Wrong::NotTheSame)
        );
        assert_eq!(wrong_with("three brown cows", "three brown cows"), None);
        // The limit is in letters, as in the program, and not in bytes.
        assert_eq!(
            wrong_with("ひみつのことばですよ", "ひみつのことばですよ"),
            None
        );
    }
}
