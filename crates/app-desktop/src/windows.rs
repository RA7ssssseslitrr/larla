//! The two windows. They are made at the start and hidden or shown from then on, so that the quick one opens at once.

use app_shared::{APP_NAME, ColorMode, ItemRef, Look, Settings};
use tauri::utils::config::Color;
use tauri::webview::{NewWindowResponse, PermissionResponse};
use tauri::{
    AppHandle, LogicalSize, Manager, Monitor, PhysicalPosition, PhysicalSize, Theme, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, Window, WindowEvent, Wry,
};

use crate::door::{dev_address, is_ours};
use crate::program::Program;

pub const MAIN: &str = "main";
pub const QUICK: &str = "quick";

const QUICK_SIZE: (f64, f64) = (680.0, 460.0);
/// The backgrounds of the default theme, for the moment before the interface paints its own.
const LIGHT: Color = Color(0xec, 0xee, 0xf2, 0xff);
const DARK: Color = Color(0x14, 0x15, 0x18, 0xff);

/// What both windows forbid: a page can only be the one of the program and cannot bring or open anything.
fn window<'a>(
    app: &'a AppHandle,
    label: &str,
    page: &str,
) -> WebviewWindowBuilder<'a, Wry, AppHandle> {
    let dev = dev_address(app).cloned();
    let window = WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()));
    #[cfg(debug_assertions)]
    let window = window.initialization_script(include_str!("problems.js"));
    window
        .title(APP_NAME)
        .visible(false)
        .on_navigation(move |address| is_ours(address, dev.as_ref()))
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_download(|_, _| false)
        .on_permission_request(|_, _| PermissionResponse::Deny)
        // On Windows the webview is a browser: without this, F5 would throw away what is being written, and it would
        // remember what people type to suggest it later.
        .browser_accelerator_keys(cfg!(debug_assertions))
        .general_autofill_enabled(false)
}

/// Makes both windows. `hidden`: the program stays ready beside the clock.
pub fn make(app: &AppHandle, settings: &Settings, hidden: bool) -> tauri::Result<()> {
    window(app, MAIN, "index.html")
        .inner_size(1180.0, 760.0)
        .min_inner_size(900.0, 600.0)
        .center()
        .prevent_overflow()
        .build()?;
    window(app, QUICK, "index.html?window=quick")
        .inner_size(QUICK_SIZE.0, QUICK_SIZE.1)
        .decorations(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .build()?;
    follow_look(app, &settings.look);
    if !hidden {
        show_main(app, None);
    }
    Ok(())
}

/// The frame of the windows and what is behind the page follow the light or dark that the person chose.
pub fn follow_look(app: &AppHandle, look: &Look) {
    app.set_theme(match look.mode {
        ColorMode::System => None,
        ColorMode::Light => Some(Theme::Light),
        ColorMode::Dark => Some(Theme::Dark),
    });
    for window in app.webview_windows().values() {
        paint(window, look);
    }
}

fn paint(window: &WebviewWindow, look: &Look) {
    let dark = match look.mode {
        ColorMode::System => window.theme().is_ok_and(|t| t == Theme::Dark),
        mode => mode == ColorMode::Dark,
    };
    let _ = window.set_background_color(Some(ground(look, dark)));
}

/// The colour behind everything. The interface knows the themes that come with the program; here the default is enough.
fn ground(look: &Look, dark: bool) -> Color {
    let own = look.custom_themes.iter().find(|t| t.id == look.theme);
    own.map(|t| if dark { &t.dark } else { &t.light })
        .and_then(|palette| palette.ground.parse().ok())
        .unwrap_or(if dark { DARK } else { LIGHT })
}

/// Brings the main window forward, at an item if there is one.
pub fn show_main(app: &AppHandle, item: Option<&ItemRef>) {
    let Some(window) = app.get_webview_window(MAIN) else {
        return;
    };
    if let Some(item) = item {
        // JSON is also how JavaScript writes a text, so the address cannot be anything else than a text.
        let _ = window.eval(format!(
            "window.location.hash = {}",
            serde_json::Value::String(address_of(item))
        ));
    }
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
}

/// The main window, if the person has none in front.
pub fn show_if_hidden(app: &AppHandle) {
    let shown = |w: WebviewWindow| w.is_visible().unwrap_or(false);
    if !app.get_webview_window(MAIN).is_some_and(shown) {
        show_main(app, None);
    }
}

/// The address of an item inside the interface: `Route::item` of `crates/app-ui/src/nav.rs`.
fn address_of(item: &ItemRef) -> String {
    let place = format!(
        "{}/{}/{}",
        encode(&item.library),
        item.path.kind.folder(),
        encode(&item.path.slug)
    );
    format!("#/browse?item={}", encode(&place))
}

fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub fn show_quick(app: &AppHandle) {
    let Some(window) = app.get_webview_window(QUICK) else {
        return;
    };
    if let Some(screen) = active_screen(app) {
        let area = screen.work_area();
        let size = LogicalSize::new(QUICK_SIZE.0, QUICK_SIZE.1).to_physical(screen.scale_factor());
        let _ = window.set_position(middle(area.position, area.size, size));
    }
    let _ = window.show();
    let _ = window.set_focus();
}

/// The shortcut that opens it also closes it.
pub fn toggle_quick(app: &AppHandle) {
    let open = app
        .get_webview_window(QUICK)
        .is_some_and(|w| w.is_visible().unwrap_or(false));
    if open {
        hide_quick(app);
    } else if !app.state::<Program>().desk.quick_left_just_now() {
        show_quick(app);
    }
}

pub fn hide_quick(app: &AppHandle) {
    let Some(window) = app.get_webview_window(QUICK) else {
        return;
    };
    let _ = window.hide();
    // On macOS the keyboard belongs to a program, not to a window: only hiding the program gives it back to the one
    // where the person was writing.
    #[cfg(target_os = "macos")]
    if !app
        .get_webview_window(MAIN)
        .is_some_and(|w| w.is_visible().unwrap_or(false))
    {
        let _ = app.hide();
    }
}

/// Where the mouse is: with several screens, the person is looking at that one.
fn active_screen(app: &AppHandle) -> Option<Monitor> {
    let mouse = app.cursor_position().ok();
    mouse
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten())
}

