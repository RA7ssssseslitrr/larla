use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::error::{ForgeError, Result};

/// A text that must not be seen: it is erased from memory when it is no longer needed and `Debug` never writes it.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(Zeroizing<String>);

impl Secret {
    pub fn new(text: impl Into<String>) -> Self {
        Secret(Zeroizing::new(text.into()))
    }

    /// The text itself, only to send it to GitHub (also as the password of Git) or to keep it in the place for
    /// passwords of the system.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(hidden)")
    }
}

/// What a session is for. Each step asks for more, so it is only asked for when it is needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Purpose {
    /// Propose to public libraries.
    Community,
    /// Also private libraries, the people in them and invitations.
    Teams,
}

impl Purpose {
    /// The permissions that GitHub is asked for, in its own words.
    pub const fn scopes(self) -> &'static str {
        match self {
            Purpose::Community => "public_repo",
            Purpose::Teams => "repo read:org",
        }
    }
}

/// What the session was allowed to do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scopes {
    /// GitHub does not say it: tokens with permissions for each repository are like this.
    Unknown,
    Known(BTreeSet<String>),
}

impl Scopes {
    /// Reads `repo, read:org` or `repo,read:org`.
    pub(crate) fn from_list(list: &str) -> Self {
        Scopes::Known(
            list.split([',', ' '])
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect(),
        )
    }

    /// Whether they are enough. `None` when it cannot be known without trying.
    pub fn allow(&self, purpose: Purpose) -> Option<bool> {
        let Scopes::Known(scopes) = self else {
            return None;
        };
        let has = |names: &[&str]| names.iter().any(|n| scopes.contains(*n));
        Some(match purpose {
            Purpose::Community => has(&["public_repo", "repo"]),
            Purpose::Teams => has(&["repo"]) && has(&["read:org", "write:org", "admin:org"]),
        })
    }
}

/// An open session with GitHub.
#[derive(Clone, PartialEq, Eq)]
pub struct Token {
    access: Secret,
    refresh: Option<Secret>,
    /// Unix seconds; `None` if it does not end by itself.
    expires_at: Option<i64>,
    refresh_expires_at: Option<i64>,
    scopes: Scopes,
}

/// It only says that there is one.
impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(hidden)")
    }
}

/// How a session is written in the place for passwords of the system.
#[derive(Serialize, Deserialize)]
struct Stored<'a> {
    access: std::borrow::Cow<'a, str>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    refresh: Option<std::borrow::Cow<'a, str>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expires_at: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    refresh_expires_at: Option<i64>,
    scopes: Scopes,
}

impl Token {
    /// It is renewed a little before it ends, so that it does not end in the middle of something.
    const MARGIN: i64 = 5 * 60;

    pub(crate) fn new(
        access: Secret,
        refresh: Option<Secret>,
        expires_at: Option<i64>,
        refresh_expires_at: Option<i64>,
        scopes: Scopes,
    ) -> Result<Self> {
        if !is_token(access.expose()) || refresh.as_ref().is_some_and(|r| !is_token(r.expose())) {
            return Err(ForgeError::Invalid("token"));
        }
        Ok(Token {
            access,
            refresh,
            expires_at,
            refresh_expires_at,
            scopes,
        })
    }

    /// A token that the person made in the settings of GitHub and pasted. `check_token` says what it can do.
    pub fn pasted(text: &str) -> Result<Self> {
        Token::new(Secret::new(text.trim()), None, None, None, Scopes::Unknown)
    }

    pub(crate) fn with_scopes(self, scopes: Scopes) -> Self {
        Token { scopes, ..self }
    }

    /// The secret itself. With Git it is the password, and the user is `x-access-token`.
    pub fn access(&self) -> &Secret {
        &self.access
    }

    pub(crate) fn refresh(&self) -> Option<&Secret> {
        self.refresh.as_ref()
    }

    pub fn scopes(&self) -> &Scopes {
        &self.scopes
    }

    pub fn expires_at(&self) -> Option<i64> {
        self.expires_at
    }

    /// It has ended or is about to: call `GitHub::renew`.
    pub fn should_renew(&self, now: i64) -> bool {
        self.expires_at
            .is_some_and(|end| end.saturating_sub(Self::MARGIN) <= now)
    }

