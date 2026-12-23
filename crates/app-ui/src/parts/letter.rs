//! A prompt with blanks, read as a letter with gaps. The person writes in the gaps, inside the text itself or in a form
//! beside it: both are the same values, so what is seen is always what will be copied.

use std::collections::HashMap;

use app_shared::{Blank, ItemRef};
use leptos::html;
use leptos::prelude::*;
use library_core::Lang;
use library_core::text::blank_label;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

use super::unseen::{UnseenNote, explain_unseen};
use crate::dom;
use crate::i18n::{t, tf};
use crate::state::app;
use crate::ui::TextArea;

/// A blank with what is written in it.
#[derive(Clone, Copy)]
pub struct Gap {
    blank: StoredValue<Blank>,
    pub value: RwSignal<String>,
}

impl Gap {
    pub fn name(&self) -> String {
        self.blank.with_value(|b| b.name.clone())
    }
    /// How people read it, starting with a capital.
    pub fn label(&self) -> String {
        self.blank.with_value(|b| {
            let mut letters = b.label.chars();
            letters
                .next()
                .map(|first| first.to_uppercase().chain(letters).collect())
                .unwrap_or_default()
        })
    }
    /// What was written the last time that it was copied.
    pub fn last(&self) -> Option<String> {
        self.blank
            .with_value(|b| b.last.clone())
            .filter(|l| !l.trim().is_empty())
    }
    pub fn is_empty(&self) -> bool {
        self.value.with(|v| v.trim().is_empty())
    }
}

/// The blanks of an item, with what was written in them since the program opened.
pub fn gaps_of(item: &ItemRef, blanks: &[Blank]) -> Vec<Gap> {
    let written = app().written;
    let before = written
        .with_untracked(|w| w.get(item).cloned())
        .unwrap_or_default();
    let gaps: Vec<Gap> = blanks
        .iter()
        .map(|blank| Gap {
            blank: StoredValue::new(blank.clone()),
            value: RwSignal::new(before.get(&blank.name).cloned().unwrap_or_default()),
        })
        .collect();
    let (item, kept) = (item.clone(), gaps.clone());
    Effect::new(move |_| {
        let now: HashMap<String, String> = kept.iter().map(|g| (g.name(), g.value.get())).collect();
        written.update_untracked(|w| {
            w.insert(item.clone(), now);
        });
    });
    gaps
}

/// The text with every gap filled in, and the labels of those that are still empty (their mark stays in the text).
pub fn fill(text: &str, gaps: &[Gap]) -> (String, Vec<String>) {
    // By what is read: `{{client_name}}` and `{{client name}}` are one gap.
    let values: HashMap<String, String> = gaps
        .iter()
        .filter(|g| !g.is_empty())
        .map(|g| (blank_label(&g.name()), g.value.get().trim().to_owned()))
        .collect();
    let filled = library_core::text::fill(text, |name| {
        values.get(&blank_label(name)).map(String::as_str)
    });
    let missing = filled
        .missing
        .iter()
        .map(|name| blank_label(name))
        .collect();
    (filled.text, missing)
}

