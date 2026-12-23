//! What the service asks to the system: dialogs, clipboard, browser, trash, the icon beside the clock and the shortcut
//! that works in every program. The page cannot call any of this: `capabilities/` does not name the plugins.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError, mpsc};
use std::time::{Duration, Instant};

use app_service::{FileKind, System};
use app_shared::{ApiError, ApiResult, Changed, ErrorCode, ItemRef, Running, Settings};
use library_core::Lang;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::{DialogExt, FileDialogBuilder, FilePath};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::program::Program;
use crate::windows::{self, MAIN};
use crate::{tray, words};

/// The event that `crates/app-ui/src/transport/tauri.rs` hears.
const CHANGED: &str = "changed";
/// Less than what a person takes to press the shortcut twice.
const JUST_NOW: Duration = Duration::from_millis(200);

pub struct Desk {
    app: AppHandle,
    /// The thread of the windows never takes it: whoever has it may be waiting for that thread.
    placed: Mutex<Placed>,
    /// There is an icon beside the clock, so closing the window does not end the program.
    background: AtomicBool,
    quick_focused: AtomicBool,
    quick_left: Mutex<Option<Instant>>,
}

/// What is in place now, outside the windows.
#[derive(Default)]
struct Placed {
    /// The keys that the settings say. They may not work: then `shortcut` is `None`.
    keys: String,
    shortcut: Option<Shortcut>,
    at_login: bool,
    /// The settings say that there is an icon beside the clock. There may be no place for it: then `tray` is `None`.
    in_background: bool,
    tray: Option<tray::Tray>,
}

fn failed(code: ErrorCode, why: impl std::fmt::Display) -> ApiError {
    ApiError::new(code).detail(why.to_string())
}

impl Desk {
    pub fn new(app: AppHandle) -> Desk {
        Desk {
            app,
            placed: Mutex::default(),
            background: AtomicBool::new(false),
            quick_focused: AtomicBool::new(false),
            quick_left: Mutex::default(),
        }
    }

    pub fn app(&self) -> &AppHandle {
        &self.app
    }

    fn placed(&self) -> MutexGuard<'_, Placed> {
        self.placed.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Puts everything in place when the libraries open. Nothing here is a reason not to start: the shortcut may be of
    /// another program today. Says whether the shortcut works.
    pub fn start(&self, settings: &Settings) -> bool {
        let keys = &settings.shortcuts.quick_window;
        let shortcut = self.place_shortcut(keys);
        if let Err(e) = &shortcut {
            eprintln!("the shortcut of the quick window does not work: {e}");
        }
        {
            let mut placed = self.placed();
            placed.keys.clone_from(keys);
            // The system may start it or not whatever the settings say, and there the last word is of the person.
            placed.at_login = settings.running.open_at_login;
        }
        if let Err(e) = self.place_tray(settings.running.keep_in_background, self.lang(settings)) {
            eprintln!("cannot stay in the background: {e}");
        }
        self.placed().in_background = settings.running.keep_in_background;
        windows::follow_look(&self.app, &settings.look);
        shortcut.is_ok()
    }

    pub fn stays_in_background(&self) -> bool {
        self.background.load(Ordering::Relaxed)
    }

    /// Tries again the icon that had no place when the program started. Says whether there is nothing left to wait for.
    pub fn try_tray(&self, settings: &Settings) -> bool {
        let wanted = settings.running.keep_in_background;
        let _ = self.place_tray(wanted, self.lang(settings));
        !wanted || self.stays_in_background()
    }

    /// Remembers whether the quick window has the keyboard, and says if it has just lost it.
    pub fn quick_lost_focus(&self, now: bool) -> bool {
        let lost = self.quick_focused.swap(now, Ordering::Relaxed) && !now;
        if lost {
            *self
                .quick_left
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
        }
        lost
    }

    /// The shortcut itself can take the keyboard from the quick window (X11 does it), which hides it an instant before
    /// the shortcut arrives. Without this, the second press would open it again instead of closing it.
    pub fn quick_left_just_now(&self) -> bool {
        let left = *self
            .quick_left
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        left.is_some_and(|at| at.elapsed() < JUST_NOW)
    }

    fn lang(&self, settings: &Settings) -> Lang {
        settings
            .language
            .or_else(|| self.language().and_then(|l| Lang::parse_loose(&l)))
            .unwrap_or(Lang::En)
    }

    fn lang_now(&self) -> Lang {
        let service = self
            .app
            .try_state::<Program>()
            .and_then(|p| p.open_service().cloned());
        service.map_or(Lang::En, |s| s.language())
    }

