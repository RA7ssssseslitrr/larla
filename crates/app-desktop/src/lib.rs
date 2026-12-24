//! The desktop program: two windows, what they need from the system and one door to the service. It decides nothing about
//! libraries: that is in `app-service`.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]

mod arguments;
mod desk;
mod door;
mod program;
mod tray;
#[cfg(feature = "updates")]
mod updates;
mod windows;
mod words;

use std::process::ExitCode;

use arguments::Mode;
use program::Program;
use tauri::{AppHandle, Manager, RunEvent};
use tauri_plugin_window_state::StateFlags;

/// Does what the arguments say, and returns when the program ends.
pub fn start() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let done = match arguments::understand(&arguments) {
        Mode::Connector => connector(),
        Mode::Help => {
            println!("{}", arguments::help(app_shared::APP_NAME));
            Ok(())
        }
        Mode::Version => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        // GTK would only stop with a message for programmers.
        #[cfg(target_os = "linux")]
        Mode::Windows { .. } if !has_screen() => {
            Err("it needs a screen, and there is none here".into())
        }
        Mode::Windows { background, quick } => {
            #[cfg(target_os = "linux")]
            clean_environment(&arguments);
            let done = run(background, quick);
            #[cfg(target_os = "linux")]
            if done.is_err() {
                start_once_more(&arguments);
            }
            done
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{}: {why}", app_shared::APP_NAME);
            ExitCode::FAILURE
        }
    }
}

#[cfg(target_os = "linux")]
fn has_screen() -> bool {
    let said = |name| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    said("DISPLAY") || said("WAYLAND_DISPLAY")
}

/// Two variables have to be right before anything starts, so the program takes its own place with them in order.
#[cfg(target_os = "linux")]
fn clean_environment(arguments: &[std::ffi::OsString]) {
    use std::env::{current_exe, var_os};
    use std::os::unix::process::CommandExt;

    /// In computers without a good driver for the graphics card (virtual machines, some NVIDIA), the usual way of
    /// painting of WebKitGTK leaves the window blank or some seconds behind. The other one works everywhere. With a 0
    /// somebody can still choose the usual one.
    const PAINTER: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";

    let Ok(program) = current_exe() else { return };
    let mut again = std::process::Command::new(&program);
    let mut different = false;
    if var_os(PAINTER).is_none() {
        again.env(PAINTER, "1");
        different = true;
    }
    // With the ones of another program, that one would start with the computer instead of this one.
    if !desk::is_inside(&program, var_os("APPDIR").as_deref()) {
        for inherited in ["APPIMAGE", "APPDIR"] {
            if var_os(inherited).is_some() {
                again.env_remove(inherited);
                different = true;
            }
        }
    }
    if different {
        // It only comes back if it could not be done, and then the program goes on as it was.
        let why = again.args(arguments).exec();
        eprintln!("cannot put the environment in order: {why}");
    }
}

/// The one that was open can be closing right now: it still has the name of the program, and does not answer to it any
/// more. So the whole start is tried once more.
#[cfg(target_os = "linux")]
fn start_once_more(arguments: &[std::ffi::OsString]) {
    use std::os::unix::process::CommandExt;

    const TRIED: &str = "LARLA_STARTED_ONCE_MORE";

    if std::env::var_os(TRIED).is_some() {
        return;
    }
    let Ok(program) = std::env::current_exe() else {
        return;
    };
    std::thread::sleep(std::time::Duration::from_millis(500));
    // It only comes back if it could not be done, and then the first failure is told.
    let _ = std::process::Command::new(program)
        .args(arguments)
        .env(TRIED, "1")
        .exec();
}

/// An AI program started this one to read the libraries: no windows, only the standard input and output.
fn connector() -> Result<(), String> {
    let home = app_service::default_home()
        .ok_or("this computer does not say where programs keep their data")?;
    app_service::serve_connector(&home, sys_locale::get_locale()).map_err(|e| e.to_string())
}

