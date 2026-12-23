//! What the program asks to the system around it: windows, dialogs, the clipboard. The desktop shell implements it, and
//! the tests use one that writes down what was asked.

use std::path::{Path, PathBuf};

use app_shared::{ApiResult, Changed, ErrorCode, ItemRef, Settings, UpdateInfo};

/// What a file dialog looks for or saves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// Markdown, plain text or ZIP.
    Items,
    Markdown,
    Text,
    Zip,
    Theme,
    Picture,
    Backup,
}

impl FileKind {
    /// Extensions without the dot; the first one is the one written.
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            FileKind::Items => &["md", "markdown", "mdx", "mdc", "txt", "zip"],
            FileKind::Markdown => &["md"],
            FileKind::Text => &["txt"],
            FileKind::Zip => &["zip"],
            FileKind::Theme => &["json"],
            FileKind::Picture => &["jpg", "jpeg", "png", "webp"],
            FileKind::Backup => &["age"],
        }
    }
}

pub trait System: Send + Sync {
    /// Opens an address that was already checked, in the browser of the person.
    fn open_link(&self, url: &str) -> ApiResult<()>;
    fn copy(&self, text: &str) -> ApiResult<()>;
    fn show_main(&self, item: Option<&ItemRef>) -> ApiResult<()>;
    fn close_quick(&self) -> ApiResult<()>;
    /// Shows a file or a folder in the file manager.
    fn reveal(&self, path: &Path) -> ApiResult<()>;
    /// Asks for files. Empty: the person cancelled.
    fn pick_files(&self, kind: FileKind, several: bool) -> ApiResult<Vec<PathBuf>>;
    fn pick_folder(&self) -> ApiResult<Option<PathBuf>>;
    fn save_as(&self, suggested: &str, kind: FileKind) -> ApiResult<Option<PathBuf>>;
    /// Moves a folder to the trash of the system.
    fn trash(&self, path: &Path) -> ApiResult<()>;
    /// The language of the system (`es-ES`).
    fn language(&self) -> Option<String>;
    /// Tells every window that something changed.
    fn changed(&self, what: Changed);
    /// Puts in place what lives outside the windows (global shortcuts). It only looks at what changed: some keys that
    /// did not work since the start are not a reason to refuse the rest.
    /// When another program has the keys of the quick window: `AlreadyExists`, with the field `shortcuts.quick_window`.
    /// When they are not good for that, `Invalid` with the same field.
    fn apply(&self, settings: &Settings) -> ApiResult<()>;
    /// Tries again the keys that did not work at the start. It fails as `apply`.
    fn try_quick_keys(&self) -> ApiResult<()> {
        Ok(())
    }
    /// The command that opens the quick window, where its keys only work if the person gives them to it in the settings
    /// of the system.
    fn quick_command(&self) -> Option<String> {
        None
    }
    /// The folder of the person, where the settings of their AI programs are.
    fn home(&self) -> Option<PathBuf>;
    /// A variable of the environment, where some programs say that they keep their things in another place.
    fn variable(&self, name: &str) -> Option<String> {
        std::env::var(name).ok()
    }
    /// Whether this copy of the program can ask if there is a newer version.
    fn updates(&self) -> bool {
        false
    }
    fn check_update(&self) -> ApiResult<Option<UpdateInfo>> {
        Err(ErrorCode::Unsupported.into())
    }
    fn install_update(&self) -> ApiResult<()> {
        Err(ErrorCode::Unsupported.into())
    }
    /// The program itself, to tell an AI program how to start the connector.
    fn program(&self) -> Option<PathBuf>;
}
