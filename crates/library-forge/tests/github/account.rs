use library_forge::testing::{FakeClock, FakeGitHub, Reply, SECRET};
use library_forge::{ForgeError, LOGIN_PAGE, Purpose, Scopes, SignIn, Token};
use serde_json::{Value, json};

use crate::{TEAMS, as_user, user_json, with};

const CLIENT: &str = "Ov23liExampleOfPublicId";
const CODE: &str = "POST /web/login/device/code";
const TOKEN: &str = "POST /web/login/oauth/access_token";

fn code_json() -> Value {
    json!({
        "device_code": "3584d83530557fdd1f46af8289938c8ef79f9dc5", "user_code": "WDJB-MJHT",
        "verification_uri": "https://github.com/login/device", "expires_in": 900, "interval": 5,
    })
}

fn token_json() -> Value {
    json!({
        "access_token": SECRET, "expires_in": 28800, "refresh_token": "ghr_made_up_secret_to_renew",
        "refresh_token_expires_in": 15897600, "scope": "repo,read:org", "token_type": "bearer",
    })
}

fn error(code: &str) -> Reply {
    Reply::json(
        200,
        json!({ "error": code, "error_description": "…", "error_uri": "https://docs.github.com" }),
    )
}

#[test]
fn signing_in_with_a_code_from_start_to_end() {
    let fake = FakeGitHub::start();
    fake.on(CODE, Reply::json(200, code_json()))
        .on(TOKEN, error("authorization_pending"))
        .on(
            TOKEN,
            Reply::json(200, json!({ "error": "slow_down", "interval": 10 })),
        )
        .on(TOKEN, Reply::json(200, token_json()));
    let github = fake.client();
    let code = github.start_sign_in(CLIENT, Purpose::Teams).unwrap();
    assert_eq!(
        (code.user_code.as_str(), code.interval, code.expires_at),
        ("WDJB-MJHT", 5, FakeClock::START + 900)
    );
    assert_eq!(LOGIN_PAGE, "https://github.com/login/device");
    assert!(
        !format!("{code:?}").contains("3584d8"),
        "the hidden half of the code is not shown"
    );

    assert_eq!(github.poll_sign_in(&code).unwrap(), SignIn::Waiting);
    assert_eq!(
        github.poll_sign_in(&code).unwrap(),
        SignIn::SlowDown { interval: 10 }
    );
    let SignIn::Done(token) = github.poll_sign_in(&code).unwrap() else {
        panic!("not done")
    };
    assert_eq!(token.access().expose(), SECRET);
    assert_eq!(token.expires_at(), Some(FakeClock::START + 28_800));
    assert!(token.can_renew(FakeClock::START + 28_800));
    assert_eq!(token.scopes().allow(Purpose::Teams), Some(true));

    let seen = fake.seen();
    assert_eq!(
        seen[0].body,
        format!("client_id={CLIENT}&scope=repo+read%3Aorg")
    );
    assert_eq!(seen[0].header("accept"), Some("application/json"));
    assert!(
        seen[1]
            .body
            .contains("device_code=3584d83530557fdd1f46af8289938c8ef79f9dc5")
    );
    assert!(
        seen[1]
            .body
            .contains("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Adevice_code")
    );
    // Nothing secret goes in the address, which others could keep.
    assert!(seen.iter().all(|s| !s.target.contains('?')));
}

#[test]
fn the_community_only_needs_public_repositories() {
    let fake = FakeGitHub::start();
    fake.on(CODE, Reply::json(200, code_json()));
    fake.client()
        .start_sign_in(CLIENT, Purpose::Community)
        .unwrap();
    assert!(fake.seen()[0].body.ends_with("&scope=public_repo"));
}

#[test]
fn a_sign_in_that_does_not_end_well() {
    let fake = FakeGitHub::start();
    fake.on(CODE, Reply::json(200, code_json()));
    let github = fake.client();
    let code = github.start_sign_in(CLIENT, Purpose::Community).unwrap();
    for (answer, expected) in [
        (error("access_denied"), Ok(SignIn::Denied)),
        (error("expired_token"), Ok(SignIn::Expired)),
        (error("incorrect_device_code"), Ok(SignIn::Expired)),
        (error("slow_down"), Ok(SignIn::SlowDown { interval: 10 })),
        (
            error("incorrect_client_credentials"),
            Err(ForgeError::SignInUnavailable),
        ),
        (
            error("device_flow_disabled"),
            Err(ForgeError::SignInUnavailable),
        ),
    ] {
        fake.forget(TOKEN).on(TOKEN, answer);
        assert_eq!(github.poll_sign_in(&code), expected);
    }
    for answer in [
        error("something_new"),
        Reply::json(200, json!({})),
        Reply::json(200, json!([1, 2])),
        Reply::json(200, with(token_json(), json!({ "access_token": 7 }))),
        Reply::json(
            200,
            with(
                token_json(),
                json!({ "access_token": "gho_x\r\nX-Evil: 1" }),
            ),
        ),
        Reply::json(200, with(token_json(), json!({ "token_type": "mac" }))),
        Reply::bytes(200, "<html>captive portal</html>"),
        Reply::no(502, "Bad gateway"),
    ] {
        fake.forget(TOKEN).on(TOKEN, answer.clone());
        assert!(
            matches!(github.poll_sign_in(&code), Err(ForgeError::BadAnswer(_))),
            "{answer:?}"
        );
    }
    // Once its time is over there is nothing to ask.
    let asked = fake.seen().len();
    fake.clock.advance(901);
    assert_eq!(github.poll_sign_in(&code), Ok(SignIn::Expired));
    assert_eq!(fake.seen().len(), asked);
}