    /// It can still be renewed without asking the person to sign in again.
    pub fn can_renew(&self, now: i64) -> bool {
        self.refresh.is_some() && self.refresh_expires_at.is_none_or(|end| end > now)
    }

    /// The whole session as text, only for the place for passwords of the system.
    pub fn to_keychain(&self) -> Zeroizing<String> {
        let stored = Stored {
            access: self.access.expose().into(),
            refresh: self.refresh.as_ref().map(|r| r.expose().into()),
            expires_at: self.expires_at,
            refresh_expires_at: self.refresh_expires_at,
            scopes: self.scopes.clone(),
        };
        // Texts, numbers and a list of texts can always be written.
        Zeroizing::new(serde_json::to_string(&stored).unwrap_or_default())
    }

    /// `None` if what was kept is not a session.
    pub fn from_keychain(text: &str) -> Option<Self> {
        let stored: Stored = serde_json::from_str(text).ok()?;
        Token::new(
            Secret::new(stored.access),
            stored.refresh.map(Secret::new),
            stored.expires_at,
            stored.refresh_expires_at,
            stored.scopes,
        )
        .ok()
    }
}

/// Letters that every kind of token of GitHub uses. Anything else could break the line of the request where it travels.
fn is_token(s: &str) -> bool {
    (10..=2000).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACCESS: &str = "gho_made_up_secret_for_the_tests";
    const REFRESH: &str = "ghr_made_up_secret_to_renew_the_session";

    fn token() -> Token {
        Token::new(
            Secret::new(ACCESS),
            Some(Secret::new(REFRESH)),
            Some(10_000),
            Some(90_000),
            Scopes::from_list("repo,read:org"),
        )
        .unwrap()
    }

    #[test]
    fn debug_shows_nothing_of_the_secret() {
        let t = token();
        for shown in [
            format!("{t:?}"),
            format!("{t:#?}"),
            format!("{:?}", t.access()),
            format!("{:#?}", Some(t.clone())),
        ] {
            assert!(
                !shown.contains("gho_") && !shown.contains("made_up") && !shown.contains("ghr_"),
                "{shown}"
            );
        }
    }

    #[test]
    fn it_is_kept_and_read_back_whole() {
        let t = token();
        assert_eq!(Token::from_keychain(&t.to_keychain()), Some(t));
        let simple = Token::pasted(&format!("  {ACCESS}\n")).unwrap();
        assert_eq!(simple.access().expose(), ACCESS);
        assert_eq!(Token::from_keychain(&simple.to_keychain()), Some(simple));
        for bad in [
            "",
            "{}",
            "null",
            "{\"access\":\"a b\\nX: y\",\"scopes\":\"unknown\"}",
            "{\"access\":7,\"scopes\":\"unknown\"}",
        ] {
            assert_eq!(Token::from_keychain(bad), None, "{bad}");
        }
    }

    #[test]
    fn what_could_break_a_request_is_not_a_token() {
        for bad in [
            "",
            "short",
            "gho_16C7e42F29\r\nX-Evil: 1",
            "gho 16C7e42F292c6912",
            "gho_ñ6C7e42F292c6912E77",
            &"a".repeat(3000),
        ] {
            assert_eq!(Token::pasted(bad), Err(ForgeError::Invalid("token")));
        }
    }

    #[test]
    fn it_is_renewed_a_little_before_it_ends() {
        let t = token();
        assert!(!t.should_renew(9_000) && t.should_renew(9_700) && t.should_renew(20_000));
        assert!(t.can_renew(20_000) && !t.can_renew(90_000));
        let forever = Token::pasted(ACCESS).unwrap();
        assert!(!forever.should_renew(i64::MAX) && !forever.can_renew(0));
    }

    #[test]
    fn what_each_permission_is_enough_for() {
        let can = |list: &str| {
            (
                Scopes::from_list(list).allow(Purpose::Community),
                Scopes::from_list(list).allow(Purpose::Teams),
            )
        };
        assert_eq!(can(""), (Some(false), Some(false)));
        assert_eq!(can("public_repo"), (Some(true), Some(false)));
        assert_eq!(can("repo"), (Some(true), Some(false)));
        assert_eq!(can("repo, read:org"), (Some(true), Some(true)));
        assert_eq!(can("repo,admin:org,gist"), (Some(true), Some(true)));
        assert_eq!(Scopes::Unknown.allow(Purpose::Teams), None);
    }
}