    /// Menus and icons belong to the thread of the windows.
    fn in_window_thread<T: Send + 'static>(
        &self,
        f: impl FnOnce(&AppHandle) -> T + Send + 'static,
    ) -> ApiResult<T> {
        let (send, receive) = mpsc::channel();
        let app = self.app.clone();
        let task = move || {
            let _ = send.send(f(&app));
        };
        self.app
            .run_on_main_thread(task)
            .map_err(|e| failed(ErrorCode::Internal, e))?;
        receive.recv().map_err(|e| failed(ErrorCode::Internal, e))
    }

    /// The previous shortcut stays until the new one works. If the person is not changing it, nothing is tried: they
    /// already know if it is of another program.
    fn place_shortcut(&self, keys: &str) -> ApiResult<()> {
        let mut placed = self.placed();
        if placed.keys == keys {
            return Ok(());
        }
        // Under Wayland they would only be heard over some windows, and there the system has its own for this.
        let wanted = read_shortcut(keys)
            .map_err(not_good)?
            .filter(|_| !on_wayland());
        if placed.shortcut != wanted {
            let shortcuts = self.app.global_shortcut();
            if let Some(wanted) = wanted {
                let open =
                    |app: &AppHandle,
                     _: &Shortcut,
                     event: tauri_plugin_global_shortcut::ShortcutEvent| {
                        if event.state == ShortcutState::Pressed {
                            windows::toggle_quick(app);
                        }
                    };
                shortcuts
                    .on_shortcut(wanted, open)
                    .map_err(|e| why_not(e.to_string()))?;
            }
            if let Some(old) = std::mem::replace(&mut placed.shortcut, wanted) {
                let _ = shortcuts.unregister(old);
            }
        }
        placed.keys = keys.to_owned();
        Ok(())
    }

    fn place_at_login(&self, wanted: bool) -> ApiResult<()> {
        let mut placed = self.placed();
        if placed.at_login == wanted {
            return Ok(());
        }
        let system = self.app.autolaunch();
        let done = if wanted {
            system.enable()
        } else {
            system.disable()
        };
        done.map_err(|e| failed(ErrorCode::Unsupported, e).field("running.open_at_login"))?;
        placed.at_login = wanted;
        Ok(())
    }

    fn place_tray(&self, wanted: bool, lang: Lang) -> ApiResult<()> {
        let mut placed = self.placed();
        // Whoever already had it on, and is changing another thing, is not stopped by it.
        let known = placed.in_background;
        let refuse = |why: String| {
            if known {
                Ok(())
            } else {
                Err(no_background(why))
            }
        };
        match (&placed.tray, wanted) {
            (None, false) => {}
            (Some(tray), true) if tray.lang() == lang => {}
            // The old icon goes before the new one comes: with both, some systems keep an empty place.
            _ => {
                if wanted && !tray::has_place() {
                    return refuse(tray::NO_PLACE.into());
                }
                self.background.store(false, Ordering::Relaxed);
                let old = placed.tray.take();
                let made = self.in_window_thread(move |app| {
                    drop(old);
                    if wanted {
                        tray::Tray::make(app, lang).map(Some)
                    } else {
                        Ok(None)
                    }
                })?;
                match made {
                    Ok(tray) => placed.tray = tray,
                    Err(why) => return refuse(why),
                }
                self.background
                    .store(placed.tray.is_some(), Ordering::Relaxed);
            }
        }
        placed.in_background = wanted;
        Ok(())
    }

    fn dialog(&self, title: &str) -> FileDialogBuilder<tauri::Wry> {
        let dialog = self.app.dialog().file().set_title(title);
        // Only the main window asks for files.
        match self.app.get_webview_window(MAIN) {
            Some(window) => dialog.set_parent(&window),
            None => dialog,
        }
    }
}

fn no_background(why: String) -> ApiError {
    failed(ErrorCode::Unsupported, why).field("running.keep_in_background")
}

fn not_good(why: String) -> ApiError {
    ApiError::new(ErrorCode::Invalid)
        .field("shortcuts.quick_window")
        .detail(why)
}

/// Why the system does not give a shortcut. Windows and Linux say when another program has it; macOS does not.
fn why_not(why: String) -> ApiError {
    if why.starts_with("HotKey already registered") {
        ApiError::new(ErrorCode::AlreadyExists)
            .field("shortcuts.quick_window")
            .detail(why)
    } else {
        not_good(why)
    }
}

