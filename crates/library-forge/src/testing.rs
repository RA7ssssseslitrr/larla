//! A pretend GitHub on this computer, for the tests of this crate and of the ones that use it. Each address gives the
//! answers that the test prepared, in order (the last one stays), and what was asked is kept to look at it later.
//!
//! The addresses begin with `/api` (the API), `/web` (the pages of signing in) or `/raw` (public files).

#![expect(clippy::expect_used, reason = "only for tests")]

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use serde_json::{Value, json};

use crate::client::{Clock, GitHub};
use crate::token::{Scopes, Secret, Token};

/// The secret of [`FakeGitHub::signed_in`].
pub const SECRET: &str = "gho_made_up_secret_for_the_tests";

/// A clock that only moves when somebody sleeps or a test moves it.
pub struct FakeClock {
    now: AtomicI64,
    slept: Mutex<Vec<u64>>,
}

impl FakeClock {
    pub const START: i64 = 1_800_000_000;

    pub fn advance(&self, seconds: i64) {
        self.now.fetch_add(seconds, Ordering::SeqCst);
    }

    /// The seconds of each wait.
    pub fn slept(&self) -> Vec<u64> {
        lock(&self.slept).clone()
    }
}

impl Clock for FakeClock {
    fn now(&self) -> i64 {
        self.now.load(Ordering::SeqCst)
    }

    fn sleep(&self, time: Duration) {
        self.advance(i64::try_from(time.as_secs()).unwrap_or(i64::MAX));
        lock(&self.slept).push(time.as_secs());
    }
}

/// A request that arrived.
#[derive(Clone, Debug)]
pub struct Seen {
    pub method: String,
    /// The address, with what comes after `?`.
    pub target: String,
    headers: HashMap<String, String>,
    pub body: String,
}

impl Seen {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&name.to_ascii_lowercase())
            .map(String::as_str)
    }

    pub fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }

    /// `POST /api/user/repos`.
    pub fn line(&self) -> String {
        format!("{} {}", self.method, self.target)
    }
}

#[derive(Clone, Debug)]
pub struct Reply {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    manner: Manner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Manner {
    Normal,
    /// Says nothing and closes the connection.
    HangUp,
    /// Says that there is more than what it sends.
    CutShort,
    /// Never stops sending.
    Endless,
    /// Waits before answering.
    Slow(Duration),
}

impl Reply {
    pub fn json(status: u16, body: Value) -> Self {
        Reply::bytes(status, body.to_string()).header("content-type", "application/json")
    }

    pub fn bytes(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Reply {
            status,
            headers: Vec::new(),
            body: body.into(),
            manner: Manner::Normal,
        }
    }

    /// A refusal like the ones of GitHub.
    pub fn no(status: u16, message: &str) -> Self {
        Reply::json(
            status,
            json!({ "message": message, "status": status.to_string() }),
        )
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }

    pub fn hang_up() -> Self {
        Reply {
            manner: Manner::HangUp,
            ..Reply::bytes(200, "")
        }
    }

    pub fn cut_short(self) -> Self {
        Reply {
            manner: Manner::CutShort,
            ..self
        }
    }

    pub fn endless() -> Self {
        Reply {
            manner: Manner::Endless,
            ..Reply::bytes(200, vec![b' '; 64 * 1024])
        }
    }

