//! The rules of a library of prompts, skills, agents, processes and guides.
//!
//! This crate never touches the disk or the network. The program, the connector for AIs, the command line and the
//! interface (compiled to WebAssembly) all share it, so an item means the same thing everywhere.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]

pub mod categories;
pub mod checks;
pub mod diff;
pub mod file;
pub mod fingerprint;
pub mod item;
pub mod manifest;
pub mod markdown;
pub mod permissions;
pub mod place;
pub mod process;
pub mod rules;
pub mod safety;
pub mod search;
pub mod skill;
pub mod text;

pub use item::*;
