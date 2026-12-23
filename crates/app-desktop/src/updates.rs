//! New versions of the program, with the official updater of Tauri. It is behind the `updates` feature until the owner
//! of the project has a key to sign the releases: `crates/app-desktop/README.md` says how to turn it on.
//!
//! Nothing here runs by itself: the service calls it when the interface gives the order, never without connection.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use app_shared::{ApiError, ApiResult, ErrorCode, UpdateInfo};
use tauri::plugin::TauriPlugin;
use tauri::utils::config::BundleType;
use tauri::utils::platform::bundle_type;
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_updater::{Config, Error, Update, UpdaterExt};

use crate::program::Program;

/// For the question. The download takes as long as it needs.
const PATIENCE: Duration = Duration::from_secs(20);

/// The version that the person saw: that one is installed, not another that came out meanwhile. Closing the program
/// forgets it, and then the newest one is installed.
#[derive(Default)]
pub struct Found(Mutex<Option<Update>>);

pub fn plugin() -> TauriPlugin<Wry, Config> {
    tauri_plugin_updater::Builder::new().build()
}

/// Whether this copy of the program was made with a key to check who signed the new versions.
pub fn possible(app: &AppHandle) -> bool {
    let settings = app.config().plugins.0.get("updater");
    let key = settings.and_then(|s| s.get("pubkey")?.as_str());
    key.is_some_and(|k| !k.trim().is_empty())
}

fn failed(e: Error) -> ApiError {
    let code = match &e {
        Error::Reqwest(_) | Error::Network(_) => ErrorCode::NoConnection,
        _ => ErrorCode::RemoteFailed,
    };
    ApiError::new(code).detail(e.to_string())
}

/// Asks the page of the releases if there is a newer version. It waits for the network: not from the window thread.
pub fn check(app: &AppHandle) -> ApiResult<Option<UpdateInfo>> {
    if !possible(app) {
        return Err(ErrorCode::Unsupported.into());
    }
    let closing = app.clone();
    let updater = app
        .updater_builder()
        .timeout(PATIENCE)
        // On Windows the installer ends the program by itself.
        .on_before_exit(move || closing.state::<Program>().close())
        .build()
        .map_err(failed)?;
    let update = tauri::async_runtime::block_on(updater.check()).map_err(failed)?;
    let info = update.as_ref().map(|u| UpdateInfo {
        version: u.version.clone(),
        notes: u.body.clone().unwrap_or_default(),
        by_hand: by_hand(),
    });
    *found(app) = update;
    Ok(info)
}

/// On Linux the packages of the system belong to whoever is in charge of the computer, and putting one in place asks for a
/// password: the person downloads it, as the first time. An AppImage is a file of the person, like the program elsewhere.
fn by_hand() -> bool {
    cfg!(target_os = "linux") && !matches!(bundle_type(), Some(BundleType::AppImage))
}

/// Downloads the version that `check` found, checks who signed it, puts it in place and starts it.
pub fn install(app: &AppHandle) -> ApiResult<()> {
    if !possible(app) || by_hand() {
        return Err(ErrorCode::Unsupported.into());
    }
    // The interface remembers until the next day what was found, also if the program was closed meanwhile.
    let known = found(app).is_some();
    if !known {
        check(app)?;
    }
    // It stays there: if the download fails, the person can try again.
    let mut update = found(app).clone().ok_or(ErrorCode::NotFound)?;
    update.timeout = None;
    let download = update.download_and_install(|_, _| {}, || {});
    tauri::async_runtime::block_on(download).map_err(failed)?;
    app.request_restart();
    Ok(())
}

fn found(app: &AppHandle) -> std::sync::MutexGuard<'_, Option<Update>> {
    let found = app.state::<Found>().inner();
    found.0.lock().unwrap_or_else(PoisonError::into_inner)
}
