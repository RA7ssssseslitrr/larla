//! The door through which an AI reads the libraries of the person, and writes in the one they chose. It speaks MCP by
//! the standard input and output: no port is opened.
//!
//! The person decides in the program which libraries are open, and it is looked at again each time. What the libraries
//! say goes to the AI as data, apart from our own words, because it was written by people who may be strangers.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]
// Only the protocol goes there: a stray line would end the conversation.
#![deny(clippy::print_stdout)]

use std::io;
use std::sync::Arc;

mod answers;
mod args;
mod server;
mod shelf;
#[cfg(test)]
mod tests;
mod tools;
mod words;
mod work;

pub use shelf::*;

#[cfg(test)]
extern crate self as library_mcp;

/// Attends an AI until it closes the connection.
pub fn serve_stdio<S: Shelf>(shelf: Arc<S>, version: &str) -> io::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let (read, write) = (tokio::io::stdin(), tokio::io::stdout());
    let ended = runtime.block_on(server::attend(shelf, version, read, write));
    // An order that is still waiting for the disk does not keep the program alive once nobody listens.
    runtime.shutdown_background();
    ended
}
