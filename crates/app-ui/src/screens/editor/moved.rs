//! When something new is saved without closing it, its address changes and the editor is drawn again. What was on the
//! screen passes from one to the other, cursor included: nobody notices.

use std::cell::RefCell;

use app_shared::ItemRef;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::form::Form;
use super::model::{Base, Beside, Pane, Question, Writing};
use crate::dom;
use crate::state::app;

struct Moved {
    base: Base,
    beside: Beside,
    form: Form,
    pane: Pane,
    details: bool,
    question: Option<Question>,
    place: Option<Place>,
}

/// Where the cursor was.
struct Place {
    field: String,
    selection: Option<(u32, u32)>,
    scroll: i32,
}

thread_local! {
    static MOVED: RefCell<Option<Moved>> = const { RefCell::new(None) };
}

impl Writing {
    pub fn hand_over(self) {
        MOVED.set(Some(Moved {
            base: self.base.get_untracked(),
            beside: self.beside.get_value(),
            form: untrack(|| self.fields.form()),
            pane: self.pane.get_untracked(),
            details: self.details.get_untracked(),
            question: self.question.get_untracked(),
            place: place_of_cursor(),
        }));
    }

    /// The editor of an item that was new a moment ago, as it was left.
    pub fn resume(item: &ItemRef) -> Option<Writing> {
        let moved = MOVED.take()?;
        if moved.base.item.as_ref() != Some(item) {
            return None;
        }
        let mut writing = Writing::start(
            moved.base,
            item.library.clone(),
            moved.beside,
            moved.form,
            None,
        );
        writing.came_back = true;
        writing.pane.set(moved.pane);
        writing.details.set(moved.details);
        writing.question.set(moved.question);
        writing
            .saved_in
            .set(Some(untrack(|| app().library_name(&item.library))));
        if let Some(place) = moved.place {
            dom::next_frame(move || put_back(&place));
        }
        Some(writing)
    }
}

fn place_of_cursor() -> Option<Place> {
    let active = document().active_element()?;
    let field = active
        .closest("[data-field]")
        .ok()??
        .get_attribute("data-field")?;
    let selection = active
        .dyn_ref::<web_sys::HtmlTextAreaElement>()
        .and_then(|a| Some((a.selection_start().ok()??, a.selection_end().ok()??)))
        .or_else(|| {
            let input = active.dyn_ref::<web_sys::HtmlInputElement>()?;
            Some((input.selection_start().ok()??, input.selection_end().ok()??))
        });
    let scroll = document()
        .query_selector(".editor-write")
        .ok()
        .flatten()
        .map_or(0, |e| e.scroll_top());
    Some(Place {
        field,
        selection,
        scroll,
    })
}

fn put_back(place: &Place) {
    let find = |selector: &str| document().query_selector(selector).ok().flatten();
    if let Some(pane) = find(".editor-write") {
        pane.set_scroll_top(place.scroll);
    }
    let inside = ":is(textarea, input, select, button)";
    let Some(field) = find(&format!("[data-field=\"{}\"] {inside}", place.field)) else {
        return;
    };
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    if let Some(field) = field.dyn_ref::<web_sys::HtmlElement>() {
        let _ = field.focus_with_options(&options);
    }
    if let Some((start, end)) = place.selection {
        if let Some(area) = field.dyn_ref::<web_sys::HtmlTextAreaElement>() {
            let _ = area.set_selection_range(start, end);
        } else if let Some(input) = field.dyn_ref::<web_sys::HtmlInputElement>() {
            let _ = input.set_selection_range(start, end);
        }
    }
}
