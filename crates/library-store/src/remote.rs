//! Talking to the place where a library is shared.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use git2::{
    AutotagOption, CertificateCheckStatus, Cred, CredentialType, FetchOptions, Oid, ProxyOptions,
    PushOptions, Reference, RemoteCallbacks,
};
use git2::{ErrorClass, ErrorCode, RemoteRedirect, Repository};

use crate::error::{Result, StoreError};

/// The most that is downloaded at once (300 MB): a library of texts never gets there.
const MAX_BYTES: usize = 300 * 1024 * 1024;
const MAX_OBJECTS: usize = 2_000_000;
/// The longest that bringing something can take. A library of texts takes seconds.
const MAX_TIME: Duration = Duration::from_secs(15 * 60);

/// The address of a shared library: `https`, without a user or a password inside.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteUrl {
    url: String,
    host: String,
}

impl RemoteUrl {
    pub fn https(url: &str) -> Result<RemoteUrl> {
        let rest = url.strip_prefix("https://").ok_or(StoreError::BadAddress)?;
        let (host, path) = rest.split_once('/').ok_or(StoreError::BadAddress)?;
        let good_host = !host.is_empty()
            && host.contains('.')
            && host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'));
        let good_path = path.len() > 1
            && path.len() < 500
            && !path
                .split('/')
                .any(|p| p.is_empty() || p == "." || p == "..")
            && path
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '-' | '_' | '~'));
        if !good_host || !good_path {
            return Err(StoreError::BadAddress);
        }
        Ok(RemoteUrl {
            url: url.to_owned(),
            host: host.to_ascii_lowercase(),
        })
    }

    /// A folder of this computer that plays the role of the site. Only for tests: `https` is the only way outside them.
    #[doc(hidden)]
    pub fn folder_for_tests(path: &std::path::Path) -> RemoteUrl {
        RemoteUrl {
            url: path.display().to_string(),
            host: String::new(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.url
    }

    pub fn host(&self) -> &str {
        &self.host
    }
}

/// How to enter: the session of the person, if the library asks for it, and a way to stop.
#[derive(Clone, Copy)]
pub struct Access<'a> {
    pub token: Option<&'a str>,
    pub cancel: &'a AtomicBool,
}

impl std::fmt::Debug for Access<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Access")
            .field("signed_in", &self.token.is_some())
            .finish()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Why {
    Cancelled,
    TooBig,
    TooSlow,
}

/// Looks, in every place where libgit2 lets us, at whether it has to stop, and remembers why.
///
/// There is no such place in these cases, and only closing the program ends them at once:
/// - while the site says which branches it has. A site made to do harm can send names for ever, and they stay in memory.
///   This is why the program only talks by itself to sites that somebody looks after;
/// - while what is sent goes out, once it started;
/// - a wait: 20 seconds to connect and 60 for each answer (see [`crate::git::ready`]);
/// - one single piece of up to 2 GB: what is counted is what comes through the network, and it can come compressed.
pub(crate) struct Watch<'a> {
    access: Access<'a>,
    until: Instant,
    why: Cell<Option<Why>>,
}

impl<'a> Watch<'a> {
    pub fn new(access: Access<'a>) -> Self {
        Watch {
            access,
            until: Instant::now() + MAX_TIME,
            why: Cell::new(None),
        }
    }

    fn stop(&self, why: Why) -> bool {
        self.why.set(Some(why));
        false
    }

    fn go_on(&self) -> bool {
        if self.access.cancel.load(Ordering::Relaxed) {
            self.stop(Why::Cancelled)
        } else if Instant::now() > self.until {
            self.stop(Why::TooSlow)
        } else {
            true
        }
    }

    /// For our own work with what arrived.
    pub fn check(&self) -> Result<()> {
        if self.go_on() {
            return Ok(());
        }
        Err(self.reason().unwrap_or(StoreError::Cancelled))
    }

    fn ask(&self) -> Result<(), git2::Error> {
        if self.go_on() {
            return Ok(());
        }
        Err(stopped())
    }

    fn reason(&self) -> Option<StoreError> {
        self.why.get().map(|why| match why {
            Why::Cancelled => StoreError::Cancelled,
            Why::TooBig => StoreError::TooBig,
            Why::TooSlow => StoreError::TooSlow,
        })
    }
}

fn stopped() -> git2::Error {
    git2::Error::new(ErrorCode::User, ErrorClass::Callback, "stopped")
}

