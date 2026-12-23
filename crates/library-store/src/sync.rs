//! Keeping a library equal in the computers of several people.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use git2::{Oid, Repository};
use library_core::manifest::{FORMAT, Manifest};
use library_core::place::{self, Place};
use library_core::{ItemPath, file, safety};

use crate::about::{self, AboutSent, NextPage, PAGE};
use crate::arriving::{self, Arriving};
use crate::compare::last_changes;
use crate::error::{Result, StoreError};
use crate::git::{self, Files, KEPT, ORIGIN};
use crate::history;
use crate::library::{self, Held, Library, Problem, Reason, Writer};
use crate::local::{LocalState, UNKNOWN};
use crate::merge::{self, Clash, Conflict, Decision, Merged, Side, Theirs};
use crate::questions::{Question, are_many, gone, items, which};
use crate::remote::{self, Access, RemoteUrl, Sending, Sent, Watch};

const JOINING: &str = ".joining-";

pub struct SyncRequest<'a> {
    pub url: &'a RemoteUrl,
    pub access: Access<'a>,
    pub who: &'a Writer,
    /// This person can write in the shared library. If not, it only receives, and what was changed here stays and waits.
    pub can_send: bool,
    /// The library came inside the program and this person cannot write in it. The first time, there is nothing of theirs
    /// to join: the shared one is the good one.
    pub came_with_the_program: bool,
    /// Whether the site says that there is another library now at that address. `None`: it cannot say it.
    pub another_library: Option<bool>,
    /// The question to which the person said yes. If it is not the same now, it is asked again.
    pub accept: Option<Question>,
    pub decisions: &'a [Decision],
    /// Keys that the person said are an example ([`library_core::safety::secrets::Secret::id`]).
    pub allow: &'a [String],
    /// The page that follows the one that is there when the library says something else of itself: it gets that page, and
    /// the library as it was and as it goes. `None`: it stays as it is, because a person wrote it again.
    pub page: Option<&'a NextPage>,
}

/// The branch of a library that this program shares.
const FIRST_BRANCH: &str = "main";

/// A secret key in something that was about to leave the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockedSecret {
    /// Path of the file inside the library.
    pub file: String,
    pub item: Option<ItemPath>,
    pub title: String,
    pub provider: String,
    pub covered: String,
    pub id: String,
    /// It is in the name of the file, and changing the text does not take it out.
    pub in_name: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SyncOutcome {
    /// Items that changed here.
    pub received: u32,
    /// Items that changed there.
    pub sent: u32,
    pub conflicts: Vec<Conflict>,
    /// Nothing was sent because of these.
    pub blocked: Vec<BlockedSecret>,
    /// Files of the shared library that are not used.
    pub ignored: Vec<Problem>,
    /// It stopped to ask this and did nothing: neither here nor there.
    pub question: Option<Question>,
    pub about: Option<AboutSent>,
}

/// What follows after joining.
enum Next {
    /// Another synchronization of this computer got ahead.
    Again,
    Send(Oid),
    Done,
}

/// The library after joining, before anything of it is used.
struct Joined {
    /// What goes to the shared library: theirs, with the changes of this person on top if there are any.
    to_send: Oid,
    /// The same with what stays only here.
    new: Oid,
    undecided: BTreeMap<String, Option<String>>,
    outcome: SyncOutcome,
    questions: Vec<Question>,
    /// Items that leave this computer because the shared library was started again.
    gone: u32,
}

/// The items (or collections) that differ between two states.
fn different(a: &Files, b: &Files) -> BTreeSet<String> {
    a.keys()
        .chain(b.keys())
        .filter(|p| a.get(*p).map(|k| k.oid) != b.get(*p).map(|k| k.oid))
        .map(|p| history::subject(p))
        .collect()
}

