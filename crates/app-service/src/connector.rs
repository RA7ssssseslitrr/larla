//! The libraries as the connector for AIs sees them. It runs in another process, started by the AI program, so it looks
//! at the settings again before each answer: what the person closes, closes at once.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use app_shared::*;
use library_mcp::Shelf;

use crate::error::{fail, invalid};
use crate::look::once_each;
use crate::open_shelf::OpenShelf;
use crate::state::{Home, INSTALLED, LIBRARIES, Record, SETTINGS};
use crate::{FileKind, Keychain, Service, Sites, System, lock, look};

/// A system without windows: whatever would need one is refused.
struct ConnectorSystem {
    language: Option<String>,
}

fn no_windows<T>() -> ApiResult<T> {
    Err(fail(ErrorCode::Unsupported, "the connector has no windows"))
}

impl System for ConnectorSystem {
    fn open_link(&self, _: &str) -> ApiResult<()> {
        no_windows()
    }
    fn copy(&self, _: &str) -> ApiResult<()> {
        no_windows()
    }
    fn show_main(&self, _: Option<&ItemRef>) -> ApiResult<()> {
        no_windows()
    }
    fn close_quick(&self) -> ApiResult<()> {
        no_windows()
    }
    fn reveal(&self, _: &Path) -> ApiResult<()> {
        no_windows()
    }
    fn pick_files(&self, _: FileKind, _: bool) -> ApiResult<Vec<PathBuf>> {
        no_windows()
    }
    fn pick_folder(&self) -> ApiResult<Option<PathBuf>> {
        no_windows()
    }
    fn save_as(&self, _: &str, _: FileKind) -> ApiResult<Option<PathBuf>> {
        no_windows()
    }
    fn trash(&self, _: &Path) -> ApiResult<()> {
        no_windows()
    }
    fn language(&self) -> Option<String> {
        self.language.clone()
    }
    fn changed(&self, _: Changed) {}
    fn apply(&self, _: &Settings) -> ApiResult<()> {
        Ok(())
    }
    fn home(&self) -> Option<PathBuf> {
        None
    }
    fn program(&self) -> Option<PathBuf> {
        None
    }
}

/// The connector has no session of GitHub, not even the possibility of asking for it.
struct NoKeychain;

impl Keychain for NoKeychain {
    fn works(&self) -> bool {
        false
    }
    fn read(&self) -> Option<String> {
        None
    }
    fn write(&self, _: &str) -> bool {
        false
    }
    fn erase(&self) -> bool {
        true
    }
}

/// Attends an AI by the standard input and output until it closes the connection. `language` is the one of the system.
pub fn serve_connector(dir: &Path, language: Option<String>) -> std::io::Result<()> {
    library_mcp::serve_stdio(
        Arc::new(connector(dir, language)),
        env!("CARGO_PKG_VERSION"),
    )
}

/// What the connector sees of the libraries kept in a folder.
pub fn connector(dir: &Path, language: Option<String>) -> impl Shelf + use<> {
    OpenShelf {
        service: Service::looking(dir, language),
        writing: Mutex::default(),
    }
}

impl Service {
    /// Only what is already on the disk: it makes nothing, and never uses the network.
    fn looking(dir: &Path, language: Option<String>) -> Service {
        let service = Service::with(
            Home::new(dir),
            Arc::new(ConnectorSystem { language }),
            Arc::new(NoKeychain),
            Sites::real(),
        );
        service.cut(true);
        service
    }

    /// Reads again what the windows may have changed. A library that the person did not open is not even in the list: this
    /// process never reads it, so nothing of it can come out, not even whether it has a word.
    pub(crate) fn look_again(&self) {
        let settings = look::sound(self.home.look(SETTINGS));
        let mut records: Vec<Record> = self.home.look(LIBRARIES);
        records.retain(|r| settings.ai.enabled && settings.ai.libraries.contains(&r.id));
        *lock(&self.settings) = settings;
        *lock(&self.records) = records;
        *lock(&self.installed) = self.home.look(INSTALLED);
        let known: Vec<String> = lock(&self.records).iter().map(|r| r.id.clone()).collect();
        lock(&self.open).retain(|id, _| known.contains(id));
        let mut catalog = lock(&self.catalog);
        let gone: Vec<String> = catalog
            .shelves
            .keys()
            .filter(|id| !known.contains(id))
            .cloned()
            .collect();
        for id in gone {
            catalog.remove(&id);
        }
    }
}

/// Where AIs can write.
impl Service {
    /// Only in a library that is on this computer and nowhere else. What is written in a shared one leaves by itself with
    /// the next synchronization, and no person would have seen it.
    pub(crate) fn takes_ai_writing(&self, id: &str) -> bool {
        let here = |r: Record| {
            !r.is_for_others() && matches!(r.kind, LibraryKind::Personal | LibraryKind::Local)
        };
        self.record(id).is_ok_and(here) && self.editable(id).is_ok()
    }

    /// Whether the person has this library, now, as the one where AIs write.
    pub(crate) fn is_open_to_ai_writing(&self, id: &str) -> bool {
        let ai = look::sound(self.home.look(SETTINGS)).ai;
        let is_it = |l: &String| l == id;
        ai.enabled && ai.libraries.iter().any(is_it) && ai.write_to.as_ref().is_some_and(is_it)
    }

    /// What the person chose for the AIs, or why it cannot be.
    pub(crate) fn sound_ai_access(&self, mut new: AiAccess) -> ApiResult<AiAccess> {
        new.libraries.retain(|id| self.record(id).is_ok());
        once_each(&mut new.libraries, String::clone);
        if let Some(id) = &new.write_to
            && !self.takes_ai_writing(id)
        {
            // Not something that they choose now, but a choice that is no longer good.
            let old = lock(&self.settings).ai.write_to.as_ref() == Some(id);
            if !old && self.record(id).is_ok() {
                return Err(invalid("ai"));
            }
            new.write_to = None;
        }
        Ok(new)
    }

    /// A library that begins to be shared stops being the one where AIs write. The connector would not do it anyway, so if
    /// the settings cannot be written it is not a reason to say that sharing failed.
    pub(crate) fn no_more_ai_writing(&self, id: &str) {
        let mut settings = self.settings();
        if settings.ai.write_to.as_deref() == Some(id) {
            settings.ai.write_to = None;
            let _ = self.change_settings(settings);
        }
    }
}
