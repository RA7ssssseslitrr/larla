//! Bringing a backup back. It never takes anything away: it adds what is missing and puts beside what is different.
//!
//! It only writes in a library that lives nowhere else than in this computer. What was in a shared one goes to a library
//! of its own: from there the person takes to the others what they want them to have.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use app_shared::*;
use library_core::manifest::{FORMAT as LIBRARY_FORMAT, MAX_NAME, Manifest};
use library_core::place::is_slug;
use library_store::{Library, raw_files};

use crate::backup::{FORMAT, Kept, LIST, LeftOutList, List, MAX_FILE, PICTURE, SETTINGS, folder};
use crate::contents::{Contents, Files, Plan, pour};
use crate::error::{disk, fail, store};
use crate::home::{Understood, understand};
use crate::libraries::random_id;
use crate::state::Record;
use crate::system::FileKind;
use crate::{Service, backup, lock, look};

/// More than any library of this computer can have.
const NO_LIMIT: u64 = u64::MAX;

/// What came of bringing a library back.
struct Brought {
    library: String,
    plan: Plan,
}

impl Service {
    pub(crate) fn backup_in(&self, password: &str) -> ApiResult<Option<BackupRestored>> {
        let chosen = self.system.pick_files(FileKind::Backup, false)?;
        let Some(path) = chosen.into_iter().next() else {
            return Ok(None);
        };
        if fs::metadata(&path).map_err(disk)?.len() > MAX_FILE {
            return Err(ErrorCode::TooBig.into());
        }
        let mut files = Files::new();
        let mut unread: Vec<(String, &'static str)> = Vec::new();
        for packed in backup::open(&fs::read(&path).map_err(disk)?, password)? {
            match packed.content {
                Ok(bytes) => {
                    files.insert(packed.name, bytes);
                }
                Err(reason) => unread.push((packed.name, reason)),
            }
        }
        let list = files
            .remove(LIST)
            .ok_or_else(|| fail(ErrorCode::BadLibrary, "it is not a backup"))?;
        // A value of a newer version is not a reason to leave the texts there.
        let (list, how): (List, _) = understand(&list);
        if how == Understood::Nothing || list.format == 0 {
            return Err(fail(ErrorCode::BadLibrary, "it is not a backup"));
        }
        if list.format > FORMAT {
            return Err(fail(
                ErrorCode::BadLibrary,
                "it needs a newer version of the program",
            ));
        }
        // Everything is understood before anything is written.
        let mut left_out = LeftOutList::default();
        let mut shelves = self.shelves(list, &mut files, &mut left_out);
        for (path, reason) in unread {
            let inside = |(kept, _): &(Kept, Contents)| {
                let inside = path.strip_prefix(&folder(&kept.id))?;
                Some((kept.name.clone(), inside.to_owned()))
            };
            let (library, path) = shelves
                .iter()
                .find_map(inside)
                .unwrap_or_else(|| (String::new(), path.clone()));
            left_out.add(&library, path, reason);
        }
        shelves.sort_by_key(|(kept, _)| kept.kind != Some(LibraryKind::Personal));

        let mut answer = BackupRestored::default();
        let mut touched = Vec::new();
        for (kept, shelf) in shelves {
            match self.bring_back(&kept, &shelf) {
                Ok(None) => {}
                Ok(Some(Brought { library, plan })) => {
                    answer.added += plan.added;
                    answer.beside += plan.beside;
                    answer.was_shared |= kept.url.is_some();
                    left_out.add_all(&kept.name, plan.left_out);
                    // If it cannot be read now, the list of libraries says it.
                    let _ = self.after_change(&library);
                    if !touched.contains(&library) {
                        touched.push(library);
                    }
                }
                Err(_) => left_out.add(&kept.name, kept.id, "damaged"),
            }
        }
        self.settings_back(&files, &mut left_out);
        self.system.changed(Changed::Libraries);
        for id in touched {
            answer.libraries.push(self.info(&self.record(&id)?));
        }
        answer.left_out = left_out.finish();
        Ok(Some(answer))
    }

    /// Each library of the backup with its files, taken out of `files`.
    fn shelves(
        &self,
        list: List,
        files: &mut Files,
        left_out: &mut LeftOutList,
    ) -> Vec<(Kept, Contents)> {
        let mut own: BTreeMap<String, (Files, Files)> = BTreeMap::new();
        for (path, bytes) in std::mem::take(files) {
            let of = |place: &str| path.strip_prefix(place)?.split_once('/');
            if let Some((id, inside)) = of("libraries/") {
                let (its, _) = own.entry(id.to_owned()).or_default();
                its.insert(inside.to_owned(), bytes);
            } else if let Some((id, inside)) = of("broken/") {
                let (_, broken) = own.entry(id.to_owned()).or_default();
                broken.insert(inside.to_owned(), bytes);
            } else {
                files.insert(path, bytes);
            }
        }
        let mut shelves = Vec::new();
        for mut kept in list.libraries {
            let (its, broken) = own.remove(&kept.id).unwrap_or_default();
            let (mut contents, broken) = (Contents::read(its), Contents::read(broken));
            contents.broken = broken.files;
            contents.problems.extend(broken.problems);
            if let Some(manifest) = &contents.manifest {
                kept.name.clone_from(&manifest.name);
            }
            if kept.name.is_empty() {
                kept.name.clone_from(&kept.id);
            }
            left_out.add_all(&kept.name, std::mem::take(&mut contents.problems));
            shelves.push((kept, contents));
        }
        shelves
    }

    /// Whether a library of the backup can be joined to this one: the two are the same and nobody else sees it. To have
    /// the same identifier is not enough, because whoever knows it can write it in theirs.
    fn is_the_same(&self, record: &Record, kept: &Kept, shelf: &Contents) -> bool {
        if record.is_for_others() {
            return false;
        }
        if kept.kind == Some(LibraryKind::Personal) {
            return record.kind == LibraryKind::Personal;
        }
        record.kind == LibraryKind::Local
            && record.origin == kept.url
            && shelf.manifest.as_ref().is_some_and(|m| {
                self.snapshot(&record.id, false)
                    .is_ok_and(|s| s.manifest.id == m.id)
            })
    }

    fn all_files(&self, id: &str) -> Files {
        let mut raw = raw_files(&self.home.library(id), NO_LIMIT).unwrap_or_default();
        raw.files.extend(raw.shown);
        raw.files
    }

    /// Puts a library of the backup in the one that is here, if there is one where it can be, and in a new one if not.
    /// `None`: there was nothing to bring.
    fn bring_back(&self, kept: &Kept, shelf: &Contents) -> ApiResult<Option<Brought>> {
        let records = lock(&self.records).clone();
        // What was not trusted does not go into something that is.
        let fits = |r: &Record| kept.trusted || !r.trusted;
        let (same, rest): (Vec<Record>, Vec<Record>) = records
            .into_iter()
            .partition(|r| self.is_the_same(r, kept, shelf));
        let (here, not_here): (Vec<Record>, Vec<Record>) = same.into_iter().partition(fits);
        // The library that others share, if the person is in it again: what is there is not brought twice.
        let joined = rest.iter().filter(|r| {
            let url = r.remote.as_ref().map(|r| r.url.as_str());
            url.is_some() && url == kept.url.as_deref()
        });
        let others: Vec<Files> = not_here
            .iter()
            .chain(joined)
            .map(|r| self.all_files(&r.id))
            .collect();
        for record in &here {
            let there = self.all_files(&record.id);
            let poured = self.library(&record.id).and_then(|library| {
                self.pour_in(&library, &record.id, kept, shelf, &there, &others)
            });
            // One where it cannot be written now is not a reason to leave the texts in the backup.
            if let Ok(plan) = poured {
                return Ok(
                    (!plan.is_empty() || !plan.left_out.is_empty()).then(|| Brought {
                        library: record.id.clone(),
                        plan,
                    }),
                );
            }
        }
        if !others.is_empty() && shelf.joining(&Files::new(), &others).is_empty() {
            return Ok(None);
        }
        self.bring_new(kept, shelf, &others).map(Some)
    }

    /// Writes in the library `id` what it needs of `shelf`. What an AI wrote and nobody looked at is marked first: if that
    /// is not possible, nothing is written.
    fn pour_in(
        &self,
        library: &Library,
        id: &str,
        kept: &Kept,
        shelf: &Contents,
        there: &Files,
        others: &[Files],
    ) -> ApiResult<Plan> {
        let mut marked = Ok(());
        let plan = pour(library, &self.writer(), there, |here| {
            let plan = shelf.joining(here, others);
            marked = self.mark_unseen_from_ai(id, &kept.unseen_from_ai, plan.texts());
            if marked.is_ok() {
                plan
            } else {
                Plan::default()
            }
        })?;
        marked.map(|()| plan)
    }

    /// Makes a library of this computer for one of the backup. To be in the shared one again, the person joins it.
    fn bring_new(&self, kept: &Kept, shelf: &Contents, others: &[Files]) -> ApiResult<Brought> {
        let records = lock(&self.records).clone();
        let used: BTreeSet<String> = records.iter().map(|r| self.name_of(&r.id)).collect();
        let known = shelf.manifest.clone();
        let mut manifest = known.unwrap_or_else(|| Manifest {
            format: LIBRARY_FORMAT,
            id: kept.id.clone(),
            name: kept.name.clone(),
            description: String::new(),
            color: String::new(),
        });
        manifest.format = LIBRARY_FORMAT;
        manifest.name = free_name(&manifest.name, &used);
        if !is_slug(&manifest.id) {
            manifest.id = random_id()?;
        }
        let id = format!("lib-{}", random_id()?);
        let dir = self.home.library(&id);
        let made = Library::create(&dir, &manifest, &self.writer())
            .map_err(store)
            .and_then(|library| self.pour_in(&library, &id, kept, shelf, &Files::new(), others))
            .and_then(|plan| {
                self.add_record(Record {
                    id: id.clone(),
                    kind: LibraryKind::Local,
                    trusted: kept.trusted,
                    remote: None,
                    origin: kept.url.clone(),
                    halfway: None,
                    allowed: BTreeSet::new(),
                })?;
                Ok(plan)
            });
        match made {
            Ok(plan) => Ok(Brought { library: id, plan }),
            Err(e) => {
                // It was made just now, and everything it has is in the backup.
                let _ = fs::remove_dir_all(&dir);
                Err(e)
            }
        }
    }

    fn settings_back(&self, files: &Files, left_out: &mut LeftOutList) {
        let Some(bytes) = files.get(SETTINGS) else {
            return;
        };
        let (settings, how) = understand::<Settings>(bytes);
        let picture = files.get(PICTURE).map(Vec::as_slice);
        if how == Understood::Nothing || self.settings_in(settings, picture, left_out).is_err() {
            left_out.add("", SETTINGS, "unreadable");
        }
    }

    /// On a new computer, everything as it was. On one that is in use only the themes that are missing are added.
    fn settings_in(
        &self,
        backup: Settings,
        picture: Option<&[u8]>,
        left_out: &mut LeftOutList,
    ) -> ApiResult<()> {
        let now = self.settings();
        let mut new = look::sound(backup);
        if now.onboarded {
            let mut both = now.clone();
            new.look
                .custom_themes
                .retain(|t| !now.look.custom_themes.iter().any(|h| h.id == t.id));
            both.look.custom_themes.extend(new.look.custom_themes);
            return self.change_settings(both).map(drop);
        }
        // The libraries have other names on this computer, and the doors for AIs are opened by hand each time.
        new.ai = AiAccess::default();
        // Restoring is not a way to go out to the internet.
        new.privacy.offline |= now.privacy.offline;
        if let Some(picture) = picture
            && self.keep_picture(picture).is_err()
        {
            left_out.add("", PICTURE, "unreadable");
        }
        if self.change_settings(new.clone()).is_ok() {
            return Ok(());
        }
        // Another program can have the same shortcut in this computer: the rest is good all the same.
        new.shortcuts = now.shortcuts;
        new.running = now.running;
        self.change_settings(new).map(drop)
    }
}

/// `Work`, or `Work (2)` if there is another one: two with the same name could not be told apart.
fn free_name(name: &str, used: &BTreeSet<String>) -> String {
    let mut free = name.to_owned();
    let mut n = 2;
    while used.contains(&free) {
        let number = format!(" ({n})");
        let start: String = name.chars().take(MAX_NAME - number.len()).collect();
        free = format!("{}{number}", start.trim_end());
        n += 1;
    }
    free
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_libraries_are_told_apart() {
        let used = BTreeSet::from(["Work".to_owned(), "Work (2)".to_owned(), "x".repeat(100)]);
        assert_eq!(free_name("Home", &used), "Home");
        assert_eq!(free_name("Work", &used), "Work (3)");
        let long = free_name(&"x".repeat(100), &used);
        assert!(long.ends_with(" (2)") && long.chars().count() == 100);
    }
}
