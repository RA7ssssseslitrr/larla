//! Failures as codes: the interface turns them into a sentence in the language of the person.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// The order does not exist, its data is wrong or this window may not give it.
    BadRequest,
    NotAllowed,
    NotFound,
    AlreadyExists,
    /// A field is missing or wrong; `field` says which one.
    Invalid,
    /// There is a secret key in the text and it was about to leave the computer.
    SecretFound,
    /// Somebody (another window, an AI, another program) changed it meanwhile.
    ChangedMeanwhile,
    ReadOnlyLibrary,
    /// «Work offline» is on.
    Offline,
    NoConnection,
    /// GitHub (or the other site) answered something unexpected.
    RemoteFailed,
    NotSignedIn,
    /// The session is no longer valid or lacks a permission.
    SignInAgain,
    NoAccess,
    RateLimited,
    /// The address is not one the program can use.
    BadAddress,
    /// The library of others does not follow the format or exceeds the limits.
    BadLibrary,
    TooBig,
    WrongPassword,
    /// The system has no place to keep passwords.
    NoKeychain,
    DiskFailed,
    Unsupported,
    Internal,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[error("{code:?}{}", detail.as_deref().map(|d| format!(": {d}")).unwrap_or_default())]
pub struct ApiError {
    pub code: ErrorCode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// Technical detail in English, for «Show details» and for reports. Never holds secrets or whole texts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl ApiError {
    pub fn new(code: ErrorCode) -> Self {
        ApiError {
            code,
            field: None,
            detail: None,
        }
    }
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
    pub fn field(mut self, field: impl Into<String>) -> Self {
        self.field = Some(field.into());
        self
    }
}

impl From<ErrorCode> for ApiError {
    fn from(code: ErrorCode) -> Self {
        ApiError::new(code)
    }
}

/// The fields that tell apart failures with the same code, because the person has to know, or to do, something else in each
/// one: the interface has a sentence for every one of these. With `Invalid` the field is the one of the form, and it is
/// not here.
pub const TOLD_APART: &[(ErrorCode, &str)] = &[
    // ── Something would leave the computer ──
    // An AI wrote it and nobody has looked at it.
    (ErrorCode::NotAllowed, "by_ai"),
    // Where it would go there is another library now, or it is seen by everybody, or by the whole organization.
    (ErrorCode::NotAllowed, "another_library"),
    (ErrorCode::NotAllowed, "now_public"),
    (ErrorCode::NotAllowed, "now_organization"),
    // That library takes no proposals.
    (ErrorCode::NotAllowed, "no_proposals"),
    // It is private, of an organization that does not let the program make the copy from which a proposal is sent.
    (ErrorCode::NotAllowed, "no_copies"),
    // The key is in the name of a file, in the message, or in the name of the library on GitHub.
    (ErrorCode::SecretFound, "file_name"),
    (ErrorCode::SecretFound, "message"),
    (ErrorCode::SecretFound, "repo_name"),
    // It failed halfway and something may have stayed there. `detail` is its address. The program looks at it again later.
    (ErrorCode::RemoteFailed, "left_behind"),
    // The site cannot show that it is the real one: almost always the clock of this computer is wrong.
    (ErrorCode::RemoteFailed, "certificate"),
    (ErrorCode::NoConnection, "certificate"),
    // ── Proposals ──
    // The one that was going to be improved is not in that library.
    (ErrorCode::NotFound, "original"),
    // There is nothing to propose, or it was proposed already.
    (ErrorCode::AlreadyExists, "proposal"),
    // GitHub does not let it be accepted now.
    (ErrorCode::NotAllowed, "proposal"),
    // It also changes files that are not of the library, or that are not a text: they cannot be shown.
    (ErrorCode::NotAllowed, "other_files"),
    (ErrorCode::TooBig, "message"),
    // ── Sharing and joining ──
    (ErrorCode::AlreadyExists, "repo_name"),
    // That library is already here.
    (ErrorCode::AlreadyExists, "url"),
    // Nobody that this program knows looks after that site: see `JoinLibrary`.
    (ErrorCode::NotAllowed, "site"),
    // The site is there, but it does not finish.
    (ErrorCode::NoConnection, "time"),
    // There is nobody with that name on GitHub.
    (ErrorCode::NotFound, "login"),
    // The organization has not approved this program; or it can only be done with what is public.
    (ErrorCode::NoAccess, "organization"),
    (ErrorCode::NoAccess, "public"),
    // The token cannot change anything.
    (ErrorCode::NoAccess, "token"),
    // The session is only for proposing, and that library is private.
    (ErrorCode::NoAccess, "permission"),
    // ── A library that is here and does not open at its site ──
    // It was deleted, or this person is not in it any more: nobody says which.
    (ErrorCode::NoAccess, "shut"),
    // It was in the account of this person, so it was deleted.
    (ErrorCode::NotFound, "library"),
    // The invitation was taken back, or it had been answered in the browser.
    (ErrorCode::NotFound, "invitation"),
    // ── This computer ──
    // The library was written by a newer version of this program.
    (ErrorCode::BadLibrary, "newer"),
    // The library is of others, and the person has not said that they trust it.
    (ErrorCode::NotAllowed, "trust"),
    // The text that would be installed is not the one that the person read. Without the field, the files that are already
    // installed were changed by hand.
    (ErrorCode::ChangedMeanwhile, "text"),
    // The settings of another program are not as they should be, or it changed them at that moment.
    (ErrorCode::Unsupported, "config_file"),
    (ErrorCode::ChangedMeanwhile, "config_file"),
    // It is offline, but it will not be remembered.
    (ErrorCode::DiskFailed, "offline"),
    (ErrorCode::Internal, "offline"),
    // Another program has those keys. With `Invalid`, they are not good for this.
    (ErrorCode::AlreadyExists, "shortcuts.quick_window"),
    (ErrorCode::Unsupported, "running.open_at_login"),
    (ErrorCode::Unsupported, "running.keep_in_background"),
];

pub type ApiResult<T> = Result<T, ApiError>;
