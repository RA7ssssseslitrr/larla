use leptos::prelude::*;

use crate::dom::uid;

/// An option of [`OptionCards`]: what it is called and, below, what will happen.
#[derive(Clone, Debug, PartialEq)]
pub struct OptionCard<T> {
    pub value: T,
    pub title: String,
    pub text: String,
}

impl<T> OptionCard<T> {
    pub fn new(value: T, title: impl Into<String>, text: impl Into<String>) -> Self {
        OptionCard {
            value,
            title: title.into(),
            text: text.into(),
        }
    }
}

/// Two or three ways to go on that need a sentence each. Underneath they are radio buttons: the arrows move. `None`: the
/// person has not chosen yet.
#[component]
pub fn OptionCards<T>(
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<Option<T>>,
    options: Vec<OptionCard<T>>,
    #[prop(into)] on_change: Callback<(T,)>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let name = uid("options");
    view! {
        <div class="option-cards" role="radiogroup" aria-label=label>
            {options
                .into_iter()
                .map(|option| {
                    let (same, chosen) = (option.value.clone(), option.value);
                    let help = uid("option");
                    view! {
                        <label class="option-card">
                            <input
                                type="radio"
                                name=name.clone()
                                aria-describedby=help.clone()
                                prop:checked=move || value.with(|v| v.as_ref() == Some(&same))
                                on:change=move |_| on_change.run((chosen.clone(),))
                            />
                            <span class="option-mark" aria-hidden="true"></span>
                            <span class="option-text">
                                <span class="option-title">{option.title}</span>
                                <span class="hint" id=help>
                                    {option.text}
                                </span>
                            </span>
                        </label>
                    }
                })
                .collect_view()}
        </div>
    }
}
