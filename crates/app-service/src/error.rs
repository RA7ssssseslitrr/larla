//! From what fails inside to what the interface can explain.

use std::fmt::Display;

use app_shared::{ApiError, ErrorCode};
use library_forge::ForgeError;
use library_store::StoreError;

/// What another site answers can be a whole page, and all of it would end on the screen.
const MAX_DETAIL: usize = 300;

pub fn fail(code: ErrorCode, detail: impl Display) -> ApiError {
    let detail: String = detail.to_string().chars().take(MAX_DETAIL).collect();
    ApiError::new(code).detail(detail)
}

pub fn invalid(field: &str) -> ApiError {
    ApiError::new(ErrorCode::Invalid).field(field)
}

pub fn store(e: StoreError) -> ApiError {
    let code = match &e {
        StoreError::NotFound => ErrorCode::NotFound,
        StoreError::AlreadyExists => ErrorCode::AlreadyExists,
        StoreError::ChangedMeanwhile => ErrorCode::ChangedMeanwhile,
        StoreError::Invalid(field) => return invalid(field),
        StoreError::TooBig => ErrorCode::TooBig,
        // Updating the program opens it: nothing is wrong with the library.
        StoreError::BadLibrary(why) if why.contains("newer version") => {
            return fail(ErrorCode::BadLibrary, e).field("newer");
        }
        StoreError::BadLibrary(_) | StoreError::Damaged(_) => ErrorCode::BadLibrary,
        StoreError::BadAddress => ErrorCode::BadAddress,
        StoreError::NoConnection(_) => ErrorCode::NoConnection,
        StoreError::SignInAgain => ErrorCode::SignInAgain,
        StoreError::NoAccess => ErrorCode::NoAccess,
        // It is almost always the clock of this computer.
        StoreError::RemoteFailed(why) if why.contains("certificate") => {
            return fail(ErrorCode::RemoteFailed, e).field("certificate");
        }
        StoreError::RemoteFailed(_) => ErrorCode::RemoteFailed,
        // The field tells it apart from not having a connection: the site is there, and it does not finish.
        StoreError::TooSlow => return fail(ErrorCode::NoConnection, e).field("time"),
        // Only «Work offline» and closing the program stop what is under way.
        StoreError::Cancelled => ErrorCode::Offline,
        StoreError::Disk(_) => ErrorCode::DiskFailed,
        StoreError::Internal(_) => ErrorCode::Internal,
    };
    fail(code, e)
}

/// The other way round, for what is noted down in the middle of changing or sending a library: without it, that stops.
pub fn not_written(e: ApiError) -> StoreError {
    StoreError::Disk(std::io::Error::other(e.to_string()))
}

pub fn disk(e: std::io::Error) -> ApiError {
    fail(ErrorCode::DiskFailed, e)
}

pub fn forge(e: ForgeError) -> ApiError {
    let code = match &e {
        ForgeError::Offline => ErrorCode::Offline,
        ForgeError::NoConnection(why) if why.contains("secure connection") => {
            return fail(ErrorCode::NoConnection, e).field("certificate");
        }
        ForgeError::NoConnection(_) => ErrorCode::NoConnection,
        ForgeError::NotSignedIn => ErrorCode::NotSignedIn,
        ForgeError::SignInAgain => ErrorCode::SignInAgain,
        ForgeError::SignInUnavailable => ErrorCode::Unsupported,
        ForgeError::NoAccess => ErrorCode::NoAccess,
        // The field tells these apart from the usual «no access»: what the person has to do is different.
        ForgeError::LacksPermission => return fail(ErrorCode::NoAccess, e).field("permission"),
        ForgeError::NotApproved => return fail(ErrorCode::NoAccess, e).field("organization"),
        ForgeError::NotPublic => return fail(ErrorCode::NoAccess, e).field("public"),
        ForgeError::NotFound => ErrorCode::NotFound,
        ForgeError::RateLimited { .. } => ErrorCode::RateLimited,
        ForgeError::AlreadyExists => ErrorCode::AlreadyExists,
        ForgeError::RoleNeedsOrganization => return fail(ErrorCode::Invalid, e).field("role"),
        ForgeError::ChangedMeanwhile => ErrorCode::ChangedMeanwhile,
        ForgeError::CannotAccept(_) => return fail(ErrorCode::NotAllowed, e).field("proposal"),
        ForgeError::NothingToPropose => return fail(ErrorCode::AlreadyExists, e).field("proposal"),
        ForgeError::TooBig => ErrorCode::TooBig,
        ForgeError::NotText => ErrorCode::BadLibrary,
        ForgeError::BadAddress => ErrorCode::BadAddress,
        ForgeError::Invalid(field) => return invalid(field),
        ForgeError::NotReady | ForgeError::Refused(_) | ForgeError::BadAnswer(_) => {
            ErrorCode::RemoteFailed
        }
    };
    fail(code, e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_stopped_and_what_never_ends_are_told_apart_from_a_failure() {
        let stopped = store(StoreError::Cancelled);
        assert_eq!((stopped.code, stopped.field), (ErrorCode::Offline, None));
        let slow = store(StoreError::TooSlow);
        assert_eq!(slow.code, ErrorCode::NoConnection);
        assert_eq!(slow.field.as_deref(), Some("time"));
    }

    #[test]
    fn what_the_person_can_solve_is_told_apart() {
        let field = |e: StoreError| store(e).field;
        let clock = StoreError::RemoteFailed("its certificate is not valid".into());
        assert_eq!(field(clock).as_deref(), Some("certificate"));
        assert_eq!(field(StoreError::RemoteFailed("503".into())), None);
        let newer = StoreError::BadLibrary("it needs a newer version of the program".into());
        assert_eq!(field(newer).as_deref(), Some("newer"));
        assert_eq!(field(StoreError::BadLibrary("it is empty".into())), None);
    }

    #[test]
    fn what_another_site_answers_is_cut() {
        let e = store(StoreError::RemoteFailed("á".repeat(100_000)));
        assert_eq!(e.detail.unwrap().chars().count(), MAX_DETAIL);
    }
}
