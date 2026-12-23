//! The keyboard shortcuts: they are recorded by pressing them.

use app_shared::{ApiError, CopyText, Shortcuts, TryQuickKeys};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::recording::{Heard, Refused, Which, hear};
use super::{SectionHead, focus_title, try_shortcuts};
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::nav::{Route, Section};
use crate::state::app;
use crate::transport::call;
use crate::ui::{Button, Go, Group, IconButton, Keys, TechnicalDetails, Tone};

/// What is said under a shortcut.
#[derive(Clone, Debug, PartialEq)]
enum Said {
    Refused(Refused),
    Failed(ApiError),
}

fn sentence(refused: Refused) -> String {
    match refused {
        Refused::Writes => t("settings.keys_write"),
        Refused::NeedsTwo => t("settings.keys_need_two"),
        Refused::OfTheSystem => t("settings.keys_of_the_system"),
        Refused::OfEveryProgram => t("settings.keys_of_every_program"),
        Refused::Sign => t("settings.keys_sign"),
        Refused::Taken(by) => tf("settings.keys_taken", &[("name", &t(by.label()))]),
    }
}

#[component]
pub fn ShortcutsSection() -> impl IntoView {
    let app = app();
    let shortcuts = Memo::new(move |_| app.settings.with(|s| s.shortcuts.clone()));
    let changed = Memo::new(move |_| shortcuts.with(|s| *s != Shortcuts::default()));
    // Only one is being recorded at a time.
    let recording = RwSignal::new(None::<Which>);
    let usual = move || {
        let before = shortcuts.get_untracked();
        recording.set(None);
        spawn_local(async move {
            match try_shortcuts(|s| *s = Shortcuts::default()).await {
                Ok(()) => {
                    app.toasts.done_with(
                        t("settings.keys_usual_done"),
                        t("common.undo"),
                        move || {
                            let before = before.clone();
                            spawn_local(async move {
                                if let Err(error) = try_shortcuts(|s| *s = before.clone()).await {
                                    app.toasts.error(&error);
                                }
                            });
                        },
                    );
                    if recording.try_get_untracked().is_some() {
                        focus_title();
                    }
                }
                Err(error) => app.toasts.error(&error),
            }
        });
    };
    // Once read, it is old news.
    on_cleanup(move || app.keys_refused.set(None));
    let by_hand = move || app.quick_command().is_some();
    let closed = move || {
        app.settings
            .with(|s| !s.running.keep_in_background && !s.shortcuts.quick_window.is_empty())
    };
    view! {
        <SectionHead
            title=t("settings.section_shortcuts")
            aside=move || {
                view! {
                    <Show when=move || changed.get()>
                        <Button tone=Tone::Quiet icon=Icon::Undo on_press=usual>
                            {t("settings.keys_usual")}
                        </Button>
                    </Show>
                }
            }
        />
        <Group title=t("settings.keys_everywhere")>
            {move || match app.quick_command() {
                Some(command) => view! { <ByHand command /> }.into_any(),
                None => view! { <ShortcutRow which=Which::QuickWindow shortcuts recording /> }.into_any(),
            }}
            <Show when=move || closed() && !by_hand()>
                <div class="row keys-closed">
                    <span class="row-text row-sub">{t("settings.keys_closed")}</span>
                    <Go to=Route::Settings(Section::General) class="text-link">
                        {t("settings.keys_closed_go")}
                    </Go>
                </div>
            </Show>
        </Group>
        <Group title=t("settings.keys_window") note=t("settings.keys_note")>
            <ShortcutRow which=Which::Search shortcuts recording />
            <ShortcutRow which=Which::NewItem shortcuts recording />
            <ShortcutRow which=Which::Copy shortcuts recording />
        </Group>
    }
}