/// Looks for secret keys in files that are about to be sent: in what they say and in their names, which are also sent.
pub(crate) fn secrets(
    repo: &Repository,
    files: impl IntoIterator<Item = (String, Oid)>,
    allow: &[String],
) -> Result<Vec<BlockedSecret>> {
    let mut blocked = Vec::new();
    for (path, oid) in files {
        let text = git::text(repo, oid).map_err(|e| match e {
            StoreError::BadLibrary(why) => StoreError::BadLibrary(format!("{path}: {why}")),
            e => e,
        })?;
        let mut found = safety::secrets::find_in_file(&path, &text);
        found.retain(|f| !allow.contains(&f.secret.id));
        if found.is_empty() {
            continue;
        }
        let (item, title) = match place::understand(&path) {
            Some(Place::Text { path: item, lang }) => {
                let title = file::read(&text, lang)
                    .map(|t| t.meta.title)
                    .unwrap_or_else(|_| item.slug.clone());
                (Some(item), title)
            }
            Some(Place::Support { path: item, file }) => (Some(item), file),
            _ => (None, path.clone()),
        };
        // The key can be in the title itself, and the list is shown and written down.
        let title = safety::secrets::covered_text(&title);
        blocked.extend(found.into_iter().map(|f| BlockedSecret {
            file: safety::secrets::covered_text(&path),
            item: item.clone(),
            title: title.clone(),
            provider: f.secret.provider.to_owned(),
            covered: f.secret.covered,
            id: f.secret.id,
            in_name: f.in_name,
        }));
    }
    Ok(blocked)
}

/// Refuses what is not a library that this program understands.
fn check_library(repo: &Repository, files: &Files) -> Result<()> {
    let known = files
        .get("library.yaml")
        .ok_or_else(|| StoreError::BadLibrary("it has no library.yaml".into()))?;
    let manifest = Manifest::read(&git::text(repo, known.oid)?).map_err(StoreError::BadLibrary)?;
    if manifest.format > FORMAT {
        return Err(StoreError::BadLibrary(
            "it needs a newer version of the program".into(),
        ));
    }
    Ok(())
}

fn side(repo: &Repository, files: &Files, item: &ItemPath) -> Result<Side> {
    let mut texts = Vec::new();
    for known in files.values() {
        if let Place::Text { path, lang } = &known.place
            && path == item
        {
            texts.extend(file::read(&git::text(repo, known.oid)?, *lang).ok());
        }
    }
    texts.sort_by_key(|t| t.lang);
    Ok((!texts.is_empty()).then_some(texts))
}

impl Library {
    /// Brings a shared library to this computer, in a folder that does not exist yet.
    pub fn join(dir: &Path, url: &RemoteUrl, access: Access) -> Result<(Library, Vec<Problem>)> {
        if dir.exists() {
            return Err(StoreError::AlreadyExists);
        }
        let above = dir.parent().ok_or(StoreError::Invalid("path"))?;
        fs::create_dir_all(above)?;
        // Everything happens in a folder beside it, so that a failure leaves nothing half done.
        arriving::remove_old(above, JOINING);
        let beside = tempfile::Builder::new().prefix(JOINING).tempdir_in(above)?;
        let ignored = {
            let repo = git::init(beside.path())?;
            let arriving = Arriving::start(beside.path(), None)?;
            let fetched = arriving.bring(url, "HEAD", access)?;
            let commit = fetched
                .commit
                .ok_or_else(|| StoreError::BadLibrary("it is empty".into()))?;
            let ignored = {
                let repo = &arriving.repo;
                let (files, ignored) = git::files(repo, &repo.find_commit(commit)?.tree()?)?;
                check_library(repo, &files)?;
                ignored
            };
            arriving.keep()?;
            repo.odb()?.refresh()?;
            let library = Library::at(beside.path());
            let held = library.hold_repo(repo)?;
            git::point(&held.repo, ORIGIN, commit)?;
            LocalState {
                branch: fetched.main,
                synced_at: Some(library::now()),
                ..LocalState::default()
            }
            .save(beside.path())?;
            held.move_to(commit)?;
            ignored
        };
        fs::rename(beside.path(), dir)?;
        // The folder has another name now: there is nothing to clean.
        let _ = beside.keep();
        Ok((Library::at(dir), ignored))
    }

