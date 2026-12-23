//! What no answer may do, whatever it says.

use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use library_forge::testing::{FakeClock, FakeGitHub, Reply, SECRET};
use library_forge::{ForgeError, GitHub, Token};
use serde_json::json;

use crate::{TEAMS, repo, repo_json};

const LIB: &str = "GET /api/repos/acme/lib";

#[test]
fn the_session_never_goes_to_another_place() {
    let evil = FakeGitHub::start();
    evil.on("GET /api/x", Reply::json(200, repo_json("acme/lib")));
    let fake = FakeGitHub::start();
    let inner = fake.url("/api");
    for to in [
        evil.url("/api/x"),
        evil.url("/api/x").replace("127.0.0.1", "localhost"),
        // The right beginning, but another host or another part of this one.
        format!("{inner}.evil.example/x"),
        inner.replace("http://", "http://user@"),
        fake.url("/web/x"),
        "/api/x".to_owned(),
        "//evil.example/x".to_owned(),
        String::new(),
    ] {
        for status in [301, 302, 307, 308] {
            fake.forget(LIB)
                .on(LIB, Reply::bytes(status, "").header("location", &to));
            let result = fake.signed_in(TEAMS).repository(&repo("acme/lib"));
            assert!(
                matches!(result, Err(ForgeError::BadAnswer(_))),
                "{status} {to}: {result:?}"
            );
        }
    }
    assert!(evil.seen().is_empty());

    // The next page of a list is also an address that somebody else writes.
    let list = "GET /api/repos/acme/lib/invitations?per_page=100";
    fake.on(
        list,
        Reply::json(200, json!([]))
            .header("link", &format!("<{}>; rel=\"next\"", evil.url("/api/x"))),
    );
    assert!(matches!(
        fake.signed_in(TEAMS).invitations(&repo("acme/lib")),
        Err(ForgeError::BadAnswer(_))
    ));
    assert!(evil.seen().is_empty());
}

#[test]
fn going_in_circles_ends() {
    let fake = FakeGitHub::start();
    fake.on(
        LIB,
        Reply::bytes(301, "").header("location", &fake.url("/api/repos/acme/lib")),
    );
    assert!(matches!(
        fake.client().repository(&repo("acme/lib")),
        Err(ForgeError::BadAnswer(_))
    ));
    assert_eq!(fake.seen().len(), 4);

    let line = "GET /api/repos/acme/lib/invitations?per_page=100";
    fake.on(
        line,
        Reply::json(200, json!([])).header(
            "link",
            &format!(
                "<{}>; rel=\"next\"",
                fake.url("/api/repos/acme/lib/invitations?per_page=100")
            ),
        ),
    );
    assert_eq!(
        fake.signed_in(TEAMS).invitations(&repo("acme/lib")),
        Ok(vec![])
    );
    assert_eq!(fake.seen().len(), 104);
}

#[test]
fn something_that_changes_data_is_not_repeated_by_an_ordinary_redirection() {
    let fake = FakeGitHub::start();
    let line = "DELETE /api/repos/acme/lib/collaborators/bea";
    fake.on(
        line,
        Reply::bytes(302, "").header("location", &fake.url("/api/other")),
    )
    .on("DELETE /api/other", Reply::bytes(204, ""));
    assert!(matches!(
        fake.signed_in(TEAMS)
            .remove_person(&repo("acme/lib"), "bea"),
        Err(ForgeError::BadAnswer(_))
    ));
    assert_eq!(fake.seen().len(), 1);
    fake.forget(line).on(
        line,
        Reply::bytes(307, "").header("location", &fake.url("/api/other")),
    );
    assert_eq!(
        fake.signed_in(TEAMS)
            .remove_person(&repo("acme/lib"), "bea"),
        Ok(())
    );
}

