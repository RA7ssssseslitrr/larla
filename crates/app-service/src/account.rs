//! The account on GitHub. It is only needed to share with people and to propose: everything else works without it.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;

use app_shared::*;
use library_forge::{self as forge, DeviceCode, GitHub, LOGIN_PAGE, Purpose, SignIn, Token};
use library_store::RemoteUrl;
use serde::{Deserialize, Serialize};

use crate::error::{fail, forge as failed, invalid, store};
use crate::home::Understood;
use crate::state::{ACCOUNT, Home, now};
use crate::{Service, lock};

/// It is there while a session that nobody has to use may still be in the place for passwords.
const TO_ERASE: &str = "session-to-erase.json";

/// The places of the internet that the program talks to.
pub struct Sites {
    /// The public repository of the community library.
    pub community: Option<String>,
    /// How GitHub knows this program. It is public.
    pub client_id: Option<String>,
    github: GitHub,
    /// Only in tests: a folder of this computer where each shared library is `<owner>/<name>`.
    folder: Option<std::path::PathBuf>,
}

impl Sites {
    /// The ones written in the program.
    pub fn real() -> Sites {
        Sites {
            community: COMMUNITY_URL.map(str::to_owned),
            client_id: GITHUB_CLIENT_ID.map(str::to_owned),
            github: GitHub::new(),
            folder: None,
        }
    }

    #[doc(hidden)]
    pub fn for_tests(github: GitHub, folder: &std::path::Path) -> Sites {
        Sites {
            community: None,
            client_id: Some("Iv1.test".into()),
            github,
            folder: Some(folder.to_owned()),
        }
    }

    pub(crate) fn remote(&self, clone_url: &str) -> ApiResult<RemoteUrl> {
        match &self.folder {
            None => RemoteUrl::https(clone_url).map_err(store),
            Some(folder) => {
                let path = clone_url
                    .trim_start_matches("https://github.com/")
                    .trim_end_matches(".git");
                Ok(RemoteUrl::folder_for_tests(&folder.join(path)))
            }
        }
    }
}

/// What is remembered in a file: nothing here is secret. The session itself is in the place for passwords.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Known {
    login: String,
    id: u64,
    name: Option<String>,
    can: SignInFor,
}

#[derive(Default)]
pub struct Session {
    known: Option<Known>,
    token: Option<Token>,
    /// The token is also in the place for passwords, so the session will be there the next time.
    remembered: bool,
    /// GitHub refused it, or the place for passwords does not give it. Whoever insists with a session that does not work
    /// ends blocked by GitHub, so one that was refused is not used again.
    expired: bool,
    /// A sign-in that waits for the person.
    code: Option<DeviceCode>,
    /// Goes up each time that somebody enters or leaves: what had begun before does not count any more.
    turn: u64,
}

impl Session {
    /// Without asking for the token yet: some systems ask the person for permission, and it may not be needed today.
    pub fn load(home: &Home) -> Session {
        let read = home.read::<Option<Known>>(ACCOUNT);
        if let Ok((None, Understood::Nothing | Understood::Except(_))) = read {
            // It does not say whose session is in the place for passwords, so nobody will use it or sign out of it.
            let _ = home.save(TO_ERASE, &true);
        }
        let known = read.ok().and_then(|(known, _)| known);
        let known = known.filter(|_| !there_is(home, TO_ERASE));
        Session {
            remembered: known.is_some(),
            known,
            ..Session::default()
        }
    }

    pub fn public(&self) -> Option<forge::Account> {
        self.known.as_ref().map(|k| forge::Account {
            login: k.login.clone(),
            id: k.id,
            name: k.name.clone(),
        })
    }
}

/// The person signed out, or entered in another way, while this was on its way.
fn cancelled() -> ApiError {
    fail(ErrorCode::BadRequest, "the sign-in was cancelled")
}

fn there_is(home: &Home, name: &str) -> bool {
    home.dir().join(name).exists()
}

fn purpose(p: SignInFor) -> Purpose {
    match p {
        SignInFor::Community => Purpose::Community,
        SignInFor::Teams => Purpose::Teams,
    }
}

impl Service {
    pub(crate) fn account(&self) -> Option<Account> {
        let session = lock(&self.session);
        session.known.as_ref().map(|k| Account {
            login: k.login.clone(),
            name: k.name.clone(),
            can: k.can,
            remembered: session.remembered,
            expired: session.expired,
        })
    }

    /// Which session is open now, to know later whether a failure was of this one.
    pub(crate) fn turn(&self) -> u64 {
        lock(&self.session).turn
    }

    /// The session of that `turn` does not work any more. The person is told, and nothing of theirs is lost.
    pub(crate) fn session_ended(&self, turn: u64) {
        {
            let mut session = lock(&self.session);
            if session.turn != turn || session.known.is_none() || session.expired {
                return;
            }
            session.expired = true;
        }
        self.system.changed(Changed::Account);
    }

