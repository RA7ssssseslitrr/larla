//! The first time: how the program looks, what it is for and what the person already has. Three short steps, and any of
//! them can be skipped.

use std::cell::Cell;

use app_shared::{Blank, CopyText, ItemRef, Preview};
use leptos::html;
use leptos::prelude::*;
use library_core::{ItemKind, ItemPath, text};

use super::settings::backup::RestoreDialog;
use super::settings::general::LanguageSelect;
use super::settings::look::{ModeChoice, ThemeGrid};
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon};
use crate::nav::{Route, Section};
use crate::parts::{Gap, Letter, fill, gaps_of};
use crate::state::{app, ask};
use crate::ui::{Button, Tone, when_ready};

const STEPS: usize = 3;

thread_local! {
    /// Changing the language draws everything again: this is how the person stays in the same step.
    static STEP: Cell<usize> = const { Cell::new(0) };
}

/// The steps are over: the program will not open here again.
fn finish(to: Route) {
    STEP.set(0);
    let app = app();
    if !app.settings.with_untracked(|s| s.onboarded) {
        app.change_settings(|s| s.onboarded = true);
    }
    // «Back» leads to the home from wherever they begin.
    app.nav.replace(Route::Home);
    if to != Route::Home {
        app.nav.go(to);
    }
}

#[component]
pub fn Welcome() -> impl IntoView {
    let app = app();
    let step = RwSignal::new(STEP.get());
    // Whoever comes from «About» goes back there.
    let again = app.settings.with_untracked(|s| s.onboarded);
    let node = NodeRef::<html::Div>::new();
    let go = move |to: usize| {
        STEP.set(to);
        step.set(to);
        // What had the keyboard is no longer there, and whoever listens hears where they are.
        dom::next_frame(move || {
            if let Some(node) = node.try_get_untracked().flatten() {
                let _ = dom::focus_first(&node, "h1");
                if let Some(step) = dom::all(&node, ".welcome-step").first() {
                    step.set_scroll_top(0);
                }
            }
        });
    };
    let skip = move || {
        finish(if again {
            Route::Settings(Section::About)
        } else {
            Route::Home
        })
    };
    view! {
        <div class="welcome" node_ref=node>
            <header class="welcome-top">
                <Button tone=Tone::Quiet on_press=skip>
                    {t(if again { "common.close" } else { "welcome.skip" })}
                </Button>
            </header>
            <div class="welcome-step">
                {move || match step.get() {
                    0 => view! { <Yours /> }.into_any(),
                    1 => view! { <Example /> }.into_any(),
                    _ => view! { <Already /> }.into_any(),
                }}
            </div>
            <footer class="welcome-foot">
                <span class="welcome-back">
                    <Show when=move || { step.get() > 0 }>
                        <Button icon=Icon::Back on_press=move || go(step.get_untracked().saturating_sub(1))>
                            {t("common.back")}
                        </Button>
                    </Show>
                </span>
                <span class="welcome-dots">
                    <span class="only-read">
                        {move || tf("welcome.step", &[("step", &(step.get() + 1)), ("total", &STEPS)])}
                    </span>
                    {(0..STEPS)
                        .map(|at| view! { <i aria-hidden="true" class:now=move || step.get() == at></i> })
                        .collect_view()}
                </span>
                <span class="welcome-next">
                    {move || {
                        if step.get() + 1 < STEPS {
                            view! {
                                <Button tone=Tone::Primary large=true on_press=move || go(step.get_untracked() + 1)>
                                    {t("common.next")}
                                </Button>
                            }
                                .into_any()
                        } else {
                            view! {
                                <Button tone=Tone::Primary large=true on_press=|| finish(Route::Home)>
                                    {t("welcome.start")}
                                </Button>
                            }
                                .into_any()
                        }
                    }}
                </span>
            </footer>
        </div>
    }
}

#[component]
fn Title(#[prop(into)] title: String, #[prop(into)] text: String) -> impl IntoView {
    view! {
        <div class="welcome-title">
            <h1 tabindex="-1">{title}</h1>
            <p>{text}</p>
        </div>
    }
}