/// The keys of the quick window, where only the settings of the system can give them.
#[component]
fn ByHand(command: String) -> impl IntoView {
    let copied = command.clone();
    view! {
        <div class="row" data-setting="quick_window">
            <span class="row-text">
                <span class="row-title">{t("settings.shortcut_quick_window")}</span>
                <span class="row-sub">
                    {t("settings.keys_by_hand")} {i18n::gap()} {t("settings.keys_by_hand_text")}
                </span>
                <code class="quick-command">{command}</code>
            </span>
            <span class="row-end">
                <IconButton
                    icon=Icon::Copy
                    label=t("settings.keys_by_hand_copy")
                    on_press=move || {
                        app()
                            .run_then(
                                CopyText { text: copied.clone() },
                                |()| app().toasts.done(t("item.copied")),
                            )
                    }
                />
            </span>
        </div>
    }
}

/// One shortcut: press its button and then the keys.
#[component]
fn ShortcutRow(
    which: Which,
    shortcuts: Memo<Shortcuts>,
    recording: RwSignal<Option<Which>>,
) -> impl IntoView {
    let app = app();
    let button = NodeRef::<html::Button>::new();
    let said = RwSignal::new(None::<Said>);
    let busy = RwSignal::new(false);
    let now = Memo::new(move |_| shortcuts.with(|s| which.of(s).to_owned()));
    let usual = Shortcuts::default();
    let usual = StoredValue::new(which.of(&usual).to_owned());
    let listening = Memo::new(move |_| recording.get() == Some(which));
    let help = dom::uid("keys");
    let of_the_system = move || which == Which::QuickWindow && said.with(Option::is_none);
    let refused = move || {
        app.keys_refused
            .get()
            .filter(|_| of_the_system())
            .map(|refused| {
                let keys = app.keys_said(&refused.keys);
                view! {
                    <p class="shortcut-bad">{tf(refused.why_not(), &[("keys", &keys)])}</p>
                    {refused.error.detail.map(|d| view! { <TechnicalDetails>{d}</TechnicalDetails> })}
                }
            })
    };
    let focus = move || {
        if let Some(button) = button.try_get_untracked().flatten() {
            let _ = button.focus();
        }
    };
    // They did not work when the program started.
    let is_idle = move || which == Which::QuickWindow && !app.quick_keys_work();
    let again = move || {
        if busy.get_untracked() {
            return;
        }
        said.set(None);
        busy.set(true);
        spawn_local(async move {
            let tried = call(TryQuickKeys {}).await;
            let _ = busy.try_set(false);
            match tried {
                Ok(()) => {
                    app.idle_keys.set(None);
                    let keys = app
                        .settings
                        .with_untracked(|s| app.keys_said(&s.shortcuts.quick_window));
                    let text = tf("settings.keys_work", &[("keys", &keys)]);
                    app.toasts.done(text);
                    focus();
                }
                Err(error) => {
                    let _ = said.try_set(Some(Said::Failed(error)));
                }
            }
        });
    };
    let says_idle = move || {
        let of_these = said.with(|s| !matches!(s, Some(Said::Refused(_))));
        is_idle() && of_these && app.keys_refused.with(Option::is_none)
    };
    let why_idle = move || match said.get() {
        Some(Said::Failed(error)) => i18n::error(&error),
        _ => t("settings.keys_idle"),
    };

    let save = move |keys: String| {
        recording.set(None);
        said.set(None);
        if keys == now.get_untracked() {
            // The other program may be closed now.
            if is_idle() {
                again();
            }
            return;
        }
        busy.set(true);
        spawn_local(async move {
            let saved = try_shortcuts(|s| which.put(s, keys.clone())).await;
            let _ = busy.try_set(false);
            if let Err(error) = saved {
                let _ = said.try_set(Some(Said::Failed(error)));
            }
        });
    };
    let press = move |event: web_sys::KeyboardEvent| {
        if !listening.get_untracked() {
            return;
        }
        let heard = shortcuts.with_untracked(|all| {
            hear(
                &event.key(),
                &event.code(),
                dom::held(&event),
                app.is_mac(),
                which,
                all,
            )
        });
        if heard == Heard::Leave {
            return recording.set(None);
        }
        // Neither the window nor the browser do what those keys do.
        event.prevent_default();
        event.stop_propagation();
        if event.repeat() {
            return;
        }
        match heard {
            Heard::More | Heard::Leave => {}
            Heard::Stop => {
                recording.set(None);
                said.set(None);
            }
            Heard::Refused(why) => said.set(Some(Said::Refused(why))),
            Heard::Keys(keys) => save(keys),
        }
    };
    let name = t(which.label());
    let called = name.clone();
    let label = move || {
        let keys = Some(app.keys_said(&now.get()))
            .filter(|k| !k.is_empty())
            .unwrap_or_else(|| t("settings.keys_none"));
        tf(
            "settings.keys_change",
            &[("name", &called), ("keys", &keys)],
        )
    };

    view! {
        <div class="row shortcut" data-setting=which.id()>
            <span class="row-text">
                <span class="row-title">{name}</span>
                <span class="row-sub">{t(which.hint())}</span>
            </span>
            <span class="row-end">
                <button
                    type="button"
                    class="shortcut-keys"
                    class:listening=move || listening.get()
                    node_ref=button
                    aria-label=label
                    aria-pressed=move || listening.get().to_string()
                    aria-busy=move || busy.get().then_some("true")
                    aria-describedby=help.clone()
                    on:click=move |_| {
                        said.set(None);
                        if which == Which::QuickWindow {
                            app.keys_refused.set(None);
                        }
                        recording.update(|r| *r = if *r == Some(which) { None } else { Some(which) });
                    }
                    on:keydown=press
                    on:keyup=move |event| {
                        // Letting go of the space bar would press the button again.
                        if listening.get_untracked() {
                            event.prevent_default();
                        }
                    }
                    // It also comes when the section goes away with the keyboard on it.
                    on:blur=move |_| {
                        if listening.try_get_untracked() == Some(true) {
                            recording.set(None);
                        }
                    }
                >
                    {move || {
                        if listening.get() {
                            view! { <span class="shortcut-wait">{t("settings.keys_press")}</span> }.into_any()
                        } else if now.with(String::is_empty) {
                            view! { <span class="muted">{t("settings.keys_none")}</span> }.into_any()
                        } else {
                            view! { <Keys shortcut=now /> }.into_any()
                        }
                    }}
                </button>
                <IconButton
                    icon=Icon::Undo
                    label=tf("settings.keys_usual_one", &[("name", &t(which.label()))])
                    disabled=move || now.with(|n| usual.with_value(|u| n == u))
                    on_press=move || {
                        let keys = usual.get_value();
                        let taken = shortcuts.with_untracked(|all| super::recording::taken(&keys, app.is_mac(), which, all));
                        match taken {
                            Some(by) => said.set(Some(Said::Refused(Refused::Taken(by)))),
                            None => save(keys),
                        }
                        focus();
                    }
                />
                <IconButton
                    icon=Icon::Close
                    label=tf("settings.keys_clear", &[("name", &t(which.label()))])
                    disabled=move || now.with(String::is_empty)
                    on_press=move || {
                        save(String::new());
                        focus();
                    }
                />
            </span>
            <div class="shortcut-said" id=help aria-live="polite">
                {move || {
                    said.get()
                        .map(|said| match said {
                            Said::Refused(why) => view! { <p class="shortcut-bad">{sentence(why)}</p> }.into_any(),
                            Said::Failed(_) if is_idle() => ().into_any(),
                            Said::Failed(error) => {
                                view! { <p class="shortcut-bad">{i18n::error(&error)}</p> }.into_any()
                            }
                        })
                }}
                {refused}
                <Show when=says_idle>
                    <p>
                        <span class="shortcut-bad">{why_idle}</span>
                        {i18n::gap()}
                        <button
                            type="button"
                            class="link-btn"
                            aria-busy=move || busy.get().then_some("true")
                            on:click=move |_| again()
                        >
                            {t("common.retry")}
                        </button>
                    </p>
                </Show>
                {move || listening.get().then(|| view! { <p class="muted">{t("settings.keys_press_help")}</p> })}
            </div>
        </div>
    }
}
