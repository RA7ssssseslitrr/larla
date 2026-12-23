//! A shared library that does not open at its site, or that cannot send what is only here: one place decides what each
//! screen says of it. The program decides which failure it is, the same for updating, for the people and for the
//! proposals (`crates/app-service/src/door.rs`), and its sentence is in `errors.json`. Here is the rest:
//!
//! | what happened | the sentence offers | removing it | stopping the sharing | people |
//! | --- | --- | --- | --- | --- |
//! | it was deleted (`not_found.library`) | «More options» | it can be the only copy | it can be shared again | – |
//! | taken out, or deleted (`no_access.shut`) | asking who runs it | it can be the only copy | it stays here | signing in |
//! | the session ended, or nobody is in | signing in | what was not sent | what was not sent | signing in |
//! | the session is only for proposing | the permission that is missing | what was not sent | the same | signing in |
//! | no internet, or any other failure | trying again | what was not sent | what was not sent | asked for |
//!
//! Two rules: «nothing is lost» is only said of what the others have too, and what is never sent any more is not offered
//! to be sent. A file that the program cannot use is never sent.

use app_shared::*;

use super::words::{closed, cut};
use crate::failure::{Remedy, remedy};

/// How the shared one is, seen from this computer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Door {
    /// As far as anybody knows.
    #[default]
    Open,
    /// It was deleted: nobody has it there.
    Deleted,
    /// It was deleted, or this person is not in it any more.
    Shut,
}

impl Door {
    pub fn is_open(self) -> bool {
        self == Door::Open
    }
}

pub fn door(library: &LibraryInfo) -> Door {
    match &library.sync {
        _ if !library.shut => Door::Open,
        SyncState::Failed { error } if error.code == ErrorCode::NotFound => Door::Deleted,
        SyncState::Failed { .. } | SyncState::Syncing | SyncState::Asks { .. } => Door::Shut,
        // It did not open with another account, and nobody has tried with this one.
        _ => Door::Open,
    }
}

/// Being invited can be what it lacks: somebody was taken out of it, or can only read it.
pub fn can_be_invited(library: &LibraryInfo) -> bool {
    let at_github = |r: &RemoteInfo| r.host == "github.com";
    library.kind == LibraryKind::Shared
        && library.remote.as_ref().is_some_and(at_github)
        && (library.shut && door(library) != Door::Deleted || !library.can_edit)
}

/// What would be lost by removing a library from this computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loss {
    Nothing,
    /// Changes that were not sent. 0: it is not known how many.
    Unsent(u32),
    /// Changes that this person may not send any more.
    Stuck(u32),
    /// Texts that somebody else changed too: nobody has chosen yet, so these were not sent.
    Undecided(u32),
    /// It waits for an answer, and meanwhile nothing is sent.
    Asked,
    /// The library is in no other place, with this many items.
    OnlyHere(u32),
    /// The shared one does not open any more, so this copy can be the last one.
    MaybeOnly,
    /// Its first sharing was cut: it may be in no other place, or half of it may be at this address.
    Halfway,
    /// It cannot be opened to see whether there is something that was not sent.
    Unknown,
    /// Nothing waits to be sent, but its folder has this many files that the program cannot use.
    Apart(u32),
}

pub fn loss(library: &LibraryInfo) -> Loss {
    match loss_of_texts(library) {
        Loss::Nothing | Loss::Unsent(0) if library.apart > 0 => Loss::Apart(library.apart),
        lost => lost,
    }
}

fn loss_of_texts(library: &LibraryInfo) -> Loss {
    let can_send = library.can_edit;
    let unsent = library.unsent;
    let empty = library.items == 0 && unsent == 0;
    match (library.kind, &library.sync) {
        (LibraryKind::Local, SyncState::LocalOnly) if library.items == 0 => Loss::Nothing,
        _ if cut(library).is_some() => Loss::Halfway,
        // One that cannot be read counts no items, but they may be there.
        (LibraryKind::Local | LibraryKind::Personal, _) => Loss::OnlyHere(library.items),
        _ if closed(library) => Loss::Unknown,
        _ if library.shut && empty => Loss::Nothing,
        _ if library.shut => Loss::MaybeOnly,
        (_, SyncState::NeedsDecision { items }) => Loss::Undecided(*items),
        // Of what is only read, opening the doors to everybody loses nothing.
        (
            _,
            SyncState::Asks {
                question: SyncQuestion::NowPublic | SyncQuestion::NowOrganization,
            },
        ) if !can_send && unsent == 0 => Loss::Nothing,
        // The shared one no longer has everything that is here.
        (_, SyncState::Asks { .. }) => Loss::Asked,
        // They could change it before.
        _ if !can_send && unsent > 0 => Loss::Stuck(unsent),
        (_, SyncState::Pending { .. } | SyncState::Failed { .. } | SyncState::Syncing)
            if can_send =>
        {
            Loss::Unsent(unsent)
        }
        _ => Loss::Nothing,
    }
}