/// The text of an item with its gaps in place. `html` comes clean from the program, with a `<mark class="blank">` in
/// each gap.
#[component]
pub fn Letter(#[prop(into)] html: String, gaps: Vec<Gap>, lang: Lang) -> impl IntoView {
    let node = NodeRef::<html::Div>::new();
    let gaps = StoredValue::new(gaps);

    Effect::new(move |_| {
        let Some(root) = node.get() else { return };
        for mark in dom::all(&root, "mark.blank") {
            // The mark says the name as people read it: «client name», not `client_name`.
            let said = blank_label(&mark.text_content().unwrap_or_default());
            if let Some(gap) =
                gaps.with_value(|all| all.iter().find(|g| blank_label(&g.name()) == said).copied())
            {
                open_gap(&mark, gap);
            }
        }
    });

    // A gap can be several times in the text: writing in one writes in all.
    Effect::new(move |_| {
        let values: HashMap<String, String> =
            gaps.with_value(|all| all.iter().map(|g| (g.name(), g.value.get())).collect());
        let Some(root) = node.get() else { return };
        let active = document().active_element();
        for element in dom::all(&root, ".gap") {
            let value = element
                .get_attribute("data-name")
                .and_then(|n| values.get(&n))
                .cloned()
                .unwrap_or_default();
            // Touching the one being written in would move the cursor.
            let writing = active
                .as_ref()
                .is_some_and(|a| element.is_same_node(Some(a)));
            if !writing && element.text_content().unwrap_or_default() != value {
                element.set_text_content(Some(&value));
            }
        }
    });

    let read = move |event: web_sys::Event| {
        let Some(element) = gap_of(&event) else {
            return;
        };
        // Without its last line break, which the browser adds to be able to put the cursor there.
        let text = element.inner_text();
        let text = text.strip_suffix('\n').unwrap_or(&text).to_owned();
        if text.trim().is_empty() {
            // The browser leaves a line break behind, and with it the name of the gap would not be seen.
            element.set_text_content(None);
        }
        let name = element.get_attribute("data-name").unwrap_or_default();
        if let Some(gap) = gaps.with_value(|all| all.iter().find(|g| g.name() == name).copied()) {
            gap.value.set(text);
        }
    };
    let paste = move |event: web_sys::ClipboardEvent| {
        let Some(element) = gap_of(&event) else {
            return;
        };
        if element.content_editable() == "plaintext-only" {
            return;
        }
        // Old webviews would paste colours and sizes inside the letter.
        let text = event
            .clipboard_data()
            .and_then(|d| d.get_data("text/plain").ok())
            .unwrap_or_default();
        event.prevent_default();
        dom::insert_text(&text);
    };

    explain_unseen(node);
    view! {
        <UnseenNote html=&html />
        <div class="prose letter-text" lang=lang.as_str() node_ref=node inner_html=html on:input=read on:paste=paste></div>
    }
}

fn gap_of(event: &web_sys::Event) -> Option<HtmlElement> {
    event
        .target()?
        .dyn_into::<Element>()
        .ok()?
        .closest(".gap")
        .ok()??
        .dyn_into()
        .ok()
}

/// Turns the mark into a place where to write.
fn open_gap(mark: &HtmlElement, gap: Gap) {
    let Ok(field) = document()
        .create_element("span")
        .map(JsCast::unchecked_into::<HtmlElement>)
    else {
        return;
    };
    // Inside a sentence it goes as it is written, without a capital letter.
    let (label, said) = (blank_label(&gap.name()), gap.label());
    for (name, value) in [
        ("class", "gap"),
        ("role", "textbox"),
        ("aria-multiline", "true"),
        ("aria-label", said.as_str()),
        ("data-label", label.as_str()),
        ("data-name", gap.name().as_str()),
        ("contenteditable", "plaintext-only"),
        ("tabindex", "0"),
        // The language of what the person writes is theirs, not that of the text around it.
        ("lang", app().lang().as_str()),
    ] {
        let _ = field.set_attribute(name, value);
    }
    let value = gap.value.get_untracked();
    if !value.is_empty() {
        field.set_text_content(Some(&value));
    }
    let _ = mark.replace_with_with_node_1(&field);
    if field.content_editable() != "plaintext-only" {
        let _ = field.set_attribute("contenteditable", "true");
    }
}

/// The same gaps, one below the other.
#[component]
pub fn GapsForm(gaps: Vec<Gap>) -> impl IntoView {
    view! {
        <div class="gaps-form">
            {gaps
                .into_iter()
                .map(|gap| {
                    view! {
                        <div class="gap-field">
                            <TextArea label=gap.label() value=gap.value rows=1 max_rows=8 />
                            {gap
                                .last()
                                .map(|last| {
                                    let short: String = last.chars().take(60).collect();
                                    let shown = if short.len() < last.len() { format!("{short}…") } else { short };
                                    view! {
                                        <button
                                            type="button"
                                            class="link-btn last-value"
                                            hidden=move || !gap.is_empty()
                                            on:click=move |_| gap.value.set(last.clone())
                                        >
                                            {tf("item.use_last_value", &[("value", &shown)])}
                                        </button>
                                    }
                                })}
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// «Use what I wrote last time», for every gap that is empty and has it.
#[component]
pub fn UseLast(gaps: Vec<Gap>) -> impl IntoView {
    let some = gaps.clone();
    let shown = move || some.iter().any(|g| g.is_empty() && g.last().is_some());
    view! {
        <button
            type="button"
            class="link-btn"
            hidden=move || !shown()
            on:click=move |_| {
                for gap in gaps.iter().filter(|g| g.value.with_untracked(|v| v.trim().is_empty())) {
                    if let Some(last) = gap.last() {
                        gap.value.set(last);
                    }
                }
            }
        >
            {t("item.use_last")}
        </button>
    }
}
