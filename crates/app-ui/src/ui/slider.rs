use leptos::prelude::*;

use crate::dom::uid;
use crate::i18n::t;
use crate::theme::safe_color;

/// A number inside a range, with its value written beside it.
#[component]
pub fn Slider(
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<u16>,
    #[prop(into)] on_change: Callback<(u16,)>,
    min: u16,
    max: u16,
    #[prop(default = 1)] step: u16,
    /// Written after the number: `%`, ` px`.
    #[prop(optional, into)]
    unit: String,
) -> impl IntoView {
    let id = uid("slider");
    let shown = move || format!("{}{unit}", value.get());
    let part = move || {
        let span = f32::from(max.saturating_sub(min)).max(1.0);
        format!(
            "{}%",
            (f32::from(value.get().clamp(min, max) - min) / span * 100.0).round()
        )
    };
    view! {
        <div class="slider-row">
            <label for=id.clone()>{label}</label>
            <input
                class="slider"
                id=id.clone()
                type="range"
                min=min
                max=max
                step=step
                style:--part=part
                aria-valuetext=shown.clone()
                prop:value=move || value.get().to_string()
                on:input=move |event| {
                    if let Ok(value) = event_target_value(&event).parse() {
                        on_change.run((value,));
                    }
                }
            />
            <output class="slider-value" for=id>
                {shown}
            </output>
        </div>
    }
}

/// A colour: some to choose from, the picker of the system and the code by hand.
#[component]
pub fn ColorField(
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] on_change: Callback<(String,)>,
    #[prop(optional, into)] swatches: Vec<String>,
    /// How each of them is called; without it, by its code.
    #[prop(optional)]
    names: Vec<String>,
    /// The code by hand, for who already has a colour chosen.
    #[prop(default = true)]
    code: bool,
) -> impl IntoView {
    let id = uid("color");
    let (group, named) = (format!("{id}-label"), format!("{id}-label"));
    view! {
        <div class="field" role="group" aria-labelledby=named>
            <span class="field-label" id=group>
                {label}
            </span>
            <div class="swatches">
                {swatches
                    .into_iter()
                    .enumerate()
                    .filter_map(|(at, color)| Some((at, safe_color(&color)?)))
                    .map(|(at, color)| {
                        let name = names.get(at).cloned().unwrap_or_else(|| color.clone());
                        let (same, chosen, paint) = (color.clone(), color.clone(), color);
                        view! {
                            <button
                                type="button"
                                class="swatch"
                                style:--swatch=paint
                                aria-label=name
                                aria-pressed=move || value.with(|v| v.eq_ignore_ascii_case(&same)).to_string()
                                on:click=move |_| on_change.run((chosen.clone(),))
                            ></button>
                        }
                    })
                    .collect_view()}
                <input
                    class="color-pick"
                    type="color"
                    aria-label=t("common.color_pick")
                    prop:value=move || value.with(|v| safe_color(v)).unwrap_or_else(|| "#888888".into())
                    on:input=move |event| on_change.run((event_target_value(&event),))
                />
                {code
                    .then(|| {
                        view! {
                            <input
                                class="input color-code"
                                type="text"
                                aria-label=t("common.color_code")
                                autocomplete="off"
                                spellcheck="false"
                                maxlength="7"
                                prop:value=move || value.get()
                                on:change=move |event| {
                                    // What is not a colour stays in the field for the person to finish it.
                                    if let Some(color) = safe_color(event_target_value(&event).trim()) {
                                        on_change.run((color,));
                                    }
                                }
                            />
                        }
                    })}
            </div>
        </div>
    }
}
