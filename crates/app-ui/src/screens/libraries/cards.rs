use leptos::prelude::*;

use crate::dom::uid;
use crate::icons::{Glyph, Icon};

/// An option that needs a line to be understood.
#[derive(Clone, Debug, PartialEq)]
pub struct Card<T> {
    pub value: T,
    pub icon: Icon,
    pub title: String,
    pub text: String,
}

/// Two or three options with their explanation, of which one is chosen. Underneath they are radio buttons.
#[component]
pub fn Cards<T>(
    /// The question that they answer.
    #[prop(into)]
    label: String,
    #[prop(into)] value: Signal<T>,
    options: Vec<Card<T>>,
    #[prop(into)] on_change: Callback<(T,)>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let name = uid("cards");
    view! {
        <fieldset class="field">
            <legend class="field-label">{label}</legend>
            <div class="option-cards">
                {options
                    .into_iter()
                    .map(|card| {
                        let (same, chosen) = (card.value.clone(), card.value);
                        view! {
                            <label class="option-card">
                                <input
                                    type="radio"
                                    name=name.clone()
                                    prop:checked=move || value.with(|v| *v == same)
                                    on:change=move |_| on_change.run((chosen.clone(),))
                                />
                                <Glyph icon=card.icon />
                                <span class="row-text">
                                    <span class="row-title">{card.title}</span>
                                    <span class="row-sub">{card.text}</span>
                                </span>
                            </label>
                        }
                    })
                    .collect_view()}
            </div>
        </fieldset>
    }
}
