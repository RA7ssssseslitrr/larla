//! One request and its answer: which addresses are allowed, how long it waits, how much it reads and what each refusal
//! means.

use std::io::Read;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::Value;
use ureq::Agent;
use ureq::http::{HeaderMap, HeaderValue, Method, Request, header};
use ureq::tls::{RootCerts, TlsConfig};

use crate::client::GitHub;
use crate::error::{ForgeError, Reason, Result, bad_answer};
use crate::token::Purpose;

/// How this program introduces itself: it says nothing about the person or the computer.
const USER_AGENT: &str = "library-desktop";
const API_VERSION: &str = "2026-03-10";
const JSON: &str = "application/vnd.github+json";

const CONNECT: Duration = Duration::from_secs(10);
/// For one whole request, with its answer: a server that sends one letter now and then does not keep it waiting.
const WHOLE: Duration = Duration::from_secs(45);

/// A normal answer.
pub(crate) const MAX_JSON: u64 = 4 * 1024 * 1024;
/// What is read of a refusal: only its short message matters.
const MAX_REFUSAL: u64 = 64 * 1024;
/// A repository that changed its name sends to its new place, once or twice.
const MAX_HOPS: usize = 3;
/// Without a time in the answer, GitHub asks to wait at least one minute.
const DEFAULT_WAIT: i64 = 60;
const MAX_WAIT: i64 = 24 * 60 * 60;

/// The connections. It never follows a redirection by itself.
#[derive(Clone)]
pub(crate) struct Wire(Agent);

pub(crate) struct Answer {
    pub status: u16,
    headers: HeaderMap,
    pub body: Vec<u8>,
}

impl Wire {
    pub fn new() -> Self {
        // The proxy of the environment (or of Windows) is taken by default. The certificates are the ones of the system.
        let tls = TlsConfig::builder()
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = Agent::config_builder()
            .https_only(true)
            .tls_config(tls)
            .timeout_connect(Some(CONNECT))
            .timeout_global(Some(WHOLE))
            .max_redirects(0)
            .http_status_as_error(false)
            .user_agent(USER_AGENT)
            .build();
        Wire(config.into())
    }

    #[cfg(feature = "testing")]
    pub fn for_tests(timeout: Duration) -> Self {
        let config = Agent::config_builder()
            .proxy(None)
            .timeout_global(Some(timeout))
            .max_redirects(0)
            .http_status_as_error(false)
            .user_agent(USER_AGENT)
            .build();
        Wire(config.into())
    }

    /// Sends one request. Any answer is fine here; only the lack of it is an error. `max` is for good answers.
    fn send(
        &self,
        method: &Method,
        url: &str,
        headers: &HeaderMap,
        body: Option<Vec<u8>>,
        max: u64,
    ) -> Result<Answer> {
        let mut request = Request::builder().method(method).uri(url);
        if let Some(target) = request.headers_mut() {
            target.extend(headers.iter().map(|(k, v)| (k.clone(), v.clone())));
        }
        let sent = match body {
            Some(body) => self
                .0
                .run(request.body(body).map_err(|_| bad_answer("address"))?),
            None => self
                .0
                .run(request.body(()).map_err(|_| bad_answer("address"))?),
        };
        let (parts, body) = sent.map_err(why)?.into_parts();
        let status = parts.status.as_u16();
        let good = parts.status.is_success();
        let limit = if good { max } else { MAX_REFUSAL };
        if good && body.content_length().is_some_and(|n| n > limit) {
            return Err(ForgeError::TooBig);
        }
        let mut read = Vec::new();
        // One more than allowed, to know that there was more. It counts what is read after decompressing.
        let result = body.into_reader().take(limit + 1).read_to_end(&mut read);
        if read.len() as u64 > limit {
            if good {
                return Err(ForgeError::TooBig);
            }
            read.clear();
        }
        // A refusal is a refusal even if its message was cut.
        if good {
            result.map_err(|e| why(e.into()))?;
        }
        Ok(Answer {
            status,
            headers: parts.headers,
            body: read,
        })
    }
}

