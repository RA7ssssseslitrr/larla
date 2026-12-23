//! The colour of the buttons and of what is chosen: the one of the theme, one of the suggested or any other.

use app_shared::Look;
use leptos::prelude::*;

use super::{change_look, look_now};
use crate::i18n::t;
use crate::state::app;
use crate::theme::{ACCENTS, Conditions, Rgb, colors, safe_color, theme_of};
use crate::ui::Group;

/// The colour that is really painted, if the chosen one could not be seen and was corrected.
fn corrected(look: &Look, now: Conditions) -> Option<Rgb> {
    let chosen = Rgb::parse(look.accent.as_deref()?)?;
    Some(colors(look, now).accent).filter(|painted| *painted != chosen)
}

#[component]
pub fn Accent() -> impl IntoView {
    let look = look_now();
    let accent = Memo::new(move |_| look.with(|l| l.accent.clone()));
    let conditions = move || Conditions {
        dark: app().is_dark(),
        more_contrast: app().system.more_contrast.get(),
    };
    let of_theme = Memo::new(move |_| {
        look.with(|l| {
            let theme = theme_of(l);
            let palette = if app().is_dark() {
                theme.dark
            } else {
                theme.light
            };
            safe_color(&palette.accent).unwrap_or_default()
        })
    });
    let corrected = Memo::new(move |_| look.with(|l| corrected(l, conditions())).map(Rgb::hex));
    let is_other = Memo::new(move |_| {
        accent.with(|a| {
            a.as_ref()
                .is_some_and(|a| ACCENTS.iter().all(|(_, c)| !c.eq_ignore_ascii_case(a)))
        })
    });
    let choose = |color: Option<String>| change_look(|l| l.accent = color);

    view! {
        <Group title=t("settings.accent") attr:data-setting="accent">
            <div class="accents" role="group" aria-label=t("settings.accent")>
                <button
                    type="button"
                    class="chip chip-toggle accent-theme"
                    aria-pressed=move || accent.with(Option::is_none).to_string()
                    on:click=move |_| choose(None)
                >
                    <span class="accent-dot" aria-hidden="true" style:--swatch=move || of_theme.get()></span>
                    <span class="chip-text">{t("settings.accent_theme")}</span>
                </button>
                {ACCENTS
                    .iter()
                    .map(|(name, color)| {
                        let name = t(&format!("settings.accent_{name}"));
                        view! {
                            <button
                                type="button"
                                class="swatch"
                                style:--swatch=*color
                                aria-label=name.clone()
                                data-tip=name
                                aria-pressed=move || {
                                    accent.with(|a| a.as_ref().is_some_and(|a| a.eq_ignore_ascii_case(color))).to_string()
                                }
                                on:click=move |_| choose(Some((*color).to_owned()))
                            ></button>
                        }
                    })
                    .collect_view()}
                <span class="accent-other" class:chosen=move || is_other.get()>
                    <input
                        class="color-pick"
                        type="color"
                        aria-label=t("settings.accent_other")
                        data-tip=t("settings.accent_other")
                        prop:value=move || accent.get().unwrap_or_else(|| of_theme.get())
                        on:input=move |event| choose(safe_color(&event_target_value(&event)))
                    />
                </span>
            </div>
            <p class="accent-note" role="status">
                {move || {
                    corrected
                        .get()
                        .map(|painted| {
                            view! {
                                <span class="accent-change" aria-hidden="true">
                                    <span class="accent-dot" style:--swatch=accent.get().unwrap_or_default()></span>
                                    <crate::icons::Glyph icon=crate::icons::Icon::ChevronRight />
                                    <span class="accent-dot" style:--swatch=painted></span>
                                </span>
                                <span>
                                    {t(if app().is_dark() { "settings.accent_lighter" } else { "settings.accent_darker" })}
                                </span>
                            }
                        })
                }}
            </p>
        </Group>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wearing(accent: Option<&str>) -> Look {
        Look {
            accent: accent.map(Into::into),
            ..Look::default()
        }
    }

    #[test]
    fn says_when_the_colour_is_not_the_one_that_was_chosen() {
        let day = Conditions::default();
        let night = Conditions { dark: true, ..day };
        assert!(corrected(&wearing(Some("#ffe14d")), day).is_some());
        assert!(corrected(&wearing(Some("#ffe14d")), night).is_none());
        assert!(corrected(&wearing(Some("#101040")), night).is_some());
        assert!(corrected(&wearing(None), day).is_none());
        assert!(corrected(&wearing(Some("nothing")), day).is_none());
        for (_, color) in ACCENTS {
            assert!(corrected(&wearing(Some(color)), day).is_none());
            assert!(corrected(&wearing(Some(color)), night).is_none());
        }
    }
}
