//! The program while it runs: its service, and the work that has to finish before closing.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use app_service::{Service, Sites, System, SystemKeychain};
use app_shared::{APP_NAME, ApiError, ApiResult, ErrorCode};
use tauri::{AppHandle, Manager};

use crate::desk::Desk;
use crate::windows;

/// How long closing waits for what is being written. The network is already cut by then.
const GOODBYE: Duration = Duration::from_secs(2);
/// The first synchronization leaves the start alone.
const FIRST_SYNC: Duration = Duration::from_secs(10);
/// How often the clock of the synchronization is looked at: the person may have changed it.
const LOOK_AT_CLOCK: Duration = Duration::from_secs(20);
/// How long the place for the icon beside the clock is waited for, and how often it is looked for.
const WAIT_FOR_TRAY: Duration = Duration::from_secs(10);
const LOOK_FOR_TRAY: Duration = Duration::from_millis(500);

pub struct Program {
    home: Option<PathBuf>,
    pub desk: Arc<Desk>,
    service: OnceLock<Arc<Service>>,
    /// Held while the libraries are being opened. The thread of the windows only takes it at the start.
    opening: Mutex<()>,
    work: Work,
    noticing: AtomicBool,
}

impl Program {
    pub fn new(app: AppHandle, home: Option<PathBuf>) -> Program {
        Program {
            home,
            desk: Arc::new(Desk::new(app)),
            service: OnceLock::new(),
            opening: Mutex::new(()),
            work: Work::default(),
            noticing: AtomicBool::new(false),
        }
    }

    /// The service, opening the libraries if it could not be done before: the disk may be back.
    pub fn service(&self) -> ApiResult<Arc<Service>> {
        if let Some(service) = self.service.get() {
            return Ok(service.clone());
        }
        let _one = self.opening.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(service) = self.service.get() {
            return Ok(service.clone());
        }
        let nowhere = || {
            ApiError::new(ErrorCode::DiskFailed)
                .detail("this computer does not say where programs keep their data")
        };
        let home = self.home.as_deref().ok_or_else(nowhere)?;
        let system: Arc<dyn System> = self.desk.clone();
        let service = Service::open(
            home,
            system,
            Arc::new(SystemKeychain::new(APP_NAME)),
            Sites::real(),
        )?;
        let service = Arc::new(service);
        service.quick_keys_work(self.desk.start(&service.settings()));
        let _ = self.service.set(service.clone());
        self.keep_synchronized(service.clone());
        Ok(service)
    }

    /// The service, only if it is already open. It never waits.
    pub fn open_service(&self) -> Option<&Arc<Service>> {
        self.service.get()
    }

    /// While what it returns is alive, closing waits a moment.
    pub fn working(&self) -> Working<'_> {
        self.work.start()
    }

    fn keep_synchronized(&self, service: Arc<Service>) {
        let app = self.desk.app().clone();
        let clock = move || {
            thread::sleep(FIRST_SYNC);
            let mut last = None;
            loop {
                if is_due(
                    last,
                    Instant::now(),
                    service.settings().privacy.sync_every_minutes,
                ) {
                    let program = app.state::<Program>();
                    let _working = program.working();
                    service.sync_all();
                    last = Some(Instant::now());
                }
                thread::sleep(LOOK_AT_CLOCK);
            }
        };
        if let Err(e) = thread::Builder::new().name("sync".into()).spawn(clock) {
            eprintln!("cannot synchronize by itself: {e}");
        }
    }

    /// When somebody signs in, the desktop can take some seconds to have a place for the icon beside the clock. If it has
    /// none in the end, there is a window: without either, nobody could close the program.
    pub fn wait_for_tray(&self, service: Arc<Service>) {
        let desk = self.desk.clone();
        let wait = move || {
            let end = Instant::now() + WAIT_FOR_TRAY;
            while !desk.try_tray(&service.settings()) {
                if Instant::now() > end {
                    return windows::show_if_hidden(desk.app());
                }
                thread::sleep(LOOK_FOR_TRAY);
            }
        };
        if let Err(e) = thread::Builder::new().name("tray".into()).spawn(wait) {
            eprintln!("cannot wait for a place for the icon: {e}");
            windows::show_if_hidden(self.desk.app());
        }
    }

    /// Looks for what other programs changed in the folders, without making the window wait.
    pub fn notice_changes(&self) {
        let Some(service) = self.open_service().cloned() else {
            return;
        };
        if self.noticing.swap(true, Ordering::AcqRel) {
            return;
        }
        let app = self.desk.app().clone();
        let look = move || {
            service.notice_changes();
            app.state::<Program>()
                .noticing
                .store(false, Ordering::Release);
        };
        if thread::Builder::new()
            .name("notice".into())
            .spawn(look)
            .is_err()
        {
            self.noticing.store(false, Ordering::Release);
        }
    }

    /// Cuts the network and gives what is being written a moment to finish. After this the process ends.
    pub fn close(&self) {
        if let Some(service) = self.open_service() {
            service.stop();
        }
        self.work.wait(GOODBYE);
    }
}

