//! «Add a blank»: the part of the text that changes each time. It asks for a name, or takes the word that is selected.

use leptos::prelude::*;
use library_core::text;

use super::model::Writing;
use crate::dom;
use crate::i18n::t;
use crate::icons::Icon;
use crate::ui::{Align, Button, Popover, TextField, Tone};

/// Where the blank goes, in UTF-16 as the fields of the browser count, and the name that the selection suggests.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pick {
    pub start: u32,
    pub end: u32,
    pub name: String,
    /// What was selected is a name as it is: there is nothing to ask.
    pub ready: bool,
}

fn is_name(name: &str) -> bool {
    text::blanks(&format!("{{{{{name}}}}}")) == [name]
}

/// A name that works made with what was written: without signs, in one line and not too long.
pub fn clean_name(written: &str) -> String {
    let fits =
        |c: char| c.is_alphanumeric() || matches!(c, ' ' | '_' | '-') || is_name(&format!("a{c}"));
    let spaced: String = written
        .chars()
        .map(|c| if fits(c) { c } else { ' ' })
        .collect();
    let name = spaced.split_whitespace().collect::<Vec<_>>().join(" ");
    let name: String = name.chars().take(text::MAX_BLANK).collect();
    let name = name.trim().to_owned();
    if is_name(&name) { name } else { String::new() }
}

/// What a selection of the text would be as a blank.
pub fn pick(body: &str, start: u32, end: u32) -> Pick {
    let place = |units: u32| {
        let mut seen = 0;
        body.char_indices()
            .find(|(_, c)| {
                let here = seen >= units;
                seen += c.len_utf16() as u32;
                here
            })
            .map_or(body.len(), |(at, _)| at)
    };
    let units = |at: usize| body[..at].encode_utf16().count() as u32;
    let (mut from, mut to) = (place(start.min(end)), place(start.max(end)));
    let chosen = &body[from..to];
    from += chosen.len() - chosen.trim_start().len();
    to = from.max(to - (chosen.len() - chosen.trim_end().len()));

    // A blank inside another one is not a blank: it goes after it.
    let over = text::blank_places(body)
        .map(|(range, _)| range)
        .filter(|range| from < range.end && to > range.start)
        .last();
    if let Some(range) = over {
        let at = units(range.end.max(to));
        return Pick {
            start: at,
            end: at,
            ..Pick::default()
        };
    }
    let chosen = &body[from..to];
    let ready = is_name(chosen);
    // Of a whole sentence nothing would be a good name.
    let short = chosen.chars().count() <= text::MAX_BLANK;
    Pick {
        start: units(from),
        end: units(to),
        name: if short {
            clean_name(chosen)
        } else {
            String::new()
        },
        ready,
    }
}

/// A piece of text in the place of another, with the places in UTF-16.
pub fn put(body: &str, start: u32, end: u32, piece: &str) -> String {
    let units: Vec<u16> = body.encode_utf16().collect();
    let start = (start as usize).min(units.len());
    let end = (end as usize).clamp(start, units.len());
    let text = |part: &[u16]| String::from_utf16_lossy(part);
    format!("{}{piece}{}", text(&units[..start]), text(&units[end..]))
}

/// Writes in the text, where Ctrl+Z can take it back, and leaves the cursor after it.
pub fn write_at(writing: Writing, start: u32, end: u32, piece: &str) {
    let Some(area) = writing.area.try_get_untracked().flatten() else {
        return;
    };
    let _ = area.focus();
    let _ = area.set_selection_range(start, end);
    if dom::insert_text(piece) {
        return;
    }
    let after = start + piece.encode_utf16().count() as u32;
    writing
        .fields
        .text
        .update(|body| *body = put(body, start, end, piece));
    dom::next_frame(move || {
        let _ = area.set_selection_range(after, after);
    });
}

