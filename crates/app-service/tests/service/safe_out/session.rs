//! Signing out is signing out, also when the place where the system keeps passwords does not answer.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use app_service::{Keychain, Service, Sites};
use library_forge::testing::SECRET;

use super::*;

const NEW_CODE: &str = "POST /web/login/device/code";
pub const ASK: &str = "POST /web/login/oauth/access_token";
/// What stays on the disk until the session is erased.
const MARK: &str = "session-to-erase.json";

/// A place for passwords that can stop doing what it is asked: a window that nobody answered, a locked one.
struct Moody {
    kept: Mutex<Option<String>>,
    writes: AtomicBool,
    erases: AtomicBool,
    /// The system asks the person before writing.
    is_slow: AtomicBool,
}

impl Moody {
    fn new() -> Arc<Moody> {
        Arc::new(Moody {
            kept: Mutex::default(),
            writes: true.into(),
            erases: true.into(),
            is_slow: false.into(),
        })
    }
    fn has(&self, secret: &str) -> bool {
        self.read().is_some_and(|k| k.contains(secret))
    }
}

impl Keychain for Moody {
    fn works(&self) -> bool {
        true
    }
    fn read(&self) -> Option<String> {
        self.kept.lock().unwrap().clone()
    }
    fn write(&self, secret: &str) -> bool {
        let good = self.writes.load(Ordering::SeqCst);
        if good {
            *self.kept.lock().unwrap() = Some(secret.into());
        }
        if self.is_slow.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(700));
        }
        good
    }
    fn erase(&self) -> bool {
        let good = self.erases.load(Ordering::SeqCst);
        if good {
            *self.kept.lock().unwrap() = None;
        }
        good
    }
}

fn open(world: &World, ana: &Person, keychain: &Arc<Moody>) -> Service {
    let sites = Sites::for_tests(world.github.client(), world.site.path());
    Service::open(&home(ana), ana.desk.clone(), keychain.clone(), sites).unwrap()
}

fn home(ana: &Person) -> std::path::PathBuf {
    ana.dir.path().join("moody")
}

fn enter(world: &World, service: &Service, login: &str, token: &str) -> Account {
    world.is_user(login, "repo");
    let token = token.to_owned();
    service
        .sign_in_with_token(SignInWithToken { token })
        .unwrap()
}

/// Waits for what is done apart, without making anybody wait at the start.
pub fn until(what: impl Fn() -> bool) {
    let start = Instant::now();
    while !what() {
        assert!(start.elapsed() < Duration::from_secs(20), "it never came");
        thread::sleep(Duration::from_millis(10));
    }
}

fn marked(dir: &Path) -> bool {
    dir.join(MARK).exists()
}

#[test]
fn a_session_that_could_not_be_erased_is_not_used_and_is_erased_at_the_next_start() {
    let world = World::new();
    let ana = world.person();
    let keychain = Moody::new();
    let service = open(&world, &ana, &keychain);
    enter(&world, &service, "acme", SECRET);
    keychain.erases.store(false, Ordering::SeqCst);
    service.sign_out(SignOut {}).unwrap();
    assert!(keychain.has(SECRET));
    assert_eq!(service.get_account(GetAccount {}).unwrap(), None);
    let told = |service: &Service| {
        let notices = service.list_notices(ListNotices {}).unwrap();
        notices
            .iter()
            .any(|n| n.what == NoticeKind::SessionNotErased)
    };
    assert!(told(&service));

    // The next day it still does not answer: nobody is signed in with what was left there.
    let service = open(&world, &ana, &keychain);
    assert_eq!(service.get_account(GetAccount {}).unwrap(), None);
    assert_eq!(
        code(service.my_invitations(MyInvitations {})),
        ErrorCode::NotSignedIn
    );
    assert!(marked(&home(&ana)));

    keychain.erases.store(true, Ordering::SeqCst);
    let service = open(&world, &ana, &keychain);
    until(|| !marked(&home(&ana)));
    assert!(!keychain.has(SECRET));
    assert_eq!(service.get_account(GetAccount {}).unwrap(), None);
    assert!(!told(&service), "it is old news");
}

#[test]
fn a_new_session_is_not_erased_because_of_the_one_before() {
    let world = World::new();
    let ana = world.person();
    let keychain = Moody::new();
    let service = open(&world, &ana, &keychain);
    enter(&world, &service, "acme", SECRET);
    keychain.erases.store(false, Ordering::SeqCst);
    service.sign_out(SignOut {}).unwrap();
    let account = enter(&world, &service, "bea", "ghp_another_made_up_one");
    assert!(account.remembered && !marked(&home(&ana)));
    keychain.erases.store(true, Ordering::SeqCst);
    let service = open(&world, &ana, &keychain);
    assert_eq!(service.get_account(GetAccount {}).unwrap(), Some(account));
    assert!(keychain.has("ghp_another_made_up_one"));
}

#[test]
fn signing_out_while_the_system_keeps_the_new_session_is_signing_out() {
    let world = World::new();
    let ana = world.person();
    let keychain = Moody::new();
    let service = open(&world, &ana, &keychain);
    world.is_user("acme", "repo");
    keychain.is_slow.store(true, Ordering::SeqCst);
    let answer = thread::scope(|s| {
        let token = SECRET.to_owned();
        let entering = s.spawn(|| service.sign_in_with_token(SignInWithToken { token }));
        until(|| keychain.has(SECRET));
        service.sign_out(SignOut {}).unwrap();
        entering.join().unwrap()
    });
    assert_eq!(code(answer), ErrorCode::BadRequest);
    assert_eq!(service.get_account(GetAccount {}).unwrap(), None);
    assert!(!keychain.has(SECRET) && !marked(&home(&ana)));
}

