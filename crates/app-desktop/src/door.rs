//! The only thing that a page can ask of the program: `order`. Here it is decided who may ask; what each order does and
//! whether its data is good is decided in `app-service`.

use app_shared::{ApiError, ApiResult, ErrorCode, ORDERS, dispatch};
use serde_json::Value;
use tauri::{Manager, Url, Webview};

use crate::program::Program;
use crate::windows::{MAIN, QUICK};

fn refused(why: &str) -> ApiError {
    ApiError::new(ErrorCode::BadRequest).detail(why)
}

/// The main window gives every order. The quick one, that opens over other programs, only those that read, copy, mark what
/// is used or favorite, or close.
pub fn may(window: &str, order: &str) -> ApiResult<()> {
    let quick = ORDERS
        .iter()
        .find(|(name, _)| *name == order)
        .map(|(_, quick)| *quick);
    match (window, quick) {
        (_, None) => Err(refused("unknown order")),
        (MAIN, Some(_)) | (QUICK, Some(true)) => Ok(()),
        (QUICK, Some(false)) => Err(refused("the quick window cannot give this order")),
        _ => Err(refused("this window cannot give orders")),
    }
}

/// Whether an address is a page of the program. `dev` is the address of `cargo tauri dev`, that only exists there.
pub fn is_ours(address: &Url, dev: Option<&Url>) -> bool {
    // Tauri serves the page like this in each system.
    let (scheme, host) = if cfg!(windows) {
        ("http", "tauri.localhost")
    } else {
        ("tauri", "localhost")
    };
    let packed =
        address.scheme() == scheme && address.host_str() == Some(host) && address.port().is_none();
    packed || dev.is_some_and(|dev| address.origin().is_tuple() && address.origin() == dev.origin())
}

pub fn dev_address(app: &tauri::AppHandle) -> Option<&Url> {
    if tauri::is_dev() {
        app.config().build.dev_url.as_ref()
    } else {
        None
    }
}

#[tauri::command]
pub async fn order(webview: Webview, name: String, data: Value) -> ApiResult<Value> {
    may(webview.label(), &name)?;
    // Orders wait for the disk, the network and the dialogs: never in the thread of the windows.
    let work = tauri::async_runtime::spawn_blocking(move || {
        let app = webview.app_handle();
        // Tauri already looked at where the order comes from; this does not depend on its settings being right.
        let address = webview.url().map_err(|e| refused(&e.to_string()))?;
        if !is_ours(&address, dev_address(app)) {
            return Err(refused("the page is not of the program"));
        }
        let program = app.state::<Program>();
        let _working = program.working();
        dispatch(&*program.service()?, &name, data)
    });
    // A defect in one order must not take the others with it.
    work.await
        .unwrap_or_else(|e| Err(ApiError::new(ErrorCode::Internal).detail(e.to_string())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_main_window_gives_every_order() {
        for (name, _) in ORDERS {
            assert_eq!(may("main", name), Ok(()), "{name}");
        }
    }

    #[test]
    fn the_quick_window_only_reads_copies_and_closes() {
        let allowed: Vec<&str> = ORDERS
            .iter()
            .filter(|(name, _)| may("quick", name).is_ok())
            .map(|(name, _)| *name)
            .collect();
        // Written by hand on purpose: whoever opens one more order to this window has to come here and think.
        assert_eq!(
            allowed,
            [
                "app_info",
                "get_settings",
                "copy_text",
                "show_main",
                "close_quick",
                "get_background",
                "list_libraries",
                "list_items",
                "get_item",
                "set_favorite",
                "mark_used",
                "recent_items",
                "list_collections",
            ]
        );
        for name in [
            "save_settings",
            "delete_item",
            "remove_library",
            "open_link",
            "show_settings_copies",
            "sign_in_with_token",
            "import_confirm",
        ] {
            assert_eq!(
                may("quick", name).unwrap_err().code,
                ErrorCode::BadRequest,
                "{name}"
            );
        }
    }

    #[test]
    fn nobody_else_gives_orders() {
        for window in ["", "Main", "main ", "main-2", "quick2", "other"] {
            for (name, _) in ORDERS {
                assert!(may(window, name).is_err(), "{window} {name}");
            }
        }
        for order in ["", "App_info", "app_info ", "plugin:fs|read", "eval"] {
            assert!(may("main", order).is_err(), "{order}");
        }
    }

    #[test]
    fn only_the_page_of_the_program_is_ours() {
        let ours = |address: &str, dev: Option<&str>| {
            let dev = dev.map(|d| Url::parse(d).unwrap());
            is_ours(&Url::parse(address).unwrap(), dev.as_ref())
        };
        let page = if cfg!(windows) {
            "http://tauri.localhost"
        } else {
            "tauri://localhost"
        };
        for path in [
            "/",
            "/index.html?window=quick",
            "/#/browse?item=a",
            "/?x=https://example.com",
        ] {
            assert!(ours(&format!("{page}{path}"), None), "{path}");
        }
        for other in [
            "https://example.com/",
            "https://tauri.localhost/",
            "http://localhost/",
            "http://tauri.localhost.example.com/",
            "tauri://localhost.example.com/",
            "tauri://example.com/",
            "tauri:localhost",
            "http://tauri.localhost:8080/",
            "http://127.0.0.1:1420/",
            "file:///etc/passwd",
            "data:text/html,hello",
            "about:blank",
            "javascript:alert(1)",
            "blob:tauri://localhost/1",
        ] {
            assert!(!ours(other, None), "{other}");
        }
        assert!(ours(
            "http://127.0.0.1:1420/index.html",
            Some("http://127.0.0.1:1420")
        ));
        assert!(!ours(
            "http://127.0.0.1:1421/",
            Some("http://127.0.0.1:1420")
        ));
        assert!(!ours("data:text/html,x", Some("data:text/html,x")));
    }
}
