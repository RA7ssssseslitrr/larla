//! Signing in with a code that the person writes in the page of GitHub (OAuth device flow), renewing the session and
//! trying a token that the person pasted. The program has no secret of its own: only its public identifier.

use serde::Deserialize;
use ureq::http::Method;

use crate::account::Account;
use crate::client::GitHub;
use crate::error::{ForgeError, Result, bad_answer};
use crate::http::{Answer, MAX_JSON};
use crate::token::{Purpose, Scopes, Secret, Token};

/// The only page where the person ever writes a code. If GitHub answered with another one, nobody is sent there.
pub const LOGIN_PAGE: &str = "https://github.com/login/device";

/// A sign-in that waits for the person.
#[derive(Clone, Debug)]
pub struct DeviceCode {
    /// What the person writes in [`LOGIN_PAGE`].
    pub user_code: String,
    /// Unix seconds.
    pub expires_at: i64,
    /// Seconds to wait between one question and the next.
    pub interval: u32,
    device_code: Secret,
    client_id: String,
}

/// How a sign-in is going.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignIn {
    /// The person has not finished yet.
    Waiting,
    /// It was asked too often: from now on, wait this many seconds each time.
    SlowDown {
        interval: u32,
    },
    Done(Token),
    /// The code was not used in time: another one is needed.
    Expired,
    /// The person said no.
    Denied,
}

#[derive(Deserialize)]
struct CodeAnswer {
    device_code: Option<String>,
    user_code: Option<String>,
    verification_uri: Option<String>,
    expires_in: Option<i64>,
    interval: Option<u32>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct TokenAnswer {
    access_token: Option<String>,
    token_type: Option<String>,
    scope: Option<String>,
    expires_in: Option<i64>,
    refresh_token: Option<String>,
    refresh_token_expires_in: Option<i64>,
    interval: Option<u32>,
    error: Option<String>,
}

impl GitHub {
    /// Asks for a code. `client_id` is the public identifier of this program on GitHub.
    pub fn start_sign_in(&self, client_id: &str, purpose: Purpose) -> Result<DeviceCode> {
        check_client_id(client_id)?;
        let answer = self.form(
            "/login/device/code",
            &[("client_id", client_id), ("scope", purpose.scopes())],
        )?;
        // An identifier that GitHub does not know.
        if answer.status == 404 {
            return Err(ForgeError::SignInUnavailable);
        }
        let data: CodeAnswer = sign_in_data(&answer)?;
        if let Some(error) = data.error {
            return Err(sign_in_error(&error));
        }
        let (Some(device_code), Some(user_code), Some(page)) =
            (data.device_code, data.user_code, data.verification_uri)
        else {
            return Err(bad_answer("no code to sign in"));
        };
        let good_code = (4..=20).contains(&user_code.len())
            && user_code
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if page != LOGIN_PAGE || !good_code || device_code.is_empty() || device_code.len() > 500 {
            return Err(bad_answer("the code to sign in is not valid"));
        }
        Ok(DeviceCode {
            user_code,
            expires_at: self
                .clock
                .now()
                .saturating_add(data.expires_in.unwrap_or(900).clamp(60, 3600)),
            interval: seconds_between(data.interval),
            device_code: Secret::new(device_code),
            client_id: client_id.to_owned(),
        })
    }

    /// Asks once whether the person has finished. Wait `interval` seconds between one call and the next.
    pub fn poll_sign_in(&self, code: &DeviceCode) -> Result<SignIn> {
        if self.clock.now() >= code.expires_at {
            return Ok(SignIn::Expired);
        }
        let fields = [
            ("client_id", code.client_id.as_str()),
            ("device_code", code.device_code.expose()),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ];
        let answer = self.form("/login/oauth/access_token", &fields)?;
        let data: TokenAnswer = sign_in_data(&answer)?;
        match data.error.as_deref() {
            None => Ok(SignIn::Done(self.token_from(data)?)),
            Some("authorization_pending") => Ok(SignIn::Waiting),
            // The answer brings the new wait; if it does not, it is five seconds more than the last one.
            Some("slow_down") => Ok(SignIn::SlowDown {
                interval: seconds_between(data.interval)
                    .max(code.interval.saturating_add(5).min(60)),
            }),
            Some("expired_token" | "incorrect_device_code") => Ok(SignIn::Expired),
            Some("access_denied") => Ok(SignIn::Denied),
            Some(error) => Err(sign_in_error(error)),
        }
    }

