//! Bring texts from files, a folder or an address of GitHub, looking at them before keeping them.

mod ask;
mod choice;
mod done;
mod found;
mod look;

use app_shared::{ImportPreview, ItemRef};
use leptos::prelude::*;

use crate::dom;
use crate::state::app;

/// Where the person is: choosing from where, choosing what, or looking at what came in.
#[derive(Clone, Debug, PartialEq)]
enum Step {
    Ask,
    Found(ImportPreview),
    Done(Vec<ItemRef>),
}

/// What the three steps share. What was written stays when going back to the first one.
#[derive(Clone, Copy)]
struct Bringing {
    step: RwSignal<Step>,
    /// The library where it goes.
    library: RwSignal<String>,
    address: RwSignal<String>,
    /// The program forgets what was found after a while: the first step says why the person is back in it.
    expired: RwSignal<bool>,
}

impl Bringing {
    fn go(self, step: Step) {
        // The answer may arrive when the person is already in another screen.
        if self.step.try_set(step).is_none() {
            title_first();
        }
    }
}

/// The step has changed without changing of place: the keyboard and the screen reader start again from the title.
fn title_first() {
    dom::next_frame(|| {
        let title = dom::root().and_then(|r| dom::all(&r, "#content h1").into_iter().next());
        if let Some(title) = title {
            let _ = title.set_attribute("tabindex", "-1");
            let _ = title.focus();
        }
    });
}

#[component]
pub fn Import(#[prop(optional_no_strip)] library: Option<String>) -> impl IntoView {
    let app = app();
    let places = untrack(|| app.editable());
    let library = places
        .iter()
        .find(|l| Some(&l.id) == library.as_ref())
        .or(places.first())
        .map(|l| l.id.clone())
        .unwrap_or_default();
    let bringing = Bringing {
        step: RwSignal::new(Step::Ask),
        library: RwSignal::new(library),
        address: RwSignal::new(String::new()),
        expired: RwSignal::new(false),
    };
    move || match bringing.step.get() {
        Step::Ask => view! { <ask::Ask bringing /> }.into_any(),
        Step::Found(preview) => view! { <found::Found bringing preview /> }.into_any(),
        Step::Done(items) => view! { <done::Done bringing items /> }.into_any(),
    }
}
