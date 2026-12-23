//! Colours, background, letters and shapes. Every change is seen at once, in the whole window.

mod accent;
mod background;
mod editor;
mod letters;
mod palette;
mod sample;
mod themes;

use std::cell::RefCell;

use app_shared::{ColorMode, Corners, Density, Look, Theme};
use leptos::prelude::*;

pub use self::themes::ThemeGrid;

use self::accent::Accent;
use self::background::Backgrounds;
use self::editor::ThemeEditor;
use self::letters::Letters;
use self::themes::Themes;
use super::{SectionHead, focus_title};
use crate::dom;
use crate::i18n::t;
use crate::icons::Icon;
use crate::state::app;
use crate::ui::{Button, Group, Row, Segment, Segmented, Switch, Tone};

thread_local! {
    /// How everything looked the first time that this section was opened since the program started.
    static BEFORE: RefCell<Option<Look>> = const { RefCell::new(None) };
}

/// Back to `before`, without losing anything: the themes that were made meanwhile stay.
fn back_to(before: &Look, now: &Look) -> Look {
    let is_new = |theme: &&Theme| before.custom_themes.iter().all(|t| t.id != theme.id);
    let mut look = before.clone();
    look.custom_themes
        .extend(now.custom_themes.iter().filter(is_new).cloned());
    look
}

/// The look with which the program came, with the themes of the person still there.
fn original(now: &Look) -> Look {
    Look {
        custom_themes: now.custom_themes.clone(),
        ..Look::default()
    }
}

/// Changes the whole look and offers the way back.
fn replace_look(look: Look, said: &str) {
    let app = app();
    let now = app.settings.with_untracked(|s| s.look.clone());
    app.change_settings(|s| s.look = look);
    app.toasts.done_with(t(said), t("common.undo"), move || {
        let now = now.clone();
        app.change_settings(|s| s.look = back_to(&now, &s.look));
    });
    focus_title();
}

/// The look of now, and a way to change it.
fn look_now() -> Memo<Look> {
    Memo::new(|_| app().settings.with(|s| s.look.clone()))
}

fn change_look(change: impl FnOnce(&mut Look)) {
    app().change_settings(|s| change(&mut s.look));
}

#[component]
pub fn LookSection() -> impl IntoView {
    // The theme of the person whose colours are being changed.
    let editing = RwSignal::new(None::<String>);
    let close = move || {
        editing.set(None);
        // Back to the button that opened it, if its theme is still there.
        dom::next_frame(|| {
            if let Some(root) = dom::root() {
                let _ = dom::focus_first(&root, ".edit-theme")
                    || dom::focus_first(&root, ".settings-title");
            }
        });
    };
    move || match editing.get() {
        Some(id) => view! { <ThemeEditor id on_close=close /> }.into_any(),
        None => view! { <Everything editing /> }.into_any(),
    }
}

#[component]
fn Everything(editing: RwSignal<Option<String>>) -> impl IntoView {
    let look = look_now();
    let before = StoredValue::new(
        BEFORE.with_borrow_mut(|b| b.get_or_insert_with(|| look.get_untracked()).clone()),
    );
    let changed =
        Memo::new(move |_| look.with(|now| before.with_value(|b| back_to(b, now)) != *now));
    let is_original = Memo::new(move |_| look.with(|now| original(now) == *now));
    let undo_all = move || {
        let look = before.with_value(|b| look.with_untracked(|now| back_to(b, now)));
        replace_look(look, "settings.look_before_done");
    };
    view! {
        <SectionHead
            title=t("settings.section_look")
            aside=move || {
                view! {
                    <Show when=move || changed.get()>
                        <Button tone=Tone::Quiet icon=Icon::Undo on_press=undo_all>
                            {t("settings.look_before")}
                        </Button>
                    </Show>
                }
            }
        />
        <Group attr:data-setting="mode">
            <Row title=t("settings.mode")>
                <ModeChoice />
            </Row>
        </Group>
        <Themes editing />
        <Accent />
        <Backgrounds />
        <Letters />
        <Shapes />
        <Group attr:data-setting="look_reset">
            <Row title=t("settings.look_reset") text=t("settings.look_reset_text")>
                <Button
                    disabled=is_original
                    on_press=move || replace_look(look.with_untracked(original), "settings.look_reset_done")
                >
                    {t("settings.look_reset_do")}
                </Button>
            </Row>
        </Group>
    }
}