#[test]
fn nobody_is_sent_to_another_page_to_write_the_code() {
    let fake = FakeGitHub::start();
    for page in [
        "https://github.com.evil.example/login/device",
        "http://github.com/login/device",
        "https://github.com/login/device?x=1",
        "javascript:1",
    ] {
        fake.forget(CODE).on(
            CODE,
            Reply::json(200, with(code_json(), json!({ "verification_uri": page }))),
        );
        assert!(
            matches!(
                fake.client().start_sign_in(CLIENT, Purpose::Community),
                Err(ForgeError::BadAnswer(_))
            ),
            "{page}"
        );
    }
    for code in ["", "<b>hello</b>", "Visit evil.example and write 1234"] {
        fake.forget(CODE).on(
            CODE,
            Reply::json(200, with(code_json(), json!({ "user_code": code }))),
        );
        assert!(
            fake.client()
                .start_sign_in(CLIENT, Purpose::Community)
                .is_err(),
            "{code}"
        );
    }
    // Absurd waits are brought back to something reasonable.
    fake.forget(CODE).on(
        CODE,
        Reply::json(
            200,
            with(
                code_json(),
                json!({ "interval": 0, "expires_in": 999_999_999_999i64 }),
            ),
        ),
    );
    let code = fake
        .client()
        .start_sign_in(CLIENT, Purpose::Community)
        .unwrap();
    assert_eq!(
        (code.interval, code.expires_at),
        (5, FakeClock::START + 3600)
    );
}

#[test]
fn a_program_that_is_not_registered_cannot_sign_in() {
    let fake = FakeGitHub::start();
    assert_eq!(
        fake.client()
            .start_sign_in("", Purpose::Community)
            .unwrap_err(),
        ForgeError::SignInUnavailable
    );
    assert!(fake.seen().is_empty());
    fake.on(CODE, Reply::json(404, json!({ "error": "Not Found" })));
    assert_eq!(
        fake.client()
            .start_sign_in(CLIENT, Purpose::Community)
            .unwrap_err(),
        ForgeError::SignInUnavailable
    );
    fake.forget(CODE).on(
        CODE,
        Reply::json(400, json!({ "error": "device_flow_disabled" })),
    );
    assert_eq!(
        fake.client()
            .start_sign_in(CLIENT, Purpose::Community)
            .unwrap_err(),
        ForgeError::SignInUnavailable
    );
}

fn expiring(fake: &FakeGitHub) -> Token {
    fake.on(CODE, Reply::json(200, code_json()))
        .on(TOKEN, Reply::json(200, token_json()));
    let code = fake.client().start_sign_in(CLIENT, Purpose::Teams).unwrap();
    let SignIn::Done(token) = fake.client().poll_sign_in(&code).unwrap() else {
        panic!("not done")
    };
    fake.forget(TOKEN);
    token
}

#[test]
fn a_session_that_ends_is_renewed_without_a_secret_of_the_program() {
    let fake = FakeGitHub::start();
    let old = expiring(&fake);
    fake.clock.advance(28_800);
    assert!(old.should_renew(FakeClock::START + 28_800));
    fake.on(TOKEN, Reply::json(200, with(token_json(), json!({ "access_token": "gho_new0000000000000000", "refresh_token": "ghr_new0000000000000000" }))));
    let new = fake.client().renew(CLIENT, &old).unwrap();
    assert_eq!(new.access().expose(), "gho_new0000000000000000");
    assert_eq!(new.expires_at(), Some(FakeClock::START + 57_600));
    let body = fake.seen().last().unwrap().body.clone();
    assert!(
        body.contains("grant_type=refresh_token")
            && body.contains("refresh_token=ghr_made_up_secret_to_renew")
            && !body.contains("client_secret"),
        "{body}"
    );
}

#[test]
fn a_session_that_cannot_be_renewed_asks_to_sign_in_again() {
    let fake = FakeGitHub::start();
    let old = expiring(&fake);
    fake.on(TOKEN, error("bad_refresh_token"));
    assert_eq!(
        fake.client().renew(CLIENT, &old),
        Err(ForgeError::SignInAgain)
    );
    // A lost connection is not the end of the session.
    fake.forget(TOKEN).on(TOKEN, Reply::hang_up());
    assert!(matches!(
        fake.client().renew(CLIENT, &old),
        Err(ForgeError::NoConnection(_))
    ));
    let asked = fake.seen().len();
    fake.clock.advance(15_897_600);
    assert_eq!(
        fake.client().renew(CLIENT, &old),
        Err(ForgeError::SignInAgain)
    );
    assert_eq!(
        fake.client().renew(CLIENT, &Token::pasted(SECRET).unwrap()),
        Err(ForgeError::SignInAgain)
    );
    assert_eq!(fake.seen().len(), asked);
}

