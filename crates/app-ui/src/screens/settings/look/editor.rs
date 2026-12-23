//! Changing the colours of a theme of the person, seeing it in light and in dark. It is saved by itself.

use app_shared::{Palette, Theme};
use leptos::prelude::*;

use super::super::{SectionHead, focus_title};
use super::change_look;
use super::palette::{Part, Reading, chosen_by_hand, paint, reading};
use super::sample::ThemeSample;
use super::themes::{MAX_NAME, delete, export};
use crate::i18n::t;
use crate::icons::{Glyph, Icon};
use crate::state::app;
use crate::theme::{Rgb, safe_color};
use crate::ui::{Button, Group, TextField, Tone};

/// What the program accepts as the name of a theme; `None` leaves the one that it had.
fn sound_name(written: &str) -> Option<String> {
    let name: String = written.trim().chars().take(MAX_NAME).collect();
    (!name.is_empty() && !name.chars().any(char::is_control)).then_some(name)
}

fn of_mode(theme: &Theme, dark: bool) -> &Palette {
    if dark { &theme.dark } else { &theme.light }
}

#[component]
pub fn ThemeEditor(id: String, #[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let id = StoredValue::new(id);
    let theme = Memo::new(move |_| {
        app().settings.with(|s| {
            s.look
                .custom_themes
                .iter()
                .find(|t| id.with_value(|id| t.id == *id))
                .cloned()
        })
    });
    // It can go away at any moment: deleted here, or by the notice that undoes something.
    let there = Memo::new(move |_| theme.with(Option::is_some));
    focus_title();
    Effect::new(move |_| {
        if !there.get() {
            on_close.run(());
        }
    });
    view! {
        <Show when=move || there.get()>
            <Editing id theme on_close />
        </Show>
    }
}

#[component]
fn Editing(
    id: StoredValue<String>,
    theme: Memo<Option<Theme>>,
    on_close: Callback<()>,
) -> impl IntoView {
    let first = theme.get_untracked();
    let name = RwSignal::new(first.as_ref().map(|t| t.name.clone()).unwrap_or_default());
    let by_hand = StoredValue::new(
        first
            .map(|t| [chosen_by_hand(&t.light), chosen_by_hand(&t.dark)])
            .unwrap_or_default(),
    );
    let dark = RwSignal::new(untrack(|| app().is_dark()));
    let change = move |change: &dyn Fn(&mut Theme)| {
        app().change_settings(|s| {
            let mut all = s.look.custom_themes.iter_mut();
            if let Some(theme) = all.find(|t| id.with_value(|id| t.id == *id)) {
                change(theme);
            }
        });
    };
    Effect::new(move |before: Option<()>| {
        let written = sound_name(&name.get());
        if let (Some(()), Some(name)) = (before, written) {
            change(&|theme| theme.name.clone_from(&name));
        }
    });
    let no_name = Signal::derive(move || {
        name.with(|n| sound_name(n).is_none())
            .then(|| t("settings.theme_name_missing"))
    });
    let set = Callback::new(move |(part, color): (Part, Rgb)| {
        let night = dark.get_untracked();
        if !Part::MAIN.contains(&part) {
            by_hand.update_value(|b| {
                let chosen = &mut b[usize::from(night)];
                if !chosen.contains(&part) {
                    chosen.push(part);
                }
            });
        }
        let chosen = by_hand.with_value(|b| b[usize::from(night)].clone());
        change(&|theme| {
            let palette = if night {
                &mut theme.dark
            } else {
                &mut theme.light
            };
            *palette = paint(palette, part, color, &chosen);
        });
        if part == Part::Accent {
            // One chosen apart would hide it.
            change_look(|l| l.accent = None);
        }
    });
    let shown = Signal::derive(move || {
        theme
            .get()
            .unwrap_or_else(|| crate::theme::theme_of(&app_shared::Look::default()))
    });
    let palette = Memo::new(move |_| of_mode(&shown.get(), dark.get()).clone());
    let rows = move |parts: &'static [Part]| {
        parts
            .iter()
            .map(|part| view! { <ColorRow part=*part palette set /> })
            .collect_view()
    };

    view! {
        <div class="settings-back">
            <Button tone=Tone::Quiet icon=Icon::Back on_press=on_close>
                {t("settings.section_look")}
            </Button>
        </div>
        <SectionHead title=t("settings.own_theme") />
        <Group>
            <div class="row row-form">
                <TextField label=t("settings.theme_name") value=name error=no_name max=MAX_NAME as u32 />
            </div>
        </Group>
        <section class="group" data-setting="theme_modes">
            <div class="theme-modes" role="group" aria-label=t("settings.mode")>
                {[(false, "settings.mode_light"), (true, "settings.mode_dark")]
                    .map(|(night, name)| {
                        view! {
                            <button
                                type="button"
                                class="theme-card mode-card"
                                aria-pressed=move || (dark.get() == night).to_string()
                                on:click=move |_| dark.set(night)
                            >
                                <ThemeSample theme=shown dark=night />
                                <span class="theme-name">{t(name)}</span>
                            </button>
                        }
                    })}
            </div>
            <p class="group-note">{t("settings.theme_modes_note")}</p>
        </section>
        <Group title=t("settings.colors")>{rows(Part::MAIN)}</Group>
        <details class="more-colors">
            <summary>
                <Glyph icon=Icon::ChevronRight />
                {t("settings.colors_more")}
            </summary>
            <Group note=t("settings.colors_more_note")>{rows(Part::MORE)}</Group>
        </details>
        <div class="settings-end">
            <Button icon=Icon::Export on_press=move || export(shown.get_untracked())>
                {t("settings.theme_export")}
            </Button>
            <Button tone=Tone::Danger icon=Icon::Trash on_press=move || delete(shown.get_untracked())>
                {t("settings.theme_delete")}
            </Button>
            <span class="toolbar-space"></span>
            <Button tone=Tone::Primary on_press=on_close>
                {t("common.done")}
            </Button>
        </div>
    }
}

