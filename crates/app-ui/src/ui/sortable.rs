use leptos::html;
use leptos::prelude::*;

use super::button::IconButton;
use crate::dom;
use crate::i18n::{t, tf};
use crate::icons::{Glyph, Icon};

/// A list whose order the person chooses: dragging, or with the buttons «Move up» and «Move down», which do the same
/// for whoever cannot drag.
///
/// `key` tells the elements apart, `name` is how each one is called and `row` draws it.
#[component]
pub fn SortableList<T>(
    #[prop(into)] label: String,
    #[prop(into)] items: Signal<Vec<T>>,
    #[prop(into)] on_change: Callback<(Vec<T>,)>,
    key: fn(&T) -> String,
    name: fn(&T) -> String,
    #[prop(into)] row: Callback<(T,), AnyView>,
) -> impl IntoView
where
    T: Clone + Send + Sync + 'static,
{
    let node = NodeRef::<html::Ul>::new();
    let dragged = RwSignal::new(None::<String>);
    let said = RwSignal::new(String::new());

    let place_of =
        move |id: &str| items.with_untracked(|all| all.iter().position(|i| key(i) == id));
    let move_to = move |id: &str, to: usize| {
        let mut all = items.get_untracked();
        let Some(from) = all.iter().position(|i| key(i) == id) else {
            return;
        };
        let to = to.min(all.len() - 1);
        if from == to {
            return;
        }
        let item = all.remove(from);
        said.set(tf(
            "common.moved_to",
            &[
                ("name", &name(&item)),
                ("place", &(to + 1)),
                ("total", &(all.len() + 1)),
            ],
        ));
        all.insert(to, item);
        on_change.run((all,));
    };

    // A row that moves in the page, or that arrives at an end, loses the keyboard: its button keeps it, or the other one.
    let step = move |id: String, to: usize, up: bool| {
        move_to(&id, to);
        dom::next_frame(move || {
            let Some(list) = node.try_get_untracked().flatten() else {
                return;
            };
            let rows = dom::all(&list, ":scope > li");
            let row = rows
                .iter()
                .find(|r| r.get_attribute("data-key").as_deref() == Some(id.as_str()));
            let buttons = row.map(|r| dom::all(r, ":scope > .icon-btn:not(:disabled)"));
            let buttons = buttons.unwrap_or_default();
            if let Some(button) = if up { buttons.first() } else { buttons.last() } {
                let _ = button.focus();
            }
        });
    };

    // The row moves inside the page while it is dragged, and that would end a capture of the pointer: the window is
    // listened to instead.
    let follow = window_event_listener(leptos::ev::pointermove, move |event| {
        let Some(id) = dragged.get_untracked() else {
            return;
        };
        let Some(list) = node.get_untracked() else {
            return;
        };
        let y = f64::from(event.client_y());
        let above = dom::all(&list, ":scope > li").into_iter().filter(|row| {
            let rect = row.get_bounding_client_rect();
            row.get_attribute("data-key").as_deref() != Some(id.as_str())
                && rect.top() + rect.height() / 2.0 < y
        });
        move_to(&id, above.count());
    });
    let release = window_event_listener(leptos::ev::pointerup, move |_| dragged.set(None));
    let cancel = window_event_listener(leptos::ev::pointercancel, move |_| dragged.set(None));
    on_cleanup(move || {
        follow.remove();
        release.remove();
        cancel.remove();
    });

    view! {
        <ul class="sortable" class:sorting=move || dragged.with(Option::is_some) aria-label=label node_ref=node>
            <For each=move || items.get() key=move |item| key(item) let:item>
                {
                    let id = StoredValue::new(key(&item));
                    let called = name(&item);
                    let place = Memo::new(move |_| {
                        items.track();
                        place_of(&id.get_value()).unwrap_or_default()
                    });
                    let last = Memo::new(move |_| place.get() + 1 == items.with(Vec::len));
                    view! {
                        <li
                            class="sortable-row"
                            class:dragged=move || dragged.with(|d| d.as_deref() == Some(id.get_value().as_str()))
                            data-key=id.get_value()
                        >
                            <span
                                class="grip"
                                aria-hidden="true"
                                on:pointerdown=move |event| {
                                    event.prevent_default();
                                    dragged.set(Some(id.get_value()));
                                }
                            >
                                <Glyph icon=Icon::Grip />
                            </span>
                            <span class="sortable-content">{row.run((item,))}</span>
                            <IconButton
                                icon=Icon::ChevronUp
                                label=tf("common.move_up", &[("name", &called)])
                                disabled=move || place.get() == 0
                                on_press=move || step(id.get_value(), place.get_untracked().saturating_sub(1), true)
                            />
                            <IconButton
                                icon=Icon::ChevronDown
                                label=tf("common.move_down", &[("name", &called)])
                                disabled=last
                                on_press=move || step(id.get_value(), place.get_untracked() + 1, false)
                            />
                        </li>
                    }
                }
            </For>
        </ul>
        <p class="only-read" aria-live="polite" aria-label=t("common.notices")>
            {move || said.get()}
        </p>
    }
}