    pub fn slow(self, wait: Duration) -> Self {
        Reply {
            manner: Manner::Slow(wait),
            ..self
        }
    }
}

#[derive(Default)]
struct State {
    replies: Mutex<HashMap<String, Vec<Reply>>>,
    seen: Mutex<Vec<Seen>>,
    closed: AtomicBool,
}

pub struct FakeGitHub {
    base: String,
    state: Arc<State>,
    pub clock: Arc<FakeClock>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl FakeGitHub {
    /// # Panics
    /// If this computer does not let anybody listen on a local port.
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
        let base = format!(
            "http://{}",
            listener.local_addr().expect("the port that was given")
        );
        let state = Arc::new(State::default());
        let shared = state.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if shared.closed.load(Ordering::SeqCst) {
                    return;
                }
                let state = shared.clone();
                std::thread::spawn(move || {
                    // A client that leaves before the end is part of the tests.
                    let _ = answer(&state, stream);
                });
            }
        });
        let clock = Arc::new(FakeClock {
            now: AtomicI64::new(FakeClock::START),
            slept: Mutex::default(),
        });
        FakeGitHub { base, state, clock }
    }

    /// Prepares an answer. `line` is the method and the whole address: `GET /api/user`. Several answers for the same
    /// line are given one after another. A line that ends in `*` answers to all the ones that start like it and have no
    /// answer of their own: the program makes up the name of each branch.
    pub fn on(&self, line: &str, reply: Reply) -> &Self {
        lock(&self.state.replies)
            .entry(line.to_owned())
            .or_default()
            .push(reply);
        self
    }

    /// Forgets the answers of a line, to prepare others.
    pub fn forget(&self, line: &str) -> &Self {
        lock(&self.state.replies).remove(line);
        self
    }

    /// The whole address of a path, for redirections and links to the next page.
    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    pub fn client(&self) -> GitHub {
        GitHub::for_tests(&self.base, self.clock.clone(), Duration::from_secs(5))
    }

    /// A client with little patience.
    pub fn hurried_client(&self) -> GitHub {
        GitHub::for_tests(&self.base, self.clock.clone(), Duration::from_millis(300))
    }

    /// A client with a session that has these permissions (`repo read:org`).
    ///
    /// # Panics
    /// Never: the secret is a valid one.
    pub fn signed_in(&self, scopes: &str) -> GitHub {
        let token = Token::new(
            Secret::new(SECRET),
            None,
            None,
            None,
            Scopes::from_list(scopes),
        )
        .expect("a valid secret");
        self.client().with_token(Some(token))
    }

    /// Everything that was asked, in order.
    pub fn seen(&self) -> Vec<Seen> {
        lock(&self.state.seen).clone()
    }

    pub fn lines(&self) -> Vec<String> {
        self.seen().iter().map(Seen::line).collect()
    }
}

impl Drop for FakeGitHub {
    fn drop(&mut self) {
        self.state.closed.store(true, Ordering::SeqCst);
        // Wakes up the thread that waits for somebody to call.
        let _ = TcpStream::connect(self.base.trim_start_matches("http://"));
    }
}

fn answer(state: &State, stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut words = line.split_whitespace();
    let (Some(method), Some(target)) = (words.next(), words.next()) else {
        return Ok(());
    };
    let mut headers = HashMap::new();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        let Some((name, value)) = header.trim_end().split_once(':') else {
            break;
        };
        headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
    }
    let length = headers
        .get("content-length")
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    let seen = Seen {
        method: method.to_owned(),
        target: target.to_owned(),
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
    };
    let key = seen.line();
    lock(&state.seen).push(seen);

    let reply = {
        let mut replies = lock(&state.replies);
        let key = if replies.contains_key(&key) {
            key
        } else {
            let start = |line: &&String| line.strip_suffix('*').is_some_and(|l| key.starts_with(l));
            replies.keys().find(start).cloned().unwrap_or(key)
        };
        match replies.get_mut(&key) {
            Some(list) if list.len() > 1 => list.remove(0),
            Some(list) if !list.is_empty() => list[0].clone(),
            _ => Reply::no(404, "Not Found"),
        }
    };
    send(stream, &reply)
}

fn send(mut stream: TcpStream, reply: &Reply) -> std::io::Result<()> {
    match reply.manner {
        Manner::HangUp => return Ok(()),
        Manner::Slow(wait) => std::thread::sleep(wait),
        _ => {}
    }
    let mut head = format!("HTTP/1.1 {} Status\r\nconnection: close\r\n", reply.status);
    for (name, value) in &reply.headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    match reply.manner {
        Manner::Endless => head.push_str("\r\n"),
        Manner::CutShort => head.push_str(&format!(
            "content-length: {}\r\n\r\n",
            reply.body.len() + 100
        )),
        _ if matches!(reply.status, 204 | 304) => head.push_str("\r\n"),
        _ => head.push_str(&format!("content-length: {}\r\n\r\n", reply.body.len())),
    }
    stream.write_all(head.as_bytes())?;
    stream.write_all(&reply.body)?;
    if reply.manner == Manner::Endless {
        // It ends with an error, when the other side stops reading.
        loop {
            stream.write_all(&reply.body)?;
        }
    }
    stream.flush()
}
