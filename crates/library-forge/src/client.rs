use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::error::{ForgeError, Result};
use crate::http::Wire;
use crate::token::{Purpose, Token};

/// The time, so that tests do not have to wait.
pub trait Clock: Send + Sync {
    /// Unix seconds.
    fn now(&self) -> i64;
    fn sleep(&self, time: Duration);
}

struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|d| i64::try_from(d.as_secs()).ok())
            .unwrap_or(0)
    }

    fn sleep(&self, time: Duration) {
        std::thread::sleep(time);
    }
}

/// A client of GitHub, with a session or without it. Copies are cheap and share their connections; every call blocks.
#[derive(Clone)]
pub struct GitHub {
    pub(crate) api: String,
    pub(crate) web: String,
    /// Where public files are read from, as they are.
    pub(crate) raw: String,
    pub(crate) token: Option<Token>,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) wire: Wire,
    offline: Arc<AtomicBool>,
}

impl fmt::Debug for GitHub {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GitHub")
            .field("api", &self.api)
            .field("signed_in", &self.token.is_some())
            .finish_non_exhaustive()
    }
}

impl Default for GitHub {
    fn default() -> Self {
        Self::new()
    }
}

impl GitHub {
    /// Without a session: only public things can be read, and few times an hour.
    pub fn new() -> Self {
        GitHub {
            api: "https://api.github.com".to_owned(),
            web: "https://github.com".to_owned(),
            raw: "https://raw.githubusercontent.com".to_owned(),
            token: None,
            clock: Arc::new(SystemClock),
            wire: Wire::new(),
            offline: Arc::default(),
        }
    }

    /// The same client with another session, or without it.
    pub fn with_token(self, token: Option<Token>) -> Self {
        GitHub { token, ..self }
    }

    /// The «Work offline» switch: while it is on, nothing is sent, not even in the middle of something longer.
    pub fn with_offline_switch(self, offline: Arc<AtomicBool>) -> Self {
        GitHub { offline, ..self }
    }

    /// For tests: every address is the one of a pretend GitHub on this computer, and the time is not the real one.
    #[cfg(feature = "testing")]
    pub fn for_tests(base: &str, clock: Arc<dyn Clock>, timeout: Duration) -> Self {
        GitHub {
            api: format!("{base}/api"),
            web: format!("{base}/web"),
            raw: format!("{base}/raw"),
            clock,
            wire: Wire::for_tests(timeout),
            ..Self::new()
        }
    }

    pub fn token(&self) -> Option<&Token> {
        self.token.as_ref()
    }

    pub(crate) fn check_online(&self) -> Result<()> {
        if self.offline.load(Ordering::Relaxed) {
            Err(ForgeError::Offline)
        } else {
            Ok(())
        }
    }

    /// Stops before asking for something that GitHub would refuse with a confusing «not found».
    pub(crate) fn need(&self, purpose: Purpose) -> Result<()> {
        match &self.token {
            None => Err(ForgeError::NotSignedIn),
            Some(token) if token.scopes().allow(purpose) == Some(false) => {
                Err(ForgeError::LacksPermission)
            }
            Some(_) => Ok(()),
        }
    }
}
