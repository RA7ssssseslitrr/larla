//! Reading, writing and using items.

use std::collections::HashSet;
use std::sync::Arc;

use app_shared::*;
use library_core::checks::{self, Severity};
use library_core::place::{self, Place};
use library_core::{
    BasedOn, ItemPath, ItemText, Lang, diff, fingerprint, markdown, safety, skill, text,
};
use library_store::{Draft, Library, Reason, StoreError, StoredItem, StoredText, Version};

use crate::by_ai::by_ai;
use crate::catalog::title_to_show;
use crate::error::{fail, invalid, store};
use crate::libraries::COMMUNITY;
use crate::state::{ACTIVITY, Activity, Installed, Record, key, now};
use crate::support::is_warning;
use crate::{Service, known_place, libraries, lock, support};

/// How many blanks are remembered, and how long each can be.
const MAX_BLANKS: usize = 500;
const MAX_BLANK_VALUE: usize = 2_000;

pub(crate) fn text_of(draft: ItemDraft) -> ItemText {
    ItemText {
        lang: draft.lang,
        meta: draft.meta,
        body: draft.body,
    }
}

pub(crate) fn draft_of(text: ItemText) -> ItemDraft {
    ItemDraft {
        lang: text.lang,
        meta: text.meta,
        body: text.body,
    }
}

/// Whether a person reviewed the text that is `shown`, which can be an older one than the ones that are `stored`.
fn is_reviewed(library: &Library, item: &ItemPath, stored: &StoredItem, shown: &ItemText) -> bool {
    let others = stored.texts.iter().map(|t| &t.item);
    let mut texts: Vec<ItemText> = others.filter(|t| t.lang != shown.lang).cloned().collect();
    texts.push(shown.clone());
    // Almost none says it, and reading the files takes its time.
    texts.iter().any(|t| t.meta.reviewed)
        && support::all_of(library, item, &stored.support)
            .is_some_and(|files| checks::is_reviewed(&texts, &files, shown.lang))
}

/// Refuses what would not work as an item, saying which field is wrong.
pub(crate) fn sound(text: &ItemText) -> ApiResult<()> {
    match checks::check(text)
        .errors
        .into_iter()
        .find(|f| f.severity == Severity::Serious || f.field.is_some())
    {
        Some(f) => {
            let mut e = invalid(f.field.as_deref().unwrap_or("body"));
            e.detail = Some(f.code);
            Err(e)
        }
        None => Ok(()),
    }
}

impl Service {
    pub(crate) fn items(&self, query: &ItemsQuery) -> ApiResult<ItemsPage> {
        self.refresh_all();
        let (lang, hidden) = (
            self.language(),
            lock(&self.settings).layout.hidden_kinds.clone(),
        );
        let collection = match &query.collection {
            Some(id) => Some(self.collection(id)?.items),
            None => None,
        };
        let activity = lock(&self.activity).clone();
        let records = lock(&self.records).clone();
        let away = |id: &str| records.iter().find(|r| r.id == id).map_or(u8::MAX, away);
        let mut page = lock(&self.catalog).list(
            query,
            (lang, &hidden),
            collection.as_deref(),
            &activity,
            away,
        );
        self.warn_of_support(&mut page.items);
        self.say_who_wrote(&mut page.items);
        Ok(page)
    }

