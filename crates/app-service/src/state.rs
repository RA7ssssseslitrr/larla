//! What the program remembers apart from the libraries: small JSON files in its data folder.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use app_shared::{Account, ItemRef, LibraryKind, Role, Visibility};
use library_core::{ItemPath, Lang};
use library_forge::RepoName;
use serde::{Deserialize, Serialize};

pub use crate::home::{Home, Understood};
pub use crate::left_behind::Halfway;

pub const SETTINGS: &str = "settings.json";
pub const LIBRARIES: &str = "libraries.json";
pub const ACTIVITY: &str = "activity.json";
pub const INSTALLED: &str = "installed.json";
pub const ACCOUNT: &str = "account.json";
pub const COMMUNITY: &str = "community.json";
pub const NOTICES: &str = "notices.json";

/// A library that this computer knows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    /// The name of its folder: made here, never taken from the library itself.
    pub id: String,
    pub kind: LibraryKind,
    #[serde(default)]
    pub trusted: bool,
    #[serde(default)]
    pub remote: Option<Remote>,
    /// The address where it was shared before, if it is not any more: what others wrote there is still in it.
    #[serde(default)]
    pub origin: Option<String>,
    /// Its first sharing was cut: it may be at the site or not.
    #[serde(default)]
    pub halfway: Option<Halfway>,
    /// Keys that the person said are an example, and texts of an AI that can leave as they are.
    #[serde(default)]
    pub allowed: BTreeSet<String>,
}

impl Record {
    /// What is written in it goes to other people, now or as soon as it is known where it is.
    pub fn is_for_others(&self) -> bool {
        self.remote.is_some() || self.halfway.is_some()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Remote {
    /// Address for people: `https://github.com/owner/repo`.
    pub url: String,
    pub host: String,
    pub owner: String,
    pub repo: String,
    #[serde(default)]
    pub visibility: Option<Visibility>,
    #[serde(default)]
    pub role: Option<Role>,
    /// The number of the repository on GitHub, to notice that at that address there is now another one.
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub whole_organization: bool,
    /// It did not open the last time: see [`crate::door`].
    #[serde(default)]
    pub shut: bool,
    /// The account with which it did not open. With another one it can open. `None`: nobody was signed in.
    #[serde(default)]
    pub shut_to: Option<String>,
}

impl Remote {
    /// The repository on GitHub; `None` if it is at another site.
    pub fn repo(&self) -> Option<RepoName> {
        (self.host == "github.com")
            .then(|| RepoName::new(&self.owner, &self.repo).ok())
            .flatten()
    }

    /// Whether it did not open to whoever is here now. After signing out, what the last account found is what is known.
    pub fn is_shut_to(&self, who: Option<&Account>) -> bool {
        let is_them = |me: &Account| {
            let to = self.shut_to.as_deref();
            to.is_some_and(|to| to.eq_ignore_ascii_case(&me.login))
        };
        self.shut && who.is_none_or(is_them)
    }
}

/// What the person did, only on this computer. It can be forgotten whole.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Activity {
    /// `<library>/<folder>/<slug>`.
    pub favorites: BTreeSet<String>,
    pub used: BTreeMap<String, Used>,
    /// What was written in each blank the last time, by the name of the blank.
    pub blanks: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Used {
    pub times: u32,
    pub last: i64,
}

/// An item installed in an AI program.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Installed {
    pub item: ItemRef,
    pub lang: Lang,
    pub tool: String,
    pub title: String,
    /// The file or folder that was written.
    pub path: PathBuf,
    /// The hash of the item it was made from.
    pub source: String,
    /// Each file with the hash of what was written, to know if somebody changed it later.
    pub files: BTreeMap<String, String>,
}

pub fn key(library: &str, path: &ItemPath) -> String {
    format!("{library}/{path}")
}

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
