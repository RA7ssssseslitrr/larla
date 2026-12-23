//! The only door between the interface and the program: a closed list of orders and the data they carry.
//!
//! The interface (WebAssembly) and the program (native) compile this same crate, so an order cannot mean two things.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]

pub mod api;
pub mod error;
pub mod settings;
pub mod types;

pub use api::*;
pub use error::*;
pub use settings::*;
pub use types::*;

/// The name people see. It is also in `crates/app-desktop/tauri.conf.json` and in `crates/app-ui/index.html`.
pub const APP_NAME: &str = "Larla";

/// The same name where a computer reads it: the command, the folder of the data and the settings of other programs.
/// Changing it leaves everybody without their settings.
pub const APP_COMMAND: &str = "larla";

/// Where the source code and the releases live.
pub const PROJECT_URL: &str = "https://github.com/RA7ssssseslitrr/larla";

/// The public repository of the community library. `None` until it exists: the copy inside the installer is used.
pub const COMMUNITY_URL: Option<&str> = None;

/// Public identifier of the program on GitHub (an OAuth App with device flow; it is not a secret). `None` until the
/// owner registers it: then people sign in with a token they create themselves.
pub const GITHUB_CLIENT_ID: Option<&str> = None;

/// Where a person takes away the permission that they gave to a program on GitHub, after signing out: the program cannot
/// do it, because it has no secret of its own.
pub const GITHUB_APPS_PAGE: &str = "https://github.com/settings/applications";

/// Where a person deletes on GitHub a token that they made by hand.
pub const GITHUB_TOKENS_PAGE: &str = "https://github.com/settings/tokens";