#[test]
fn a_session_that_cannot_be_kept_does_not_leave_the_one_of_before() {
    let world = World::new();
    let ana = world.person();
    let keychain = Moody::new();
    let service = open(&world, &ana, &keychain);
    enter(&world, &service, "acme", SECRET);
    keychain.writes.store(false, Ordering::SeqCst);
    let other = "ghp_another_made_up_one";
    assert!(!enter(&world, &service, "bea", other).remembered);
    assert!(!keychain.has(SECRET));
    assert!(!marked(&home(&ana)));
    let service = open(&world, &ana, &keychain);
    assert_eq!(service.get_account(GetAccount {}).unwrap(), None);
}

#[test]
fn a_computer_without_a_place_for_passwords_has_nothing_to_erase() {
    let world = World::new();
    let ana = world.person_with(app_service::MemoryKeychain::broken());
    world.sign_in(&ana, "acme", "repo");
    ana.ask(SignOut {}).unwrap();
    assert!(!marked(&ana.dir.path().join("data")));
}

#[test]
fn a_session_whose_owner_cannot_be_read_is_erased() {
    let world = World::new();
    let ana = world.person();
    let keychain = Moody::new();
    let service = open(&world, &ana, &keychain);
    enter(&world, &service, "acme", SECRET);
    drop(service);
    std::fs::write(home(&ana).join("account.json"), "{\"login\": \"ac").unwrap();
    let service = open(&world, &ana, &keychain);
    assert_eq!(service.get_account(GetAccount {}).unwrap(), None);
    until(|| !keychain.has(SECRET) && !marked(&home(&ana)));
}

#[test]
fn signing_out_does_not_wait_for_a_renewal_to_be_seen() {
    let world = World::new();
    let ana = world.person();
    world.is_user("acme", "repo, read:org");
    // For GitHub it is still the past, so for the program the session has already ended.
    world.github.clock.advance(-200_000_000);
    with_a_code(&world, &ana);
    let token = |secret: &str| {
        json!({
            "access_token": secret, "token_type": "bearer", "scope": "repo, read:org", "expires_in": 1,
            "refresh_token": "ghr_made_up", "refresh_token_expires_in": 10_000,
        })
    };
    world
        .github
        .forget(ASK)
        .on(ASK, Reply::json(200, token(SECRET)));
    ana.ask(SignInPoll {}).unwrap();
    let new = Reply::json(200, token("ghu_the_new_one")).slow(Duration::from_millis(1_500));
    world.github.forget(ASK).on(ASK, new);
    let asked = || world.github.lines().iter().filter(|l| *l == ASK).count();
    let before = asked();
    thread::scope(|s| {
        let using = s.spawn(|| ana.ask(MyInvitations {}));
        until(|| asked() > before);
        let leaving = s.spawn(|| ana.ask(SignOut {}));
        until(|| ana.ask(GetAccount {}).unwrap().is_none());
        // Closing the program now does not bring the session back the next day.
        let tomorrow = world.open(ana.dir.path(), &ana.desk, &ana.keychain);
        assert_eq!(tomorrow.get_account(GetAccount {}).unwrap(), None);
        assert!(!using.is_finished(), "it did not have to wait for it");
        assert_eq!(code(using.join().unwrap()), ErrorCode::NotSignedIn);
        leaving.join().unwrap().unwrap();
    });
    assert_eq!(ana.keychain.read(), None);
}

/// A sign-in with a code, up to where the person has said yes in the page.
pub fn with_a_code(world: &World, ana: &Person) {
    let answer = json!({
        "device_code": "made-up", "user_code": "WDJB-MJHT", "expires_in": 900, "interval": 5,
        "verification_uri": "https://github.com/login/device",
    });
    let token = json!({ "access_token": SECRET, "token_type": "bearer", "scope": "repo" });
    world
        .github
        .forget(NEW_CODE)
        .on(NEW_CODE, Reply::json(200, answer))
        .forget(ASK)
        .on(ASK, Reply::json(200, token));
    let purpose = SignInFor::Teams;
    ana.ask(SignInStart { purpose }).unwrap();
}

#[test]
fn signing_out_cancels_a_sign_in_that_was_waiting() {
    let world = World::new();
    let ana = world.person();
    world.is_user("acme", "repo");
    with_a_code(&world, &ana);
    ana.ask(SignOut {}).unwrap();
    assert_eq!(code(ana.ask(SignInPoll {})), ErrorCode::BadRequest);

    // Also when GitHub had already said yes and the program was looking at who it is.
    with_a_code(&world, &ana);
    let user = json!({ "login": "acme", "id": 1, "type": "User" });
    let slow = Reply::json(200, user).slow(Duration::from_millis(700));
    world
        .github
        .forget("GET /api/user")
        .on("GET /api/user", slow);
    let answer = thread::scope(|s| {
        let asking = s.spawn(|| ana.ask(SignInPoll {}));
        until(|| world.github.lines().iter().any(|l| l == "GET /api/user"));
        ana.ask(SignOut {}).unwrap();
        asking.join().unwrap()
    });
    assert_eq!(code(answer), ErrorCode::BadRequest);
    assert_eq!(ana.ask(GetAccount {}).unwrap(), None);
    assert_eq!(ana.keychain.read(), None);

    // And one that begins afterwards is as good as always.
    world.is_user("acme", "repo");
    with_a_code(&world, &ana);
    assert!(matches!(
        ana.ask(SignInPoll {}).unwrap(),
        SignInProgress::Done { .. }
    ));
}