    fn detail(
        &self,
        item: &ItemRef,
        stored: &StoredItem,
        shown: &ItemText,
        t: &StoredText,
        version: (u32, u32),
        written_by_ai: bool,
    ) -> ApiResult<ItemDetail> {
        let record = self.record(&item.library)?;
        // A text of strangers does not ask, by the name of a blank, for what was written in another one.
        let remembers = record.trusted;
        let activity = lock(&self.activity).clone();
        let mut card = lock(&self.catalog).card(&item.library, &item.path, stored, t, &activity);
        let (text, help) = text::split_help(&shown.body);
        let text = safety::for_ai(text);
        card.title = title_to_show(&shown.meta.title, &item.path);
        let library = self.library(&item.library)?;
        let mut checks = checks::check(shown);
        self.check_support(&mut checks, item, stored, shown)?;
        card.has_warnings |= is_warning(&checks.safety);
        card.written_by_ai = written_by_ai;
        Ok(ItemDetail {
            blanks: text::blanks(&text)
                .into_iter()
                .map(|name| Blank {
                    label: text::blank_label(&name),
                    last: activity.blanks.get(&name).filter(|_| remembers).cloned(),
                    name,
                })
                .collect(),
            // As it was written, so that hidden letters are seen here and not in what is copied.
            text_html: markdown::to_safe_html(text::split_help(&shown.body).0),
            help_html: markdown::to_safe_html(help),
            fingerprint: fingerprint::of(shown),
            version: version.0,
            versions: version.1,
            can_edit: libraries::can_edit(&record),
            checks,
            original: self.original_of(shown),
            files: stored.support.clone(),
            written_by_ai,
            reviewed: is_reviewed(&library, &item.path, stored, shown),
            for_ais: skill::header_for_ais(&item.path.slug, shown).map(|h| ForAis {
                description: h.description,
                compatibility: h.compatibility,
            }),
            folder: library
                .path_of(&t.file)
                .and_then(|p| Some(p.parent()?.display().to_string()))
                .unwrap_or_default(),
            meta: shown.meta.clone(),
            body: shown.body.clone(),
            text,
            card,
        })
    }

    /// `based_on` names the library by the identifier that it carries inside, which only the program knows.
    fn original_of(&self, text: &ItemText) -> Option<ItemRef> {
        let from = text.meta.based_on.as_ref()?;
        let path = place_of(&from.path)?;
        let ids: Vec<String> = lock(&self.records).iter().map(|r| r.id.clone()).collect();
        ids.into_iter().find_map(|library| {
            let there = self.snapshot(&library, false).ok()?;
            (there.manifest.id == from.library && there.items.contains_key(&path)).then(|| {
                ItemRef {
                    library,
                    path: path.clone(),
                }
            })
        })
    }

    pub(crate) fn item(&self, item: &ItemRef, lang: Option<Lang>) -> ApiResult<ItemDetail> {
        known_place(&item.path)?;
        let snapshot = self.snapshot(&item.library, false)?;
        let stored = snapshot.items.get(&item.path).ok_or(ErrorCode::NotFound)?;
        let t = stored.best(lang.or(Some(self.language())));
        let versions = self.history(item, t.item.lang)?;
        let by_ai = self.unseen_from_ai(item, t.item.lang, &versions);
        let last = versions.len() as u32;
        self.detail(item, stored, &t.item, t, (last, last), by_ai)
    }

    /// Saves an item. `ai` is the name of the AI that writes it, if it is not the person.
    pub(crate) fn save(&self, save: SaveItem, ai: Option<&str>) -> ApiResult<ItemDetail> {
        let library = self.editable(&save.library)?;
        let mut text = text_of(save.draft);
        text.meta.title = text.meta.title.trim().to_owned();
        text.body = text::tidy(&text.body);
        if text
            .meta
            .author
            .as_deref()
            .is_none_or(|a| a.trim().is_empty())
        {
            let name = lock(&self.settings).author_name.trim().to_owned();
            text.meta.author = (!name.is_empty()).then_some(name);
        }
        sound(&text)?;
        let kind = text.meta.kind;
        if let Some(path) = &save.path {
            known_place(path)?;
            if path.kind != kind {
                return Err(invalid("type"));
            }
        }
        let reason = match (ai, &save.path) {
            (Some(_), _) => Reason::Ai,
            (None, None) => Reason::Created,
            (None, Some(_)) => Reason::Edited,
        };
        let mut who = self.writer();
        if let Some(name) = ai {
            who.name = name.to_owned();
        }
        // What never leaves this computer keeps its name, whatever its title says. And what an AI corrects too: the
        // connector cannot change what is remembered of the item with the old name.
        let is_personal = self.record(&save.library)?.kind == LibraryKind::Personal;
        let name_follows = !is_personal && ai.is_none();
        let before = save.path.clone();
        let path = library
            .edit(&who, reason, |d: &mut Draft| {
                // It may have waited for a long time, and what is shared would leave without anybody seeing it.
                if ai.is_some() && (d.is_shared()? || !self.is_open_to_ai_writing(&save.library)) {
                    return Err(StoreError::NoAccess);
                }
                let path = match save.path {
                    Some(path) => {
                        if !d.exists(&path) {
                            return Err(match save.expected {
                                Some(_) => StoreError::ChangedMeanwhile,
                                None => StoreError::NotFound,
                            });
                        }
                        let now = d.text(&path, text.lang)?;
                        let same = match (&save.expected, &now) {
                            (Some(e), Some(t)) => fingerprint::same(e, &fingerprint::of(t)),
                            // The person opened a text that somebody removed.
                            (Some(_), None) => false,
                            // Without `expected`, a new language of an item that exists. If somebody wrote it
                            // meanwhile, the person has to see it first.
                            (None, now) => now.is_none(),
                        };
                        if !same {
                            return Err(StoreError::ChangedMeanwhile);
                        }
                        if name_follows {
                            d.follow_title(&path, &text)?
                        } else {
                            path
                        }
                    }
                    None => d.free_place(kind, &text.meta.title),
                };
                d.put(&path, &text)?;
                Ok(path)
            })
            .map_err(|e| match e {
                StoreError::NoAccess if ai.is_some() => ErrorCode::ReadOnlyLibrary.into(),
                e => store(e),
            })?;
        if let Some(old) = before.filter(|old| *old != path) {
            self.has_another_name(&save.library, &old, &path);
        }
        self.after_change(&save.library)?;
        let item = ItemRef {
            library: save.library,
            path,
        };
        let mut detail = self.item(&item, Some(text.lang))?;
        // Whoever saves it in the editor has read it, also if they change nothing.
        if ai.is_none() && detail.written_by_ai {
            // It is already saved: if this fails, it only asks them again.
            let seen = self.mark_looked_at(&item, text.lang, detail.fingerprint.clone());
            detail.written_by_ai = seen.is_err();
        }
        Ok(detail)
    }

