use leptos::prelude::*;

use crate::dom::uid;
use crate::icons::{Glyph, Icon};

/// A box with its text: pressing either changes it.
#[component]
pub fn Checkbox(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] on: Signal<bool>,
    #[prop(into)] on_change: Callback<(bool,)>,
    #[prop(optional, into)] hint: Option<String>,
    /// What it is about, for who only hears it: when several boxes in a list say the same.
    #[prop(optional, into)]
    about: Option<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {
        <label class="check">
            <input
                type="checkbox"
                disabled=move || disabled.get()
                prop:checked=move || on.get()
                on:change=move |event| on_change.run((event_target_checked(&event),))
            />
            <span class="check-mark" aria-hidden="true">
                <Glyph icon=Icon::Check />
            </span>
            <span class="check-text">
                {move || label.get()} {hint.map(|hint| view! { <span class="hint">{hint}</span> })}
                {about.map(|about| view! { <span class="only-read">{format!(" {about}")}</span> })}
            </span>
        </label>
    }
}

/// Something that is on or off, and changes at once.
#[component]
pub fn Switch(
    #[prop(into)] label: String,
    #[prop(into)] on: Signal<bool>,
    #[prop(into)] on_change: Callback<(bool,)>,
    #[prop(optional, into)] hint: Option<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    let help = uid("switch");
    view! {
        <label class="switch-row">
            <span class="switch-text">
                {label} {hint.map(|hint| view! { <span class="hint" id=help.clone()>{hint}</span> })}
            </span>
            <input
                class="switch"
                type="checkbox"
                role="switch"
                disabled=move || disabled.get()
                aria-describedby=help.clone()
                prop:checked=move || on.get()
                on:change=move |event| on_change.run((event_target_checked(&event),))
            />
        </label>
    }
}

/// An option of [`Segmented`].
#[derive(Clone, Debug, PartialEq)]
pub struct Segment<T> {
    pub value: T,
    pub label: String,
    /// With an icon, the label is its name and is not seen.
    pub icon: Option<Icon>,
}

impl<T> Segment<T> {
    pub fn text(value: T, label: impl Into<String>) -> Self {
        Segment {
            value,
            label: label.into(),
            icon: None,
        }
    }
    pub fn icon(value: T, icon: Icon, label: impl Into<String>) -> Self {
        Segment {
            value,
            label: label.into(),
            icon: Some(icon),
        }
    }
}

/// Two to five options side by side, of which one is chosen. Underneath they are radio buttons: the arrows move.
#[component]
pub fn Segmented<T>(
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<T>,
    options: Vec<Segment<T>>,
    #[prop(into)] on_change: Callback<(T,)>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let name = uid("segments");
    view! {
        <div class="segmented" role="radiogroup" aria-label=label>
            {options
                .into_iter()
                .map(|segment| {
                    let Segment { value: option, label, icon } = segment;
                    let (same, chosen) = (option.clone(), option);
                    let tip = icon.map(|_| label.clone());
                    view! {
                        <label class="segment" class:segment-icon=icon.is_some() data-tip=tip>
                            <input
                                type="radio"
                                name=name.clone()
                                prop:checked=move || value.with(|v| *v == same)
                                on:change=move |_| on_change.run((chosen.clone(),))
                            />
                            {icon.map(|icon| view! { <Glyph icon /> })}
                            <span class:only-read=icon.is_some()>{label}</span>
                        </label>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// A small filter that is on or off.
#[component]
pub fn ToggleChip(
    #[prop(into)] label: String,
    #[prop(into)] on: Signal<bool>,
    #[prop(into)] on_change: Callback<(bool,)>,
    #[prop(optional, into)] count: Option<Signal<u32>>,
    #[prop(optional_no_strip, into)] icon: Option<Icon>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class="chip chip-toggle"
            aria-pressed=move || on.get().to_string()
            on:click=move |_| on_change.run((!on.get_untracked(),))
        >
            {icon.map(|icon| view! { <Glyph icon /> })}
            <span class="chip-text">{label}</span>
            {count.map(|n| view! { <span class="count">{move || crate::i18n::number(n.get())}</span> })}
        </button>
    }
}

/// Something that was added and can be taken away.
#[component]
pub fn RemovableChip(
    #[prop(into)] label: String,
    #[prop(into)] on_remove: Callback<()>,
) -> impl IntoView {
    let name = crate::i18n::tf("common.remove_named", &[("name", &label)]);
    view! {
        <span class="chip">
            <span class="chip-text">{label}</span>
            <button type="button" class="chip-remove" aria-label=name on:click=move |_| on_remove.run(())>
                <Glyph icon=Icon::Close />
            </button>
        </span>
    }
}
