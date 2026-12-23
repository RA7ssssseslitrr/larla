//! The letter of the program and its size.

use app_shared::FontChoice;
use leptos::html;
use leptos::prelude::*;
use library_core::Lang;

use super::super::percent;
use super::{change_look, look_now};
use crate::dom;
use crate::i18n::{self, t};
use crate::ui::{Group, Slider};

/// Each letter with the class that draws its sample (`styles/tokens.css`) and its name.
const FONTS: &[(FontChoice, &str, &str)] = &[
    (FontChoice::System, "font-system", "settings.font_system"),
    (FontChoice::Rounded, "font-rounded", "settings.font_rounded"),
    (FontChoice::Serif, "font-serif", "settings.font_serif"),
    (FontChoice::Mono, "font-mono", "settings.font_mono"),
    (FontChoice::Legible, "font-legible", "settings.font_legible"),
];

#[component]
pub fn Letters() -> impl IntoView {
    let look = look_now();
    let font = Memo::new(move |_| look.with(|l| l.font));
    let cards = NodeRef::<html::Div>::new();
    // The program brings no letters: it uses those of the computer. One that this computer lacks would be drawn as the
    // usual one, and choosing it would do nothing.
    let missing = RwSignal::new(Vec::<FontChoice>::new());
    Effect::new(move |_| {
        let Some(cards) = cards.get() else { return };
        // Every Japanese letter is as wide in all of them: there is no way to know.
        if i18n::lang() == Lang::Ja {
            return;
        }
        let widths: Vec<f64> = dom::all(&cards, ".font-sample span")
            .iter()
            .map(|s| s.get_bounding_client_rect().width())
            .collect();
        let usual = widths.first().copied().unwrap_or_default();
        let same = FONTS
            .iter()
            .zip(&widths)
            .skip(1)
            .filter(|(_, width)| (**width - usual).abs() < 0.01);
        missing.set(same.map(|((font, ..), _)| *font).collect());
    });

    let size = Memo::new(move |_| look.with(|l| l.text_size));
    // While it is dragged only the sample changes: if the whole window did, the slider would run away from the pointer.
    let trying = RwSignal::new(size.get_untracked());
    Effect::new(move |_| trying.set(size.get()));

    view! {
        <Group title=t("settings.letters")>
            <div
                class="theme-grid font-grid"
                role="group"
                aria-label=t("settings.font")
                data-setting="font"
                node_ref=cards
            >
                {FONTS
                    .iter()
                    .map(|(choice, class, name)| {
                        let choice = *choice;
                        view! {
                            <button
                                type="button"
                                class="theme-card font-card"
                                hidden=move || font.get() != choice && missing.with(|m| m.contains(&choice))
                                aria-pressed=move || (font.get() == choice).to_string()
                                on:click=move |_| change_look(|l| l.font = choice)
                            >
                                <span class=format!("theme-sample font-sample {class}") aria-hidden="true">
                                    <span>{t("settings.font_sample")}</span>
                                </span>
                                <span class="theme-name">{t(name)}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <div
                class="row size-row"
                data-setting="text_size"
                on:change=move |_| {
                    let chosen = trying.get_untracked();
                    change_look(|l| l.text_size = chosen);
                }
            >
                <Slider
                    label=t("settings.text_size")
                    value=trying
                    on_change=move |value: u16| trying.set(value)
                    min=80
                    max=160
                    step=5
                    unit=percent()
                />
                // 14 pixels is the size of the text at 100 %, whatever the size of now.
                <p class="size-sample" aria-hidden="true" style:font-size=move || format!("{:.1}px", 0.14 * f32::from(trying.get()))>
                    {t("settings.text_size_sample")}
                </p>
            </div>
        </Group>
    }
}
