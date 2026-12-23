use leptos::html;
use leptos::prelude::*;

use super::choice::RemovableChip;
use super::field::Field;
use crate::dom::{self, uid};
use crate::i18n::tf;

/// A field that suggests while the person writes. The arrows move through the suggestions, Enter takes one and Esc
/// closes them.
#[component]
pub fn Combobox(
    #[prop(into)] label: String,
    /// What is written.
    text: RwSignal<String>,
    /// Each suggestion with its name. The field filters them.
    #[prop(into)]
    options: Signal<Vec<(String, String)>>,
    /// The value of the suggestion that was taken or, with `allow_new`, what was written.
    #[prop(into)]
    on_choose: Callback<(String,)>,
    /// It does not have to be one of the suggestions.
    #[prop(optional)]
    allow_new: bool,
    #[prop(optional)] hide_label: bool,
    #[prop(optional, into)] hint: Option<String>,
    #[prop(optional, into)] placeholder: Option<String>,
    /// The person went on to something else.
    #[prop(optional, into)]
    on_leave: Option<Callback<()>>,
) -> impl IntoView {
    let id = uid("combo");
    let list_id = format!("{id}-list");
    let option_id = StoredValue::new(format!("{id}-option"));
    let open = RwSignal::new(false);
    let at = RwSignal::new(None::<usize>);
    let list = NodeRef::<html::Ul>::new();

    let found = Memo::new(move |_| {
        let wanted = text.get().trim().to_lowercase();
        let mut found: Vec<(String, String)> = options.with(|all| {
            all.iter()
                .filter(|(_, name)| wanted.is_empty() || name.to_lowercase().contains(&wanted))
                .take(30)
                .cloned()
                .collect()
        });
        // What starts like that goes before what only contains it.
        found.sort_by_key(|(_, name)| !name.to_lowercase().starts_with(&wanted));
        found
    });
    let choose = move |value: String| {
        open.set(false);
        at.set(None);
        on_choose.run((value,));
    };
    let step = move |by: isize| {
        let amount = found.with_untracked(Vec::len);
        if amount == 0 {
            return;
        }
        open.set(true);
        let now = at
            .get_untracked()
            .map_or(if by > 0 { -1 } else { 0 }, |n| n as isize);
        let next = (now + by).rem_euclid(amount as isize) as usize;
        at.set(Some(next));
        dom::next_frame(move || {
            if let Some(row) = list
                .try_get_untracked()
                .flatten()
                .and_then(|l| dom::all(&l, "li").into_iter().nth(next))
            {
                dom::scroll_to_see(&row);
            }
        });
    };

    view! {
        <Field label control=id.clone() hide_label hint>
            <span class="combo">
                <input
                    class="input"
                    id=id
                    type="text"
                    role="combobox"
                    autocomplete="off"
                    placeholder=placeholder
                    aria-autocomplete="list"
                    aria-controls=list_id.clone()
                    aria-expanded=move || (open.get() && !found.with(Vec::is_empty)).to_string()
                    aria-activedescendant=move || at.get().map(|n| format!("{}-{n}", option_id.get_value()))
                    prop:value=move || text.get()
                    on:input=move |event| {
                        text.set(event_target_value(&event));
                        at.set(None);
                        open.set(true);
                    }
                    on:focus=move |_| open.set(true)
                    on:blur=move |_| {
                        open.set(false);
                        if let Some(leave) = on_leave {
                            leave.try_run(());
                        }
                    }
                    on:keydown=move |event| {
                        if dom::composing(&event) {
                            return;
                        }
                        match event.key().as_str() {
                            "ArrowDown" => step(1),
                            "ArrowUp" => step(-1),
                            "Enter" => {
                                let taken = at.get_untracked().and_then(|n| found.with_untracked(|f| f.get(n).cloned()));
                                let written = text.get_untracked().trim().to_owned();
                                match taken {
                                    Some((value, _)) => choose(value),
                                    None if allow_new && !written.is_empty() => choose(written),
                                    None => {}
                                }
                            }
                            "Escape" if open.get_untracked() => open.set(false),
                            _ => return,
                        }
                        event.prevent_default();
                    }
                />
                <ul class="combo-list" id=list_id role="listbox" node_ref=list hidden=move || !open.get() || found.with(Vec::is_empty)>
                    {move || {
                        found
                            .get()
                            .into_iter()
                            .enumerate()
                            .map(|(n, (value, name))| {
                                view! {
                                    <li
                                        id=format!("{}-{n}", option_id.get_value())
                                        role="option"
                                        class="combo-option"
                                        aria-selected=move || (at.get() == Some(n)).to_string()
                                        // Before the field loses the focus and closes the list.
                                        on:mousedown=move |event| {
                                            event.prevent_default();
                                            choose(value.clone());
                                        }
                                    >
                                        {name}
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ul>
            </span>
        </Field>
    }
}

/// Several short words, each one in its chip: labels, sites…
#[component]
pub fn TagField(
    #[prop(into)] label: String,
    #[prop(into)] values: Signal<Vec<String>>,
    #[prop(into)] on_change: Callback<(Vec<String>,)>,
    #[prop(optional, into)] suggestions: Signal<Vec<String>>,
    #[prop(optional, into)] hint: Option<String>,
    #[prop(optional, into)] placeholder: Option<String>,
    /// Whole sentences: a comma is part of them instead of separating two.
    #[prop(optional)]
    sentences: bool,
) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let options = Memo::new(move |_| {
        let taken = values.get();
        suggestions
            .get()
            .into_iter()
            .filter(|s| !taken.contains(s))
            .map(|s| (s.clone(), s))
            .collect::<Vec<_>>()
    });
    let add = move |value: String| {
        let mut all = values.get_untracked();
        // Pasting «a, b» adds two.
        for one in value
            .split(move |c| c == '\n' || (!sentences && matches!(c, ',' | '、')))
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            if !all.iter().any(|v| v == one) {
                all.push(one.to_owned());
            }
        }
        text.set(String::new());
        on_change.run((all,));
    };
    let hint = hint.unwrap_or_default();
    let placeholder = placeholder.unwrap_or_default();
    view! {
        <div class="tag-field">
            <Combobox
                label=label.clone()
                text
                options
                on_choose=add
                allow_new=true
                hint
                placeholder
                // What was written and not confirmed is not lost: it stays in sight, to be taken away if it was a slip.
                on_leave=move || {
                    if let Some(written) = text.try_get_untracked().filter(|w| !w.trim().is_empty()) {
                        add(written);
                    }
                }
            />
            <div class="chips" role="group" aria-label=tf("common.chosen", &[("name", &label)])>
                {move || {
                    values
                        .get()
                        .into_iter()
                        .map(|value| {
                            let gone = value.clone();
                            view! {
                                <RemovableChip
                                    label=value
                                    on_remove=move || {
                                        let mut all = values.get_untracked();
                                        all.retain(|v| *v != gone);
                                        on_change.run((all,));
                                    }
                                />
                            }
                        })
                        .collect_view()
                }}
            </div>
        </div>
    }
}