/// Like the system, light or dark.
#[component]
pub fn ModeChoice() -> impl IntoView {
    let look = look_now();
    view! {
        <Segmented
            label=t("settings.mode")
            value=move || look.with(|l| l.mode)
            options=vec![
                Segment::text(ColorMode::System, t("settings.mode_system")),
                Segment::text(ColorMode::Light, t("settings.mode_light")),
                Segment::text(ColorMode::Dark, t("settings.mode_dark")),
            ]
            on_change=|mode| change_look(|l| l.mode = mode)
        />
    }
}

#[component]
fn Shapes() -> impl IntoView {
    let look = look_now();
    view! {
        <Group title=t("settings.shapes")>
            <Row title=t("settings.density") attr:data-setting="density">
                <Segmented
                    label=t("settings.density")
                    value=move || look.with(|l| l.density)
                    options=vec![
                        Segment::text(Density::Compact, t("settings.density_compact")),
                        Segment::text(Density::Normal, t("settings.density_normal")),
                        Segment::text(Density::Roomy, t("settings.density_roomy")),
                    ]
                    on_change=|density| change_look(|l| l.density = density)
                />
            </Row>
            <Row title=t("settings.corners") attr:data-setting="corners">
                <Segmented
                    label=t("settings.corners")
                    value=move || look.with(|l| l.corners)
                    options=vec![
                        Segment::text(Corners::Square, t("settings.corners_square")),
                        Segment::text(Corners::Soft, t("settings.corners_soft")),
                        Segment::text(Corners::Round, t("settings.corners_round")),
                    ]
                    on_change=|corners| change_look(|l| l.corners = corners)
                />
            </Row>
            <div class="row" data-setting="motion">
                <Switch
                    label=t("settings.motion")
                    hint=t("settings.motion_hint")
                    on=move || look.with(|l| l.reduce_motion)
                    on_change=|on| change_look(|l| l.reduce_motion = on)
                />
            </div>
        </Group>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::built_in_themes;

    fn mine(id: &str, name: &str) -> Theme {
        Theme {
            id: id.into(),
            name: name.into(),
            ..built_in_themes().swap_remove(1)
        }
    }

    #[test]
    fn going_back_brings_what_there_was_and_keeps_what_is_new() {
        let before = Look {
            theme: "sea".into(),
            text_size: 120,
            custom_themes: vec![mine("a", "Old name"), mine("b", "Deleted meanwhile")],
            ..Look::default()
        };
        let now = Look {
            theme: "c".into(),
            text_size: 90,
            custom_themes: vec![mine("a", "New name"), mine("c", "Made meanwhile")],
            ..Look::default()
        };
        let back = back_to(&before, &now);
        assert_eq!((back.theme.as_str(), back.text_size), ("sea", 120));
        let names: Vec<_> = back.custom_themes.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["Old name", "Deleted meanwhile", "Made meanwhile"]);
        assert_eq!(back_to(&before, &back), back, "twice is the same as once");
    }

    #[test]
    fn the_original_look_does_not_delete_the_themes_of_the_person() {
        let now = Look {
            theme: "a".into(),
            accent: Some("#ff0000".into()),
            custom_themes: vec![mine("a", "Mine")],
            ..Look::default()
        };
        let look = original(&now);
        assert_eq!(
            (look.theme.as_str(), look.accent.as_deref()),
            ("default", None)
        );
        assert_eq!(look.custom_themes, now.custom_themes);
    }
}