/// Why there was no answer, without the address or anything else of the request.
fn why(e: ureq::Error) -> ForgeError {
    use ureq::Error as E;
    match e {
        E::Timeout(_) => ForgeError::NoConnection("timeout"),
        E::HostNotFound => ForgeError::NoConnection("name not found"),
        E::ConnectProxyFailed(_) | E::InvalidProxyUrl => ForgeError::NoConnection("proxy"),
        E::Tls(_) | E::Rustls(_) | E::Pem(_) => {
            ForgeError::NoConnection("secure connection failed")
        }
        E::Io(_) | E::ConnectionFailed => ForgeError::NoConnection("connection failed"),
        E::BodyExceedsLimit(_) => ForgeError::TooBig,
        E::Protocol(_) | E::LargeResponseHeader(..) | E::Http(_) | E::BadUri(_) => {
            bad_answer("not a valid HTTP answer")
        }
        E::Decompress(..) => bad_answer("badly compressed"),
        _ => ForgeError::NoConnection("request failed"),
    }
}

impl Answer {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }

    pub fn is_good(&self) -> bool {
        (200..300).contains(&self.status)
    }

    pub fn json<T: DeserializeOwned>(&self) -> Result<T> {
        // The error of the reader is not kept: it can quote the answer.
        serde_json::from_slice(&self.body)
            .map_err(|_| bad_answer("it does not have the expected data"))
    }

    /// The messages of a refusal: the general one and the one of each field.
    fn messages(&self) -> Vec<String> {
        let Ok(value) = serde_json::from_slice::<Value>(&self.body) else {
            return Vec::new();
        };
        let text = |v: &Value| v.as_str().map(str::to_owned);
        let mut all: Vec<String> = value.get("message").and_then(text).into_iter().collect();
        for error in value
            .get("errors")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .take(10)
        {
            all.extend(text(error).or_else(|| error.get("message").and_then(text)));
        }
        all
    }

    /// Whether some message of the refusal contains these words.
    pub fn says(&self, words: &str) -> bool {
        self.messages()
            .iter()
            .any(|m| m.to_ascii_lowercase().contains(words))
    }

    fn number(&self, header: &str) -> Option<i64> {
        self.header(header)?.trim().parse().ok()
    }

    /// The time to try again, if this is «too many requests».
    fn retry_at(&self, now: i64) -> Option<i64> {
        let wait = self.number("retry-after");
        let used_up = self.number("x-ratelimit-remaining") == Some(0);
        let limited = match self.status {
            429 => true,
            403 => {
                used_up || wait.is_some() || self.says("rate limit") || self.says("abuse detection")
            }
            _ => false,
        };
        if !limited {
            return None;
        }
        let at = match (wait, self.number("x-ratelimit-reset")) {
            (Some(seconds), _) => now.saturating_add(seconds),
            (None, Some(reset)) if used_up => reset,
            _ => now.saturating_add(DEFAULT_WAIT),
        };
        Some(at.clamp(now.saturating_add(1), now.saturating_add(MAX_WAIT)))
    }

    /// The session was opened without the permission that this request needs. GitHub says both in the answer.
    fn lacks_permission(&self) -> bool {
        let list = |name| {
            self.header(name).map(|v| {
                v.split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
            })
        };
        let (Some(has), Some(accepted)) = (list("x-oauth-scopes"), list("x-accepted-oauth-scopes"))
        else {
            return false;
        };
        // Some permissions include others.
        let covers = |mine: &str, asked: &str| {
            mine == asked
                || (mine == "repo" && (asked == "public_repo" || asked.starts_with("repo:")))
                || (mine == "admin:org" && matches!(asked, "write:org" | "read:org"))
                || (mine == "write:org" && asked == "read:org")
        };
        !accepted.is_empty()
            && !accepted
                .iter()
                .any(|asked| has.iter().any(|mine| covers(mine, asked)))
    }

    /// The address of the next page of a list.
    fn next_page(&self) -> Option<&str> {
        self.header("link")?.split(',').find_map(|link| {
            let (address, rest) = link.trim().strip_prefix('<')?.split_once('>')?;
            rest.split(';')
                .any(|p| p.trim() == "rel=\"next\"")
                .then_some(address)
        })
    }
}