/// Reads a shortcut for the whole computer. `None`: it is turned off.
fn read_shortcut(text: &str) -> Result<Option<Shortcut>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let shortcut: Shortcut = text.parse().map_err(|e| format!("{e}"))?;
    // Otherwise a letter would stop working in every other program.
    let function_key = {
        let name = shortcut.key.to_string();
        name.strip_prefix('F')
            .is_some_and(|n| n.parse::<u8>().is_ok())
    };
    if !function_key
        && !shortcut
            .mods
            .intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER)
    {
        return Err("it needs Ctrl, Alt or Cmd".into());
    }
    if app_shared::is_of_every_program(&shortcut.into_string()) {
        return Err("every program uses these keys".into());
    }
    Ok(Some(shortcut))
}

/// The path that the person chose, with the extension of its kind if they did not write it: GTK does not add it.
fn with_extension(path: PathBuf, kind: FileKind) -> PathBuf {
    let known = kind.extensions();
    let has = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| known.iter().any(|k| k.eq_ignore_ascii_case(e)));
    let Some(first) = known.first().filter(|_| !has) else {
        return path;
    };
    let mut name = path.clone().into_os_string();
    name.push(".");
    name.push(first);
    let named = PathBuf::from(name);
    // The dialog asked about the name that the person wrote, not about this one: nothing is overwritten without asking.
    if named.exists() { path } else { named }
}

/// Whether the program runs from inside the AppImage that is mounted there. The variables of an AppImage are inherited:
/// a terminal that is one gives its own to whatever it starts.
pub fn is_inside(running: &Path, mounted: Option<&OsStr>) -> bool {
    mounted.is_some_and(|m| !m.is_empty() && running.starts_with(m))
}

/// Where the program is. In an AppImage the running file is inside a folder that disappears when it closes.
fn program_path(
    running: Option<PathBuf>,
    appimage: Option<OsString>,
    mounted: Option<OsString>,
) -> Option<PathBuf> {
    let running = running?;
    match appimage {
        Some(image) if is_inside(&running, mounted.as_deref()) => Some(image.into()),
        _ => Some(running),
    }
}

/// Wayland gives the keys only to the window that is in front.
pub fn on_wayland() -> bool {
    cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
}

/// What the person writes in the settings of the system to open the quick window.
fn quick_command(program: &Path) -> String {
    let path = program.to_string_lossy();
    let place = program.parent().and_then(Path::to_str);
    let name = match (place, program.file_name()) {
        // Everything finds what is there by its name alone.
        (Some("/usr/bin" | "/usr/local/bin"), Some(name)) => name.to_string_lossy(),
        _ if path.contains(|c: char| !c.is_alphanumeric() && !"/._-+".contains(c)) => {
            format!("'{}'", path.replace('\'', r"'\''")).into()
        }
        _ => path,
    };
    format!("{name} --quick")
}

fn paths(chosen: Vec<FilePath>) -> Vec<PathBuf> {
    chosen
        .into_iter()
        .filter_map(|p| p.into_path().ok())
        .collect()
}

impl System for Desk {
    fn open_link(&self, url: &str) -> ApiResult<()> {
        tauri_plugin_opener::open_url(url, None::<&str>)
            .map_err(|e| failed(ErrorCode::Unsupported, e))
    }

    fn copy(&self, text: &str) -> ApiResult<()> {
        self.app
            .clipboard()
            .write_text(text)
            .map_err(|e| failed(ErrorCode::Unsupported, e))
    }

    fn show_main(&self, item: Option<&ItemRef>) -> ApiResult<()> {
        windows::show_main(&self.app, item);
        Ok(())
    }

    fn close_quick(&self) -> ApiResult<()> {
        windows::hide_quick(&self.app);
        Ok(())
    }

    fn reveal(&self, path: &Path) -> ApiResult<()> {
        let Err(first) = tauri_plugin_opener::reveal_item_in_dir(path) else {
            return Ok(());
        };
        // Some desktops only know how to open a folder. A file is never opened: that could run it.
        let folder = if path.is_dir() {
            Some(path)
        } else {
            path.parent()
        };
        let opened = folder
            .filter(|f| f.is_dir())
            .map(|f| tauri_plugin_opener::open_path(f, None::<&str>));
        if matches!(opened, Some(Ok(()))) {
            Ok(())
        } else {
            Err(failed(ErrorCode::Unsupported, first))
        }
    }

