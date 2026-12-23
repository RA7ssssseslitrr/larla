use leptos::prelude::*;

use crate::dom::uid;
use crate::icons::{Glyph, Icon};

/// A label with its field, its help and what is wrong with it. The label can be hidden, never missing.
#[component]
pub fn Field(
    #[prop(into)] label: String,
    /// The identifier of the control inside.
    #[prop(into)]
    control: String,
    #[prop(optional)] hide_label: bool,
    #[prop(optional_no_strip)] hint: Option<String>,
    #[prop(optional, into)] error: Signal<Option<String>>,
    children: Children,
) -> impl IntoView {
    let help = format!("{control}-help");
    let hint = hint.filter(|h| !h.is_empty());
    view! {
        <div class="field" class:has-error=move || error.with(Option::is_some)>
            <label class="field-label" class:only-read=hide_label for=control>
                {label}
            </label>
            {children()}
            <p class="field-help" id=help aria-live="polite" >
                {move || error.get().or_else(|| hint.clone())}
            </p>
        </div>
    }
}

#[component]
pub fn TextField(
    #[prop(into)] label: String,
    value: RwSignal<String>,
    #[prop(optional)] hide_label: bool,
    #[prop(optional, into)] hint: Option<String>,
    #[prop(optional, into)] error: Signal<Option<String>>,
    /// An example, ending in «…». It never takes the place of the label.
    #[prop(optional, into)]
    placeholder: Option<String>,
    /// `text`, `password`, `url`…
    #[prop(default = "text")]
    kind: &'static str,
    #[prop(optional, into)] icon: Option<Icon>,
    /// A name, an address or a code: nothing to correct.
    #[prop(optional)]
    literal: bool,
    #[prop(optional)] max: Option<u32>,
    #[prop(optional, into)] on_enter: Option<Callback<()>>,
    #[prop(optional)] node: NodeRef<leptos::html::Input>,
) -> impl IntoView {
    let id = uid("text");
    let help = format!("{id}-help");
    view! {
        <Field label control=id.clone() hide_label hint error>
            <span class="input-box">
                {icon.map(|icon| view! { <Glyph icon /> })}
                <input
                    class="input"
                    id=id
                    node_ref=node
                    type=kind
                    autocomplete="off"
                    spellcheck=(literal || kind != "text").then_some("false")
                    placeholder=placeholder
                    maxlength=max
                    aria-describedby=help
                    aria-invalid=move || error.with(Option::is_some).then_some("true")
                    prop:value=move || value.get()
                    on:input=move |event| value.set(event_target_value(&event))
                    on:keydown=move |event| {
                        if event.key() == "Enter" && !crate::dom::composing(&event) && let Some(enter) = on_enter {
                            event.prevent_default();
                            enter.run(());
                        }
                    }
                />
            </span>
        </Field>
    }
}

/// Several lines. It grows with what is written, up to `max_rows`.
#[component]
pub fn TextArea(
    #[prop(into)] label: String,
    value: RwSignal<String>,
    #[prop(optional)] hide_label: bool,
    #[prop(optional, into)] hint: Option<String>,
    #[prop(optional, into)] error: Signal<Option<String>>,
    #[prop(optional, into)] placeholder: Option<String>,
    #[prop(default = 2)] rows: u32,
    #[prop(default = 12)] max_rows: u32,
    /// The letter of code, for Markdown and other things that are written with signs.
    #[prop(optional)]
    code: bool,
    #[prop(optional)] max: Option<u32>,
    #[prop(optional)] node: NodeRef<leptos::html::Textarea>,
) -> impl IntoView {
    let id = uid("area");
    let help = format!("{id}-help");
    // The hidden copy of the text gives the height: no measuring on every key.
    view! {
        <Field label control=id.clone() hide_label hint error>
            <span class="grow" class:code=code style:--rows=rows.to_string() style:--max-rows=max_rows.to_string()>
                <span class="grow-copy" aria-hidden="true">
                    {move || format!("{}\u{200b}", value.get())}
                </span>
                <textarea
                    class="input"
                    id=id
                    node_ref=node
                    rows=rows
                    placeholder=placeholder
                    maxlength=max
                    spellcheck=code.then_some("false")
                    aria-describedby=help
                    aria-invalid=move || error.with(Option::is_some).then_some("true")
                    prop:value=move || value.get()
                    on:input=move |event| value.set(event_target_value(&event))
                ></textarea>
            </span>
        </Field>
    }
}

/// One of a short list, with the control of the system: it already works with every keyboard and screen reader.
#[component]
pub fn Select<T>(
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<T>,
    /// Each option with its name.
    #[prop(into)]
    options: Signal<Vec<(T, String)>>,
    #[prop(into)] on_change: Callback<(T,)>,
    #[prop(optional)] hide_label: bool,
    #[prop(optional, into)] hint: Option<String>,
    #[prop(optional, into)] error: Signal<Option<String>>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let id = uid("select");
    let help = format!("{id}-help");
    view! {
        <Field label control=id.clone() hide_label hint error>
            <span class="select-box">
                <select
                    class="input select"
                    id=id
                    disabled=move || disabled.get()
                    aria-describedby=help
                    on:change=move |event| {
                        let at = event_target_value(&event).parse::<usize>().ok();
                        if let Some((chosen, _)) = at.and_then(|at| options.with_untracked(|o| o.get(at).cloned())) {
                            on_change.run((chosen,));
                        }
                    }
                >
                    {move || {
                        let now = value.get();
                        options
                            .get()
                            .into_iter()
                            .enumerate()
                            .map(|(at, (option, name))| {
                                view! {
                                    <option value=at.to_string() selected=option == now>
                                        {name}
                                    </option>
                                }
                            })
                            .collect_view()
                    }}
                </select>
                <Glyph icon=Icon::ChevronDown />
            </span>
        </Field>
    }
}