fn callbacks<'a>(url: &'a RemoteUrl, watch: &'a Watch<'a>) -> RemoteCallbacks<'a> {
    let mut callbacks = RemoteCallbacks::new();
    let mut tried = false;
    callbacks.credentials(move |asked, _, allowed| {
        watch.ask()?;
        // The session only goes to the exact address of the library, and once: if it is not valid, asking again would
        // never end.
        let same = asked
            .strip_prefix("https://")
            .and_then(|r| r.split('/').next())
            .is_some_and(|h| h.eq_ignore_ascii_case(&url.host));
        match watch.access.token {
            Some(token)
                if same && !tried && allowed.contains(CredentialType::USER_PASS_PLAINTEXT) =>
            {
                tried = true;
                Cred::userpass_plaintext("x-access-token", token)
            }
            _ => Err(git2::Error::new(
                ErrorCode::Auth,
                ErrorClass::Http,
                "sign in",
            )),
        }
    });
    // Whether the certificate is good is still decided by the system. This is only one more place to stop.
    callbacks.certificate_check(move |_, _| {
        watch.ask()?;
        Ok(CertificateCheckStatus::CertificatePassthrough)
    });
    callbacks.sideband_progress(move |_| watch.go_on());
    callbacks.transfer_progress(move |p| {
        if p.received_bytes() >= MAX_BYTES || p.total_objects() >= MAX_OBJECTS {
            return watch.stop(Why::TooBig);
        }
        watch.go_on()
    });
    callbacks
}

fn proxy<'a>() -> ProxyOptions<'a> {
    let mut proxy = ProxyOptions::new();
    proxy.auto();
    proxy
}

/// Explains a failure of the network.
pub(crate) fn failure(e: git2::Error, watch: &Watch) -> StoreError {
    let said = e.message().to_owned();
    if let Some(reason) = watch.reason() {
        return reason;
    }
    // It failed for another reason just when the person asked to stop: they only want to know that it stopped.
    if watch.access.cancel.load(Ordering::Relaxed) {
        return StoreError::Cancelled;
    }
    match e.code() {
        ErrorCode::Auth => StoreError::SignInAgain,
        ErrorCode::Timeout => StoreError::TooSlow,
        _ if e.code() == ErrorCode::Certificate
            || (e.class() == ErrorClass::Ssl && said.contains("certificate")) =>
        {
            StoreError::RemoteFailed("its certificate is not valid".into())
        }
        _ if said.contains("401") => StoreError::SignInAgain,
        _ if said.contains("403") => StoreError::NoAccess,
        // GitHub answers the same to what does not exist and to what this person may not see.
        _ if said.contains("404") => StoreError::NoAccess,
        _ if said.contains("too many redirects") || said.contains("redirect") => {
            StoreError::BadAddress
        }
        _ if matches!(
            e.class(),
            ErrorClass::Net | ErrorClass::Os | ErrorClass::Ssl
        ) =>
        {
            StoreError::NoConnection(said)
        }
        _ => StoreError::RemoteFailed(said),
    }
}

/// What was found in the shared library.
pub(crate) struct Fetched {
    /// The last commit of what was asked for; `None`: it does not exist.
    pub commit: Option<Oid>,
    /// The name of the main branch.
    pub main: Option<String>,
    /// There is nothing at all.
    pub empty: bool,
}

/// Brings a branch (or `HEAD`, the main one) of the shared library. No reference is made: who asks for it decides what to
/// do with it. The site is told which versions `repo` has, so that it only sends the rest.
pub(crate) fn fetch(
    repo: &Repository,
    url: &RemoteUrl,
    what: &str,
    watch: &Watch,
) -> Result<Fetched> {
    watch.check()?;
    let mut remote = repo.remote_anonymous(&url.url)?;
    let mut options = FetchOptions::new();
    options
        .remote_callbacks(callbacks(url, watch))
        .proxy_options(proxy())
        .download_tags(AutotagOption::None)
        .update_fetchhead(false)
        .follow_redirects(RemoteRedirect::None);
    remote
        .download(&[what], Some(&mut options))
        .map_err(|e| failure(e, watch))?;
    let heads = remote.list().map_err(|e| failure(e, watch))?;
    let commit = heads.iter().find(|h| h.name() == what).map(|h| h.oid());
    let head = heads.iter().find(|h| h.name() == "HEAD");
    let is_branch = |name: &str| Reference::is_valid_name(&format!("refs/heads/{name}"));
    let main = head
        .and_then(|h| h.symref_target())
        .and_then(|h| h.strip_prefix("refs/heads/"))
        .or_else(|| {
            // Some sites do not say which one it is: it is one that is in the same place.
            let same = heads
                .iter()
                .filter(|h| head.is_some_and(|m| m.oid() == h.oid()));
            let mut names: Vec<&str> = same
                .filter_map(|h| h.name().strip_prefix("refs/heads/"))
                .collect();
            names.sort_by_key(|n| (*n != "main", *n != "master"));
            names.first().copied()
        })
        .filter(|name| is_branch(name))
        .map(str::to_owned);
    let empty = heads.is_empty();
    let _ = remote.disconnect();
    if let Some(commit) = commit {
        // It said a name and it has to be there: a version, and not something else.
        repo.find_commit(commit)
            .map_err(|_| StoreError::BadLibrary("what the site sent is not a version".into()))?;
    }
    Ok(Fetched {
        commit,
        main,
        empty,
    })
}

/// What happened when sending.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sent {
    Done,
    /// Somebody else sent something first.
    Behind,
}

/// What is about to be sent.
pub(crate) struct Sending<'a> {
    pub commit: Oid,
    pub branch: &'a str,
    /// Where that branch was when we looked; `None`: it did not exist.
    pub over: Option<Oid>,
}