    /// Secret keys in the whole library, to say so before sharing it.
    pub fn secrets(&self, allow: &[String]) -> Result<Vec<BlockedSecret>> {
        let held = self.hold()?;
        held.absorb()?;
        let files = git::files_of(&held.repo, Some(held.head()?))?;
        secrets(
            &held.repo,
            files.into_iter().map(|(p, k)| (p, k.oid)),
            allow,
        )
    }

    /// The items that are not as they were sent the last time: all of them, if it was never shared.
    pub fn unsent(&self) -> Result<BTreeSet<ItemPath>> {
        let held = self.hold()?;
        held.absorb()?;
        let sent = git::files_of(&held.repo, git::target(&held.repo, ORIGIN)?)?;
        let now = git::files_of(&held.repo, Some(held.head()?))?;
        let changed = now
            .into_iter()
            .filter(|(p, k)| sent.get(p).map(|s| s.oid) != Some(k.oid));
        Ok(changed
            .filter_map(|(_, known)| match known.place {
                Place::Text { path, .. } | Place::Support { path, .. } => Some(path),
                _ => None,
            })
            .collect())
    }

    /// Whether the others could receive the whole library as it is now, to say so before anything is made for it.
    pub fn can_be_sent(&self, access: Access) -> Result<()> {
        let held = self.hold()?;
        held.absorb()?;
        arriving::fits(&held.repo, held.head()?, None, &Watch::new(access))
    }

    /// Shares a library for the first time in a place that is still empty. Only what it has today is sent, in a single
    /// version: old texts, and what was deleted, stay on this computer. `welcome` is the page that people see there.
    /// `note` keeps the version just before it leaves: if the answer is lost, see [`Library::finish_publishing`].
    pub fn publish(
        &self,
        url: &RemoteUrl,
        who: &Writer,
        allow: &[String],
        welcome: &str,
        access: Access,
        note: &dyn Fn(&str) -> Result<()>,
    ) -> Result<Vec<BlockedSecret>> {
        let held = self.hold()?;
        held.absorb()?;
        let repo = &held.repo;
        let head = held.head()?;
        arriving::fits(repo, head, None, &Watch::new(access))?;
        let files = git::files_of(repo, Some(head))?;
        let blocked = secrets(repo, files.iter().map(|(p, k)| (p.clone(), k.oid)), allow)?;
        if !blocked.is_empty() {
            return Ok(blocked);
        }
        let there = Arriving::start(self.dir(), None)?;
        if !remote::fetch(&there.repo, url, "HEAD", &Watch::new(access))?.empty {
            return Err(StoreError::AlreadyExists);
        }
        // From nothing, and only with files of the format: whatever else the old versions had is not sent.
        let mut all: BTreeMap<String, Option<Oid>> = files
            .iter()
            .map(|(p, k)| (p.clone(), Some(k.oid)))
            .collect();
        all.insert(PAGE.into(), Some(repo.blob(welcome.as_bytes())?));
        let tree = git::tree_with(repo, git::empty_tree(repo)?, &all)?;
        let first = git::commit(repo, None, tree, who, "Share the library")?;
        let sending = Sending {
            commit: first,
            branch: FIRST_BRANCH,
            over: None,
        };
        note(&first.to_string())?;
        let mut state = LocalState::load(self.dir())?;
        state.sending = Some(first.to_string());
        state.save(self.dir())?;
        match remote::push(repo, url, &sending, access)? {
            Sent::Done => {}
            Sent::Behind => {
                state.sending = None;
                state.save(self.dir())?;
                return Err(StoreError::AlreadyExists);
            }
        }
        self.is_published(&held, first, who)?;
        Ok(Vec::new())
    }

    /// Ends a [`Library::publish`] whose answer was lost. `version`: the one that was noted down. `false`: what the site
    /// has does not come from that, or it has nothing.
    pub fn finish_publishing(
        &self,
        url: &RemoteUrl,
        who: &Writer,
        version: &str,
        access: Access,
    ) -> Result<bool> {
        let first = Oid::from_str(version).map_err(|_| StoreError::Invalid("version"))?;
        let there = Arriving::start(self.dir(), None)?;
        let found = remote::fetch(&there.repo, url, "HEAD", &Watch::new(access))?;
        // Somebody may have written on top of it already.
        let is_there = match found.commit {
            Some(now) if there.repo.find_commit(first).is_ok() => {
                now == first || there.repo.graph_descendant_of(now, first)?
            }
            _ => false,
        };
        if !is_there {
            return Ok(false);
        }
        let held = self.hold()?;
        held.repo.find_commit(first)?;
        held.absorb()?;
        self.is_published(&held, first, who)?;
        Ok(true)
    }