fn run(background: bool, quick: bool) -> Result<(), String> {
    let app = tauri::Builder::default()
        // The first one, so that a second start ends before it touches anything.
        .plugin(tauri_plugin_single_instance::init(|app, arguments, _| {
            started_again(app, &arguments)
        }))
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .with_denylist(&[windows::QUICK])
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg(arguments::BACKGROUND)
                .build(),
        )
        .invoke_handler(tauri::generate_handler![door::order])
        .on_window_event(windows::on_event)
        .setup(move |app| {
            let app = app.handle();
            #[cfg(feature = "updates")]
            if updates::possible(app) {
                app.plugin(updates::plugin())?;
                app.manage(updates::Found::default());
            }
            app.manage(Program::new(app.clone(), app_service::default_home()));
            let program = app.state::<Program>();
            // If the libraries cannot be opened the window says so, and each order tries again.
            let settings = match program.service() {
                Ok(service) => service.settings(),
                Err(e) => {
                    eprintln!("cannot open the libraries: {e}");
                    app_shared::Settings::default()
                }
            };
            // Without an icon beside the clock there has to be a window, or nobody could close the program. When somebody
            // signs in, the place for that icon may still be on its way.
            let stays = program.desk.stays_in_background();
            let waits = settings.running.keep_in_background && !stays;
            windows::make(
                app,
                &settings,
                stays && (background || quick) || waits && background,
            )?;
            if let Some(service) = program.open_service().filter(|_| waits) {
                program.wait_for_tray(service.clone());
            }
            if quick {
                windows::show_quick(app);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .map_err(|e| e.to_string())?;
    app.run(|app, event| match event {
        RunEvent::Exit => app.state::<Program>().close(),
        // A click in the Dock when the window is hidden.
        #[cfg(target_os = "macos")]
        RunEvent::Reopen {
            has_visible_windows: false,
            ..
        } => windows::show_main(app, None),
        _ => {}
    });
    Ok(())
}

/// Somebody opened the program while it was already open.
fn started_again(app: &AppHandle, arguments: &[String]) {
    match arguments::understand(arguments.get(1..).unwrap_or_default()) {
        Mode::Windows { quick: true, .. } => windows::toggle_quick(app),
        _ => windows::show_main(app, None),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    fn read(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn the_installer_has_the_name_of_the_program() {
        let packed = read(include_str!("../tauri.conf.json"));
        assert_eq!(packed["productName"], app_shared::APP_NAME);
        assert_eq!(packed["mainBinaryName"], app_shared::APP_COMMAND);
        assert_eq!(packed["bundle"]["homepage"], app_shared::PROJECT_URL);
        let page = include_str!("../../app-ui/index.html");
        let title = format!("<title>{}</title>", app_shared::APP_NAME);
        assert!(page.contains(&title), "the page has another name");
    }

    #[test]
    fn a_page_can_only_give_orders_and_hear() {
        for (window, text) in [
            ("main", include_str!("../capabilities/main.json")),
            ("quick", include_str!("../capabilities/quick.json")),
        ] {
            let capability = read(text);
            assert_eq!(capability["windows"], json!([window]));
            assert_eq!(
                capability["permissions"],
                json!(["allow-order", "core:event:allow-listen"]),
                "{window}"
            );
            assert_eq!(capability.get("remote"), None, "{window}");
        }
    }

    #[test]
    fn updates_are_signed_and_travel_covered() {
        let updates = read(include_str!("../tauri.updates.conf.json"));
        let updater = &updates["plugins"]["updater"];
        assert_eq!(updater["requireSignedVersion"], true);
        assert!(updater.get("dangerousInsecureTransportProtocol").is_none());
        for address in updater["endpoints"].as_array().unwrap() {
            assert!(
                address.as_str().unwrap().starts_with("https://"),
                "{address}"
            );
        }
    }
}