    /// What this computer remembers of an item goes on with it. The item is already saved: that a star is lost is not
    /// a reason to say that it was not.
    pub(crate) fn has_another_name(&self, library: &str, from: &ItemPath, to: &ItemPath) {
        let (old, new) = (key(library, from), key(library, to));
        let _ = self.change_activity(|a| {
            if a.favorites.remove(&old) {
                a.favorites.insert(new.clone());
            }
            if let Some(used) = a.used.remove(&old) {
                a.used.insert(new, used);
            }
        });
        let _ = self.looked_at_with_another_name(library, from, to);
        let is_it = |i: &Installed| i.item.library == library && i.item.path == *from;
        let mut installed = lock(&self.installed);
        if installed.iter().any(is_it) {
            let _ = self.change_installed(&mut installed, |all| {
                for i in all.iter_mut().filter(|i| is_it(i)) {
                    i.item.path = to.clone();
                }
                Ok(())
            });
        }
    }

    pub(crate) fn after_change(&self, library: &str) -> ApiResult<()> {
        self.snapshot(library, true)?;
        self.changed(library);
        Ok(())
    }

    pub(crate) fn delete(&self, item: &ItemRef) -> ApiResult<()> {
        known_place(&item.path)?;
        let library = self.editable(&item.library)?;
        library
            .edit(&self.writer(), Reason::Deleted, |d| d.remove(&item.path))
            .map_err(store)?;
        self.after_change(&item.library)
    }

    pub(crate) fn deleted(&self, library: &str) -> ApiResult<Vec<DeletedItem>> {
        let found = self.library(library)?.deleted().map_err(store)?;
        Ok(found
            .into_iter()
            .map(|d| DeletedItem {
                title: title_to_show(&d.title, &d.path),
                item: ItemRef {
                    library: library.to_owned(),
                    path: d.path,
                },
                deleted_at: d.at,
            })
            .collect())
    }

    pub(crate) fn undelete(&self, item: &ItemRef) -> ApiResult<ItemDetail> {
        known_place(&item.path)?;
        self.editable(&item.library)?
            .restore_deleted(&self.writer(), &item.path)
            .map_err(store)?;
        self.after_change(&item.library)?;
        self.item(item, None)
    }