    /// The site has this version, the first one. What was changed here since then waits to be sent, and the versions of
    /// before are kept here: from now on nothing comes from them.
    fn is_published(&self, held: &Held, first: Oid, who: &Writer) -> Result<()> {
        let repo = &held.repo;
        let head = held.head()?;
        if head != first && !repo.graph_descendant_of(head, first)? {
            let (sent, now) = (
                git::files_of(repo, Some(first))?,
                git::files_of(repo, Some(head))?,
            );
            let gone = sent.keys().filter(|p| !now.contains_key(*p));
            let changes: BTreeMap<String, Option<Oid>> = now
                .iter()
                .filter(|(p, k)| sent.get(*p).map(|s| s.oid) != Some(k.oid))
                .map(|(p, k)| (p.clone(), Some(k.oid)))
                .chain(gone.map(|p| (p.clone(), None)))
                .collect();
            let new = if changes.is_empty() {
                first
            } else {
                let tree = git::tree_with(repo, repo.find_commit(first)?.tree_id(), &changes)?;
                let message = library::message(&sent, &changes, |_| Reason::Edited);
                git::commit(repo, Some(first), tree, who, &message)?
            };
            keep(repo, head)?;
            held.move_to(new)?;
        }
        // First this: until the other is written, what was being sent is still known.
        git::point(repo, ORIGIN, first)?;
        LocalState {
            branch: Some(FIRST_BRANCH.into()),
            synced_at: Some(library::now()),
            ..LocalState::default()
        }
        .save(self.dir())
    }

    /// Forgets where it was shared. The versions and the files stay. If something was waiting for a decision, what others
    /// wrote is kept among the versions, because nobody will ask any more.
    pub fn stop_sharing(&self) -> Result<()> {
        let held = self.hold()?;
        let state = LocalState::load(self.dir())?;
        if (state.unsure || !state.undecided.is_empty())
            && let Some(theirs) = git::target(&held.repo, ORIGIN)?
        {
            keep(&held.repo, theirs)?;
        }
        git::forget(&held.repo, ORIGIN)?;
        LocalState {
            replaced: state.replaced,
            ..LocalState::default()
        }
        .save(self.dir())
    }

    /// Items changed here that have not been sent, and items that wait for a decision.
    pub fn pending(&self) -> Result<(u32, u32)> {
        let held = self.hold()?;
        held.absorb()?;
        let state = LocalState::load(self.dir())?;
        let Some(origin) = git::target(&held.repo, ORIGIN)? else {
            // If it was never joined with the shared one, nothing of here has to be sent. If what the others had was lost
            // in a repair, everything can be different.
            let mine = git::files_of(&held.repo, Some(held.head()?))?;
            let unsure = if state.unsure { items(&mine).len() } else { 0 };
            return Ok((0, unsure as u32));
        };
        let theirs = git::files_of(&held.repo, Some(origin))?;
        let mine = git::files_of(&held.repo, Some(held.head()?))?;
        let changed = different(&theirs, &mine);
        if state.unsure {
            return Ok((0, changed.len() as u32));
        }
        let undecided: BTreeSet<String> = state
            .undecided
            .keys()
            .map(|p| history::subject(p))
            .collect();
        let to_send = changed.iter().filter(|i| !undecided.contains(*i)).count();
        Ok((to_send as u32, undecided.len() as u32))
    }

    /// Unix seconds of the last synchronization that ended well.
    pub fn synced_at(&self) -> Option<i64> {
        LocalState::load(self.dir()).ok()?.synced_at
    }