fn is_due(last: Option<Instant>, now: Instant, every_minutes: u16) -> bool {
    let every = Duration::from_secs(u64::from(every_minutes) * 60);
    !every.is_zero() && last.is_none_or(|last| now.saturating_duration_since(last) >= every)
}

/// Counts what is being done.
#[derive(Default)]
struct Work {
    now: Mutex<usize>,
    done: Condvar,
}

pub struct Working<'a>(&'a Work);

impl Work {
    fn start(&self) -> Working<'_> {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        Working(self)
    }

    /// Waits until there is nothing left, or as much as it is told.
    fn wait(&self, patience: Duration) {
        let now = self.now.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = self.done.wait_timeout_while(now, patience, |now| *now > 0);
    }
}

impl Drop for Working<'_> {
    fn drop(&mut self) {
        *self.0.now.lock().unwrap_or_else(PoisonError::into_inner) -= 1;
        self.0.done.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synchronizes_when_it_is_time() {
        let start = Instant::now();
        let after = |minutes: u64| start + Duration::from_secs(minutes * 60);
        assert!(is_due(None, start, 15), "the first time");
        assert!(!is_due(Some(start), after(14), 15));
        assert!(is_due(Some(start), after(15), 15));
        assert!(is_due(Some(start), after(1), 1));
        assert!(!is_due(None, start, 0), "only by hand");
        assert!(!is_due(Some(start), after(10_000), 0));
        assert!(
            !is_due(Some(after(5)), start, 1),
            "a clock that goes back is not a reason to fail"
        );
    }

    #[test]
    fn closing_waits_for_what_is_being_done_but_not_forever() {
        let work = Arc::new(Work::default());
        let before = Instant::now();
        work.wait(Duration::from_secs(5));
        assert!(
            before.elapsed() < Duration::from_secs(1),
            "with nothing to do it does not wait"
        );

        let other = work.clone();
        let (started, wait) = std::sync::mpsc::channel();
        let task = thread::spawn(move || {
            let _working = other.start();
            started.send(()).unwrap();
            thread::sleep(Duration::from_millis(200));
        });
        wait.recv().unwrap();
        let before = Instant::now();
        work.wait(Duration::from_secs(20));
        assert!(
            before.elapsed() >= Duration::from_millis(100)
                && before.elapsed() < Duration::from_secs(10)
        );
        task.join().unwrap();

        let _stuck = work.start();
        let before = Instant::now();
        work.wait(Duration::from_millis(100));
        assert!(
            before.elapsed() >= Duration::from_millis(100)
                && before.elapsed() < Duration::from_secs(5)
        );
    }

    #[test]
    fn what_fails_in_the_middle_also_counts_as_done() {
        let work = Arc::new(Work::default());
        let other = work.clone();
        let failed = thread::spawn(move || {
            let _working = other.start();
            panic!("on purpose");
        });
        assert!(failed.join().is_err());
        assert_eq!(*work.now.lock().unwrap(), 0);
    }
}