    /// What failed for want of a session, or with another account, is not true after entering or leaving. That a library
    /// did not open is written in its record, with the account.
    fn forget_refusals(&self) {
        let is_of_the_session = |e: &ApiError| {
            matches!(
                (e.code, e.field.as_deref()),
                (ErrorCode::SignInAgain | ErrorCode::NotSignedIn, _)
                    | (ErrorCode::NoAccess, Some("permission" | "shut"))
                    | (ErrorCode::NotFound, Some("library"))
            )
        };
        lock(&self.syncing).retain(
            |_, state| !matches!(state, SyncState::Failed { error } if is_of_the_session(error)),
        );
        self.system.changed(Changed::Libraries);
    }

    /// The open session, ready to be used.
    pub(crate) fn token(&self) -> ApiResult<Option<Token>> {
        let turn = self.turn();
        self.open_session().inspect_err(|e| {
            if e.code == ErrorCode::SignInAgain {
                self.session_ended(turn);
            }
        })
    }

    /// Only one at a time gets here: GitHub cancels a session when it is renewed, so two renewals at once would leave the
    /// person outside.
    fn open_session(&self) -> ApiResult<Option<Token>> {
        if lock(&self.session).known.is_none() {
            return Ok(None);
        }
        let _one = lock(&self.entering);
        let token = {
            let session = lock(&self.session);
            if session.known.is_none() {
                return Ok(None);
            }
            if session.expired && session.token.is_some() {
                return Err(ErrorCode::SignInAgain.into());
            }
            session.token.clone()
        };
        let token = match token {
            Some(t) => t,
            None => match self.keychain.read().and_then(|t| Token::from_keychain(&t)) {
                Some(t) => {
                    let came_back = {
                        let mut session = lock(&self.session);
                        session.token = Some(t.clone());
                        std::mem::take(&mut session.expired)
                    };
                    if came_back {
                        self.system.changed(Changed::Account);
                    }
                    t
                }
                None => return Err(ErrorCode::SignInAgain.into()),
            },
        };
        if !token.should_renew(now()) {
            return Ok(Some(token));
        }
        let client_id = self
            .sites
            .client_id
            .as_deref()
            .ok_or(ErrorCode::SignInAgain)?;
        let new = self.visitor().renew(client_id, &token).map_err(failed)?;
        // Before anything else: the old one does not work any more.
        let kept = self.keychain.write(&new.to_keychain());
        let mut session = lock(&self.session);
        if session.known.is_none() {
            // The person signed out meanwhile, and that order erases what was kept.
            return Ok(None);
        }
        session.token = Some(new.clone());
        session.remembered = kept;
        Ok(Some(new))
    }

    /// GitHub without a session.
    fn visitor(&self) -> GitHub {
        self.sites
            .github
            .clone()
            .with_offline_switch(Arc::clone(&self.offline))
    }

    /// GitHub with the session of the person, if there is one.
    pub(crate) fn github(&self) -> ApiResult<GitHub> {
        self.online()?;
        Ok(self.visitor().with_token(self.token()?))
    }

    /// GitHub with the session, or without it and why it cannot be used: enough to look at public things.
    pub(crate) fn github_to_look(&self) -> ApiResult<(GitHub, Option<ApiError>)> {
        self.online()?;
        let (token, without) = match self.token() {
            Ok(token) => (token, None),
            Err(why) => (None, Some(why)),
        };
        Ok((self.visitor().with_token(token), without))
    }

    pub(crate) fn start_sign_in(&self, what_for: SignInFor) -> ApiResult<SignInCode> {
        self.online()?;
        let turn = lock(&self.session).turn;
        let client_id = self
            .sites
            .client_id
            .as_deref()
            .ok_or(ErrorCode::Unsupported)?;
        let code = self
            .visitor()
            .start_sign_in(client_id, purpose(what_for))
            .map_err(failed)?;
        let answer = SignInCode {
            code: code.user_code.clone(),
            page: LOGIN_PAGE.into(),
            expires_in: (code.expires_at - now()).clamp(0, 3600) as u32,
            poll_every: code.interval,
        };
        let mut session = lock(&self.session);
        if session.turn != turn {
            return Err(cancelled());
        }
        session.code = Some(code);
        Ok(answer)
    }

    pub(crate) fn poll_sign_in(&self) -> ApiResult<SignInProgress> {
        self.online()?;
        let (code, turn) = {
            let session = lock(&self.session);
            (session.code.clone(), session.turn)
        };
        let code = code.ok_or(ErrorCode::BadRequest)?;
        let progress = self.visitor().poll_sign_in(&code).map_err(failed)?;
        if matches!(progress, SignIn::Done(_) | SignIn::Expired | SignIn::Denied) {
            let waiting = &mut lock(&self.session).code;
            // The person may have asked for another code meanwhile.
            if waiting
                .as_ref()
                .is_some_and(|c| c.user_code == code.user_code)
            {
                *waiting = None;
            }
        }
        Ok(match progress {
            SignIn::Waiting => SignInProgress::Waiting,
            SignIn::SlowDown { interval } => SignInProgress::SlowDown {
                poll_every: interval,
            },
            SignIn::Expired => SignInProgress::Expired,
            SignIn::Denied => SignInProgress::Denied,
            SignIn::Done(token) => SignInProgress::Done {
                account: self.enter(token, turn)?,
            },
        })
    }

