//! The list of libraries of this computer.

use std::collections::BTreeSet;
use std::fs;
use std::sync::Arc;
use std::time::Duration;

use app_shared::*;
use library_core::ItemPath;
use library_core::manifest::{FORMAT, MAX_DESCRIPTION, MAX_NAME, Manifest, is_color};
use library_core::safety::{for_a_list, hidden};
use library_store::{Library, Reason, Snapshot, StoreError};

use crate::backup::LeftOutList;
use crate::community::only_ready;
use crate::error::{fail, invalid, store};
use crate::state::Record;
use crate::{Service, lock};

pub const PERSONAL: &str = "personal";
pub const COMMUNITY: &str = "community";

/// How long a library is trusted to be as it was, before looking at the disk again.
const LOOK_AGAIN: Duration = Duration::from_secs(2);

/// Random letters for names of folders and identifiers.
pub(crate) fn random_id() -> ApiResult<String> {
    let mut bytes = [0u8; 8];
    getrandom::fill(&mut bytes).map_err(|e| fail(ErrorCode::Internal, e))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn check(draft: &LibraryDraft) -> ApiResult<LibraryDraft> {
    let name = draft.name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME || name.chars().any(char::is_control) {
        return Err(invalid("name"));
    }
    if draft.description.chars().count() > MAX_DESCRIPTION {
        return Err(invalid("description"));
    }
    if !draft.color.is_empty() && !is_color(&draft.color) {
        return Err(invalid("color"));
    }
    Ok(LibraryDraft {
        name: name.into(),
        description: draft.description.trim().into(),
        color: draft.color.clone(),
    })
}

impl Service {
    /// The library, if this person can change it here.
    pub(crate) fn editable(&self, id: &str) -> ApiResult<Arc<Library>> {
        if !can_edit(&self.record(id)?) {
            return Err(ErrorCode::ReadOnlyLibrary.into());
        }
        self.library(id)
    }

    /// What a library has now, noticing what other programs changed in it.
    pub(crate) fn snapshot(&self, id: &str, now: bool) -> ApiResult<Arc<Snapshot>> {
        let library = self.library(id)?;
        // The first orders of the window arrive together.
        let _one = (id == COMMUNITY).then(|| lock(&self.checking));
        let before = {
            let catalog = lock(&self.catalog);
            match catalog.shelves.get(id) {
                Some(s) if !now && s.looked_at.elapsed() < LOOK_AGAIN => {
                    return Ok(s.snapshot.clone());
                }
                Some(s) => Some(s.snapshot.clone()),
                None => None,
            }
        };
        // Without the catalogue in the hand: reading the disk can be slow and others may need it.
        let mut fresh = match library.read(before.as_deref()) {
            Ok(fresh) => fresh,
            Err(e) => self.start_again(id, e)?.read(None).map_err(store)?,
        };
        // What arrives in a synchronization waits among the versions, so they are not moved then: there is another look at
        // the end of it.
        let is_syncing = || lock(&self.syncing).get(id) == Some(&SyncState::Syncing);
        if library.is_the_past_damaged() && !is_syncing() {
            // What there is today is fine. If the rest cannot be put in order now, it can be used all the same.
            let damage = StoreError::Damaged("an older version".into());
            let mended = self.start_again(id, damage).ok();
            if let Some(mended) = mended.and_then(|l| l.read(None).ok()) {
                fresh = mended;
            }
        }
        for file in library.take_beside() {
            let values = vec![fresh.manifest.name.clone(), file];
            self.notice_of(id, NoticeKind::FileKeptBeside, values);
        }
        let is_the_same = |b: &&Arc<Snapshot>| {
            b.head == fresh.head && b.problems == fresh.problems && b.apart == fresh.apart
        };
        if let Some(before) = before.as_ref().filter(is_the_same) {
            if let Some(s) = lock(&self.catalog).shelves.get_mut(id) {
                s.looked_at = std::time::Instant::now();
            }
            return Ok(before.clone());
        }
        self.tell_what_broke(id, before.as_deref(), &fresh);
        // Everything that the program gives comes from here. It takes its time, so only when something changed; and the
        // copy that comes with the program was already chosen when it was built.
        if id == COMMUNITY && library.was_joined() {
            only_ready(&library, &mut fresh);
        }
        let fresh = Arc::new(fresh);
        lock(&self.catalog).put(id, fresh.clone());
        Ok(fresh)
    }

    /// Looks at every library. One that fails does not stop the others: it only shows as empty.
    pub(crate) fn refresh_all(&self) {
        let ids: Vec<String> = lock(&self.records).iter().map(|r| r.id.clone()).collect();
        for id in ids {
            let _ = self.snapshot(&id, false);
        }
    }

    /// Tells the windows what other programs, or an AI, changed in the folders. The shell calls it when the person comes
    /// back to the window.
    pub fn notice_changes(&self) {
        let ids: Vec<String> = lock(&self.records).iter().map(|r| r.id.clone()).collect();
        for id in ids {
            let before = lock(&self.catalog)
                .shelves
                .get(&id)
                .map(|s| s.snapshot.clone());
            let Ok(now) = self.snapshot(&id, true) else {
                continue;
            };
            match before {
                Some(before) if Arc::ptr_eq(&before, &now) => {}
                Some(_) => self.changed(&id),
                // It could not be opened, and now it can.
                None => {
                    self.changed(&id);
                    self.system.changed(Changed::Libraries);
                }
            }
        }
    }

    pub(crate) fn info(&self, record: &Record) -> LibraryInfo {
        let snapshot = self.snapshot(&record.id, false);
        let apart = snapshot.as_ref().map_or(0, |s| match record.remote {
            Some(_) => s.apart.len(),
            // What is in the versions and cannot be used is nowhere else either.
            None => {
                let broken = s.problems.iter().map(|p| &p.path);
                broken.chain(&s.apart).collect::<BTreeSet<_>>().len()
            }
        });
        let (name, description, color, items) = match &snapshot {
            Ok(s) => (
                s.manifest.name.clone(),
                hidden::remove(&s.manifest.description),
                s.manifest.color.clone(),
                s.items.len(),
            ),
            Err(_) => (self.name_of(&record.id), String::new(), String::new(), 0),
        };
        let (sync, unsent) = match snapshot {
            Ok(_) => self.sync_state(record),
            // The field tells it apart from not having been able to synchronize: here there is nothing to open.
            Err(error) => {
                let error = error.field("folder");
                (SyncState::Failed { error }, 0)
            }
        };
        let folder = || record.remote.as_ref().map_or(&record.id, |r| &r.repo);
        let name = Some(for_a_list(&name)).filter(|n| !n.is_empty());
        LibraryInfo {
            id: record.id.clone(),
            name: name.unwrap_or_else(|| folder().clone()),
            description,
            kind: record.kind,
            color,
            items: items as u32,
            can_edit: can_edit(record),
            remote: record.remote.as_ref().map(|r| RemoteInfo {
                url: r.url.clone(),
                host: r.host.clone(),
                owner: r.owner.clone(),
                repo: r.repo.clone(),
                visibility: r.visibility,
                role: r.role,
                whole_organization: r.whole_organization,
            }),
            sync,
            trusted: record.trusted,
            unsent,
            shut: record.remote.as_ref().is_some_and(|r| r.shut),
            apart: apart as u32,
        }
    }

    pub(crate) fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        let records = lock(&self.records).clone();
        Ok(records.iter().map(|r| self.info(r)).collect())
    }

    pub(crate) fn new_library(&self, draft: LibraryDraft) -> ApiResult<LibraryInfo> {
        let draft = check(&draft)?;
        let id = format!("lib-{}", random_id()?);
        let manifest = Manifest {
            format: FORMAT,
            id: random_id()?,
            name: draft.name,
            description: draft.description,
            color: draft.color,
        };
        let dir = self.home.library(&id);
        Library::create(&dir, &manifest, &self.writer()).map_err(store)?;
        let record = Record {
            id,
            kind: LibraryKind::Local,
            trusted: true,
            remote: None,
            origin: None,
            halfway: None,
            allowed: Default::default(),
        };
        if let Err(e) = self.add_record(record.clone()) {
            // It was made just now and has nothing. Left there, it would come back as one that the list lost.
            let _ = fs::remove_dir_all(&dir);
            return Err(e);
        }
        self.system.changed(Changed::Libraries);
        Ok(self.info(&record))
    }

    pub(crate) fn rename_library(&self, id: &str, draft: LibraryDraft) -> ApiResult<LibraryInfo> {
        let draft = check(&draft)?;
        let library = self.editable(id)?;
        let mut manifest = self.snapshot(id, true)?.manifest.clone();
        manifest.name = draft.name;
        manifest.description = draft.description;
        manifest.color = draft.color;
        library
            .edit(&self.writer(), Reason::Edited, |d| {
                d.put_manifest(&manifest)
            })
            .map_err(store)?;
        self.snapshot(id, true)?;
        self.system.changed(Changed::Libraries);
        Ok(self.info(&self.record(id)?))
    }

    pub(crate) fn take_away_library(&self, id: &str) -> ApiResult<()> {
        let record = self.record(id)?;
        if matches!(record.kind, LibraryKind::Personal | LibraryKind::Community) {
            return Err(ErrorCode::NotAllowed.into());
        }
        let open = lock(&self.open).remove(id);
        if let Some(library) = open {
            library.close();
        }
        let dir = self.home.library(id);
        // One that does not open because its folder is gone can be taken away too.
        if fs::symlink_metadata(&dir).is_ok() {
            self.system.trash(&dir)?;
        }
        lock(&self.catalog).remove(id);
        self.change_records(|all| {
            all.retain(|r| r.id != id);
            Ok(())
        })?;
        let here = format!("{id}/");
        self.change_activity(|a| {
            a.favorites.retain(|k| !k.starts_with(&here));
            a.used.retain(|k, _| !k.starts_with(&here));
        })?;
        self.system.changed(Changed::Libraries);
        Ok(())
    }

    pub(crate) fn trust(&self, id: &str, trusted: bool) -> ApiResult<LibraryInfo> {
        self.update_record(id, |r| {
            r.trusted = trusted || matches!(r.kind, LibraryKind::Personal)
        })?;
        self.system.changed(Changed::Libraries);
        Ok(self.info(&self.record(id)?))
    }

    pub(crate) fn problems_of(&self, id: &str) -> ApiResult<Vec<SkippedFile>> {
        let mut all = LeftOutList::default();
        all.add_all(id, self.snapshot(id, false)?.problems.clone());
        Ok(all.finish().into_iter().map(|one| one.file).collect())
    }

    pub(crate) fn reveal(&self, id: &str, item: Option<&ItemPath>) -> ApiResult<()> {
        let library = self.library(id)?;
        let path = match item {
            // Showing a file of it opens the folder. Showing the folder would open the one where all the libraries are.
            None => Some(library.dir().join("library.yaml"))
                .filter(|file| file.exists())
                .unwrap_or_else(|| library.dir().to_path_buf()),
            Some(path) => {
                let snapshot = self.snapshot(id, false)?;
                let stored = snapshot.items.get(path).ok_or(ErrorCode::NotFound)?;
                library
                    .path_of(&stored.best(None).file)
                    .ok_or(ErrorCode::NotFound)?
            }
        };
        self.system.reveal(&path)
    }
}

/// Whether this person can change the library here. In a shared one it depends on what they can do there: a change that
/// could never be sent would only confuse.
pub(crate) fn can_edit(record: &Record) -> bool {
    match record.kind {
        LibraryKind::Personal | LibraryKind::Local => true,
        LibraryKind::Community => false,
        LibraryKind::Shared => record
            .remote
            .as_ref()
            .is_some_and(|r| r.role.is_some_and(|role| role >= Role::Write)),
    }
}