/// What is still on its way when somebody stops sharing. Nothing of this computer is lost by that.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OnItsWay {
    #[default]
    Nothing,
    /// Texts of others that wait for a choice: theirs would only be among the versions.
    Undecided(u32),
    /// The last things that others sent have not come, because it waits for an answer.
    Asked,
    /// Changes of this person that the others would never see.
    Unsent(u32),
}

pub fn on_its_way(library: &LibraryInfo) -> OnItsWay {
    match &library.sync {
        _ if !door(library).is_open() => OnItsWay::Nothing,
        SyncState::NeedsDecision { items } => OnItsWay::Undecided(*items),
        SyncState::Asks { .. } => OnItsWay::Asked,
        _ if library.can_edit && library.unsent > 0 => OnItsWay::Unsent(library.unsent),
        _ => OnItsWay::Nothing,
    }
}

/// What has to be done before trying to send again, if trying alone would end the same way.
pub fn stops_sending(library: &LibraryInfo) -> Option<Remedy> {
    match &library.sync {
        SyncState::Failed { error } => Some(remedy(error)).filter(|r| *r != Remedy::Retry),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n;

    fn shared(sync: SyncState, can_edit: bool, unsent: u32) -> LibraryInfo {
        LibraryInfo {
            id: "x".into(),
            name: "X".into(),
            description: String::new(),
            kind: LibraryKind::Shared,
            color: String::new(),
            items: 3,
            can_edit,
            remote: Some(RemoteInfo {
                url: "https://github.com/ana-ruiz/recetas".into(),
                host: "github.com".into(),
                owner: "ana-ruiz".into(),
                repo: "recetas".into(),
                visibility: Some(Visibility::Private),
                role: Some(if can_edit { Role::Write } else { Role::Read }),
                whole_organization: false,
            }),
            sync,
            trusted: true,
            unsent,
            shut: false,
            apart: 0,
        }
    }

    fn failed(code: ErrorCode, field: Option<&str>) -> SyncState {
        let error = ApiError::new(code);
        SyncState::Failed {
            error: match field {
                Some(field) => error.field(field),
                None => error,
            },
        }
    }

    /// The table of the beginning, one line for each case: the failure and whether the program knows that the door is
    /// shut; whether this person could change it; what they had not sent; and what each screen does with it.
    #[test]
    fn what_each_person_reads_when_a_library_does_not_open() {
        use ErrorCode::*;
        use Remedy::{Nothing as Said, Retry, SignIn};
        let unsent = OnItsWay::Unsent;
        let nothing = OnItsWay::Nothing;
        let cases = [
            // Deleted: only its owner knows it for sure.
            (NotFound, Some("library"), true, true, 0),
            (NotFound, Some("library"), true, true, 2),
            // Taken out, or deleted.
            (NoAccess, Some("shut"), true, true, 0),
            (NoAccess, Some("shut"), true, true, 1),
            (NoAccess, Some("shut"), true, false, 0),
            (NoAccess, Some("shut"), true, false, 1),
            // They closed their session afterwards: it is still shut.
            (NotSignedIn, None, true, false, 0),
            // The session is what is missing.
            (SignInAgain, None, false, true, 1),
            (SignInAgain, None, false, true, 0),
            (SignInAgain, None, false, false, 1),
            (SignInAgain, None, false, false, 0),
            (NotSignedIn, None, false, true, 1),
            (NoAccess, Some("permission"), false, true, 1),
            // The internet failed a moment.
            (NoConnection, None, false, true, 1),
            (NoConnection, None, false, true, 0),
            (NoConnection, None, false, false, 1),
            (NoConnection, None, false, false, 0),
        ];
        let expected = [
            (Door::Deleted, Said, Loss::MaybeOnly, nothing),
            (Door::Deleted, Said, Loss::MaybeOnly, nothing),
            (Door::Shut, Said, Loss::MaybeOnly, nothing),
            (Door::Shut, Said, Loss::MaybeOnly, nothing),
            (Door::Shut, Said, Loss::MaybeOnly, nothing),
            (Door::Shut, Said, Loss::MaybeOnly, nothing),
            (Door::Shut, SignIn, Loss::MaybeOnly, nothing),
            (Door::Open, SignIn, Loss::Unsent(1), unsent(1)),
            (Door::Open, SignIn, Loss::Unsent(0), nothing),
            (Door::Open, SignIn, Loss::Stuck(1), nothing),
            (Door::Open, SignIn, Loss::Nothing, nothing),
            (Door::Open, SignIn, Loss::Unsent(1), unsent(1)),
            (Door::Open, SignIn, Loss::Unsent(1), unsent(1)),
            (Door::Open, Retry, Loss::Unsent(1), unsent(1)),
            (Door::Open, Retry, Loss::Unsent(0), nothing),
            (Door::Open, Retry, Loss::Stuck(1), nothing),
            (Door::Open, Retry, Loss::Nothing, nothing),
        ];
        assert_eq!(cases.len(), expected.len());
        for ((code, field, shut, can_edit, unsent), (at, way_out, lost, going)) in
            cases.into_iter().zip(expected)
        {
            let library = LibraryInfo {
                shut,
                ..shared(failed(code, field), can_edit, unsent)
            };
            let SyncState::Failed { error } = &library.sync else {
                unreachable!()
            };
            let case = format!("{code:?} {field:?} {can_edit} {unsent}");
            assert_eq!(door(&library), at, "{case}");
            assert_eq!(remedy(error), way_out, "{case}");
            assert_eq!(loss(&library), lost, "{case}");
            assert_eq!(on_its_way(&library), going, "{case}");
        }
    }

    #[test]
    fn nobody_is_sent_to_ask_the_owner_when_they_are_the_owner_or_lack_a_session() {
        i18n::use_lang(library_core::Lang::Es);
        let says = |code, field: Option<&str>| {
            let SyncState::Failed { error } = failed(code, field) else {
                unreachable!()
            };
            i18n::error(&error)
        };
        assert!(says(ErrorCode::NoAccess, Some("shut")).contains("quien la lleva"));
        for (code, field) in [
            (ErrorCode::NotFound, Some("library")),
            (ErrorCode::NoAccess, Some("permission")),
            (ErrorCode::SignInAgain, None),
            (ErrorCode::NotSignedIn, None),
        ] {
            let said = says(code, field);
            assert!(
                !said.contains("dueño") && !said.contains("quien la lleva"),
                "{code:?}"
            );
        }
    }

    #[test]
    fn what_would_be_lost_is_never_said_less_than_it_is() {
        use LibraryKind::{Local, Shared};
        let no_connection = || failed(ErrorCode::NoConnection, None);
        let no_folder = || failed(ErrorCode::BadLibrary, Some("folder"));
        let halfway = || failed(ErrorCode::RemoteFailed, Some("left_behind"));
        let asks = |question| SyncState::Asks { question };
        let gone = || SyncQuestion::ManyGone {
            items: 6,
            of: 10,
            here: false,
            which: "a".into(),
        };
        let up = || SyncState::UpToDate { at: Some(1) };
        let sends = |changes| SyncState::Pending { changes };
        let decide = SyncState::NeedsDecision { items: 1 };
        let opened = || asks(SyncQuestion::NowPublic);
        // The kind, the state, the items, whether it can be changed, what was not sent, and what is lost.
        let cases = [
            (Local, SyncState::LocalOnly, 3, true, 0, Loss::OnlyHere(3)),
            (Local, SyncState::LocalOnly, 0, true, 0, Loss::Nothing),
            (Local, no_connection(), 0, true, 0, Loss::OnlyHere(0)),
            (Local, halfway(), 3, true, 0, Loss::Halfway),
            (Shared, up(), 3, true, 0, Loss::Nothing),
            (Shared, sends(2), 3, true, 2, Loss::Unsent(2)),
            (Shared, sends(2), 3, false, 2, Loss::Stuck(2)),
            (Shared, decide, 3, true, 1, Loss::Undecided(1)),
            (Shared, asks(gone()), 3, true, 0, Loss::Asked),
            (Shared, asks(gone()), 3, false, 0, Loss::Asked),
            (Shared, opened(), 3, true, 0, Loss::Asked),
            (Shared, opened(), 3, false, 0, Loss::Nothing),
            (Shared, opened(), 3, false, 1, Loss::Asked),
            (Shared, SyncState::Syncing, 3, true, 0, Loss::Unsent(0)),
            (Shared, SyncState::Syncing, 3, false, 1, Loss::Stuck(1)),
            (Shared, no_folder(), 0, true, 0, Loss::Unknown),
            (Shared, no_folder(), 0, false, 0, Loss::Unknown),
        ];
        for (kind, sync, items, can_edit, unsent, lost) in cases {
            let library = LibraryInfo {
                kind,
                items,
                ..shared(sync, can_edit, unsent)
            };
            assert_eq!(loss(&library), lost, "{library:?}");
        }
        // One that was deleted when it had nothing takes nothing with it.
        let empty = LibraryInfo {
            shut: true,
            items: 0,
            ..shared(failed(ErrorCode::NotFound, Some("library")), true, 0)
        };
        assert_eq!(loss(&empty), Loss::Nothing);
    }

    #[test]
    fn files_that_are_only_in_the_folder_are_never_nothing() {
        let up = || SyncState::UpToDate { at: Some(1) };
        let opened = || SyncState::Asks {
            question: SyncQuestion::NowPublic,
        };
        let broke = |code| failed(code, None);
        let with = |apart, library| loss(&LibraryInfo { apart, ..library });
        for library in [
            shared(up(), true, 0),
            shared(up(), false, 0),
            shared(opened(), false, 0),
            shared(SyncState::Syncing, true, 0),
            shared(broke(ErrorCode::NoConnection), true, 0),
            shared(broke(ErrorCode::NoConnection), false, 0),
            LibraryInfo {
                items: 0,
                shut: true,
                ..shared(broke(ErrorCode::NoAccess), true, 0)
            },
            LibraryInfo {
                items: 0,
                kind: LibraryKind::Local,
                ..shared(SyncState::LocalOnly, true, 0)
            },
        ] {
            assert_eq!(with(2, library.clone()), Loss::Apart(2), "{library:?}");
            assert_ne!(with(0, library), Loss::Apart(0));
        }
        // First what can be sent. Once it is, the files are what is left.
        let waits = SyncState::Pending { changes: 3 };
        assert_eq!(with(2, shared(waits, true, 3)), Loss::Unsent(3));
    }

    #[test]
    fn what_did_not_open_with_another_account_is_not_said_of_this_one() {
        for sync in [
            SyncState::UpToDate { at: Some(1) },
            SyncState::Pending { changes: 1 },
        ] {
            let library = LibraryInfo {
                shut: true,
                ..shared(sync, true, 1)
            };
            assert!(door(&library).is_open() && can_be_invited(&library));
            // Nobody knows yet whether it opens: that nothing is lost would be too much to say.
            assert_eq!(loss(&library), Loss::MaybeOnly);
        }
    }

    #[test]
    fn what_is_halfway_is_said_before_stopping() {
        let asks = SyncState::Asks {
            question: SyncQuestion::NowPublic,
        };
        let decide = SyncState::NeedsDecision { items: 2 };
        let waits = || SyncState::Pending { changes: 4 };
        assert_eq!(
            on_its_way(&shared(decide, false, 2)),
            OnItsWay::Undecided(2)
        );
        assert_eq!(on_its_way(&shared(asks, true, 0)), OnItsWay::Asked);
        assert_eq!(on_its_way(&shared(waits(), true, 4)), OnItsWay::Unsent(4));
        // The others would not see them anyway.
        assert_eq!(on_its_way(&shared(waits(), false, 4)), OnItsWay::Nothing);
    }

    #[test]
    fn an_invitation_is_looked_for_where_it_can_open_something() {
        let up = || SyncState::UpToDate { at: None };
        assert!(!can_be_invited(&shared(up(), true, 0)));
        assert!(can_be_invited(&shared(up(), false, 0)));
        let shut = LibraryInfo {
            shut: true,
            ..shared(failed(ErrorCode::NoAccess, Some("shut")), true, 0)
        };
        assert!(can_be_invited(&shut));
    }
}