    pub(crate) fn sign_in_by_hand(&self, token: &str) -> ApiResult<Account> {
        self.online()?;
        let turn = lock(&self.session).turn;
        let token = Token::pasted(token).map_err(|_| invalid("token"))?;
        self.enter(token, turn)
    }

    /// Opens a session. If somebody entered or left since `turn`, the token is forgotten: the person already changed
    /// their mind.
    fn enter(&self, token: Token, turn: u64) -> ApiResult<Account> {
        let (account, token) = self.visitor().check_token(token).map_err(failed)?;
        // A token that does not say what it can do is tried as if it could do everything: GitHub will say.
        let can = match token.scopes().allow(Purpose::Teams) {
            Some(false) => SignInFor::Community,
            _ => SignInFor::Teams,
        };
        if can == SignInFor::Community && token.scopes().allow(Purpose::Community) == Some(false) {
            return Err(
                fail(ErrorCode::NoAccess, "the token cannot change repositories").field("token"),
            );
        }
        let known = Known {
            login: account.login,
            id: account.id,
            name: account.name,
            can,
        };
        let _one = lock(&self.entering);
        if lock(&self.session).turn != turn {
            return Err(cancelled());
        }
        let written = self.keychain.write(&token.to_keychain());
        let remembered = written
            && self.home.save(ACCOUNT, &Some(&known)).is_ok()
            && self.home.erase(TO_ERASE).is_ok();
        if !remembered {
            // This one lasts until the program closes, and the one of before does not come back then.
            self.forget_kept(written)?;
        }
        // The system may have asked the person before keeping it, and meanwhile they could sign out.
        let is_wanted = {
            let mut session = lock(&self.session);
            let is_wanted = session.turn == turn;
            if is_wanted {
                *session = Session {
                    known: Some(known),
                    token: Some(token),
                    remembered,
                    expired: false,
                    code: None,
                    turn: turn + 1,
                };
            }
            is_wanted
        };
        if !is_wanted {
            self.forget_kept(written)?;
            return Err(cancelled());
        }
        self.system.changed(Changed::Account);
        self.forget_refusals();
        self.account().ok_or_else(|| ErrorCode::Internal.into())
    }

    pub(crate) fn leave_account(&self) -> ApiResult<()> {
        // Before waiting for anybody: the program can be closed meanwhile, and tomorrow nobody has to be signed in.
        if there_is(&self.home, ACCOUNT) {
            // If it cannot be written now, it is tried again below.
            let _ = self.home.save(TO_ERASE, &true);
        }
        {
            // At once: a renewal under way can take long, and nothing has to begin with this session any more.
            let mut session = lock(&self.session);
            *session = Session {
                turn: session.turn + 1,
                ..Session::default()
            };
        }
        self.system.changed(Changed::Account);
        self.forget_refusals();
        let _one = lock(&self.entering);
        if lock(&self.session).known.is_some() {
            // Somebody entered while this waited: what is kept is theirs.
            return Ok(());
        }
        let left = self.forget_kept(false);
        self.system.changed(Changed::Account);
        left
    }

    /// Takes the session out of the place for passwords and out of the disk. If that place does not answer, a mark
    /// says that what is there is not to be used, and [`Service::forget_again`] erases it at the next start. `written`:
    /// something was kept there just now.
    fn forget_kept(&self, written: bool) -> ApiResult<()> {
        let kept = written || [ACCOUNT, TO_ERASE].iter().any(|f| there_is(&self.home, f));
        // The mark goes first: the program can be closed while the system asks the person for a password.
        let marked = if kept {
            self.home.save(TO_ERASE, &true)
        } else {
            Ok(())
        };
        let account = self.home.erase(ACCOUNT);
        let erased = self.keychain.erase();
        if erased && account.is_ok() {
            return self.home.erase(TO_ERASE);
        }
        // A computer without a place for passwords cannot erase either, and there it is not a problem.
        if kept && !erased {
            self.notice(NoticeKind::SessionNotErased, Vec::new());
        }
        account.or(marked)
    }

    /// Whether the session of somebody who signed out is still in the place for passwords.
    pub(crate) fn waits_to_be_erased(&self) -> bool {
        there_is(&self.home, TO_ERASE)
    }

    /// Tries again what the last time could not be erased. It can take a minute, so nobody waits for it.
    pub(crate) fn forget_again(&self) {
        if !self.waits_to_be_erased() {
            return;
        }
        let (home, keychain) = (self.home.clone(), Arc::clone(&self.keychain));
        let entering = Arc::clone(&self.entering);
        // Without a thread there is another start tomorrow.
        let _ = thread::Builder::new().name("forget".into()).spawn(move || {
            let _one = lock(&entering);
            // Somebody may have entered meanwhile, and then what is kept is theirs.
            if there_is(&home, TO_ERASE) && keychain.erase() && home.erase(ACCOUNT).is_ok() {
                let _ = home.erase(TO_ERASE);
            }
        });
    }

    /// Turns the switch that cuts every connection, also the ones that are open.
    pub(crate) fn cut(&self, offline: bool) {
        self.offline.store(offline, Ordering::Relaxed);
    }
}