#[test]
fn an_answer_too_big_is_left_unread() {
    let fake = FakeGitHub::start();
    fake.on(LIB, Reply::endless());
    let start = Instant::now();
    assert_eq!(
        fake.client().repository(&repo("acme/lib")),
        Err(ForgeError::TooBig)
    );
    fake.forget(LIB)
        .on(LIB, Reply::bytes(200, vec![b' '; 5 * 1024 * 1024]));
    assert_eq!(
        fake.client().repository(&repo("acme/lib")),
        Err(ForgeError::TooBig)
    );
    // A refusal with a huge message is still a refusal.
    fake.forget(LIB)
        .on(LIB, Reply::bytes(404, vec![b'x'; 5 * 1024 * 1024]));
    assert_eq!(
        fake.client().repository(&repo("acme/lib")),
        Err(ForgeError::NotFound)
    );
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn answers_that_are_not_what_they_say() {
    let fake = FakeGitHub::start();
    let deep = format!("{}1{}", "[".repeat(100_000), "]".repeat(100_000));
    for body in [
        "",
        "null",
        "[]",
        "{",
        "\"x\"",
        "<html>Sign in to the hotel wifi</html>",
        "{\"full_name\":\"acme/lib\"}",
        &deep,
    ] {
        fake.forget(LIB).on(LIB, Reply::bytes(200, body));
        assert!(
            matches!(
                fake.client().repository(&repo("acme/lib")),
                Err(ForgeError::BadAnswer(_))
            ),
            "{}",
            &body[..body.len().min(40)]
        );
    }
    fake.forget(LIB)
        .on(LIB, Reply::bytes(200, vec![0xff, 0xfe, 0x00]));
    assert!(matches!(
        fake.client().repository(&repo("acme/lib")),
        Err(ForgeError::BadAnswer(_))
    ));
    fake.forget(LIB).on(
        LIB,
        Reply::bytes(200, "this is not gzip").header("content-encoding", "gzip"),
    );
    assert!(fake.client().repository(&repo("acme/lib")).is_err());
    fake.forget(LIB).on(
        LIB,
        Reply::json(200, repo_json("acme/lib")).header("x-long", &"y".repeat(200_000)),
    );
    assert!(fake.client().repository(&repo("acme/lib")).is_err());
    for status in [500, 502, 503, 418] {
        fake.forget(LIB).on(LIB, Reply::no(status, "Unicorn!"));
        assert!(
            matches!(
                fake.client().repository(&repo("acme/lib")),
                Err(ForgeError::BadAnswer(_))
            ),
            "{status}"
        );
    }
}

#[test]
fn without_a_connection() {
    let fake = FakeGitHub::start();
    fake.on(LIB, Reply::hang_up());
    assert!(matches!(
        fake.client().repository(&repo("acme/lib")),
        Err(ForgeError::NoConnection(_))
    ));
    fake.forget(LIB)
        .on(LIB, Reply::json(200, repo_json("acme/lib")).cut_short());
    assert!(matches!(
        fake.client().repository(&repo("acme/lib")),
        Err(ForgeError::NoConnection(_))
    ));
    fake.forget(LIB).on(
        LIB,
        Reply::json(200, repo_json("acme/lib")).slow(Duration::from_secs(2)),
    );
    let start = Instant::now();
    assert_eq!(
        fake.hurried_client().repository(&repo("acme/lib")),
        Err(ForgeError::NoConnection("timeout"))
    );
    assert!(start.elapsed() < Duration::from_millis(1500));

    // Nobody listens there.
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let github = GitHub::for_tests(
        &format!("http://127.0.0.1:{port}"),
        fake.clock.clone(),
        Duration::from_secs(2),
    );
    assert!(matches!(
        github.repository(&repo("acme/lib")),
        Err(ForgeError::NoConnection(_))
    ));
}

#[test]
fn working_offline_sends_nothing() {
    let fake = FakeGitHub::start();
    fake.on(LIB, Reply::json(200, repo_json("acme/lib")));
    let switch = Arc::new(AtomicBool::new(true));
    let github = fake.signed_in(TEAMS).with_offline_switch(switch.clone());
    assert_eq!(
        github.repository(&repo("acme/lib")),
        Err(ForgeError::Offline)
    );
    assert!(matches!(
        github.start_sign_in("abc", library_forge::Purpose::Teams),
        Err(ForgeError::Offline)
    ));
    assert!(fake.seen().is_empty());
    switch.store(false, Ordering::Relaxed);
    assert!(github.repository(&repo("acme/lib")).is_ok());
}

#[test]
fn too_many_requests_say_when_to_try_again() {
    let fake = FakeGitHub::start();
    let now = FakeClock::START;
    let used_up = |reset: i64| {
        Reply::no(403, "API rate limit exceeded")
            .header("x-ratelimit-remaining", "0")
            .header("x-ratelimit-reset", &reset.to_string())
    };
    for (reply, retry_at) in [
        (used_up(now + 1200), now + 1200),
        (
            Reply::no(429, "Too many").header("retry-after", "90"),
            now + 90,
        ),
        (
            Reply::no(403, "Slow down").header("retry-after", "7"),
            now + 7,
        ),
        (
            Reply::no(403, "You have exceeded a secondary rate limit."),
            now + 60,
        ),
        (
            Reply::no(429, "Too many")
                .header("x-ratelimit-remaining", "40")
                .header("x-ratelimit-reset", "5"),
            now + 60,
        ),
        // Absurd times do not close the door for years, nor open it in the past.
        (used_up(i64::MAX), now + 86_400),
        (used_up(5), now + 1),
        (
            Reply::no(429, "Too many").header("retry-after", "-50"),
            now + 1,
        ),
        (
            Reply::no(429, "Too many").header("retry-after", "soon"),
            now + 60,
        ),
    ] {
        fake.forget(LIB).on(LIB, reply.clone());
        assert_eq!(
            fake.client().repository(&repo("acme/lib")),
            Err(ForgeError::RateLimited { retry_at }),
            "{reply:?}"
        );
    }
    // Without anything about limits, it is just «no».
    fake.forget(LIB).on(
        LIB,
        Reply::no(403, "Forbidden").header("x-ratelimit-remaining", "12"),
    );
    assert_eq!(
        fake.client().repository(&repo("acme/lib")),
        Err(ForgeError::NoAccess)
    );
}

#[test]
fn a_session_without_the_permission_is_not_one_that_ended() {
    let fake = FakeGitHub::start();
    let line = "DELETE /api/repos/acme/lib/collaborators/bea";
    // GitHub hides it behind a «not found».
    let hidden = |has: &str, needs: &str| {
        Reply::no(404, "Not Found")
            .header("x-oauth-scopes", has)
            .header("x-accepted-oauth-scopes", needs)
    };
    fake.on(line, hidden("public_repo, read:org", "repo"));
    assert_eq!(
        fake.signed_in(TEAMS)
            .remove_person(&repo("acme/lib"), "bea"),
        Err(ForgeError::LacksPermission)
    );
    fake.forget(line)
        .on(line, hidden("repo, admin:org", "public_repo, read:org"));
    assert_eq!(
        fake.signed_in(TEAMS)
            .remove_person(&repo("acme/lib"), "bea"),
        Err(ForgeError::NotFound)
    );
    // Reading something that is not there is only that.
    fake.on(LIB, hidden("public_repo", "repo"));
    assert_eq!(
        fake.signed_in("public_repo").repository(&repo("acme/lib")),
        Err(ForgeError::NotFound)
    );
    // It could see the private ones when it began, so somebody took that away in the page of GitHub.
    assert_eq!(
        fake.signed_in(TEAMS).repository(&repo("acme/lib")),
        Err(ForgeError::LacksPermission)
    );

    fake.forget(LIB).on(LIB, Reply::no(401, "Bad credentials"));
    assert_eq!(
        fake.signed_in(TEAMS).repository(&repo("acme/lib")),
        Err(ForgeError::SignInAgain)
    );
    assert_eq!(
        fake.client().repository(&repo("acme/lib")),
        Err(ForgeError::NotSignedIn)
    );
}

/// Keeps everything that any library writes in the log.
struct Everything;

static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());