/// A list that GitHub gives in pages.
pub(crate) struct List<T> {
    pub items: Vec<T>,
    /// There were more than the program asks for.
    pub more: bool,
}

impl GitHub {
    /// Sends a request to the API. `path` begins with `/` and is already encoded. The answer can still be a refusal, but
    /// not one about the session or about too many requests.
    pub(crate) fn ask(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
        max: u64,
    ) -> Result<Answer> {
        self.ask_as(JSON, method, format!("{}{path}", self.api), body, max)
    }

    pub(crate) fn ask_as(
        &self,
        accept: &'static str,
        method: Method,
        url: String,
        body: Option<&Value>,
        max: u64,
    ) -> Result<Answer> {
        let mut headers = HeaderMap::new();
        headers.insert(header::ACCEPT, HeaderValue::from_static(accept));
        headers.insert(
            "x-github-api-version",
            HeaderValue::from_static(API_VERSION),
        );
        if let Some(token) = &self.token {
            let mut value = HeaderValue::from_str(&format!("Bearer {}", token.access().expose()))
                .map_err(|_| ForgeError::SignInAgain)?;
            value.set_sensitive(true);
            headers.insert(header::AUTHORIZATION, value);
        }
        let body = body.map(|b| b.to_string().into_bytes());
        if body.is_some() {
            headers.insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            );
        }

