use leptos::html;
use leptos::prelude::*;

use super::overlay::{Align, Popover};
use crate::dom;
use crate::icons::{Glyph, Icon};

/// Something to do from a menu.
#[derive(Clone, Default)]
pub struct MenuItem {
    pub label: String,
    pub icon: Option<Icon>,
    pub on_press: Option<Callback<()>>,
    /// It loses something: it goes in red, at the end.
    pub danger: bool,
    /// A line above, to separate it from the previous ones.
    pub apart: bool,
    /// For options of which one is chosen.
    pub chosen: Option<bool>,
    pub disabled: bool,
}

impl MenuItem {
    pub fn new(
        icon: Icon,
        label: impl Into<String>,
        on_press: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        MenuItem {
            label: label.into(),
            icon: Some(icon),
            on_press: Some(on_press.into()),
            ..MenuItem::default()
        }
    }

    pub fn option(
        chosen: bool,
        label: impl Into<String>,
        on_press: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        MenuItem {
            label: label.into(),
            chosen: Some(chosen),
            on_press: Some(on_press.into()),
            ..MenuItem::default()
        }
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn apart(mut self) -> Self {
        self.apart = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A button that opens a list of things to do. Arrows, Home, End and the first letter move; Enter chooses; Esc closes.
#[component]
pub fn Menu(
    #[prop(into)] label: Signal<String>,
    #[prop(optional, into)] icon: Option<Icon>,
    #[prop(optional)] icon_only: bool,
    #[prop(optional)] arrow: bool,
    #[prop(optional)] align: Align,
    #[prop(optional, into)] class: String,
    /// Asked for each time it opens.
    #[prop(into)]
    items: Callback<(), Vec<MenuItem>>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let list = NodeRef::<html::Div>::new();

    let step = move |to: &dyn Fn(usize, usize) -> usize| {
        let Some(list) = list.get_untracked() else {
            return;
        };
        let all = dom::all(&list, "button:not([disabled])");
        if all.is_empty() {
            return;
        }
        let active = document().active_element();
        let now = all
            .iter()
            .position(|e| active.as_ref().is_some_and(|a| e.is_same_node(Some(a))))
            .unwrap_or(0);
        let _ = all[to(now, all.len()).min(all.len() - 1)].focus();
    };
    let by_letter = move |letter: &str| {
        let Some(list) = list.get_untracked() else {
            return;
        };
        let letter = letter.to_lowercase();
        let found = dom::all(&list, "button:not([disabled])")
            .into_iter()
            .find(|e| {
                e.text_content()
                    .is_some_and(|t| t.trim().to_lowercase().starts_with(&letter))
            });
        if let Some(found) = found {
            let _ = found.focus();
        }
    };

    let content = move || {
        view! {
            <div
                class="menu"
                role="presentation"
                node_ref=list
                on:keydown=move |event| {
                    let key = event.key();
                    match key.as_str() {
                        "ArrowDown" => step(&|now, all| (now + 1) % all),
                        "ArrowUp" => step(&|now, all| (now + all - 1) % all),
                        "Home" => step(&|_, _| 0),
                        "End" => step(&|_, all| all - 1),
                        "Tab" => return open.set(false),
                        key if key.chars().count() == 1 && key != " " && !event.ctrl_key() && !event.meta_key() => {
                            by_letter(key);
                        }
                        _ => return,
                    }
                    event.prevent_default();
                }
            >
                {items
                    .run(())
                    .into_iter()
                    .map(|item| {
                        let press = item.on_press;
                        view! {
                            <button
                                type="button"
                                class="menu-item"
                                class:danger=item.danger
                                class:apart=item.apart
                                role=if item.chosen.is_some() { "menuitemradio" } else { "menuitem" }
                                aria-checked=item.chosen.map(|c| c.to_string())
                                tabindex="-1"
                                disabled=item.disabled
                                on:click=move |_| {
                                    open.set(false);
                                    if let Some(press) = press {
                                        press.run(());
                                    }
                                }
                            >
                                {match (item.chosen, item.icon) {
                                    (Some(true), _) => view! { <Glyph icon=Icon::Check /> }.into_any(),
                                    (Some(false), _) => view! { <span class="icon"></span> }.into_any(),
                                    (None, Some(icon)) => view! { <Glyph icon /> }.into_any(),
                                    (None, None) => ().into_any(),
                                }}
                                <span>{item.label}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        }
    };
    let content = ViewFn::from(content);

    match icon {
        Some(icon) => {
            view! { <Popover label icon icon_only arrow align class role="menu" focus="button:not([disabled])" open content /> }
                .into_any()
        }
        None => view! { <Popover label arrow align class role="menu" focus="button:not([disabled])" open content /> }.into_any(),
    }
}