#[test]
fn a_pasted_token_says_whose_it_is_and_what_it_can_do() {
    let fake = FakeGitHub::start();
    as_user(&fake, "ana", "gist, repo, read:org");
    let (account, token) = fake
        .client()
        .check_token(Token::pasted(SECRET).unwrap())
        .unwrap();
    assert_eq!(
        (account.login.as_str(), account.name.as_deref()),
        ("ana", Some("Ana López"))
    );
    assert_eq!(
        account.private_email(),
        "583231+ana@users.noreply.github.com"
    );
    assert_eq!(token.scopes().allow(Purpose::Teams), Some(true));
    let seen = &fake.seen()[0];
    assert_eq!(
        seen.header("authorization"),
        Some(format!("Bearer {SECRET}").as_str())
    );
    assert_eq!(seen.header("x-github-api-version"), Some("2026-03-10"));
    assert_eq!(seen.header("user-agent"), Some("library-desktop"));

    // A classic one without permissions, and one with its own list of repositories.
    fake.forget("GET /api/user").on(
        "GET /api/user",
        Reply::json(200, user_json("ana")).header("x-oauth-scopes", ""),
    );
    assert_eq!(
        fake.client()
            .check_token(Token::pasted(SECRET).unwrap())
            .unwrap()
            .1
            .scopes()
            .allow(Purpose::Community),
        Some(false)
    );
    fake.forget("GET /api/user")
        .on("GET /api/user", Reply::json(200, user_json("ana")));
    assert_eq!(
        fake.client()
            .check_token(Token::pasted(SECRET).unwrap())
            .unwrap()
            .1
            .scopes(),
        &Scopes::Unknown
    );

    fake.forget("GET /api/user")
        .on("GET /api/user", Reply::no(401, "Bad credentials"));
    assert_eq!(
        fake.client().check_token(Token::pasted(SECRET).unwrap()),
        Err(ForgeError::SignInAgain)
    );
}

#[test]
fn the_name_of_the_account_cannot_break_the_signature_of_a_version() {
    let fake = FakeGitHub::start();
    fake.on(
        "GET /api/user",
        Reply::json(
            200,
            with(
                user_json("ana"),
                json!({ "name": "Ana\nCo-authored-by: x <x@y>" }),
            ),
        ),
    );
    assert_eq!(
        fake.signed_in(TEAMS).account().unwrap().name.as_deref(),
        Some("AnaCo-authored-by: x <x@y>")
    );
    fake.forget("GET /api/user").on(
        "GET /api/user",
        Reply::json(200, with(user_json("ana"), json!({ "name": null }))),
    );
    assert_eq!(fake.signed_in(TEAMS).account().unwrap().name, None);
    fake.forget("GET /api/user")
        .on("GET /api/user", Reply::json(200, user_json("../../evil")));
    assert!(matches!(
        fake.signed_in(TEAMS).account(),
        Err(ForgeError::BadAnswer(_))
    ));
    assert_eq!(fake.client().account(), Err(ForgeError::NotSignedIn));
}

#[test]
fn only_the_organizations_where_a_library_can_be_created() {
    let fake = FakeGitHub::start();
    let member = |login: &str, state: &str, role: &str, can: Value| json!({ "state": state, "role": role, "organization": { "login": login, "id": 1 }, "user": { "login": "ana" }, "permissions": can });
    let first = "/api/user/memberships/orgs?state=active&per_page=100";
    let second = "/api/user/memberships/orgs?state=active&per_page=100&page=2";
    fake.on(
        &format!("GET {first}"),
        Reply::json(
            200,
            json!([
                member(
                    "zeta",
                    "active",
                    "member",
                    json!({ "can_create_repository": true })
                ),
                member(
                    "closed",
                    "active",
                    "member",
                    json!({ "can_create_repository": false })
                ),
                member("silent", "active", "member", Value::Null),
                member("invited", "pending", "admin", Value::Null),
            ]),
        )
        .header(
            "link",
            &format!(
                "<{}>; rel=\"next\", <{}>; rel=\"last\"",
                fake.url(second),
                fake.url(second)
            ),
        ),
    )
    .on(
        &format!("GET {second}"),
        Reply::json(200, json!([member("Acme", "active", "admin", Value::Null)])),
    );
    let found: Vec<String> = fake
        .signed_in(TEAMS)
        .organizations()
        .unwrap()
        .into_iter()
        .map(|o| o.login)
        .collect();
    assert_eq!(found, ["Acme", "zeta"]);
    assert_eq!(
        fake.signed_in("public_repo").organizations(),
        Err(ForgeError::LacksPermission)
    );
}
