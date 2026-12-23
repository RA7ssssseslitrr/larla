//! What can go wrong, in terms that the program can explain to a person.

pub type Result<T, E = StoreError> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("not found")]
    NotFound,
    #[error("it already exists")]
    AlreadyExists,
    #[error("it was changed meanwhile")]
    ChangedMeanwhile,
    #[error("`{0}` is not valid")]
    Invalid(&'static str),
    #[error("too big")]
    TooBig,
    /// It does not follow the format or it is damaged.
    #[error("not a library that can be read: {0}")]
    BadLibrary(String),
    /// What this computer keeps of a library cannot be read, but its files are in the folder: `Library::repair` starts
    /// again from them.
    #[error("its versions cannot be read: {0}")]
    Damaged(String),
    #[error("not an address that can be used")]
    BadAddress,
    #[error("no connection: {0}")]
    NoConnection(String),
    /// There is a connection, but the site does not finish.
    #[error("the site takes too long")]
    TooSlow,
    /// The site did not accept the session.
    #[error("the site asks to sign in again")]
    SignInAgain,
    #[error("no access")]
    NoAccess,
    #[error("the site answered: {0}")]
    RemoteFailed(String),
    #[error("cancelled")]
    Cancelled,
    #[error("disk: {0}")]
    Disk(#[from] std::io::Error),
    #[error("internal: {0}")]
    Internal(String),
}

/// Failures of Git on the computer itself. Those of the network go through [`crate::remote::failure`].
impl From<git2::Error> for StoreError {
    fn from(e: git2::Error) -> Self {
        match e.code() {
            git2::ErrorCode::NotFound => {
                StoreError::BadLibrary(format!("missing piece: {}", e.message()))
            }
            // The disk is full, or another program has the file open.
            _ if e.class() == git2::ErrorClass::Os => {
                StoreError::Disk(std::io::Error::other(e.message().to_owned()))
            }
            _ => StoreError::Internal(format!("git: {}", e.message())),
        }
    }
}
