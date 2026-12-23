// Without this Windows would open a console behind the program. Pipes still work, and the connector for AIs uses them.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]

fn main() -> std::process::ExitCode {
    app_desktop::start()
}
