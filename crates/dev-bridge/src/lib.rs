//! The real program behind a web server of this computer. See `README.md`.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]

pub mod github;
pub mod server;
pub mod stage;
