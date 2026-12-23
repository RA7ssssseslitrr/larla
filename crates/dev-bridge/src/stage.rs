//! A computer without windows: it answers the dialogs with what was prepared and writes down everything else.

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use app_service::{FileKind, System};
use app_shared::{ApiError, ApiResult, Changed, ErrorCode, ItemRef, Settings, UpdateInfo};
use serde::{Deserialize, Serialize};

/// What the person does with a dialog.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Files(Vec<PathBuf>),
    Folder(PathBuf),
    Save(PathBuf),
    /// Accepts the name that the program suggests, in this folder.
    SaveIn(PathBuf),
    Cancel,
}

#[derive(Clone, Debug, Serialize)]
pub struct Dialog {
    pub asks: &'static str,
    pub extensions: &'static [&'static str],
    pub suggested: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Seen {
    pub opened: Vec<String>,
    pub copied: Vec<String>,
    pub revealed: Vec<PathBuf>,
    pub trashed: Vec<PathBuf>,
    /// The main window was brought forward, at an item or not.
    pub main: Vec<Option<ItemRef>>,
    pub quick_closed: u32,
    /// The new version was brought: the real program would have closed.
    pub updated: u32,
    pub dialogs: Vec<Dialog>,
    pub changed: Vec<Changed>,
    /// The settings that were put in place outside the windows: shortcuts and working in the background.
    pub applied: Vec<Settings>,
}

pub struct Stage {
    data: PathBuf,
    language: String,
    /// The number of a newer version of the program, if there is one.
    update: Option<String>,
    answers: Mutex<VecDeque<Answer>>,
    seen: Mutex<Seen>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn failed(why: impl std::fmt::Display) -> ApiError {
    ApiError::new(ErrorCode::DiskFailed).detail(why.to_string())
}

impl Stage {
    pub fn new(data: PathBuf, language: String, update: Option<String>) -> std::io::Result<Stage> {
        fs::create_dir_all(data.join("home"))?;
        Ok(Stage {
            data,
            language,
            update,
            answers: Mutex::default(),
            seen: Mutex::default(),
        })
    }

    pub fn prepare(&self, answers: Vec<Answer>) {
        lock(&self.answers).extend(answers);
    }

    pub fn seen(&self) -> Seen {
        lock(&self.seen).clone()
    }

    pub fn forget(&self) {
        *lock(&self.seen) = Seen::default();
    }

    fn see(&self, f: impl FnOnce(&mut Seen)) -> ApiResult<()> {
        f(&mut lock(&self.seen));
        Ok(())
    }

    fn ask(&self, asks: &'static str, kind: Option<FileKind>, suggested: Option<&str>) -> Answer {
        let extensions = kind.map(FileKind::extensions).unwrap_or_default();
        let _ = self.see(|s| {
            s.dialogs.push(Dialog {
                asks,
                extensions,
                suggested: suggested.map(str::to_owned),
            })
        });
        lock(&self.answers).pop_front().unwrap_or(Answer::Cancel)
    }
}

/// A test that prepared the answer of another dialog has to know it, not to see something cancelled.
fn wrong<T>(asked: &str, answer: &Answer) -> ApiResult<T> {
    Err(ApiError::new(ErrorCode::Internal).detail(format!(
        "the dialog asks for {asked} and the answer prepared is {answer:?}"
    )))
}

impl System for Stage {
    fn open_link(&self, url: &str) -> ApiResult<()> {
        self.see(|s| s.opened.push(url.to_owned()))
    }
    fn copy(&self, text: &str) -> ApiResult<()> {
        self.see(|s| s.copied.push(text.to_owned()))
    }
    fn show_main(&self, item: Option<&ItemRef>) -> ApiResult<()> {
        self.see(|s| s.main.push(item.cloned()))
    }
    fn close_quick(&self) -> ApiResult<()> {
        self.see(|s| s.quick_closed += 1)
    }
    fn reveal(&self, path: &Path) -> ApiResult<()> {
        if !path.exists() {
            return Err(failed(format!("{} does not exist", path.display())));
        }
        self.see(|s| s.revealed.push(path.to_owned()))
    }
    fn pick_files(&self, kind: FileKind, several: bool) -> ApiResult<Vec<PathBuf>> {
        match self.ask("files", Some(kind), None) {
            Answer::Files(files) if several || files.len() < 2 => Ok(files),
            Answer::Cancel => Ok(Vec::new()),
            other => wrong(if several { "files" } else { "one file" }, &other),
        }
    }
    fn pick_folder(&self) -> ApiResult<Option<PathBuf>> {
        match self.ask("folder", None, None) {
            Answer::Folder(folder) => Ok(Some(folder)),
            Answer::Cancel => Ok(None),
            other => wrong("a folder", &other),
        }
    }
    fn save_as(&self, suggested: &str, kind: FileKind) -> ApiResult<Option<PathBuf>> {
        match self.ask("save", Some(kind), Some(suggested)) {
            Answer::Save(path) => Ok(Some(path)),
            Answer::SaveIn(folder) => Ok(Some(folder.join(suggested))),
            Answer::Cancel => Ok(None),
            other => wrong("where to save", &other),
        }
    }
    fn trash(&self, path: &Path) -> ApiResult<()> {
        let trash = self.data.join("trash");
        fs::create_dir_all(&trash).map_err(failed)?;
        let free = (0..)
            .map(|n: u32| trash.join(n.to_string()))
            .find(|p| !p.exists());
        fs::rename(path, free.ok_or_else(|| failed("the trash is full"))?).map_err(failed)?;
        self.see(|s| s.trashed.push(path.to_owned()))
    }
    fn language(&self) -> Option<String> {
        Some(self.language.clone())
    }
    fn changed(&self, what: Changed) {
        let _ = self.see(|s| s.changed.push(what));
    }
    fn apply(&self, settings: &Settings) -> ApiResult<()> {
        self.see(|s| s.applied.push(settings.clone()))
    }
    fn home(&self) -> Option<PathBuf> {
        Some(self.data.join("home"))
    }
    /// The real ones could lead to the real settings of the AI programs of whoever is developing.
    fn variable(&self, _: &str) -> Option<String> {
        None
    }
    fn updates(&self) -> bool {
        self.update.is_some()
    }
    fn check_update(&self) -> ApiResult<Option<UpdateInfo>> {
        let version = self.update.clone().ok_or(ErrorCode::Unsupported)?;
        let notes = "What is new in this version.".into();
        Ok(Some(UpdateInfo {
            version,
            notes,
            by_hand: false,
        }))
    }
    fn install_update(&self) -> ApiResult<()> {
        self.update.as_ref().ok_or(ErrorCode::Unsupported)?;
        self.see(|s| s.updated += 1)
    }
    fn program(&self) -> Option<PathBuf> {
        Some(PathBuf::from("/usr/bin").join(app_shared::APP_COMMAND))
    }
}