    fn pick_files(&self, kind: FileKind, several: bool) -> ApiResult<Vec<PathBuf>> {
        let lang = self.lang_now();
        let dialog = self
            .dialog(words::pick(lang, kind))
            .add_filter(words::files(lang, kind), kind.extensions());
        let chosen = if several {
            dialog.blocking_pick_files()
        } else {
            dialog.blocking_pick_file().map(|f| vec![f])
        };
        Ok(paths(chosen.unwrap_or_default()))
    }

    fn pick_folder(&self) -> ApiResult<Option<PathBuf>> {
        let chosen = self
            .dialog(words::pick_folder(self.lang_now()))
            .blocking_pick_folder();
        Ok(paths(chosen.into_iter().collect()).pop())
    }

    fn save_as(&self, suggested: &str, kind: FileKind) -> ApiResult<Option<PathBuf>> {
        let lang = self.lang_now();
        let dialog = self
            .dialog(words::save(lang))
            .add_filter(words::files(lang, kind), kind.extensions());
        let chosen = dialog.set_file_name(suggested).blocking_save_file();
        Ok(paths(chosen.into_iter().collect())
            .pop()
            .map(|p| with_extension(p, kind)))
    }

    fn trash(&self, path: &Path) -> ApiResult<()> {
        #[allow(unused_mut)]
        let mut bin = trash::TrashContext::new();
        #[cfg(target_os = "macos")]
        {
            use trash::macos::{DeleteMethod, TrashContextExtMacos};
            // The other way asks the person for permission to control the Finder.
            bin.set_delete_method(DeleteMethod::NsFileManager);
        }
        bin.delete(path)
            .map_err(|e| failed(ErrorCode::DiskFailed, e))
    }

    fn language(&self) -> Option<String> {
        sys_locale::get_locale()
    }

    fn changed(&self, what: Changed) {
        if what == Changed::Settings
            && let Some(service) = self
                .app
                .try_state::<Program>()
                .and_then(|p| p.open_service().cloned())
        {
            let settings = service.settings();
            windows::follow_look(&self.app, &settings.look);
            if let Err(e) =
                self.place_tray(settings.running.keep_in_background, self.lang(&settings))
            {
                eprintln!("cannot stay in the background: {e}");
            }
        }
        let _ = self.app.emit(CHANGED, &what);
    }

    fn apply(&self, settings: &Settings) -> ApiResult<()> {
        let (old_keys, old_shortcut, old_at_login) = {
            let placed = self.placed();
            (placed.keys.clone(), placed.shortcut, placed.at_login)
        };
        let Running {
            keep_in_background,
            open_at_login,
        } = settings.running;
        let placed = self
            .place_shortcut(&settings.shortcuts.quick_window)
            .and_then(|()| self.place_at_login(open_at_login))
            .and_then(|()| self.place_tray(keep_in_background, self.lang(settings)));
        if placed.is_err() {
            // The settings will not be saved: everything goes back to what they say.
            let _ = self.place_at_login(old_at_login);
            let _ = self.place_shortcut(&old_shortcut.map(|s| s.into_string()).unwrap_or_default());
            self.placed().keys = old_keys;
        }
        placed
    }

    fn try_quick_keys(&self) -> ApiResult<()> {
        let keys = {
            let mut placed = self.placed();
            if placed.shortcut.is_some() {
                return Ok(());
            }
            std::mem::take(&mut placed.keys)
        };
        let tried = self.place_shortcut(&keys);
        self.placed().keys = keys;
        tried
    }

    fn home(&self) -> Option<PathBuf> {
        self.app.path().home_dir().ok()
    }

    #[cfg(feature = "updates")]
    fn updates(&self) -> bool {
        crate::updates::possible(&self.app)
    }

    #[cfg(feature = "updates")]
    fn check_update(&self) -> ApiResult<Option<app_shared::UpdateInfo>> {
        crate::updates::check(&self.app)
    }

    #[cfg(feature = "updates")]
    fn install_update(&self) -> ApiResult<()> {
        crate::updates::install(&self.app)
    }

    fn quick_command(&self) -> Option<String> {
        self.program()
            .filter(|_| on_wayland())
            .map(|program| quick_command(&program))
    }