#[component]
pub fn AddBlank(writing: Writing) -> impl IntoView {
    let open = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let wrong = RwSignal::new(None::<String>);
    let place = StoredValue::new(Pick::default());

    let insert = move |name: String| {
        let Pick { start, end, .. } = place.get_value();
        open.set(false);
        // Closing gives the keyboard back to the button; then it goes on to the text.
        dom::next_frame(move || write_at(writing, start, end, &format!("{{{{{name}}}}}")));
    };
    let look = move || {
        let (start, end) = writing
            .area
            .get_untracked()
            .map(|area| {
                let place = |at: Result<Option<u32>, _>| at.ok().flatten().unwrap_or_default();
                (place(area.selection_start()), place(area.selection_end()))
            })
            .unwrap_or_default();
        let found = writing.fields.text.with_untracked(|b| pick(b, start, end));
        wrong.set(None);
        name.set(found.name.clone());
        place.set_value(found.clone());
        if found.ready {
            insert(found.name);
        }
        found.ready
    };
    let add = move || {
        let clean = clean_name(&name.get_untracked());
        if clean.is_empty() {
            wrong.set(Some(t("editor.blank_wrong")));
        } else {
            insert(clean);
        }
    };
    let content = move || {
        let known = writing.fields.text.with_untracked(|b| text::blanks(b));
        view! {
            <div class="add-blank">
                <p>{t("editor.blank_help")}</p>
                <TextField
                    label=t("editor.blank_name")
                    value=name
                    placeholder=t("editor.blank_example")
                    error=wrong
                    on_enter=add
                />
                {(!known.is_empty())
                    .then(|| {
                        view! {
                            <div class="add-blank-known">
                                <p class="hint" id="known-blanks">{t("editor.blank_known")}</p>
                                <div class="chips" role="group" aria-labelledby="known-blanks">
                                    {known
                                        .into_iter()
                                        .map(|name| {
                                            let label = text::blank_label(&name);
                                            view! {
                                                <button
                                                    type="button"
                                                    class="chip chip-toggle"
                                                    on:click=move |_| insert(name.clone())
                                                >
                                                    <span class="chip-text">{label}</span>
                                                </button>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            </div>
                        }
                    })}
                <div class="add-blank-end">
                    <Button tone=Tone::Primary on_press=add>{t("editor.blank_add")}</Button>
                </div>
            </div>
        }
    };
    view! {
        <span class="editor-tip" data-tip=t("editor.blank_tip")>
            <Popover label=t("editor.blank") icon=Icon::Prompt align=Align::End open instead=look content />
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picked(body: &str, chosen: &str) -> Pick {
        let at = body.find(chosen).unwrap();
        let units = |text: &str| text.encode_utf16().count() as u32;
        pick(body, units(&body[..at]), units(&body[..at + chosen.len()]))
    }

    #[test]
    fn a_word_becomes_a_blank_as_it_is() {
        let body = "Escribe a Marta 😀 sobre el pedido.";
        let found = picked(body, "pedido");
        assert_eq!((found.name.as_str(), found.ready), ("pedido", true));
        let after = put(body, found.start, found.end, "{{pedido}}");
        assert_eq!(after, "Escribe a Marta 😀 sobre el {{pedido}}.");
        // A double click also takes the space after the word.
        let found = picked(body, " Marta ");
        assert!(found.ready);
        assert_eq!(
            put(body, found.start, found.end, "{{Marta}}"),
            "Escribe a {{Marta}} 😀 sobre el pedido."
        );
        assert!(picked("{{期間}}の売上と費用", "費用").ready);
    }

    #[test]
    fn what_cannot_be_a_name_suggests_one() {
        let found = picked("Cuesta 3.000 €, más o menos.", "3.000 €");
        assert_eq!((found.name.as_str(), found.ready), ("3 000", false));
        let found = picked("Una\nDos", "Una\nDos");
        assert_eq!((found.name.as_str(), found.ready), ("Una Dos", false));
        let long = "palabra ".repeat(20);
        let found = pick(&long, 0, long.len() as u32);
        assert_eq!((found.name.as_str(), found.ready), ("", false));
        assert_eq!(found.end, long.trim_end().len() as u32);
        assert_eq!(pick("", 0, 0), Pick::default());
        assert_eq!(pick("a", 40, 90).start, 1);
    }

    #[test]
    fn nothing_goes_inside_another_blank() {
        let body = "Hola, {{nombre}}. Adiós.";
        for (start, end) in [(8, 8), (8, 14), (6, 16), (2, 9)] {
            let found = pick(body, start, end);
            assert_eq!((found.start, found.end, found.ready), (16, 16, false));
        }
        assert_eq!(pick(body, 6, 6).start, 6);
        assert_eq!(pick(body, 16, 16).start, 16);
    }

    #[test]
    fn names_are_cleaned() {
        assert_eq!(clean_name("  el {{cliente}}!  "), "el cliente");
        assert_eq!(clean_name("nombre_del_negocio"), "nombre_del_negocio");
        assert_eq!(clean_name("読み手"), "読み手");
        assert_eq!(clean_name("co\u{301}digo"), "co\u{301}digo");
        assert_eq!(clean_name("¿?"), "");
        assert_eq!(clean_name("_"), "");
        assert!(clean_name(&"a ".repeat(90)).chars().count() <= text::MAX_BLANK);
    }
}
