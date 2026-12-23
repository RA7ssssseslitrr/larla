//! The libraries of a person on their computer: folders of Markdown files whose every version is kept, and the way they
//! travel to the libraries of others.
//!
//! Git does the remembering and the travelling, but it never touches the disk by itself: this crate reads each file from
//! the repository, checks its path with [`library_core::place`] and writes it. That way a library made to trick Git
//! (links, `..`, reserved names) has nothing to hold on to.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]

mod about;
mod apart;
mod arriving;
mod compare;
mod deleted;
mod disk;
pub mod error;
mod folder;
mod git;
mod history;
mod library;
mod local;
mod merge;
mod names;
mod past;
mod pieces;
mod proposals;
mod questions;
mod raw;
mod remote;
mod repair;
mod review;
mod sync;
mod turn;

pub use about::{AboutSent, NextPage};
pub use apart::add_apart;
pub use deleted::Deleted;
pub use disk::write_whole as write_file;
pub use error::{Result, StoreError};
pub use history::Version;
pub use library::{Draft, Library, Problem, Reason, Snapshot, StoredItem, StoredText, Writer};
pub use merge::{Choice, Conflict, Decision, Side};
pub use proposals::Destination;
pub use questions::Question;
pub use raw::{RawFiles, raw_files};
pub use remote::{Access, RemoteUrl};
pub use repair::Repaired;
pub use review::{ProposedSupport, ProposedText, Reviewed, SupportFile};
pub use sync::{BlockedSecret, SyncOutcome, SyncRequest};
