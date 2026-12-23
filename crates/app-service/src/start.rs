//! Opening the program. Nothing here can stop it: what fails is left out, the person is told, and it is tried again the
//! next time.

use std::fs;

use app_shared::*;
use library_core::Lang;
use library_core::manifest::{FORMAT, Manifest};
use library_store::Library;

use crate::error::{disk, store};
use crate::libraries::{COMMUNITY, PERSONAL, random_id};
use crate::records::nothing_in;
use crate::state::Record;
use crate::{Service, lock};

impl Service {
    /// «My library» and the one of the community exist from the first minute, without internet, and every library that
    /// is in its folder is in the list. `damaged`: the list could not be read whole.
    pub(crate) fn first_libraries(&self, damaged: bool) {
        let first = |id: &str, kind, remote| Record {
            id: id.to_owned(),
            kind,
            trusted: true,
            remote,
            origin: None,
            halfway: None,
            allowed: Default::default(),
        };
        // If it fails it does not open, and that is said below.
        let _ = self.prepare_personal();
        self.remember(vec![first(PERSONAL, LibraryKind::Personal, None)]);

        let _ = self.prepare_community();
        let remote = self.community_remote();
        match self.record(COMMUNITY) {
            Ok(r) if r.remote == remote => {}
            Ok(_) => {
                let update = |r: &mut Record| r.remote = remote.clone();
                if self.update_record(COMMUNITY, update).is_err()
                    && let Some(r) = lock(&self.records).iter_mut().find(|r| r.id == COMMUNITY)
                {
                    update(r);
                }
            }
            Err(_) => self.remember(vec![first(COMMUNITY, LibraryKind::Community, remote)]),
        }

        let forgotten = self.forgotten();
        if damaged || !forgotten.is_empty() {
            let values = vec![forgotten.len().to_string()];
            self.remember(forgotten);
            self.notice(NoticeKind::ListDamaged, values);
        }

        let ids: Vec<String> = lock(&self.records).iter().map(|r| r.id.clone()).collect();
        for id in ids {
            // One can be opened and not read: nothing can be written in its folder, for example.
            if self.snapshot(&id, true).is_err() {
                self.notice_of(&id, NoticeKind::LibraryClosed, vec![self.name_of(&id)]);
            }
        }
    }

    /// Makes «My library» if there is nothing in its place. A folder where nothing was written is what is left of a
    /// first start that was cut.
    fn prepare_personal(&self) -> ApiResult<()> {
        let dir = self.home.library(PERSONAL);
        if Library::open(&dir).is_ok() || !nothing_in(&dir) {
            return Ok(());
        }
        let known = self.record(PERSONAL).is_ok();
        if fs::symlink_metadata(&dir).is_ok() {
            self.home.put_folder_aside(PERSONAL).map_err(disk)?;
        }
        let name = match self.system_language() {
            Lang::Es => "Mi biblioteca",
            Lang::PtBr => "Minha biblioteca",
            Lang::Ja => "マイライブラリ",
            Lang::En => "My library",
        };
        let manifest = Manifest {
            format: FORMAT,
            id: random_id()?,
            name: name.into(),
            description: String::new(),
            color: "#3b6fd4".into(),
        };
        Library::create(&dir, &manifest, &self.writer()).map_err(store)?;
        if known {
            // It was already in use, so it is not a first start: something emptied it.
            self.notice_of(PERSONAL, NoticeKind::LibraryEmptied, vec![name.to_owned()]);
        }
        Ok(())
    }
}
