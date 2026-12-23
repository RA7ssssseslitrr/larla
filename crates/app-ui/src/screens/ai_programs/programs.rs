//! The programs that were found on this computer, and how to connect the library to each one.

use app_shared::{AiTool, ApiError, ConnectAiTool, CopyText, ErrorCode, ShowSettingsCopies};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::words::{self, Paste};
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::parts::{Fold, Problem};
use crate::state::{Load, app};
use crate::transport::call;
use crate::ui::{Badge, Button, EmptyState, ErrorNotice, Group, Mood, Tone};

#[component]
pub fn Programs(tools: RwSignal<Load<Vec<AiTool>>>, look_again: Callback<()>) -> impl IntoView {
    let app = app();
    let on = Memo::new(move |_| app.settings.with(|s| s.ai.enabled));
    let all = move || tools.with(|t| t.ready().cloned().unwrap_or_default());
    // The ones that were connected or taken away here: what to do next is said in their line.
    let changed = RwSignal::new(Vec::<String>::new());
    let found = Memo::new(move |_| {
        let is_useful = |t: &AiTool| {
            on.get()
                || t.connected
                || t.other_folder.is_some()
                || changed.with(|c| c.contains(&t.id))
        };
        all()
            .into_iter()
            .filter(|t| t.found && is_useful(t))
            .collect::<Vec<_>>()
    });
    let some = Memo::new(move |_| !found.with(Vec::is_empty));
    let missing = Memo::new(move |_| {
        let names = all().into_iter().filter(|t| !t.found).map(|t| t.name);
        i18n::list(&names.filter(|n| !n.is_empty()).collect::<Vec<_>>())
    });
    let other = Memo::new(move |_| all().into_iter().find(|t| t.name.is_empty()));
    let search = move || view! { <Button on_press=look_again>{t("ai.look_again")}</Button> };
    move || {
        // Turned off and with nothing to undo: there is nothing to say.
        (on.get() || some.get()).then(|| {
            view! {
                <Group title=t("ai.programs")>
                    <For each=move || found.get() key=|tool| tool.id.clone() let:tool>
                        <Program tool tools on changed />
                    </For>
                    {move || {
                        (!some.get())
                            .then(|| {
                                view! {
                                    <EmptyState
                                        icon=Icon::Ai
                                        title=t("ai.none_found")
                                        text=tf("ai.none_found_text", &[("names", &missing.get())])
                                    >
                                        {search()}
                                    </EmptyState>
                                }
                            })
                    }}
                </Group>
                {move || on.get().then(|| view! { <Others some missing other search /> })}
            }
        })
    }
}

/// The programs that are not on this computer, and what to paste in one that this program does not know.
#[component]
fn Others(
    some: Memo<bool>,
    missing: Memo<String>,
    other: Memo<Option<AiTool>>,
    #[prop(into)] search: ViewFn,
) -> impl IntoView {
    view! {
        <Fold title=t("ai.more_programs")>
            {move || {
                (some.get() && !missing.with(String::is_empty))
                    .then(|| {
                        view! {
                            <p>{tf("ai.missing", &[("names", &missing.get())])}</p>
                            <p>{search.run()}</p>
                        }
                    })
            }}
            {move || other.get().map(|tool| view! { <HowTo tool /> })}
        </Fold>
    }
}

