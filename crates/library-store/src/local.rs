//! What this computer remembers of a library and nobody else needs: where it is shared and what waits for a decision.
//! It lives inside the hidden folder of Git, so it is neither seen nor sent.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::disk;
use crate::error::Result;

pub(crate) const FILE: &str = "library-local.json";

/// In [`LocalState::undecided`]: it is not known what both started from, so the person always decides.
pub const UNKNOWN: &str = "?";

/// The most versions remembered in [`LocalState::replaced`].
const MAX_REPLACED: usize = 20;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocalState {
    /// Files that two people changed at once, with what both started from (`None`: it did not exist). Until the person
    /// decides, that is what the next synchronization compares with.
    pub undecided: BTreeMap<String, Option<String>>,
    /// Unix seconds of the last time that everything matched.
    pub synced_at: Option<i64>,
    /// The branch of the shared library.
    pub branch: Option<String>,
    /// What there was here each time that the shared library was started again: the items that were in it and are not any
    /// more were deleted then, although no version says so.
    pub replaced: Vec<Replaced>,
    /// Questions to which the person said yes ([`crate::Question`], by their `which`), while the synchronization that
    /// asked them has not ended.
    pub agreed: Vec<String>,
    /// The version that was on its way to the site the last time. If the answer was lost, the others can have it.
    pub sending: Option<String>,
    /// This file was damaged: some items were perhaps waiting, and nobody knows which.
    pub unsure: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replaced {
    /// The last version.
    pub tip: String,
    pub at: i64,
}

impl LocalState {
    /// Only a file that does not exist means that nothing is remembered. If it is damaged it is kept aside, and what was
    /// waiting is asked again: thinking that nothing waited would send texts of this person over those of the others.
    pub fn load(dir: &Path) -> Result<LocalState> {
        let path = dir.join(".git").join(FILE);
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.into()),
        };
        if let Ok(state) = serde_json::from_slice(&bytes) {
            return Ok(state);
        }
        let free = (1..100)
            .map(|n| path.with_extension(format!("json.damaged-{n}")))
            .find(|p| !p.exists());
        if let Some(aside) = free {
            disk::write_whole(&aside, &bytes)?;
        }
        let state = LocalState {
            unsure: true,
            ..Self::default()
        };
        state.save(dir)?;
        Ok(state)
    }

    pub fn save(&self, dir: &Path) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(self)
            .map_err(|e| crate::StoreError::Internal(e.to_string()))?;
        disk::write_whole(&dir.join(".git").join(FILE), &bytes)
    }

    pub fn replace(&mut self, tip: git2::Oid, at: i64) {
        let tip = tip.to_string();
        self.replaced.retain(|r| r.tip != tip);
        self.replaced.push(Replaced { tip, at });
        let extra = self.replaced.len().saturating_sub(MAX_REPLACED);
        self.replaced.drain(..extra);
    }
}