    /// Whether something of a shared library can have come in, also if that was cut before the end.
    pub fn was_joined(&self) -> bool {
        // The branch is written down before the first file changes.
        !LocalState::load(self.dir()).is_ok_and(|s| s.branch.is_none() && !s.unsure)
    }

    /// Receives what others changed, joins it with what was changed here and sends the result.
    pub fn sync(&self, request: &SyncRequest) -> Result<SyncOutcome> {
        let mut outcome = SyncOutcome::default();
        // If somebody sends something at the same moment, it starts again with that.
        for _ in 0..4 {
            let branch = LocalState::load(self.dir())?.branch;
            let what = branch
                .as_deref()
                .map_or("HEAD".to_owned(), |b| format!("refs/heads/{b}"));
            // Without holding the library: the network can be slow, and meanwhile people keep writing.
            let known = git::target(&git::open(self.dir())?, ORIGIN)?;
            let arriving = Arriving::start(self.dir(), known)?;
            let fetched = arriving.bring(request.url, &what, request.access)?;
            let incoming = fetched
                .commit
                .ok_or_else(|| StoreError::BadLibrary("the shared library is empty".into()))?;
            let branch = branch.or(fetched.main).unwrap_or_else(|| "main".into());

            let ready =
                match self.join_with(arriving, known, incoming, &branch, request, &mut outcome)? {
                    Next::Again => continue,
                    Next::Done => return Ok(outcome),
                    Next::Send(ready) => ready,
                };
            let repo = git::open(self.dir())?;
            arriving::fits(&repo, ready, Some(incoming), &Watch::new(request.access))?;
            let sending = Sending {
                commit: ready,
                branch: &branch,
                over: Some(incoming),
            };
            match remote::push(&repo, request.url, &sending, request.access)? {
                Sent::Done => {
                    let held = self.hold()?;
                    advance(&held.repo, ready)?;
                    self.synced(&branch)?;
                    return Ok(outcome);
                }
                Sent::Behind => outcome.sent = 0,
            }
        }
        Err(StoreError::ChangedMeanwhile)
    }

    fn synced(&self, branch: &str) -> Result<()> {
        let mut state = LocalState::load(self.dir())?;
        state.synced_at = Some(library::now());
        state.branch = Some(branch.to_owned());
        state.sending = None;
        state.save(self.dir())
    }

    /// Joins the shared library, which is still apart, with this one.
    fn join_with(
        &self,
        arriving: Arriving,
        known: Option<Oid>,
        incoming: Oid,
        branch: &str,
        request: &SyncRequest,
        outcome: &mut SyncOutcome,
    ) -> Result<Next> {
        let held = self.hold()?;
        held.absorb()?;
        let origin = git::target(&held.repo, ORIGIN)?;
        if origin != known {
            // What arrived can be older than what is already here.
            return Ok(Next::Again);
        }
        let old = held.head()?;
        let mut state = LocalState::load(self.dir())?;
        let joined = join(&arriving.repo, origin, old, incoming, &mut state, request)?;

        for question in joined.questions {
            let which = question.which();
            if state.agreed.iter().any(|yes| yes == which) {
                continue;
            }
            if request.accept.as_ref().map(Question::which) == Some(which) {
                // There can be another question after this one: this is not asked again.
                let mut notes = LocalState::load(self.dir())?;
                notes.agreed.push(which.to_owned());
                notes.save(self.dir())?;
                state.agreed.push(which.to_owned());
                continue;
            }
            *outcome = SyncOutcome {
                question: Some(question),
                ..SyncOutcome::default()
            };
            return Ok(Next::Done);
        }

        arriving.keep()?;
        let repo = &held.repo;
        repo.odb()?.refresh()?;
        let (to_send, new) = (joined.to_send, joined.new);
        let received = outcome.received + joined.outcome.received;
        *outcome = SyncOutcome {
            received,
            ..joined.outcome
        };
        // Each step can be the last one. The decisions are forgotten only when the library already follows them: until
        // then the items still wait, and what can happen is that it is asked again, never that the answer is the opposite.
        if new != old && !repo.graph_descendant_of(new, old)? {
            keep(repo, old)?;
        }
        if joined.gone > 0 {
            state.replace(old, library::now());
        }
        state.branch = Some(branch.to_owned());
        let mut meanwhile = state.clone();
        for (path, base) in &joined.undecided {
            meanwhile
                .undecided
                .entry(path.clone())
                .or_insert_with(|| base.clone());
        }
        meanwhile.save(self.dir())?;
        if new != old {
            held.move_to(new)?;
        }
        git::point(repo, ORIGIN, incoming)?;
        state.undecided = joined.undecided;
        state.unsure = false;
        state.agreed.clear();
        state.sending = (to_send != incoming).then(|| to_send.to_string());
        state.save(self.dir())?;
        if to_send != incoming {
            return Ok(Next::Send(to_send));
        }
        if outcome.blocked.is_empty() {
            self.synced(branch)?;
        }
        Ok(Next::Done)
    }
}