    /// Changes a session that ends for a new one. The old one stops working at once, so the new one has to be kept
    /// before anything else, and two renewals of the same session must never happen at the same time.
    pub fn renew(&self, client_id: &str, token: &Token) -> Result<Token> {
        check_client_id(client_id)?;
        let refresh = token
            .refresh()
            .filter(|_| token.can_renew(self.clock.now()))
            .ok_or(ForgeError::SignInAgain)?;
        let fields = [
            ("client_id", client_id),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh.expose()),
        ];
        let answer = self.form("/login/oauth/access_token", &fields)?;
        let data: TokenAnswer = sign_in_data(&answer)?;
        match data.error.as_deref() {
            None => {
                let without_scopes = data.scope.is_none();
                let renewed = self.token_from(data)?;
                Ok(if without_scopes {
                    renewed.with_scopes(token.scopes().clone())
                } else {
                    renewed
                })
            }
            Some("bad_refresh_token") => Err(ForgeError::SignInAgain),
            Some(error) => Err(sign_in_error(error)),
        }
    }

    /// Tries a token: whose it is and what it can do.
    pub fn check_token(&self, token: Token) -> Result<(Account, Token)> {
        let github = self.clone().with_token(Some(token.clone()));
        let answer = github.ask(Method::GET, "/user", None, MAX_JSON)?;
        if !answer.is_good() {
            return Err(github.refusal(&Method::GET, &answer));
        }
        let account = Account::from_answer(&answer)?;
        // Without this line of the answer, it is a token with its own list of repositories, and GitHub does not say it.
        let scopes = answer
            .header("x-oauth-scopes")
            .map_or(Scopes::Unknown, Scopes::from_list);
        Ok((account, token.with_scopes(scopes)))
    }

    fn token_from(&self, data: TokenAnswer) -> Result<Token> {
        let access = data
            .access_token
            .map(Secret::new)
            .ok_or_else(|| bad_answer("no session"))?;
        if !data
            .token_type
            .is_none_or(|t| t.eq_ignore_ascii_case("bearer"))
        {
            return Err(bad_answer("another type of session"));
        }
        let now = self.clock.now();
        let end = |seconds: Option<i64>| seconds.filter(|s| *s > 0).map(|s| now.saturating_add(s));
        let scopes = data
            .scope
            .as_deref()
            .map_or(Scopes::Unknown, Scopes::from_list);
        let refresh = data
            .refresh_token
            .filter(|r| !r.is_empty())
            .map(Secret::new);
        Token::new(
            access,
            refresh,
            end(data.expires_in),
            end(data.refresh_token_expires_in),
            scopes,
        )
        .map_err(|_| bad_answer("the session is not valid"))
    }
}

fn check_client_id(id: &str) -> Result<()> {
    let good = (1..=100).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
    if good {
        Ok(())
    } else {
        Err(ForgeError::SignInUnavailable)
    }
}

fn seconds_between(asked: Option<u32>) -> u32 {
    asked.unwrap_or(5).clamp(5, 60)
}

/// The errors of these pages come as data, with a good or a bad status.
fn sign_in_data<T: serde::de::DeserializeOwned>(answer: &Answer) -> Result<T> {
    if answer.is_good() || matches!(answer.status, 400 | 401 | 403 | 422) {
        answer.json()
    } else {
        Err(bad_answer(&format!("status {}", answer.status)))
    }
}

fn sign_in_error(error: &str) -> ForgeError {
    match error {
        "incorrect_client_credentials"
        | "device_flow_disabled"
        | "unauthorized_client"
        | "unsupported_grant_type"
        | "Not Found" => ForgeError::SignInUnavailable,
        _ => bad_answer("signing in failed"),
    }
}