        let mut url = url;
        for _ in 0..=MAX_HOPS {
            self.check_online()?;
            let answer = self.wire.send(&method, &url, &headers, body.clone(), max)?;
            match answer.status {
                301 | 302 | 307 | 308 => {
                    let to = answer.header("location").unwrap_or_default();
                    // Something that changes data is only repeated when the answer says that it must be.
                    let may_repeat = method == Method::GET || matches!(answer.status, 307 | 308);
                    if !may_repeat || !self.is_api(to) {
                        return Err(bad_answer("redirected to another place"));
                    }
                    url = to.to_owned();
                }
                401 if self.token.is_some() => return Err(ForgeError::SignInAgain),
                401 => return Err(ForgeError::NotSignedIn),
                _ => {
                    return match answer.retry_at(self.clock.now()) {
                        Some(retry_at) => Err(ForgeError::RateLimited { retry_at }),
                        None => Ok(answer),
                    };
                }
            }
        }
        Err(bad_answer("too many redirections"))
    }

    /// Only the API itself, with the same protocol, host and port.
    fn is_api(&self, url: &str) -> bool {
        url.strip_prefix(self.api.as_str())
            .is_some_and(|rest| rest.starts_with('/'))
    }

    /// What GitHub says about a refusal, to show it as a detail. If the secret of the session came back in it, it is
    /// covered.
    pub(crate) fn reason(&self, answer: &Answer) -> Reason {
        let messages = answer.messages();
        if messages.is_empty() {
            return Reason::new(&format!("status {}", answer.status));
        }
        let mut text = messages.join(". ");
        if let Some(token) = &self.token {
            text = text.replace(token.access().expose(), "(hidden)");
        }
        Reason::new(&text)
    }

    /// What a refusal means when the request has nothing more precise to say about it.
    pub(crate) fn refusal(&self, method: &Method, answer: &Answer) -> ForgeError {
        match answer.status {
            403 if answer.header("x-github-sso").is_some()
                || answer.says("oauth app access restrictions") =>
            {
                ForgeError::NotApproved
            }
            403 if answer.lacks_permission() => ForgeError::LacksPermission,
            403 if answer.says("archived") => ForgeError::Refused(self.reason(answer)),
            403 | 451 => ForgeError::NoAccess,
            // Changing something: the lack of a permission also looks like this. Reading: it may well not exist, unless
            // the session had the permission when it began.
            404 if (method != Method::GET || self.began_with_teams())
                && answer.lacks_permission() =>
            {
                ForgeError::LacksPermission
            }
            404 | 410 => ForgeError::NotFound,
            409 => ForgeError::ChangedMeanwhile,
            413 => ForgeError::TooBig,
            400 | 405 | 422 => ForgeError::Refused(self.reason(answer)),
            status => bad_answer(&format!("status {status}")),
        }
    }

    fn began_with_teams(&self) -> bool {
        let scopes = self.token.as_ref().map(|t| t.scopes());
        scopes.is_some_and(|s| s.allow(Purpose::Teams) == Some(true))
    }

    /// Asks and reads the data of a good answer.
    pub(crate) fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.get_up_to(path, MAX_JSON)
    }

    pub(crate) fn get_up_to<T: DeserializeOwned>(&self, path: &str, max: u64) -> Result<T> {
        let answer = self.ask(Method::GET, path, None, max)?;
        if answer.is_good() {
            answer.json()
        } else {
            Err(self.refusal(&Method::GET, &answer))
        }
    }

    /// Changes something; `refused` can give a more precise meaning to a refusal.
    pub(crate) fn change(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
        refused: impl Fn(&Answer) -> Option<ForgeError>,
    ) -> Result<Answer> {
        let answer = self.ask(method.clone(), path, body, MAX_JSON)?;
        if answer.is_good() {
            return Ok(answer);
        }
        Err(refused(&answer).unwrap_or_else(|| self.refusal(&method, &answer)))
    }

    /// Reads a list page by page, up to `most` things. `path` carries its own `per_page`.
    pub(crate) fn list<T: DeserializeOwned>(
        &self,
        path: &str,
        most: usize,
        max: u64,
    ) -> Result<List<T>> {
        let mut items: Vec<T> = Vec::new();
        let mut url = format!("{}{path}", self.api);
        // A server that always promises one more page, even an empty one, does not keep the program busy for ever.
        for _ in 0..100 {
            let answer = self.ask_as(JSON, Method::GET, url, None, max)?;
            if !answer.is_good() {
                return Err(self.refusal(&Method::GET, &answer));
            }
            items.extend(answer.json::<Vec<T>>()?);
            let next = answer.next_page().map(str::to_owned);
            if items.len() > most || (items.len() == most && next.is_some()) {
                items.truncate(most);
                return Ok(List { items, more: true });
            }
            match next {
                None => return Ok(List { items, more: false }),
                Some(next) if self.is_api(&next) => url = next,
                Some(_) => return Err(bad_answer("the next page is in another place")),
            }
        }
        Ok(List { items, more: true })
    }

    /// Sends a form to the pages of signing in. Never with the session.
    pub(crate) fn form(&self, path: &str, fields: &[(&str, &str)]) -> Result<Answer> {
        self.check_online()?;
        let body = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(fields)
            .finish();
        let mut headers = HeaderMap::new();
        headers.insert(header::ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded"),
        );
        let answer = self.wire.send(
            &Method::POST,
            &format!("{}{path}", self.web),
            &headers,
            Some(body.into_bytes()),
            MAX_REFUSAL,
        )?;
        match answer.retry_at(self.clock.now()) {
            Some(retry_at) => Err(ForgeError::RateLimited { retry_at }),
            None if (300..400).contains(&answer.status) => {
                Err(bad_answer("redirected to another place"))
            }
            None => Ok(answer),
        }
    }

    /// Reads a public file as it is. Never with the session, so nothing private can come this way.
    pub(crate) fn public_file(&self, path: &str, max: u64) -> Result<Vec<u8>> {
        self.check_online()?;
        let answer = self.wire.send(
            &Method::GET,
            &format!("{}{path}", self.raw),
            &HeaderMap::new(),
            None,
            max,
        )?;
        match answer.retry_at(self.clock.now()) {
            Some(retry_at) => Err(ForgeError::RateLimited { retry_at }),
            None if answer.is_good() => Ok(answer.body),
            None if matches!(answer.status, 404 | 410) => Err(ForgeError::NotFound),
            None => Err(bad_answer(&format!("status {}", answer.status))),
        }
    }
}