/// Where both come from, and whether the shared library was started again.
fn start(
    repo: &Repository,
    origin: Option<Oid>,
    head: Oid,
    incoming: Oid,
) -> Result<(Option<Oid>, bool)> {
    let comes_from = |new: Oid, old: Oid| -> Result<bool> {
        Ok(new == old || repo.graph_descendant_of(new, old)?)
    };
    let common = repo.merge_base(head, incoming).ok();
    let Some(origin) = origin else {
        return Ok((common, false));
    };
    // It was already joined here, or sent from here, and the program was closed before writing it down.
    let already = common == Some(incoming) && !comes_from(origin, incoming)?;
    if !already && !comes_from(incoming, origin)? {
        return Ok((Some(origin), true));
    }
    Ok(match common {
        Some(common) if already || comes_from(common, origin)? => (Some(common), false),
        _ => (Some(origin), false),
    })
}

/// Works out how the library would be, without changing anything of it: `repo` is the one where what arrives waits.
fn join(
    repo: &Repository,
    origin: Option<Oid>,
    old: Oid,
    incoming: Oid,
    state: &mut LocalState,
    request: &SyncRequest,
) -> Result<Joined> {
    let mut outcome = SyncOutcome::default();
    let (theirs, ignored) = git::files(repo, &repo.find_commit(incoming)?.tree()?)?;
    check_library(repo, &theirs)?;
    let (from, unrelated) = start(repo, origin, old, incoming)?;
    let again = unrelated || (origin.is_some() && request.another_library == Some(true));
    let base = git::files_of(repo, from)?;
    let mine = git::files_of(repo, Some(old))?;

    let only_a_copy = request.came_with_the_program && !request.can_send && origin.is_none();
    let mut merged = if only_a_copy {
        Merged::default()
    } else {
        if state.unsure {
            for path in base.keys().chain(mine.keys()) {
                if base.get(path).map(|k| k.oid) != mine.get(path).map(|k| k.oid) {
                    let unknown = || Some(UNKNOWN.to_owned());
                    state.undecided.entry(path.clone()).or_insert_with(unknown);
                }
            }
        }
        let others = Theirs {
            files: &theirs,
            odd: &ignored,
        };
        merge::merge(
            repo,
            &base,
            &mine,
            &others,
            &state.undecided,
            request.decisions,
        )?
    };
    outcome.ignored = ignored;
    outcome.conflicts = conflicts(repo, incoming, &mine, &theirs, merged.conflicts)?;
    if request.can_send {
        let outgoing = merged
            .send
            .iter()
            .filter_map(|(p, o)| o.map(|o| (p.clone(), o)));
        outcome.blocked = secrets(repo, outgoing, request.allow)?;
    }
    if !request.can_send || !outcome.blocked.is_empty() {
        // Nothing leaves, but what others sent is joined here.
        let send = std::mem::take(&mut merged.send);
        merged.hold.extend(send);
    }
    outcome.about = about::with_its_page(repo, incoming, &theirs, &mut merged.send, request)?;

    let previous = |tree: Oid, parent: Oid| -> Result<Option<Oid>> {
        let c = repo.find_commit(old)?;
        // It can be from when this person had another name, and that one does not leave.
        let who = c.author();
        let is_theirs =
            who.name() == Ok(&request.who.name) && who.email() == Ok(&request.who.email);
        let is_same = c.tree_id() == tree && c.parent_count() == 1 && c.parent_id(0)? == parent;
        Ok((is_theirs && is_same).then_some(old))
    };
    let make = |parent: Oid, changes: &BTreeMap<String, Option<Oid>>| -> Result<Oid> {
        let under = repo.find_commit(parent)?.tree_id();
        let tree = git::tree_with(repo, under, changes)?;
        if tree == under {
            return Ok(parent);
        }
        // The same as in the last try that could not be sent: there is no need for another version.
        if let Some(same) = previous(tree, parent)? {
            return Ok(same);
        }
        let before = git::files_of(repo, Some(parent))?;
        let message = library::message(&before, changes, |_| Reason::Edited);
        git::commit(repo, Some(parent), tree, request.who, &message)
    };
    let to_send = make(incoming, &merged.send)?;
    let new = make(to_send, &merged.hold)?;

    let after = git::files_of(repo, Some(new))?;
    let sent = git::files_of(repo, Some(to_send))?;
    outcome.received = different(&mine, &after).len() as u32;
    outcome.sent = different(&theirs, &sent).len() as u32;

    let mut questions = Vec::new();
    let mut lost = 0;
    if !only_a_copy {
        let (mine, theirs) = (items(&mine), items(&theirs));
        let (after, sent) = (items(&after), items(&sent));
        let mut many = |before: &BTreeSet<ItemPath>, after: &BTreeSet<ItemPath>, here: bool| {
            let gone = gone(before, after);
            if are_many(&gone, before) {
                questions.push(Question::ManyGone {
                    items: gone.len() as u32,
                    of: before.len() as u32,
                    here,
                    which: which(if here { "gone here" } else { "gone there" }, &gone),
                });
            }
        };
        if !again {
            many(&mine, &after, false);
        }
        many(&theirs, &sent, true);
        if again {
            let gone = gone(&mine, &after);
            lost = gone.len() as u32;
            let another_library = match request.another_library {
                Some(another) => another,
                None => repo.merge_base(old, incoming).is_err(),
            };
            let what = format!("again {another_library} {}", first_of(repo, incoming)?);
            let question = Question::StartedAgain {
                gone: lost,
                another_library,
                which: which(&what, &gone),
            };
            questions.insert(0, question);
        }
    }
    Ok(Joined {
        to_send,
        new,
        undecided: merged.undecided,
        outcome,
        questions,
        gone: lost,
    })
}