    fn program(&self) -> Option<PathBuf> {
        program_path(
            std::env::current_exe().ok(),
            std::env::var_os("APPIMAGE"),
            std::env::var_os("APPDIR"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_of_the_quick_window_can_be_copied_as_it_is() {
        let of = |path| quick_command(Path::new(path));
        assert_eq!(of("/usr/bin/larla"), "larla --quick");
        assert_eq!(
            of("/home/ana/Apps/larla_1.0.AppImage"),
            "/home/ana/Apps/larla_1.0.AppImage --quick"
        );
        assert_eq!(
            of("/home/ana/My apps/l'app"),
            r"'/home/ana/My apps/l'\''app' --quick"
        );
    }

    #[test]
    fn reads_the_shortcuts_that_the_settings_can_have() {
        assert!(
            read_shortcut(&Settings::default().shortcuts.quick_window)
                .unwrap()
                .is_some()
        );
        for text in [
            "Alt+Space",
            "Ctrl+Shift+K",
            "CmdOrCtrl+Alt+1",
            "Super+Enter",
            "F9",
            "Shift+F2",
            " Ctrl+J ",
        ] {
            assert!(read_shortcut(text).unwrap().is_some(), "{text}");
        }
        assert_eq!(read_shortcut(""), Ok(None));
        assert_eq!(read_shortcut("   "), Ok(None));
    }

    #[test]
    fn a_shortcut_that_would_break_the_keyboard_is_refused() {
        for text in [
            "K",
            "Space",
            "Enter",
            "Shift+A",
            "Shift+Space",
            "Ctrl",
            "Ctrl+",
            "+",
            "Ctrl+Shift",
            "Ctrl+A+B",
            "Ctrl+ñandú",
            "日本",
            "Ctrl+C",
            "Super+V",
            "CmdOrCtrl+Shift+S",
        ] {
            assert!(read_shortcut(text).is_err(), "{text}");
        }
    }

    #[test]
    fn going_back_reads_the_same_shortcut() {
        for text in [
            "CmdOrCtrl+Shift+Space",
            "Alt+1",
            "F9",
            "Ctrl+Alt+ArrowUp",
            "Super+,",
        ] {
            let shortcut = read_shortcut(text).unwrap().unwrap();
            assert_eq!(
                read_shortcut(&shortcut.into_string()),
                Ok(Some(shortcut)),
                "{text}"
            );
        }
    }

    #[test]
    fn keys_of_another_program_are_told_apart_from_keys_that_are_not_good() {
        // `tests/windows.mjs` looks at what the system really says.
        let taken = why_not("HotKey already registered: HotKey { mods: Modifiers(ALT) }".into());
        assert_eq!(taken.code, ErrorCode::AlreadyExists);
        let other = why_not("RegisterEventHotKey failed for KeyK".into());
        assert_eq!(other.code, ErrorCode::Invalid);
        assert_eq!(taken.field, other.field);
    }

    #[test]
    fn a_saved_file_has_its_extension_and_never_takes_the_place_of_another() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name);
        assert_eq!(
            with_extension(at("notes.md"), FileKind::Markdown),
            at("notes.md")
        );
        assert_eq!(
            with_extension(at("notes.MD"), FileKind::Markdown),
            at("notes.MD")
        );
        assert_eq!(
            with_extension(at("notes"), FileKind::Markdown),
            at("notes.md")
        );
        assert_eq!(with_extension(at("v1.2"), FileKind::Zip), at("v1.2.zip"));
        assert_eq!(
            with_extension(at("photo.jpeg"), FileKind::Picture),
            at("photo.jpeg")
        );
        std::fs::write(at("taken.md"), "mine").unwrap();
        assert_eq!(with_extension(at("taken"), FileKind::Markdown), at("taken"));
    }

    #[test]
    fn an_appimage_is_the_file_that_the_person_has() {
        let some = |t: &str| Some(OsString::from(t));
        let inside = Some(PathBuf::from("/tmp/.mount_gitAbc/usr/bin/larla"));
        let installed = Some(PathBuf::from("/usr/bin/larla"));
        let image = Some(PathBuf::from("/home/ana/larla.AppImage"));
        let at = "/home/ana/larla.AppImage";
        assert_eq!(
            program_path(inside.clone(), some(at), some("/tmp/.mount_gitAbc")),
            image
        );
        assert_eq!(program_path(installed.clone(), None, None), installed);
        // Started from a terminal that is an AppImage itself.
        assert_eq!(
            program_path(
                installed.clone(),
                some("/opt/term.AppImage"),
                some("/tmp/.mount_termXyz")
            ),
            installed
        );
        assert_eq!(
            program_path(installed.clone(), some("/opt/term.AppImage"), some("")),
            installed
        );
        assert_eq!(program_path(None, some(at), some("/tmp")), None);
    }
}
