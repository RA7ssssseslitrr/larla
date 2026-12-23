//! What to show when something that lives on GitHub cannot be brought: most of the time the person can fix it right there.

use app_shared::{Account, ApiError, ErrorCode, LibraryInfo, SignInFor, SyncLibrary, Visibility};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::failure::{Remedy, remedy};
use crate::i18n::{self, t};
use crate::icons::Icon;
use crate::nav::Route;
use crate::parts::{Problem, SignIn};
use crate::state::app;
use crate::transport::call;
use crate::ui::{Button, EmptyState, ErrorNotice, GoOnline, Tone};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The person chose to work offline.
    Offline,
    /// Signing in, or signing in again, is what is missing.
    SignIn,
    /// The library is not shared, or it is on a site where the program cannot read proposals.
    NotShared,
    Other,
}

/// `can_see`: the session, if there is one, is of the kind that this library needs.
pub fn trouble(error: &ApiError, can_see: bool) -> Trouble {
    use ErrorCode::*;
    match remedy(error) {
        Remedy::GoOnline => return Trouble::Offline,
        Remedy::SignIn => return Trouble::SignIn,
        _ => {}
    }
    match error.code {
        // An organization that has not accepted the program does not do it because of another session.
        NoAccess if error.field.is_some() => Trouble::Other,
        // GitHub does not say that a private library exists, and answers little to somebody without an account.
        NotFound | NoAccess | RateLimited if !can_see => Trouble::SignIn,
        BadRequest | Unsupported => Trouble::NotShared,
        _ => Trouble::Other,
    }
}

/// Whether there is a session and it reaches this library. One that is only for public things does not see the private.
fn can_see(account: Option<&Account>, library: Option<&LibraryInfo>) -> bool {
    account.is_some_and(|a| a.reaches(purpose(library)))
}

/// What the session has to be able to do for this library.
pub fn purpose(library: Option<&LibraryInfo>) -> SignInFor {
    let private = library
        .and_then(|l| l.remote.as_ref())
        .is_some_and(|r| r.visibility == Some(Visibility::Private));
    if private {
        SignInFor::Teams
    } else {
        SignInFor::Community
    }
}

/// The library is not on GitHub as the program knew it: others see it now, or it is another one. Nothing is sent until the
/// person knows it.
pub fn is_another_now(error: &ApiError) -> bool {
    let reasons = ["now_public", "now_organization", "another_library"];
    error.code == ErrorCode::NotAllowed
        && (error.field.as_deref()).is_some_and(|field| reasons.contains(&field))
}

/// Synchronizing asks what to do about it, in the page of the library.
#[component]
pub fn Synchronize(error: ApiError, library: String) -> impl IntoView {
    let synchronize = move || {
        let order = SyncLibrary {
            library: library.clone(),
            decisions: vec![],
            allow: vec![],
            accept: None,
        };
        app().nav.go(Route::Library(library.clone()));
        // That page says how it goes, and what the program asks.
        spawn_local(async move {
            let _ = call(order).await;
        });
    };
    view! {
        <Problem text=i18n::error(&error) error>
            <Button tone=Tone::Primary icon=Icon::Sync on_press=synchronize>
                {t("proposals.synchronize")}
            </Button>
        </Problem>
    }
}

#[component]
pub fn TroubleView(
    error: ApiError,
    #[prop(into)] library: String,
    #[prop(into)] on_retry: Callback<()>,
) -> impl IntoView {
    let app = app();
    let info = app
        .libraries
        .with_untracked(|all| all.iter().find(|l| l.id == library).cloned());
    let can_see = app
        .account
        .with_untracked(|account| can_see(account.as_ref(), info.as_ref()));
    match trouble(&error, can_see) {
        Trouble::Offline => view! { <Offline /> }.into_any(),
        Trouble::SignIn => {
            // GitHub has said that the permission of before is not enough.
            let purpose = match error.code {
                ErrorCode::NoAccess => SignInFor::Teams,
                _ => purpose(info.as_ref()),
            };
            view! { <SignIn purpose on_done=on_retry /> }.into_any()
        }
        Trouble::NotShared => view! {
            <EmptyState
                icon=Icon::Proposals
                title=t("proposals.not_shared_title")
                text=t("proposals.not_shared_text")
            />
        }
        .into_any(),
        Trouble::Other => view! { <ErrorNotice error retry=on_retry /> }.into_any(),
    }
}

