use app_shared::{LibraryInfo, LibraryKind, SyncState};
use leptos::prelude::*;

use crate::i18n::{t, tn};
use crate::icons::{Glyph, Icon};
use crate::theme::safe_color;

/// The colour of a library: a point that tells it apart at a glance.
#[component]
pub fn LibraryDot(#[prop(into)] color: String) -> impl IntoView {
    view! { <span class="library-dot" aria-hidden="true" style:--dot=safe_color(&color).unwrap_or_else(|| "#888888".into())></span> }
}

/// How a library is with respect to the shared one, in one sentence. `None`: it only lives here.
pub fn sync_text(state: &SyncState) -> Option<String> {
    Some(match state {
        SyncState::LocalOnly => return None,
        SyncState::UpToDate { .. } => t("library.sync_up_to_date"),
        SyncState::Pending { changes } => tn("library.sync_pending", *changes),
        SyncState::Syncing => t("library.sync_now"),
        SyncState::NeedsDecision { items } => tn("library.sync_decide", *items),
        SyncState::Asks { .. } => t("library.sync_asks"),
        // Its folder, not the shared one, is what cannot be reached.
        SyncState::Failed { error } if error.field.as_deref() == Some("folder") => {
            t("library.sync_closed")
        }
        // Only a first sharing leaves something halfway in a library.
        SyncState::Failed { error } if error.field.as_deref() == Some("left_behind") => {
            t("sharing.state_cut")
        }
        SyncState::Failed { .. } => t("library.sync_failed"),
    })
}

/// How a library is: being shared for the first time is not the same as being updated.
pub fn state_text(library: &LibraryInfo) -> Option<String> {
    match library.sync {
        SyncState::Syncing if library.kind == LibraryKind::Local => Some(t("sharing.state_first")),
        _ => sync_text(&library.sync),
    }
}

/// Only when there is something to know: everything in order is said with silence.
#[component]
pub fn SyncMark(library: LibraryInfo) -> impl IntoView {
    let (icon, class) = match library.sync {
        SyncState::LocalOnly | SyncState::UpToDate { .. } => return None,
        SyncState::Pending { .. } => (Icon::Export, "sync-mark"),
        SyncState::Syncing => (Icon::Sync, "sync-mark turning"),
        SyncState::NeedsDecision { .. } | SyncState::Asks { .. } => {
            (Icon::Decide, "sync-mark mood-warn")
        }
        SyncState::Failed { .. } => (Icon::Warning, "sync-mark mood-warn"),
    };
    let text = state_text(&library)?;
    let tip = text.clone();
    Some(view! {
        <span class=class data-tip=tip>
            <Glyph icon />
            <span class="only-read">{text}</span>
        </span>
    })
}
