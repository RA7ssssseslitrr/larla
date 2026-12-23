//! What somebody proposes for a library: the list, and one of them with its changes and its checks.

mod change;
mod decide;
pub mod details;
mod exact;
mod files;
mod list;
mod notices;
mod one;
mod risks;
pub mod trouble;

pub use change::Reading;
pub use list::Proposals;
pub use one::ProposalScreen;

use app_shared::{LibraryKind, ProposalState};
use leptos::prelude::*;

use crate::i18n::{self, t};
use crate::parts::LibraryDot;
use crate::state::app;
use crate::ui::{Badge, Mood};

/// What a proposal does, when this program wrote its title: «Add: …» or «Improve: …», always in English because
/// everybody reads the same one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    Add,
    Improve,
    Unknown,
}

pub fn title_of(title: &str) -> (Aim, &str) {
    let cut = |verb: &str| {
        let rest = title.strip_prefix(verb)?.trim();
        (!rest.is_empty()).then_some(rest)
    };
    cut("Add:")
        .map(|rest| (Aim::Add, rest))
        .or_else(|| cut("Improve:").map(|rest| (Aim::Improve, rest)))
        .unwrap_or((Aim::Unknown, title.trim()))
}

#[component]
fn StateBadge(state: ProposalState) -> impl IntoView {
    let (key, mood) = match state {
        ProposalState::InReview => ("proposals.in_review", Some(Mood::Info)),
        ProposalState::Accepted => ("proposals.accepted", Some(Mood::Good)),
        ProposalState::Declined => ("proposals.declined", None),
    };
    match mood {
        Some(mood) => view! { <Badge label=t(key) mood /> }.into_any(),
        None => view! { <Badge label=t(key) /> }.into_any(),
    }
}

/// The name of a library for a sentence that is written once.
pub fn name_of(library: &str) -> String {
    untrack(|| app().library_name(library))
}

/// What is accepted there is not given to anybody until it is tested or reviewed.
pub fn is_community(library: &str) -> bool {
    untrack(|| app().library(library)).is_some_and(|l| l.kind == LibraryKind::Community)
}

/// The name of a library with its colour, as it is now.
#[component]
pub fn LibraryName(#[prop(into)] id: String) -> impl IntoView {
    move || {
        app().library(&id).map(|library| {
            view! {
                <LibraryDot color=library.color.clone() />
                {i18n::library_name(&library)}
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_says_what_it_does_without_english_words() {
        assert_eq!(title_of("Add: Minutes"), (Aim::Add, "Minutes"));
        assert_eq!(title_of("Improve:  Acta "), (Aim::Improve, "Acta"));
        assert_eq!(title_of("Better minutes"), (Aim::Unknown, "Better minutes"));
        assert_eq!(title_of("Add:"), (Aim::Unknown, "Add:"));
        assert_eq!(
            title_of("Address: a guide"),
            (Aim::Unknown, "Address: a guide")
        );
    }
}
