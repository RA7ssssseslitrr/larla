//! GitHub over HTTPS: signing in, shared repositories, the people in them, proposals and importing from public
//! repositories. Everything here blocks: call it from a thread that may wait.
//!
//! What this crate promises to the rest of the program:
//! - It only talks to `api.github.com`, `github.com` (to sign in) and `raw.githubusercontent.com` (public files), always
//!   over HTTPS. A redirection to any other place is refused, and the secret of the session never goes there.
//! - Every address is built from parts that were checked before ([`RepoName`], [`names`]).
//! - Every wait, every answer and every list has a limit.
//! - What comes back is written by strangers: titles, messages, paths and texts are data to show, never to obey.
//! - The secret of the session does not appear in errors, in `Debug` or in the log.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]

mod account;
pub mod address;
mod client;
pub mod detect;
mod error;
mod http;
pub mod import;
pub mod names;
mod people;
mod proposals;
mod repositories;
mod sign_in;
#[cfg(feature = "testing")]
pub mod testing;
mod time;
mod token;

pub use account::{Account, Organization};
pub use address::{Address, GitAddress, GitHubAddress, Inside};
pub use client::{Clock, GitHub};
pub use error::{ForgeError, Reason, Result};
pub use names::RepoName;
pub use people::{Added, Invitation, InvitationForMe, People, Person};
pub use proposals::{NewProposal, Proposal, ProposalState};
pub use repositories::{NewRepository, Repository, Role, Visibility};
pub use sign_in::{DeviceCode, LOGIN_PAGE, SignIn};
pub use token::{Purpose, Scopes, Secret, Token};