fn middle(
    at: PhysicalPosition<i32>,
    area: PhysicalSize<u32>,
    size: PhysicalSize<u32>,
) -> PhysicalPosition<i32> {
    // Something bigger than the screen starts where the screen starts.
    let half = |area: u32, size: u32| i32::try_from(area.saturating_sub(size) / 2).unwrap_or(0);
    PhysicalPosition::new(
        at.x + half(area.width, size.width),
        at.y + half(area.height, size.height),
    )
}

/// Everything that happens to the windows. It runs in their thread: nothing here may wait.
pub fn on_event(window: &Window, event: &WindowEvent) {
    let app = window.app_handle();
    let program = app.state::<Program>();
    match (window.label(), event) {
        (MAIN, WindowEvent::CloseRequested { api, .. }) => {
            if program.desk.stays_in_background() {
                api.prevent_close();
                let _ = window.hide();
            } else {
                // The window goes away with the program and not before: its size and its place are written down then.
                api.prevent_close();
                let _ = window.hide();
                // The quick window is only hidden: without this it would keep the program alive.
                app.exit(0);
            }
        }
        (MAIN, WindowEvent::Focused(true)) => program.notice_changes(),
        (QUICK, WindowEvent::CloseRequested { api, .. }) => {
            api.prevent_close();
            hide_quick(app);
        }
        // Some systems announce that a window is without the keyboard while it is opening: that is not leaving it.
        (QUICK, WindowEvent::Focused(focused)) => {
            if program.desk.quick_lost_focus(*focused) {
                hide_quick(app);
            }
        }
        (label, WindowEvent::ThemeChanged(_)) => {
            if let (Some(service), Some(window)) =
                (program.open_service(), app.get_webview_window(label))
            {
                paint(&window, &service.settings().look);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use app_shared::{Palette, Theme as Colors};
    use library_core::{ItemKind, ItemPath};

    use super::*;

    #[test]
    fn an_item_has_the_address_that_the_interface_understands() {
        let item = |library: &str, slug: &str| ItemRef {
            library: library.into(),
            path: ItemPath {
                kind: ItemKind::Prompt,
                slug: slug.into(),
            },
        };
        assert_eq!(
            address_of(&item("personal", "meeting-notes")),
            "#/browse?item=personal%2Fprompts%2Fmeeting-notes"
        );
        // What a page could give to get out of the text: everything ends as plain letters.
        let nasty = address_of(&item("a\"+alert(1)+\"</script>\n\u{2028}", "ñ/../\\"));
        assert!(
            nasty
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"#/?=%-_.".contains(&b)),
            "{nasty}"
        );
        assert!(
            nasty.contains("%2522") && nasty.contains("%25C3%25B1"),
            "encoded twice, as nav.rs does: {nasty}"
        );
    }

    #[test]
    fn the_quick_window_opens_in_the_middle_of_its_screen() {
        let middle = |x, y, width, height, w, h| {
            let p = middle(
                PhysicalPosition::new(x, y),
                PhysicalSize::new(width, height),
                PhysicalSize::new(w, h),
            );
            (p.x, p.y)
        };
        assert_eq!(middle(0, 0, 1920, 1080, 680, 460), (620, 310));
        assert_eq!(
            middle(-2560, 200, 2560, 1440, 1360, 920),
            (-1960, 460),
            "a screen to the left, at double size"
        );
        assert_eq!(
            middle(0, 25, 640, 400, 680, 460),
            (0, 25),
            "bigger than the screen"
        );
        assert_eq!(middle(0, 0, u32::MAX, u32::MAX, 0, 0), (i32::MAX, i32::MAX));
    }

    #[test]
    fn what_is_behind_the_page_is_never_a_surprise() {
        let mut look = Look::default();
        assert_eq!(ground(&look, false), LIGHT);
        assert_eq!(ground(&look, true), DARK);
        let palette = |ground: &str| Palette {
            ground: ground.into(),
            surface: "#ffffff".into(),
            raised: "#ffffff".into(),
            line: "#cccccc".into(),
            text: "#000000".into(),
            muted: "#555555".into(),
            accent: "#0000ff".into(),
            on_accent: "#ffffff".into(),
            good: "#00aa00".into(),
            warn: "#aa7700".into(),
            bad: "#aa0000".into(),
        };
        look.custom_themes.push(Colors {
            id: "mine".into(),
            name: "Mine".into(),
            light: palette("#fff8e7"),
            dark: palette("nonsense"),
        });
        assert_eq!(ground(&look, false), LIGHT, "it is not the one in use");
        look.theme = "mine".into();
        assert_eq!(ground(&look, false), Color(0xff, 0xf8, 0xe7, 0xff));
        assert_eq!(ground(&look, true), DARK);
    }
}
