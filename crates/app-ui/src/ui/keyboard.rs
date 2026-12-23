//! The keyboard does not get lost. A list that is drawn again, or a button that goes away once it is pressed, takes with
//! it what had the keyboard, and a screen reader is sent back to the top of the page. It goes on in whatever took its
//! place. A screen that knows of a better one goes there itself: this waits, and only acts if nobody did.

use std::cell::{Cell, RefCell};

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlElement, MutationObserver, MutationObserverInit, Node};

use crate::dom;

const REACHED: &str = ":is(a[href], button, input, select, textarea, summary, [tabindex]):not(:disabled, [tabindex='-1'])";
/// Out of here it is another screen.
const SCREEN: &str = "main, dialog, body";

/// Where something is: what it is inside of, from near to far, and how many things that the keyboard reaches there are
/// before it in each.
pub struct Spot {
    what: HtmlElement,
    inside: Vec<(Element, usize)>,
}

impl Spot {
    pub fn of(what: HtmlElement) -> Option<Spot> {
        let screen = what.closest(SCREEN).ok()??;
        let mut before = reached(&screen);
        before.retain(|e| {
            e.compare_document_position(&what) & Node::DOCUMENT_POSITION_FOLLOWING != 0
        });
        let mut inside = Vec::new();
        let mut around = what.parent_element();
        while let Some(one) = around.filter(|e| !e.is_same_node(Some(&screen))) {
            let first = before.iter().rev().take_while(|e| one.contains(Some(e)));
            inside.push((one.clone(), first.count()));
            around = one.parent_element();
        }
        Some(Spot { what, inside })
    }

    fn is_gone(&self) -> bool {
        !in_sight(&self.what)
    }

    fn is_off(&self) -> bool {
        !self.is_gone() && self.what.matches(":disabled").unwrap_or(false)
    }

    /// To the thing itself, or to what took its place. `false`: there is nothing there yet.
    pub fn go_on(&self) -> bool {
        if !self.is_gone() {
            return self.what.focus().is_ok();
        }
        let near = self.inside.iter().find(|(e, _)| in_sight(e));
        let found = match near {
            Some((place, at)) => {
                let there = reached(place);
                there.get(*at).or(there.last()).cloned()
            }
            None => document()
                .get_element_by_id("content")
                .and_then(|e| e.dyn_into().ok()),
        };
        let still = web_sys::FocusOptions::new();
        still.set_prevent_scroll(true);
        found.is_some_and(|e| e.focus_with_options(&still).is_ok())
    }
}

fn in_sight(element: &Element) -> bool {
    element.get_client_rects().length() > 0
}

fn reached(inside: &Element) -> Vec<HtmlElement> {
    let mut all = dom::all(inside, REACHED);
    all.retain(|e| in_sight(e));
    all
}

thread_local! {
    static LAST: RefCell<Option<Spot>> = const { RefCell::new(None) };
    /// It is going to look in a moment.
    static SOON: Cell<bool> = const { Cell::new(false) };
}

/// Follows the keyboard for as long as the window is open. It is called once.
pub fn keep() {
    let moved = window_event_listener(leptos::ev::focusin, |event| {
        let place = event
            .target()
            .and_then(|t| t.dyn_into::<HtmlElement>().ok())
            // With the mouse nobody is waiting there.
            .filter(|e| e.matches(":focus-visible").unwrap_or(false))
            .and_then(Spot::of);
        LAST.set(place);
    });
    // The person goes on by themselves.
    let pressed = window_event_listener(leptos::ev::keydown, |_| {
        if LAST.with_borrow(|last| last.as_ref().is_some_and(Spot::is_gone)) {
            LAST.set(None);
        }
    });
    let clicked = window_event_listener(leptos::ev::pointerdown, |_| LAST.set(None));
    std::mem::forget((moved, pressed, clicked));

    let changed = Closure::<dyn Fn()>::new(|| {
        if LAST.with_borrow(Option::is_none) || SOON.replace(true) {
            return;
        }
        // Closing a dialog, and the screens that choose the place, take a frame or two.
        dom::next_frame(|| dom::next_frame(|| dom::next_frame(find_again)));
    });
    let options = MutationObserverInit::new();
    options.set_child_list(true);
    options.set_subtree(true);
    options.set_attribute_filter(&js_sys::Array::of2(&"hidden".into(), &"disabled".into()));
    if let (Ok(observer), Some(root)) = (
        MutationObserver::new(changed.as_ref().unchecked_ref()),
        dom::root(),
    ) {
        let _ = observer.observe_with_options(&root, &options);
    }
    changed.forget();
}

fn find_again() {
    SOON.set(false);
    let nowhere = document()
        .active_element()
        .is_none_or(|e| e.tag_name() == "BODY");
    if !nowhere {
        return;
    }
    // Going there is heard above, which writes the new place: nothing can be borrowed meanwhile.
    let Some(last) = LAST.take() else { return };
    // What is switched off while it is being saved also loses it: it comes back when that ends.
    if last.is_off() || !last.go_on() {
        LAST.set(Some(last));
    }
}
