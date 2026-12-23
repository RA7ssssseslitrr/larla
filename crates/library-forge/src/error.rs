use std::fmt;

/// Why something with GitHub did not work. None of them carries a secret or the answer that GitHub sent.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ForgeError {
    /// «Work offline» is on: nothing was sent.
    #[error("working offline")]
    Offline,
    /// There was no answer. The text is a short technical reason (`timeout`, `name not found`…).
    #[error("no connection: {0}")]
    NoConnection(&'static str),
    #[error("not signed in")]
    NotSignedIn,
    /// The session is no longer valid.
    #[error("the session is no longer valid")]
    SignInAgain,
    /// The session works, but it was opened without the permission this needs.
    #[error("the session lacks a permission")]
    LacksPermission,
    /// This program is not registered (or not allowed) to sign people in with a code.
    #[error("signing in with a code is not available")]
    SignInUnavailable,
    #[error("no access")]
    NoAccess,
    /// The organization has to approve this program first (restricted OAuth apps or single sign-on).
    #[error("the organization has not approved this program")]
    NotApproved,
    /// It does not exist, or this person may not know that it does: GitHub does not say which.
    #[error("not found")]
    NotFound,
    /// Only public repositories can be imported from.
    #[error("the repository is not public")]
    NotPublic,
    /// Too many requests. `retry_at` is in Unix seconds.
    #[error("too many requests until {retry_at}")]
    RateLimited { retry_at: i64 },
    #[error("it already exists")]
    AlreadyExists,
    /// A role that this repository cannot give. In a personal account everybody who is invited can write: only the
    /// repositories of an organization have people who only read, or more than one administrator.
    #[error("only the repositories of an organization can have this role")]
    RoleNeedsOrganization,
    /// It is not what the person saw any more.
    #[error("it changed meanwhile")]
    ChangedMeanwhile,
    /// GitHub does not let this proposal in: it clashes with later changes, it is a draft or some check is missing.
    #[error("the proposal cannot be accepted: {0}")]
    CannotAccept(Reason),
    /// The proposal has nothing different from the library.
    #[error("there is nothing to propose")]
    NothingToPropose,
    /// GitHub is still preparing the copy: try again in a moment.
    #[error("GitHub is still preparing the copy")]
    NotReady,
    #[error("too big")]
    TooBig,
    #[error("not a text file")]
    NotText,
    /// The address is not one the program can use.
    #[error("the address cannot be used")]
    BadAddress,
    /// A value that was going to be sent is not valid; the text says which one (`login`, `repository`, `branch`…).
    #[error("invalid {0}")]
    Invalid(&'static str),
    /// GitHub understood the request and said no.
    #[error("refused: {0}")]
    Refused(Reason),
    /// The answer is not the one this request has.
    #[error("unexpected answer: {0}")]
    BadAnswer(Reason),
}

pub type Result<T, E = ForgeError> = std::result::Result<T, E>;

/// A short technical explanation, in the English of GitHub, for «Show details».
#[derive(Clone, PartialEq, Eq)]
pub struct Reason(String);

impl Reason {
    const MAX: usize = 200;

    /// One line of visible characters, cut to a reasonable length.
    pub(crate) fn new(text: &str) -> Self {
        let clean: String = text
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .take(Self::MAX)
            .collect();
        Reason(clean.split_whitespace().collect::<Vec<_>>().join(" "))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl From<&str> for Reason {
    fn from(text: &str) -> Self {
        Reason::new(text)
    }
}

/// An answer that does not have the shape this request has.
pub(crate) fn bad_answer(what: &str) -> ForgeError {
    ForgeError::BadAnswer(Reason::new(what))
}