/// The version in which a history starts: it tells one library from another.
fn first_of(repo: &Repository, version: Oid) -> Result<Oid> {
    let mut first = repo.find_commit(version)?;
    while let Ok(before) = first.parent(0) {
        first = before;
    }
    Ok(first.id())
}

/// What the person has to see to decide.
fn conflicts(
    repo: &Repository,
    incoming: Oid,
    mine: &Files,
    theirs: &Files,
    clashes: Vec<Clash>,
) -> Result<Vec<Conflict>> {
    let mut changes = last_changes(repo, incoming, clashes.iter().map(|c| c.item.clone()))?;
    clashes
        .into_iter()
        .map(|c| {
            let (their_author, their_at) = changes
                .remove(&c.item)
                .map_or((None, None), |(who, at)| (who, Some(at)));
            Ok(Conflict {
                mine: side(repo, mine, &c.item)?,
                theirs: side(repo, theirs, &c.item)?,
                path: c.item,
                their_author,
                their_at,
                seen: c.seen,
                files: c.files,
            })
        })
        .collect()
}

/// Writes down what the shared library has now, unless something newer was already written.
fn advance(repo: &Repository, to: Oid) -> Result<()> {
    match git::target(repo, ORIGIN)? {
        Some(now) if now == to || !repo.graph_descendant_of(to, now)? => Ok(()),
        _ => git::point(repo, ORIGIN, to),
    }
}

/// Keeps the versions that end in this commit. They are never sent.
fn keep(repo: &Repository, commit: Oid) -> Result<()> {
    git::point(repo, &format!("{KEPT}/{commit}"), commit)
}