/// A colour with its name, how well it reads, the picker of the system and its code.
#[component]
fn ColorRow(part: Part, palette: Memo<Palette>, set: Callback<(Part, Rgb)>) -> impl IntoView {
    let id = crate::dom::uid("part");
    let color = Memo::new(move |_| palette.with(|p| safe_color(part.of(p)).unwrap_or_default()));
    let read = Memo::new(move |_| palette.with(|p| reading(part, p)));
    let wrong = RwSignal::new(false);
    let choose = move |text: &str| {
        let chosen = Rgb::parse(text);
        wrong.set(chosen.is_none());
        if let Some(chosen) = chosen {
            set.run((part, chosen));
        }
    };
    let name = t(part.label());
    let code = format!("{name}, {}", t("common.color_code"));
    view! {
        <div class="row color-row">
            <label class="row-text" for=id.clone()>
                <span class="row-title">{name}</span>
                {move || {
                    read.get()
                        .map(|reading| {
                            let (mood, said) = match reading {
                                Reading::VeryWell => ("reads-well", "settings.reads_very_well"),
                                Reading::Well => ("reads-well", "settings.reads_well"),
                                Reading::Badly => ("reads-badly", "settings.reads_badly"),
                            };
                            view! { <span class=format!("row-sub {mood}")>{t(said)}</span> }
                        })
                }}
            </label>
            <span class="row-end">
                <input
                    class="input color-code"
                    type="text"
                    aria-label=code
                    autocomplete="off"
                    spellcheck="false"
                    maxlength="7"
                    aria-invalid=move || wrong.get().then_some("true")
                    prop:value=move || color.get()
                    on:change=move |event| {
                        let written = event_target_value(&event);
                        let written = written.trim();
                        // «2a5fc4» is as clear as «#2a5fc4».
                        choose(&if written.starts_with('#') { written.to_owned() } else { format!("#{written}") });
                    }
                />
                <input
                    class="color-pick"
                    id=id
                    type="color"
                    prop:value=move || color.get()
                    on:input=move |event| choose(&event_target_value(&event))
                />
            </span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_the_program_would_refuse_is_not_sent() {
        // It would delete the whole theme.
        for bad in ["", "   ", "a\nb"] {
            assert_eq!(sound_name(bad), None, "{bad:?}");
        }
        assert_eq!(sound_name("  Noche  ").as_deref(), Some("Noche"));
        let long = sound_name(&"é".repeat(80));
        assert_eq!(long.map(|n| n.chars().count()), Some(MAX_NAME));
    }
}