/// One change that libgit2 is about to ask the site for: the name of the reference, where it is there, and where it will be.
type Update<'a> = (&'a str, Oid, Oid);

/// The last look before anything leaves: only that branch, only that version, and only if nobody moved it meanwhile.
/// `None`: it is not what was asked for.
fn as_decided(what: &Sending, updates: &[Update]) -> Option<Sent> {
    let [(name, from, to)] = updates else {
        return updates.is_empty().then_some(Sent::Done);
    };
    if name.strip_prefix("refs/heads/") != Some(what.branch) || *to != what.commit {
        return None;
    }
    let there = (!from.is_zero()).then_some(*from);
    Some(if there == what.over || *from == *to {
        Sent::Done
    } else {
        Sent::Behind
    })
}

/// Sends a version to a branch. Never overwrites what others sent.
pub(crate) fn push(
    repo: &Repository,
    url: &RemoteUrl,
    what: &Sending,
    access: Access,
) -> Result<Sent> {
    let watch = Watch::new(access);
    watch.check()?;
    // A real site attends the senders one by one. A folder, in the tests, has nobody who does it.
    let turn = match url.host.is_empty() {
        // A file of its own: Windows does not open a folder, and does not lock what is only open to add at the end.
        true => std::fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(std::path::Path::new(&url.url).join("one-by-one"))
            .ok(),
        false => None,
    };
    if let Some(turn) = &turn {
        turn.lock()?;
    }
    let mut remote = repo.remote_anonymous(&url.url)?;
    let mut refused: Option<String> = None;
    let behind = Cell::new(false);
    let result = {
        let mut callbacks = callbacks(url, &watch);
        callbacks.push_update_reference(|_, status| {
            if let Some(reason) = status {
                refused = Some(reason.to_owned());
            }
            Ok(())
        });
        callbacks.push_negotiation(|updates| {
            watch.ask()?;
            let updates = updates
                .iter()
                .map(|u| Ok((u.dst_refname()?, u.src(), u.dst())))
                .collect::<Result<Vec<Update>, git2::Error>>()?;
            match as_decided(what, &updates) {
                Some(Sent::Done) => Ok(()),
                Some(Sent::Behind) => {
                    behind.set(true);
                    Err(stopped())
                }
                None => Err(git2::Error::from_str("this is not what was decided")),
            }
        });
        let mut options = PushOptions::new();
        options
            .remote_callbacks(callbacks)
            .proxy_options(proxy())
            .follow_redirects(RemoteRedirect::None);
        // By its identifier: a reference with a fixed name can be changed by somebody else before it is sent.
        remote.push(
            &[format!("{}:refs/heads/{}", what.commit, what.branch)],
            Some(&mut options),
        )
    };
    match result {
        Err(_) if behind.get() => Ok(Sent::Behind),
        Err(e) if e.code() == ErrorCode::NotFastForward => Ok(Sent::Behind),
        Err(e) => Err(failure(e, &watch)),
        Ok(()) => match refused {
            None => Ok(Sent::Done),
            Some(r)
                if r.contains("fast-forward")
                    || r.contains("fetch first")
                    || r.contains("stale")
                    || r.contains("cannot lock") =>
            {
                Ok(Sent::Behind)
            }
            Some(r)
                if r.contains("protected") || r.contains("denied") || r.contains("permission") =>
            {
                Err(StoreError::NoAccess)
            }
            Some(r) => Err(StoreError::RemoteFailed(r)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_was_decided_leaves() {
        let id = |n: u8| Oid::from_bytes(&[n; 20]).unwrap();
        let zero = Oid::ZERO_SHA1;
        let what = Sending {
            commit: id(2),
            branch: "main",
            over: Some(id(1)),
        };
        let says = |updates: &[Update]| as_decided(&what, updates);
        let main = "refs/heads/main";
        assert_eq!(says(&[(main, id(1), id(2))]), Some(Sent::Done));
        assert_eq!(says(&[(main, id(3), id(2))]), Some(Sent::Behind));
        assert_eq!(says(&[(main, zero, id(2))]), Some(Sent::Behind));
        for other in [
            &[(main, id(1), id(9))][..],
            &[("refs/heads/other", id(1), id(2))],
            &[("refs/tags/main", id(1), id(2))],
            &[(main, id(1), id(2)), ("refs/heads/more", zero, id(2))],
        ] {
            assert_eq!(says(other), None);
        }
    }

    #[test]
    fn it_remembers_why_it_stopped() {
        let cancel = AtomicBool::new(false);
        let access = Access {
            token: None,
            cancel: &cancel,
        };
        let watch = Watch::new(access);
        assert!(watch.check().is_ok());
        cancel.store(true, Ordering::Relaxed);
        assert!(matches!(watch.check(), Err(StoreError::Cancelled)));
        cancel.store(false, Ordering::Relaxed);
        let late = Watch {
            until: Instant::now(),
            ..Watch::new(access)
        };
        std::thread::sleep(Duration::from_millis(2));
        assert!(matches!(
            failure(late.ask().unwrap_err(), &late),
            StoreError::TooSlow
        ));
    }
}
