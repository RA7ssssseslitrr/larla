//! What happened while nobody was looking. It is kept until the person dismisses it.

use app_shared::*;
use library_core::place::{self, Place};
use library_store::Snapshot;
use sha2::{Digest, Sha256};

use crate::libraries::PERSONAL;
use crate::state::NOTICES;
use crate::{Service, lock};

/// Beyond this the oldest ones go away: the person has stopped reading them.
const MAX_NOTICES: usize = 200;
const MAX_VALUES: usize = 8;
const MAX_VALUE: usize = 300;

/// The same thing has the same one, so it is not said twice.
fn id_of(what: NoticeKind, library: Option<&str>, values: &[String]) -> String {
    let text = serde_json::to_vec(&(what, library, values)).unwrap_or_default();
    let hash = Sha256::digest(&text);
    hash.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// They can be names that others wrote: one line, without hidden letters.
fn clean(value: String) -> String {
    library_core::safety::for_a_list(&value)
        .chars()
        .take(MAX_VALUE)
        .collect()
}

/// The title of the text of a file, or the name of its collection: the last one that could be read.
fn title_of(now: &Snapshot, file: &str) -> Option<String> {
    match place::understand(file)? {
        Place::Text { path, .. } => {
            let texts = &now.items.get(&path)?.texts;
            let text = texts.iter().find(|t| t.file == file)?;
            Some(text.item.meta.title.clone())
        }
        Place::Collection(slug) => Some(now.collections.get(&slug)?.name.clone()),
        _ => None,
    }
}

/// What this window knows goes with what is written: one that could not be written then is still to be read.
fn add_missing(all: &mut Vec<Notice>, mine: &[Notice]) {
    let missing = mine.iter().filter(|n| !all.contains(n)).cloned();
    let missing: Vec<Notice> = missing.collect();
    all.extend(missing);
    let extra = all.len().saturating_sub(MAX_NOTICES);
    all.drain(..extra);
}

/// The same thing, told by an earlier version, that did not say which library it was.
fn is_old_news(old: &Notice, new: &Notice) -> bool {
    old.library.is_none()
        && new.library.is_some()
        && old.what == new.what
        && old.values == new.values
}

impl Service {
    /// Tells the person something the next time they look. It never fails: whoever calls is already in trouble.
    /// `values` are the names, paths or numbers that [`NoticeKind`] says.
    pub fn notice(&self, what: NoticeKind, values: Vec<String>) {
        self.tell(what, None, values);
    }

    /// The same about a library, by its id.
    pub fn notice_of(&self, library: &str, what: NoticeKind, values: Vec<String>) {
        self.tell(what, Some(library.to_owned()), values);
    }

    fn tell(&self, what: NoticeKind, library: Option<String>, values: Vec<String>) {
        let values: Vec<String> = values.into_iter().take(MAX_VALUES).map(clean).collect();
        let new = Notice {
            id: id_of(what, library.as_deref(), &values),
            what,
            library,
            values,
        };
        {
            let mut notices = lock(&self.notices);
            if notices.iter().any(|n| n.id == new.id) {
                return;
            }
            notices.retain(|old| !is_old_news(old, &new));
            notices.push(new.clone());
            self.write_notices(&mut notices, |all| {
                all.retain(|old| !is_old_news(old, &new));
            });
        }
        self.system.changed(Changed::Libraries);
    }

    /// Tells which texts another program left in a way that nobody understands, once each time that the program looks at
    /// them for the first time, and takes back what was mended.
    pub(crate) fn tell_what_broke(&self, id: &str, before: Option<&Snapshot>, now: &Snapshot) {
        let broken = |of: &Snapshot| -> Vec<(String, String)> {
            let is_broken = |why| matches!(why, "unreadable" | "not_text" | "too_big");
            let files = of.problems.iter().filter(|p| is_broken(p.reason));
            files
                .filter_map(|p| Some((title_of(of, &p.path)?, p.path.clone())))
                .collect()
        };
        let all = broken(now);
        self.forget_if(|n| {
            n.what == NoticeKind::NotUnderstood
                && n.library.as_deref() == Some(id)
                && !all
                    .iter()
                    .any(|(_, file)| n.values.last() == Some(&clean(file.clone())))
        });
        let known = before.map(broken).unwrap_or_default();
        for (title, file) in all {
            if !known.iter().any(|(_, f)| *f == file) {
                self.notice_of(id, NoticeKind::NotUnderstood, vec![title, file]);
            }
        }
    }

    /// Whether the keys of the quick window work since the program started: only what puts them in place knows it.
    pub fn quick_keys_work(&self, work: bool) {
        if work {
            self.forget_notices(NoticeKind::QuickKeysDoNotWork);
        } else {
            let keys = self.settings().shortcuts.quick_window;
            self.notice(NoticeKind::QuickKeysDoNotWork, vec![keys]);
        }
    }

    /// Writes what this window knows. If it cannot be done, it is true at least while the program is open.
    fn write_notices(&self, notices: &mut Vec<Notice>, forget: impl FnOnce(&mut Vec<Notice>)) {
        let mine = notices.clone();
        let kept = self.home.change(NOTICES, &mine, |all| {
            forget(all);
            add_missing(all, &mine);
            Ok(())
        });
        if let Ok((all, ())) = kept {
            *notices = all;
        }
    }

    /// They are not true any more.
    pub(crate) fn forget_notices(&self, what: NoticeKind) {
        self.forget_if(|n| n.what == what);
    }

    fn forget_if(&self, is_over: impl Fn(&Notice) -> bool) {
        {
            let mut notices = lock(&self.notices);
            if !notices.iter().any(&is_over) {
                return;
            }
            notices.retain(|n| !is_over(n));
            self.write_notices(&mut notices, |all| all.retain(|n| !is_over(n)));
        }
        self.system.changed(Changed::Libraries);
    }

    pub(crate) fn notices(&self) -> Vec<Notice> {
        let mut notices = lock(&self.notices).clone();
        for old in &mut notices {
            // How an earlier version said that «My library» was empty.
            if old.what == NoticeKind::LibraryClosed
                && old.library.is_none()
                && old.values == [PERSONAL]
            {
                old.what = NoticeKind::LibraryEmptied;
            }
        }
        // It is tried again at each start, so it can be old news.
        if !self.waits_to_be_erased() {
            notices.retain(|n| n.what != NoticeKind::SessionNotErased);
        }
        // Nobody can do anything about a library that is not here any more.
        let is_here = |id: &String| self.record(id).is_ok();
        notices.retain(|n| n.library.as_ref().is_none_or(is_here));
        // Nor about one that opens now. Those of an earlier version do not say which one it is: if it still does not open,
        // this start said it again.
        let does_not_open = |id: &String| self.snapshot(id, false).is_err();
        notices.retain(|n| {
            n.what != NoticeKind::LibraryClosed || n.library.as_ref().is_some_and(does_not_open)
        });
        notices
    }

    /// Dismissing it twice is the same as once: it can be in two windows.
    pub(crate) fn dismiss(&self, id: &str) -> ApiResult<()> {
        let mut notices = lock(&self.notices);
        let mut mine = notices.clone();
        mine.retain(|n| n.id != id);
        let (all, ()) = self.home.change(NOTICES, &mine, |all| {
            all.retain(|n| n.id != id);
            add_missing(all, &mine);
            Ok(())
        })?;
        *notices = all;
        Ok(())
    }
}