    pub(crate) fn copy(&self, copy: CopyItem) -> ApiResult<ItemDetail> {
        known_place(&copy.from.path)?;
        let to = self.editable(&copy.to_library)?;
        if copy.remove_original {
            self.editable(&copy.from.library)?;
        }
        let snapshot = self.snapshot(&copy.from.library, true)?;
        let stored = snapshot
            .items
            .get(&copy.from.path)
            .ok_or(ErrorCode::NotFound)?;
        if copy.remove_original {
            // What cannot be read would not be copied, and it would be removed with the rest.
            let of_it = |path: &str| match place::understand(path) {
                Some(Place::Text { path, .. } | Place::Support { path, .. }) => {
                    path == copy.from.path
                }
                _ => false,
            };
            if let Some(problem) = snapshot.problems.iter().find(|p| of_it(&p.path)) {
                return Err(fail(
                    ErrorCode::BadLibrary,
                    format!("{}: {}", problem.path, problem.reason),
                ));
            }
        }
        let from = self.library(&copy.from.library)?;
        let author = lock(&self.settings).author_name.trim().to_owned();
        let mut texts: Vec<ItemText> = stored.texts.iter().map(|t| t.item.clone()).collect();
        let origins = self.origins_in(&copy.to_library)?;
        for text in &mut texts {
            if copy.as_my_version {
                let original = BasedOn {
                    title: text.meta.title.clone(),
                    author: text.meta.author.clone().unwrap_or_default(),
                    library: snapshot.manifest.id.clone(),
                    path: copy.from.path.to_string(),
                    fingerprint: fingerprint::of(text),
                    license: text.meta.said_license(),
                };
                let meta = &mut text.meta;
                meta.based_on = Some(original);
                meta.author = (!author.is_empty()).then(|| author.clone());
                meta.score = None;
                meta.tested_with.clear();
                meta.tested_on = None;
                meta.tested_hash = None;
                meta.reviewed = false;
                meta.reviewed_hash = None;
            }
            let origin = text.meta.based_on.take();
            text.meta.based_on = origin.and_then(|o| origins.told(&o, text.lang));
        }
        let mut support = Vec::new();
        for file in &stored.support {
            support.push((
                file.clone(),
                from.support_file(&copy.from.path, file).map_err(store)?,
            ));
        }
        // A copy does not make it a text of the person: if they have not looked at it, it still says who wrote it.
        let unseen = self.unseen_of_item(&copy.from, stored.texts.iter().map(|t| &t.item))?;
        if !unseen.is_empty() && self.record(&copy.to_library)?.is_for_others() {
            return Err(by_ai());
        }
        let (mut who, mut reason) = (self.writer(), Reason::Created);
        if let Some((_, author)) = unseen.into_iter().next_back() {
            (who.name, reason) = (author, Reason::Ai);
        }
        let title = stored.best(Some(Lang::En)).item.meta.title.clone();
        let base = self.name_to_give(&copy.from, title)?;
        let path = to
            .edit(&who, reason, |d| {
                let files: Vec<&str> = support.iter().map(|(name, _)| &**name).collect();
                let path = d.free_place_with(copy.from.path.kind, &base, &files);
                for text in &texts {
                    d.put(&path, text)?;
                }
                for (file, content) in &support {
                    d.put_support(&path, file, content)?;
                }
                Ok(path)
            })
            .map_err(store)?;
        self.after_change(&copy.to_library)?;
        if copy.remove_original {
            let item = &copy.from.path;
            from.edit(&self.writer(), Reason::Deleted, |d| {
                // Somebody can have written in it meanwhile: only what was copied is removed.
                let now = d.texts(item)?;
                let same = now.iter().eq(stored.texts.iter().map(|t| &t.item))
                    && d.paths(item).len() == now.len() + support.len()
                    && d.support(item)? == support;
                if !same {
                    return Err(StoreError::ChangedMeanwhile);
                }
                d.remove(item)
            })
            .map_err(store)?;
            self.after_change(&copy.from.library)?;
        }
        self.item(
            &ItemRef {
                library: copy.to_library,
                path,
            },
            None,
        )
    }

    /// The language in which an item is shown when nobody says one.
    fn lang_of(&self, item: &ItemRef, lang: Option<Lang>) -> ApiResult<Lang> {
        known_place(&item.path)?;
        let snapshot = self.snapshot(&item.library, false)?;
        let stored = snapshot.items.get(&item.path).ok_or(ErrorCode::NotFound)?;
        Ok(stored.best(lang.or(Some(self.language()))).item.lang)
    }