/// «Work offline» is on: it can be turned off right here.
#[component]
pub fn Offline() -> impl IntoView {
    view! {
        <EmptyState icon=Icon::Offline title=t("errors.offline_title") text=t("proposals.offline_text")>
            <GoOnline tone=Tone::Primary />
        </EmptyState>
    }
}

/// The library of the address is not on this computer any more.
#[component]
pub fn NoLibrary() -> impl IntoView {
    view! {
        <EmptyState icon=Icon::Library title=t("proposals.gone_title") text=t("proposals.gone_text")>
            <Button on_press=|| app().nav.go(Route::Libraries)>{t("proposals.gone_open")}</Button>
        </EmptyState>
    }
}

#[cfg(test)]
mod tests {
    use app_shared::{LibraryKind, RemoteInfo, SyncState};

    use super::*;

    #[test]
    fn what_can_be_fixed_by_signing_in_says_so() {
        let of = |code: ErrorCode, account| trouble(&code.into(), account);
        assert_eq!(of(ErrorCode::NotSignedIn, false), Trouble::SignIn);
        assert_eq!(of(ErrorCode::SignInAgain, true), Trouble::SignIn);
        // Without an account, «it does not exist» may be «it is private».
        assert_eq!(of(ErrorCode::NotFound, false), Trouble::SignIn);
        assert_eq!(of(ErrorCode::NotFound, true), Trouble::Other);
        assert_eq!(of(ErrorCode::NoAccess, true), Trouble::Other);
        let closed = ApiError::new(ErrorCode::NoAccess).field("organization");
        assert_eq!(trouble(&closed, false), Trouble::Other);
        assert_eq!(of(ErrorCode::Offline, false), Trouble::Offline);
        assert_eq!(of(ErrorCode::Unsupported, true), Trouble::NotShared);
        assert_eq!(of(ErrorCode::NoConnection, false), Trouble::Other);
    }

    #[test]
    fn only_what_synchronizing_solves_offers_it() {
        let of = |code: ErrorCode, field: &str| is_another_now(&ApiError::new(code).field(field));
        for field in ["now_public", "now_organization", "another_library"] {
            assert!(of(ErrorCode::NotAllowed, field), "{field}");
        }
        assert!(!of(ErrorCode::NotAllowed, "other_files"));
        assert!(!of(ErrorCode::NoAccess, "now_public"));
        assert!(!is_another_now(&ErrorCode::NotAllowed.into()));
    }

    #[test]
    fn a_session_for_public_things_does_not_reach_a_private_library() {
        let account = |can| Account {
            login: "ana".into(),
            name: None,
            can,
            remembered: true,
            expired: false,
        };
        let library = |visibility| LibraryInfo {
            id: "x".into(),
            name: "X".into(),
            description: String::new(),
            kind: LibraryKind::Shared,
            color: String::new(),
            items: 0,
            can_edit: false,
            remote: Some(RemoteInfo {
                url: String::new(),
                host: "github.com".into(),
                owner: "a".into(),
                repo: "b".into(),
                visibility: Some(visibility),
                role: None,
                whole_organization: false,
            }),
            sync: SyncState::LocalOnly,
            trusted: false,
            unsent: 0,
            shut: false,
            apart: 0,
        };
        let sees = |can, visibility| can_see(Some(&account(can)), Some(&library(visibility)));
        assert!(!sees(SignInFor::Community, Visibility::Private));
        assert!(sees(SignInFor::Teams, Visibility::Private));
        assert!(sees(SignInFor::Community, Visibility::Public));
        assert!(!can_see(None, Some(&library(Visibility::Public))));
    }
}