/// Language and look: the window itself is the sample.
#[component]
fn Yours() -> impl IntoView {
    view! {
        <Title title=t("welcome.title") text=t("welcome.text") />
        <div class="welcome-look">
            <div class="welcome-row">
                <div data-setting="language">
                    <LanguageSelect />
                </div>
                <div class="field">
                    <span class="field-label" aria-hidden="true">
                        {t("settings.mode")}
                    </span>
                    <ModeChoice />
                </div>
            </div>
            <ThemeGrid />
        </div>
        <p class="welcome-note">{t("welcome.look_note")}</p>
    }
}

/// In the sentences the gaps are written `[like this]`: between braces they would be taken for data of the sentence.
fn with_gaps(sentence: &str) -> String {
    sentence.replace('[', "{{").replace(']', "}}")
}

/// What a prompt is, by using one.
#[component]
fn Example() -> impl IntoView {
    let app = app();
    let text = with_gaps(&t("welcome.example"));
    let blanks: Vec<Blank> = text::blanks(&text)
        .into_iter()
        .map(|name| Blank {
            label: text::blank_label(&name),
            name,
            last: None,
        })
        .collect();
    // It is in no library: only what is written in it is kept while the program is open.
    let item = ItemRef {
        library: "welcome".into(),
        path: ItemPath {
            kind: ItemKind::Prompt,
            slug: i18n::lang().as_str().to_lowercase(),
        },
    };
    let gaps: Vec<Gap> = gaps_of(&item, &blanks);
    let markdown = text.clone();
    let letter = ask(move || {
        Some(Preview {
            markdown: markdown.clone(),
        })
    });
    let copied = RwSignal::new(false);
    let (inside, filled) = (gaps.clone(), gaps);
    let copy = move || {
        let (text, _) = untrack(|| fill(&text, &filled));
        app.run_then(CopyText { text }, move |()| copied.set(true));
    };
    view! {
        <Title title=t("welcome.example_title") text=t("welcome.example_text") />
        <div class="letter welcome-letter">
            {when_ready(letter, move |html| view! { <Letter html gaps=inside.clone() lang=i18n::lang() /> })}
        </div>
        <div class="welcome-copy">
            <p role="status">
                {move || t(if copied.get() { "welcome.example_copied" } else { "welcome.example_how" })}
            </p>
            <Button
                icon=Icon::Copy
                on_press=copy
            >
                {t("welcome.example_copy")}
            </Button>
        </div>
    }
}

/// Where to begin for whoever does not come with empty hands.
#[component]
fn Already() -> impl IntoView {
    let restoring = RwSignal::new(false);
    let way = |icon: Icon, title: &str, text: &str, go: Callback<()>| {
        view! {
            <li>
                <button type="button" class="welcome-way" on:click=move |_| go.run(())>
                    <span class="welcome-icon">
                        <Glyph icon />
                    </span>
                    <span class="welcome-words">
                        <strong>{t(title)}</strong>
                        <span class="hint">{t(text)}</span>
                    </span>
                    <Glyph icon=Icon::ChevronRight />
                </button>
            </li>
        }
    };
    view! {
        <Title title=t("welcome.already_title") text=t("welcome.already_text") />
        <ul class="welcome-ways">
            {way(
                Icon::Import,
                "welcome.bring",
                "welcome.bring_text",
                Callback::new(|()| finish(Route::Import { library: None })),
            )}
            {way(
                Icon::People,
                "welcome.team",
                "welcome.team_text",
                Callback::new(|()| finish(Route::Libraries)),
            )}
            {way(
                Icon::Backup,
                "welcome.restore",
                "welcome.restore_text",
                Callback::new(move |()| restoring.set(true)),
            )}
        </ul>
        <p class="welcome-note">{t("welcome.already_note")}</p>
        <Show when=move || restoring.get()>
            <RestoreDialog on_close=move || restoring.set(false) />
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_has_the_same_gaps_in_every_language() {
        for lang in library_core::Lang::ALL {
            i18n::use_lang(*lang);
            let text = with_gaps(&t("welcome.example"));
            assert_eq!(text::blanks(&text).len(), 3, "{lang:?}: {text}");
            assert!(!text.contains(['[', ']']));
        }
        i18n::use_lang(library_core::Lang::En);
    }
}
