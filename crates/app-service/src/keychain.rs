//! The place where the system keeps passwords: Keychain on macOS, Credential Manager on Windows and the Secret Service of
//! the desktop on Linux. If there is none, the session lives only in memory: it is never written to a file.

use std::sync::mpsc;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

/// Keeps one text: the open session. Failing is normal (a computer without a keychain), so nothing here is an error.
pub trait Keychain: Send + Sync {
    fn works(&self) -> bool;
    fn read(&self) -> Option<String>;
    /// `false`: it could not be kept.
    fn write(&self, secret: &str) -> bool;
    /// `true`: there is nothing kept any more. `false`: it could not be erased, or it is not known.
    fn erase(&self) -> bool;
}

/// The one of the system.
pub struct SystemKeychain {
    service: String,
}

/// Some keychains ask the person for a password in a window that can stay behind the others: the program does not wait
/// forever. GitHub's own command line does the same.
const PATIENCE: Duration = Duration::from_secs(4);
/// When reading there may be a question to answer («allow always»).
const PATIENCE_READING: Duration = Duration::from_secs(60);
const USER: &str = "github";
/// Credential Manager keeps 2560 bytes for each password; a session is a few hundred.
const MAX_BYTES: usize = 2_000;

impl SystemKeychain {
    pub fn new(service: &str) -> Self {
        SystemKeychain {
            service: service.to_owned(),
        }
    }

    fn ask<T: Send + 'static>(
        &self,
        patience: Duration,
        f: impl FnOnce(keyring::Entry) -> keyring::Result<T> + Send + 'static,
    ) -> Option<keyring::Result<T>> {
        let service = self.service.clone();
        let work = move || keyring::Entry::new(&service, USER).and_then(f);
        within(patience, work, drop)
    }
}

/// Does something that can take long. If nobody waits for it any more when it ends, `late` gets what it did.
fn within<T: Send + 'static>(
    patience: Duration,
    work: impl FnOnce() -> T + Send + 'static,
    late: impl FnOnce(T) + Send + 'static,
) -> Option<T> {
    let (send, receive) = mpsc::channel();
    thread::Builder::new()
        .name("keychain".into())
        .spawn(move || {
            if let Err(done) = send.send(work()) {
                late(done.0);
            }
        })
        .ok()?;
    receive.recv_timeout(patience).ok()
}

impl Keychain for SystemKeychain {
    fn works(&self) -> bool {
        // On Linux the store can exist and be locked or without a collection: only a question tells.
        matches!(
            self.ask(PATIENCE, |e| e.get_password().map(drop)),
            Some(Ok(()) | Err(keyring::Error::NoEntry))
        )
    }

    fn read(&self) -> Option<String> {
        self.ask(PATIENCE_READING, |e| e.get_password())?.ok()
    }

    fn write(&self, secret: &str) -> bool {
        if secret.len() > MAX_BYTES {
            return false;
        }
        let (secret, service) = (secret.to_owned(), self.service.clone());
        let work = move || {
            let entry = keyring::Entry::new(&service, USER)?;
            entry.set_password(&secret)?;
            Ok((entry, secret))
        };
        // The program already said that it is not kept, and it would not erase it when the person signs out.
        let late = |done: keyring::Result<(keyring::Entry, String)>| {
            if let Ok((entry, secret)) = done
                && entry.get_password().is_ok_and(|now| now == secret)
            {
                let _ = entry.delete_credential();
            }
        };
        matches!(within(PATIENCE_READING, work, late), Some(Ok(_)))
    }

    fn erase(&self) -> bool {
        matches!(
            self.ask(PATIENCE_READING, |e| e.delete_credential()),
            Some(Ok(()) | Err(keyring::Error::NoEntry))
        )
    }
}

/// One that forgets everything when the program closes: for tests, and for computers without a keychain.
#[derive(Default)]
pub struct MemoryKeychain {
    kept: Mutex<Option<String>>,
    /// Pretends to be a computer without a place for passwords.
    broken: bool,
}

impl MemoryKeychain {
    pub fn broken() -> Self {
        MemoryKeychain {
            broken: true,
            ..Self::default()
        }
    }
}

impl Keychain for MemoryKeychain {
    fn works(&self) -> bool {
        !self.broken
    }
    fn read(&self) -> Option<String> {
        self.kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
    fn write(&self, secret: &str) -> bool {
        if !self.broken {
            *self.kept.lock().unwrap_or_else(PoisonError::into_inner) = Some(secret.to_owned());
        }
        !self.broken
    }
    fn erase(&self) -> bool {
        *self.kept.lock().unwrap_or_else(PoisonError::into_inner) = None;
        !self.broken
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_ends_when_nobody_waits_is_undone() {
        let (send, undone) = mpsc::channel();
        let (go, wait) = mpsc::channel();
        let work = move || {
            let _ = wait.recv();
            "kept"
        };
        let late = move |done| {
            let _ = send.send(done);
        };
        assert_eq!(within(Duration::from_millis(1), work, late), None);
        go.send(()).unwrap();
        assert_eq!(undone.recv_timeout(Duration::from_secs(20)), Ok("kept"));

        let late = |_| panic!("somebody was waiting");
        assert_eq!(within(Duration::from_secs(20), || 1, late), Some(1));
    }
}