#[component]
fn Program(
    tool: AiTool,
    tools: RwSignal<Load<Vec<AiTool>>>,
    /// AIs can read something.
    #[prop(into)]
    on: Signal<bool>,
    changed: RwSignal<Vec<String>>,
) -> impl IntoView {
    let line = NodeRef::<html::Div>::new();
    let id = StoredValue::new(tool.id.clone());
    let name = StoredValue::new(tool.name.clone());
    let can_connect = tool.can_connect;
    let now = Memo::new(move |_| {
        tools.with(|t| {
            let mut all = t.ready()?.iter();
            all.find(|t| t.id == id.get_value()).cloned()
        })
    });
    let connected = Memo::new(move |_| now.with(|t| t.as_ref().is_some_and(|t| t.connected)));
    let elsewhere = Memo::new(move |_| now.with(|t| t.as_ref()?.other_folder.clone()));
    let is_elsewhere = Memo::new(move |_| elsewhere.with(Option::is_some));
    let copies = Memo::new(move |_| now.with(|t| t.as_ref()?.copies.clone()));
    let busy = RwSignal::new(false);
    let failure = RwSignal::new(None::<ApiError>);
    // It was connected just now: the program only sees it when it starts.
    let fresh = RwSignal::new(false);
    let unfolded = RwSignal::new(false);

    let put = move |connect: bool| {
        busy.set(true);
        failure.set(None);
        spawn_local(async move {
            let answer = call(ConnectAiTool {
                tool: id.get_value(),
                connect,
            })
            .await;
            let _ = busy.try_set(false);
            match answer {
                Ok(now) => {
                    let _ = fresh.try_set(true);
                    let _ = changed.try_update(|c| c.push(now.id.clone()));
                    let _ = tools.try_update(|t| {
                        if let Load::Ready(all) = t
                            && let Some(old) = all.iter_mut().find(|t| t.id == now.id)
                        {
                            *old = now;
                        }
                    });
                    // The button that was pressed can be gone: the other one of the line has the keyboard.
                    dom::next_frame(move || {
                        let lost = document()
                            .active_element()
                            .is_none_or(|e| e.tag_name() == "BODY");
                        if lost && let Some(line) = line.try_get_untracked().flatten() {
                            dom::focus_first(&line, ".btn");
                        }
                    });
                }
                Err(error) => {
                    // What cannot be done alone can still be done by hand: that is shown at once.
                    if error.code == ErrorCode::Unsupported {
                        let _ = unfolded.try_set(true);
                    }
                    if let Some(Some(error)) = failure.try_set(Some(error)) {
                        // They went to another screen.
                        app().toasts.error(&error);
                    }
                }
            }
        });
    };
    let state = move || {
        let key = match (connected.get(), on.get(), fresh.get()) {
            _ if is_elsewhere.get() && on.get() => "ai.other_folder",
            _ if is_elsewhere.get() => "ai.other_folder_off",
            (true, false, _) => "ai.connected_off",
            (true, true, true) => "ai.connected_now",
            (true, true, false) => "ai.connected",
            (false, _, true) => "ai.disconnected_now",
            (false, _, false) if can_connect => "ai.not_connected",
            (false, _, false) => "ai.by_hand",
        };
        tf(key, &[("name", &name.get_value())])
    };
    view! {
        <div class="program">
            <div class="program-line" node_ref=line>
                <span class="row-text">
                    <span class="row-title">
                        {tool.name.clone()}
                        {move || connected.get().then(|| view! { <Badge label=t("ai.badge_connected") mood=Mood::Good icon=Icon::Check /> })}
                        {move || is_elsewhere.get().then(|| view! { <Badge label=t("ai.badge_other_folder") mood=Mood::Warn icon=Icon::Folder /> })}
                    </span>
                    <span class="row-sub" role="status">{state}</span>
                    {move || elsewhere.get().filter(|f| !f.is_empty()).map(|folder| view! { <span class="path">{folder}</span> })}
                </span>
                {can_connect
                    .then(|| {
                        // The one of another folder is connected here, or taken away. With everything off here, connecting
                        // it would only leave it reading nothing.
                        let takes_away = move || connected.get() || (is_elsewhere.get() && !on.get());
                        view! {
                            {move || {
                                (is_elsewhere.get() && !takes_away())
                                    .then(|| {
                                        view! {
                                            <Button tone=Tone::Quiet busy on_press=move || put(false)>
                                                {t("ai.disconnect")}
                                                <span class="only-read">" " {name.get_value()}</span>
                                            </Button>
                                        }
                                    })
                            }}
                            <Button busy on_press=move || put(!takes_away())>
                                {move || {
                                    t(
                                        if takes_away() {
                                            "ai.disconnect"
                                        } else if is_elsewhere.get() {
                                            "ai.connect_here"
                                        } else {
                                            "ai.connect"
                                        },
                                    )
                                }}
                                <span class="only-read">" " {name.get_value()}</span>
                            </Button>
                        }
                    })}
            </div>
            {move || {
                failure
                    .get()
                    .map(|error| match words::connect_words(&error) {
                        Some(key) => {
                            view! { <Problem text=tf(key, &[("name", &name.get_value())]) error /> }.into_any()
                        }
                        None => view! { <ErrorNotice error /> }.into_any(),
                    })
            }}
            <Fold title=t(if can_connect { "ai.details" } else { "ai.how" }) open=unfolded>
                <HowTo tool copies />
            </Fold>
        </div>
    }
}

/// The exact text to connect it by hand and where it goes, and what changes when the program does it.
#[component]
fn HowTo(tool: AiTool, #[prop(optional, into)] copies: Signal<Option<String>>) -> impl IntoView {
    let text = match words::where_to_paste(&tool) {
        Paste::File => "ai.paste_file",
        Paste::Terminal => "ai.paste_terminal",
        Paste::SomeSettings => "ai.paste_other",
    };
    let id = tool.id.clone();
    view! {
        {tool
            .config_file
            .map(|file| {
                view! {
                    <p>{t("ai.file_changes")}</p>
                    <p class="path">{file}</p>
                }
            })}
        {move || copies.get().map(|folder| view! { <Copies tool=id.clone() folder /> })}
        <p>{t(text)}</p>
        <Snippet text=tool.snippet />
    }
}

/// How the settings were before, if something has to be put back by hand.
#[component]
fn Copies(tool: String, folder: String) -> impl IntoView {
    let show = move || app().run(ShowSettingsCopies { tool: tool.clone() });
    view! {
        <p>{t("ai.copies")}</p>
        <p class="path">{folder}</p>
        <Button icon=Icon::Folder on_press=show>{t("item.show_in_folder")}</Button>
        <p class="hint">{t("ai.copies_keys")}</p>
    }
}

/// A text to be copied as it is, whole.
#[component]
fn Snippet(text: String) -> impl IntoView {
    let app = app();
    let copied = RwSignal::new(false);
    let copy = {
        let text = text.clone();
        move || {
            app.run_then(CopyText { text: text.clone() }, move |()| {
                let _ = copied.try_set(true);
                dom::after(2_500, move || {
                    let _ = copied.try_set(false);
                });
            });
        }
    };
    view! {
        <div class="snippet">
            <pre tabindex="0" translate="no" aria-label=t("ai.snippet")>
                {text}
            </pre>
            <Button tone=Tone::Normal icon=Icon::Copy on_press=copy>
                {move || t(if copied.get() { "item.copied" } else { "ai.copy" })}
            </Button>
        </div>
    }
}