impl log::Log for Everything {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        LOG.lock()
            .unwrap()
            .push(format!("{} {}", record.target(), record.args()));
    }
    fn flush(&self) {}
}

#[test]
fn the_secret_is_not_in_errors_debug_or_the_log() {
    static LOGGER: OnceLock<()> = OnceLock::new();
    LOGGER.get_or_init(|| {
        log::set_logger(&Everything).unwrap();
        log::set_max_level(log::LevelFilter::Trace);
    });
    let fake = FakeGitHub::start();
    let github = fake.signed_in(TEAMS);
    let mut shown = vec![
        format!("{github:?}"),
        format!("{github:#?}"),
        format!("{:?}", github.token()),
    ];
    // A server that sends back what it received.
    for reply in [
        Reply::no(422, &format!("bad token {SECRET}")),
        Reply::no(403, &format!("archived {SECRET}")),
        Reply::no(500, SECRET),
        Reply::bytes(
            200,
            format!("{{\"full_name\": \"{SECRET}\", \"x\": {SECRET}}}"),
        ),
        Reply::json(200, json!({ "full_name": SECRET })),
        Reply::bytes(302, "").header("location", &format!("http://127.0.0.1:1/{SECRET}")),
        Reply::hang_up(),
    ] {
        fake.forget(LIB).on(LIB, reply);
        let error = github.repository(&repo("acme/lib")).unwrap_err();
        shown.push(format!("{error} {error:?}"));
    }
    shown.push(format!(
        "{:?}",
        Token::pasted(&format!("{SECRET} and more")).unwrap_err()
    ));
    assert!(
        fake.seen()
            .iter()
            .all(|s| s.header("authorization") == Some(&format!("Bearer {SECRET}"))),
        "the session was sent"
    );

    // The one address is the exception: it was the pretend GitHub that wrote the secret in it.
    let log = LOG.lock().unwrap().clone();
    assert!(!log.is_empty(), "the log was being kept");
    shown.extend(
        log.into_iter()
            .filter(|l| !l.contains("http://127.0.0.1:1/")),
    );
    for text in shown {
        assert!(!text.contains(SECRET), "{text}");
    }
}