    /// The versions of an item in a language, the newest first. Of the community, only the texts that were ready some
    /// day.
    pub(crate) fn history(&self, item: &ItemRef, lang: Lang) -> ApiResult<Vec<Version>> {
        let library = self.library(&item.library)?;
        let mut versions = library.versions(&item.path, lang).map_err(store)?;
        if item.library != COMMUNITY || versions.len() < 2 || !library.was_joined() {
            return Ok(versions);
        }
        let states = library.every_state(&item.path).map_err(store)?;
        let given: HashSet<String> = states
            .iter()
            .filter(|(texts, files)| checks::ready_langs(texts, files).contains(&lang))
            .flat_map(|(texts, _)| texts.iter().filter(|t| t.lang == lang))
            .map(fingerprint::of)
            .collect();
        versions.retain(|v| given.contains(&v.fingerprint));
        let numbers = (1..=versions.len() as u32).rev();
        for (version, number) in versions.iter_mut().zip(numbers) {
            version.number = number;
        }
        Ok(versions)
    }

    pub(crate) fn versions(
        &self,
        item: &ItemRef,
        lang: Option<Lang>,
    ) -> ApiResult<Vec<VersionInfo>> {
        let lang = self.lang_of(item, lang)?;
        let found = self.history(item, lang)?;
        Ok(found
            .into_iter()
            .map(|v| VersionInfo {
                number: v.number,
                id: v.id,
                at: v.at,
                author: safety::for_a_list(&v.author),
                fingerprint: v.fingerprint,
                reason: v.reason.as_str().into(),
            })
            .collect())
    }

    pub(crate) fn version(
        &self,
        item: &ItemRef,
        lang: Option<Lang>,
        id: &str,
    ) -> ApiResult<ItemDetail> {
        let lang = self.lang_of(item, lang)?;
        let versions = self.history(item, lang)?;
        let number = in_history(&versions, id)?.number;
        let old = self
            .library(&item.library)?
            .version(&item.path, lang, id)
            .map_err(store)?;
        let snapshot = self.snapshot(&item.library, false)?;
        let stored = snapshot.items.get(&item.path).ok_or(ErrorCode::NotFound)?;
        self.detail(
            item,
            stored,
            &old,
            stored.best(Some(lang)),
            (number, versions.len() as u32),
            self.unseen_from_ai(item, lang, &versions),
        )
    }

    pub(crate) fn difference(
        &self,
        item: &ItemRef,
        lang: Option<Lang>,
        from: &str,
        to: Option<&str>,
    ) -> ApiResult<Vec<DiffLine>> {
        let lang = self.lang_of(item, lang)?;
        let library = self.library(&item.library)?;
        let versions = self.history(item, lang)?;
        for id in [Some(from), to].into_iter().flatten() {
            in_history(&versions, id)?;
        }
        let old = library.version(&item.path, lang, from).map_err(store)?;
        let new = match to {
            Some(id) => library.version(&item.path, lang, id).map_err(store)?,
            None => {
                let snapshot = self.snapshot(&item.library, false)?;
                let stored: Option<ItemText> = snapshot
                    .items
                    .get(&item.path)
                    .and_then(|i| i.text(lang))
                    .map(|t| t.item.clone());
                stored.ok_or(ErrorCode::NotFound)?
            }
        };
        Ok(compare_texts(Some(&old), Some(&new)))
    }

    pub(crate) fn go_back(
        &self,
        item: &ItemRef,
        lang: Option<Lang>,
        id: &str,
    ) -> ApiResult<ItemDetail> {
        let lang = self.lang_of(item, lang)?;
        self.editable(&item.library)?
            .restore_version(&self.writer(), &item.path, lang, id)
            .map_err(store)?;
        self.after_change(&item.library)?;
        self.item(item, Some(lang))
    }

    pub(crate) fn change_activity(&self, change: impl FnOnce(&mut Activity)) -> ApiResult<()> {
        let mut activity = lock(&self.activity);
        let (now, ()) = self.home.change(ACTIVITY, &activity.clone(), |a| {
            change(a);
            Ok(())
        })?;
        *activity = now;
        Ok(())
    }

    pub(crate) fn favorite(&self, item: &ItemRef, favorite: bool) -> ApiResult<()> {
        self.lang_of(item, None)?;
        let key = key(&item.library, &item.path);
        self.change_activity(|a| {
            if favorite {
                a.favorites.insert(key);
            } else {
                a.favorites.remove(&key);
            }
        })?;
        self.changed(&item.library);
        Ok(())
    }

