//! What deserves a look before a library is shared: it may be there on purpose, and only the person knows.

use app_shared::{Blocked, ItemRef};
use leptos::html;
use leptos::prelude::*;

use crate::dom;
use crate::i18n::{self, tn};
use crate::nav::Route;
use crate::parts::found_in;
use crate::ui::*;

/// How many texts are seen before asking for the rest.
const FIRST: usize = 6;

/// A text with everything that was found in it: one line for each thing, not for each time.
#[derive(Clone, Debug, PartialEq)]
struct Place {
    item: Option<ItemRef>,
    title: String,
    /// The sentence, and the pieces where it is.
    found: Vec<(String, Vec<String>)>,
}

fn by_place(all: Vec<Blocked>) -> Vec<Place> {
    let mut places: Vec<Place> = Vec::new();
    for one in all {
        let title = found_in(&one);
        let at = places
            .iter()
            .position(|p| p.item == one.item && p.title == title)
            .unwrap_or_else(|| {
                places.push(Place {
                    item: one.item,
                    title,
                    found: Vec::new(),
                });
                places.len() - 1
            });
        let said = i18n::finding(&one.finding);
        let piece = one.finding.excerpt.filter(|e| !e.is_empty());
        let found = &mut places[at].found;
        match found.iter_mut().find(|(same, _)| *same == said) {
            Some((_, pieces)) => pieces.extend(piece),
            None => found.push((said, piece.into_iter().collect())),
        }
    }
    places
}

/// The texts, each one with a link to open it.
#[component]
pub fn ToLookAt(found: Vec<Blocked>) -> impl IntoView {
    let places = by_place(found);
    let hidden = places.len().saturating_sub(FIRST);
    // One more line is not worth a button.
    let whole = RwSignal::new(hidden <= 1);
    let places = StoredValue::new(places);
    let list = NodeRef::<html::Ul>::new();
    view! {
        <ul class="to-look" node_ref=list>
            {move || {
                let shown = if whole.get() { usize::MAX } else { FIRST };
                places.get_value().into_iter().take(shown).map(|place| view! { <Line place /> }).collect_view()
            }}
        </ul>
        {move || {
            (!whole.get())
                .then(|| {
                    view! {
                        <Button
                            tone=Tone::Quiet
                            class="row-more"
                            on_press=move || {
                                whole.set(true);
                                dom::go_on_in(list, FIRST);
                            }
                        >
                            {tn("sharing.deleted_more", hidden as u32)}
                        </Button>
                    }
                })
        }}
    }
}

#[component]
fn Line(place: Place) -> impl IntoView {
    let title = match place.item {
        Some(item) => view! {
            <Go to=Route::item(item) class="link-btn blocked-title">
                {place.title}
            </Go>
        }
        .into_any(),
        None => view! { <span class="blocked-title">{place.title}</span> }.into_any(),
    };
    view! {
        <li>
            {title}
            {place
                .found
                .into_iter()
                .map(|(said, pieces)| {
                    view! {
                        <span class="blocked-what">
                            {said}
                            {pieces
                                .into_iter()
                                .map(|piece| view! { <q class="excerpt">{piece}</q> })
                                .collect_view()}
                        </span>
                    }
                })
                .collect_view()}
        </li>
    }
}

#[cfg(test)]
mod tests {
    use library_core::checks::{Finding, Severity};
    use library_core::{ItemKind, ItemPath, Lang};

    use super::*;

    #[test]
    fn what_is_found_is_gathered_by_text() {
        i18n::use_lang(Lang::Es);
        let found = |slug: &str, code: &str, excerpt: Option<&str>| Blocked {
            item: Some(ItemRef {
                library: "l".into(),
                path: ItemPath {
                    kind: ItemKind::Prompt,
                    slug: slug.into(),
                },
            }),
            title: slug.into(),
            finding: Finding {
                code: code.into(),
                severity: Severity::Info,
                field: None,
                excerpt: excerpt.map(Into::into),
                values: Vec::new(),
                blocks_sharing: false,
                more: 0,
            },
            allow_id: String::new(),
        };
        let places = by_place(vec![
            found("a", "original_missing", None),
            found("b", "email", Some("a…@x.es")),
            found("b", "email", Some("b…@x.es")),
            found("b", "original_missing", None),
        ]);
        assert_eq!(places.len(), 2);
        assert_eq!(places[0].found.len(), 1);
        assert!(places[0].found[0].1.is_empty());
        assert_eq!(places[1].found.len(), 2);
        assert_eq!(places[1].found[0].1, ["a…@x.es", "b…@x.es"]);
    }
}
