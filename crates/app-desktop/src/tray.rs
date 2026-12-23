//! The icon beside the clock, while the program stays ready without its window.

use std::panic::{AssertUnwindSafe, catch_unwind};

use app_shared::APP_NAME;
use library_core::Lang;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, include_image};

use crate::{windows, words};

const OPEN: &str = "open";
const QUICK: &str = "quick";
const QUIT: &str = "quit";
pub const NO_PLACE: &str = "this system has no place for icons";

pub struct Tray {
    app: AppHandle,
    icon: TrayIcon,
    lang: Lang,
}

impl Tray {
    pub fn lang(&self) -> Lang {
        self.lang
    }

    /// Call it from the thread of the windows, once [`has_place`] says yes.
    pub fn make(app: &AppHandle, lang: Lang) -> Result<Tray, String> {
        // On Linux the library that draws it may not be installed, and the one that looks for it panics.
        let made = catch_unwind(AssertUnwindSafe(|| build(app, lang)));
        let icon = made.map_err(|_| NO_PLACE)?.map_err(|e| e.to_string())?;
        Ok(Tray {
            app: app.clone(),
            icon,
            lang,
        })
    }
}

/// Whether somebody will show the icon. Windows and macOS always do.
#[cfg(not(target_os = "linux"))]
pub fn has_place() -> bool {
    true
}

/// Whether somebody will show the icon. On Linux it is made without a failure also when the desktop has no place for it,
/// as GNOME without its extension, and then nobody could quit the program from there.
#[cfg(target_os = "linux")]
pub fn has_place() -> bool {
    linux::shows_items().unwrap_or(false) || linux::has_old_tray().unwrap_or(false)
}

#[cfg(target_os = "linux")]
mod linux {
    use std::error::Error;
    use std::time::Duration;

    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::ConnectionExt;
    use zbus::blocking::fdo::DBusProxy;
    use zbus::blocking::{Proxy, connection};

    const WATCHER: &str = "org.kde.StatusNotifierWatcher";
    /// It is asked while the program starts.
    const PATIENCE: Duration = Duration::from_secs(1);

    /// The way of today: KDE, GNOME with its extension, XFCE and most of the others.
    pub fn shows_items() -> Result<bool, Box<dyn Error>> {
        let bus = connection::Builder::session()?
            .method_timeout(PATIENCE)
            .build()?;
        if !DBusProxy::new(&bus)?.name_has_owner(WATCHER.try_into()?)? {
            return Ok(false);
        }
        let watcher = Proxy::new(&bus, WATCHER, "/StatusNotifierWatcher", WATCHER)?;
        // One that does not say it is there for something.
        let shown = watcher.get_property("IsStatusNotifierHostRegistered");
        Ok(shown.unwrap_or(true))
    }

    /// The one of X11, where the icon goes when there is no other. Under Wayland it cannot go there.
    pub fn has_old_tray() -> Result<bool, Box<dyn Error>> {
        if crate::desk::on_wayland() {
            return Ok(false);
        }
        let (screens, screen) = x11rb::connect(None)?;
        let name = format!("_NET_SYSTEM_TRAY_S{screen}");
        let tray = screens.intern_atom(true, name.as_bytes())?.reply()?.atom;
        if tray == x11rb::NONE {
            return Ok(false);
        }
        let owner = screens.get_selection_owner(tray)?.reply()?.owner;
        screens.flush()?;
        Ok(owner != x11rb::NONE)
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        // Tauri keeps another copy: the icon only goes away when that one does.
        let _ = self.app.remove_tray_by_id(self.icon.id());
    }
}

fn build(app: &AppHandle, lang: Lang) -> tauri::Result<TrayIcon> {
    let words = words::tray(lang);
    let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    let menu = Menu::with_items(
        app,
        &[
            &item(OPEN, words.open)?,
            &item(QUICK, words.quick)?,
            &item(QUIT, words.quit)?,
        ],
    )?;
    let tray = TrayIconBuilder::new();
    // macOS paints the shape in the colour of its bar.
    let tray = if cfg!(target_os = "macos") {
        tray.icon_templated(include_image!("icons/tray-macos.png"))
    } else {
        tray.icon(include_image!("icons/32x32.png"))
    };
    tray.tooltip(APP_NAME)
        .menu(&menu)
        // On Windows one click opens the program and the other button the menu; on macOS any click opens the menu.
        .show_menu_on_left_click(!cfg!(windows))
        .on_menu_event(|app, event| match event.id().as_ref() {
            OPEN => windows::show_main(app, None),
            QUICK => windows::show_quick(app),
            QUIT => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if cfg!(windows)
                && let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
            {
                windows::show_main(tray.app_handle(), None);
            }
        })
        .build(app)
}