    pub(crate) fn used(&self, item: &ItemRef, blanks: Vec<(String, String)>) -> ApiResult<()> {
        self.lang_of(item, None)?;
        if !lock(&self.settings).privacy.remember_recent {
            return Ok(());
        }
        let key = key(&item.library, &item.path);
        self.change_activity(|a| {
            let used = a.used.entry(key).or_default();
            used.times = used.times.saturating_add(1);
            used.last = now();
            for (name, value) in blanks {
                // A key or a password written in a blank is not something to keep in a file.
                let private = !safety::secrets::find(&value).is_empty();
                if name.chars().count() > text::MAX_BLANK
                    || value.chars().count() > MAX_BLANK_VALUE
                    || private
                {
                    continue;
                }
                if value.trim().is_empty() {
                    a.blanks.remove(&name);
                } else if a.blanks.contains_key(&name) || a.blanks.len() < MAX_BLANKS {
                    a.blanks.insert(name, value);
                }
            }
        })
    }

    pub(crate) fn forget(&self) -> ApiResult<()> {
        self.change_activity(|a| {
            a.used.clear();
            a.blanks.clear();
        })?;
        self.home.erase_aside(ACTIVITY)?;
        self.system.changed(Changed::Libraries);
        Ok(())
    }

    pub(crate) fn recent(&self, limit: u32) -> ApiResult<Vec<ItemCard>> {
        self.refresh_all();
        let activity = lock(&self.activity).clone();
        let lang = self.language();
        let mut last: Vec<(&String, i64)> =
            activity.used.iter().map(|(k, u)| (k, u.last)).collect();
        last.sort_by_key(|(k, at)| (std::cmp::Reverse(*at), *k));
        let mut catalog = lock(&self.catalog);
        let mut cards = Vec::new();
        for (key, _) in last {
            if cards.len() >= limit.min(50) as usize {
                break;
            }
            let Some((library, path)) = key.split_once('/') else {
                continue;
            };
            let Some(path) = place_of(path) else { continue };
            let Some(snapshot) = catalog
                .shelves
                .get(library)
                .map(|s| Arc::clone(&s.snapshot))
            else {
                continue;
            };
            if let Some(item) = snapshot.items.get(&path) {
                cards.push(catalog.card(library, &path, item, item.best(Some(lang)), &activity));
            }
        }
        drop(catalog);
        self.warn_of_support(&mut cards);
        self.say_who_wrote(&mut cards);
        Ok(cards)
    }
}

fn in_history<'a>(versions: &'a [Version], id: &str) -> ApiResult<&'a Version> {
    let found = versions.iter().find(|v| v.id == id);
    found.ok_or_else(|| ErrorCode::NotFound.into())
}

/// Which goes first when two texts have the same title.
fn away(library: &Record) -> u8 {
    match library.kind {
        _ if !library.trusted => 2,
        LibraryKind::Personal | LibraryKind::Local => 0,
        LibraryKind::Community | LibraryKind::Shared => 1,
    }
}

/// `prompts/meeting-minutes` as a place.
pub(crate) fn place_of(path: &str) -> Option<ItemPath> {
    let (folder, slug) = path.split_once('/')?;
    let kind = library_core::ItemKind::from_folder(folder)?;
    library_core::place::is_slug(slug).then(|| ItemPath {
        kind,
        slug: slug.to_owned(),
    })
}

/// The differences that a person can understand: title, description and text.
pub(crate) fn compare_texts(before: Option<&ItemText>, after: Option<&ItemText>) -> Vec<DiffLine> {
    let readable = |t: Option<&ItemText>| match t {
        None => String::new(),
        Some(t) => {
            let mut s = format!("{}\n", t.meta.title);
            for line in [
                &t.meta.description,
                t.meta.trigger.as_ref().unwrap_or(&String::new()),
            ] {
                if !line.is_empty() {
                    s.push_str(line);
                    s.push('\n');
                }
            }
            // What the item says it can do matters as much as its text.
            for p in t.meta.permissions.iter().flatten() {
                s.push_str(&format!("{}: {} {}\n", p.id, p.purpose, p.sites.join(" ")));
            }
            if let Some(link) = &t.meta.link {
                s.push_str(link);
                s.push('\n');
            }
            s.push('\n');
            s.push_str(&t.body);
            s
        }
    };
    diff::compare(&readable(before), &readable(after))
}
