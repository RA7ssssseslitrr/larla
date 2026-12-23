//! The little of Git that the program uses, always on objects and never on the disk of the person.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::sync::Once;

use git2::{
    FileMode, ObjectType, Oid, Repository, RepositoryInitOptions, RepositoryOpenFlags, Tree,
};
use library_core::file::{self, MAX_FILE};
use library_core::place::{self, Place};
use library_core::{ItemKind, ItemPath, Lang};

use crate::disk;
use crate::error::{Result, StoreError};
use crate::library::Problem;

/// The branch where a library lives on this computer.
pub const HEAD: &str = "refs/heads/main";
/// What is in the folder: a commit with those files. It is [`HEAD`], unless the program was interrupted or something could
/// not be written; then it is what there was before, or a commit that only serves for this.
pub const SHOWN: &str = "refs/local/shown";
/// What the shared library had the last time.
pub const ORIGIN: &str = "refs/remotes/origin/main";
/// Changes that were joined into one before sending them: they keep every version, and they never leave the computer.
pub const KEPT: &str = "refs/local/kept";

/// More files than this is not a library of texts.
pub const MAX_FILES: usize = 100_000;

/// Prepares libgit2 once for the whole program.
pub fn ready() {
    static READY: Once = Once::new();
    READY.call_once(|| {
        use git2::ConfigLevel::{Global, System, XDG};
        // SAFETY: these options are global variables of libgit2 without a lock of their own. `Once` makes it one thread
        // at a time, and every use of Git in this crate goes through `ready` first.
        #[allow(unsafe_code)]
        unsafe {
            // The Git settings of the computer (proxies, address rewriting, helpers) must not change what this does.
            for level in [System, Global, XDG] {
                let _ = git2::opts::set_search_path(level, "");
            }
            // Git does not open what belongs to another user, because the settings and the hooks of a strange folder could
            // run something. Here nothing of it is run, and only the folders of the program are opened: they can belong to
            // another user when they come from another disk, or from a backup of the whole computer.
            let _ = git2::opts::set_verify_owner_validation(false);
            // A site that stops answering cannot leave the program waiting for ever.
            let _ = git2::opts::set_server_connect_timeout_in_milliseconds(20_000);
            let _ = git2::opts::set_server_timeout_in_milliseconds(60_000);
        }
    });
}

pub fn init(dir: &Path) -> Result<Repository> {
    ready();
    let mut options = RepositoryInitOptions::new();
    options
        .no_reinit(true)
        .external_template(false)
        .initial_head("main")?;
    Repository::init_opts(dir, &options)?;
    open(dir)
}

/// Asks Git to force each piece and each reference to the disk. Without it, a power cut some seconds after saving leaves
/// a reference to a piece that is empty, and the library cannot be read.
const FLUSH: &str = "core.fsyncObjectFiles";

pub fn open(dir: &Path) -> Result<Repository> {
    let repo = open_as_it_is(dir)?;
    let mut settings = repo.config()?;
    if settings.get_bool(FLUSH).unwrap_or(false) || settings.set_bool(FLUSH, true).is_err() {
        return Ok(repo);
    }
    // It is only looked at when the pieces are opened.
    drop(repo);
    open_as_it_is(dir)
}

fn open_as_it_is(dir: &Path) -> Result<Repository> {
    ready();
    let nowhere_else: [&OsStr; 0] = [];
    Repository::open_ext(dir, RepositoryOpenFlags::NO_SEARCH, nowhere_else).map_err(|e| {
        match e.code() {
            git2::ErrorCode::NotFound => StoreError::NotFound,
            _ => StoreError::BadLibrary(e.message().to_owned()),
        }
    })
}

/// The file where Git notes down the versions that start the history although they say that they come from another one.
pub const SHALLOW: &str = "shallow";

/// Makes the history start again in some versions: what they come from cannot be read, and Git does not look for it.
pub fn cut_history(git_folder: &Path, versions: &BTreeSet<Oid>) -> Result<()> {
    if versions.is_empty() {
        return Ok(());
    }
    let lines: String = versions.iter().map(|v| format!("{v}\n")).collect();
    disk::write_whole(&git_folder.join(SHALLOW), lines.as_bytes())
}

/// Opens a library and lists what it has today. It fails if anything that is needed for that is damaged.
pub fn current(dir: &Path) -> Result<(Repository, Files)> {
    let repo = open(dir)?;
    // We do not use this one, but Git looks at it every time that the branch moves.
    repo.find_reference("HEAD")?;
    let head = target(&repo, HEAD)?.ok_or(StoreError::NotFound)?;
    let files = files_of(&repo, Some(head))?;
    Ok((repo, files))
}

/// The commit of a reference, if it exists.
pub fn target(repo: &Repository, name: &str) -> Result<Option<Oid>> {
    match repo.refname_to_id(name) {
        Ok(oid) => Ok(Some(oid)),
        Err(e) if e.code() == git2::ErrorCode::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn point(repo: &Repository, name: &str, to: Oid) -> Result<()> {
    repo.reference(name, to, true, "")?;
    Ok(())
}

pub fn forget(repo: &Repository, name: &str) -> Result<()> {
    match repo.find_reference(name) {
        Ok(mut r) => Ok(r.delete()?),
        Err(e) if e.code() == git2::ErrorCode::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

/// Removes the locks of the references that only who holds the library moves: whoever left them there is dead, and Git
/// would wait for them for ever.
pub fn drop_locks(git_folder: &Path) {
    for name in [HEAD, SHOWN, ORIGIN] {
        let _ = fs::remove_file(git_folder.join(format!("{name}.lock")));
    }
    for entry in fs::read_dir(git_folder.join(KEPT)).into_iter().flatten() {
        if let Ok(entry) = entry
            && entry.path().extension().is_some_and(|e| e == "lock")
        {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// What it means that something of our own versions cannot be read. A disk that does not let us read now is not damage:
/// it can be another program that has the file open.
pub fn damage(e: StoreError) -> StoreError {
    match e {
        StoreError::BadLibrary(why) | StoreError::Internal(why) => StoreError::Damaged(why),
        StoreError::NotFound => StoreError::Damaged("there are no versions".into()),
        other => other,
    }
}

/// A file of the format inside a commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub place: Place,
    pub oid: Oid,
}

/// The files of the format, by their path. The rest is not looked at.
pub type Files = BTreeMap<String, Known>;

/// The folders of the format, at the top of a library.
pub fn is_library_folder(name: &str) -> bool {
    name == "collections" || library_core::ItemKind::from_folder(name).is_some()
}

/// Lists what a tree has of the format. What is not safe, or does not belong inside a folder of the format, is left out
/// and noted down.
pub fn files(repo: &Repository, tree: &Tree) -> Result<(Files, Vec<Problem>)> {
    files_in(repo, String::new(), tree.id())
}

/// The same, only in one folder (`skills/voice/`).
fn files_in(repo: &Repository, folder: String, tree: Oid) -> Result<(Files, Vec<Problem>)> {
    let mut found = Files::new();
    let mut problems = Vec::new();
    let mut seen = 0usize;
    let mut pending = vec![(folder, tree)];
    let odb = repo.odb()?;
    while let Some((folder, id)) = pending.pop() {
        let tree = repo.find_tree(id)?;
        for entry in tree.iter() {
            seen += 1;
            if seen > MAX_FILES {
                return Err(StoreError::TooBig);
            }
            let top = folder.is_empty();
            let Ok(name) = entry.name() else {
                if !top {
                    problems.push(Problem::new(format!("{folder}?"), "unsafe_path"));
                }
                continue;
            };
            let path = format!("{folder}{name}");
            match (entry.kind(), entry.filemode()) {
                (Some(ObjectType::Tree), _) => {
                    if top && !is_library_folder(name) {
                        continue;
                    }
                    if path.matches('/').count() >= 4 {
                        problems.push(Problem::new(path, "unsafe_path"));
                        continue;
                    }
                    pending.push((format!("{path}/"), entry.id()));
                }
                (Some(ObjectType::Blob), 0o100644 | 0o100755 | 0o100664) => {
                    match place::understand(&path) {
                        Some(place) => {
                            let (size, _) = odb.read_header(entry.id())?;
                            if size > MAX_FILE {
                                problems.push(Problem::new(path, "too_big"));
                            } else {
                                found.insert(
                                    path,
                                    Known {
                                        place,
                                        oid: entry.id(),
                                    },
                                );
                            }
                        }
                        None if top => {}
                        None => problems.push(Problem::new(path, "not_known")),
                    }
                }
                // Links and submodules point somewhere else: nothing of a library may do that.
                _ => problems.push(Problem::new(path, "link")),
            }
        }
    }
    for path in place::same_names(found.keys().map(String::as_str), |_| false) {
        found.remove(&path);
        problems.push(Problem::new(path, "same_name"));
    }
    problems.sort();
    Ok((found, problems))
}

/// The files of one item in a version. Empty: it did not have it.
pub fn files_of_item(
    repo: &Repository,
    tree: &Tree,
    item: &ItemPath,
) -> Result<BTreeMap<String, Oid>> {
    let entry = |path: &str| match tree.get_path(Path::new(path)) {
        Ok(e) => Ok(Some(e)),
        Err(e) if e.code() == git2::ErrorCode::NotFound => Ok(None),
        Err(e) => Err(StoreError::from(e)),
    };
    let mut found = BTreeMap::new();
    if item.kind == ItemKind::Skill {
        let folder = item.to_string();
        if let Some(e) = entry(&folder)?.filter(|e| e.kind() == Some(ObjectType::Tree)) {
            let (files, _) = files_in(repo, format!("{folder}/"), e.id())?;
            found.extend(files.into_iter().map(|(path, known)| (path, known.oid)));
        }
    } else {
        for lang in Lang::ALL {
            let path = Place::Text {
                path: item.clone(),
                lang: Some(*lang),
            }
            .file();
            if let Some(e) = entry(&path)?.filter(|e| e.kind() == Some(ObjectType::Blob)) {
                found.insert(path, e.id());
            }
        }
    }
    Ok(found)
}

pub fn files_of(repo: &Repository, commit: Option<Oid>) -> Result<Files> {
    match commit {
        Some(c) => Ok(files(repo, &repo.find_commit(c)?.tree()?)?.0),
        None => Ok(Files::new()),
    }
}

/// The text of a blob. Everything in the format is text in UTF-8.
pub fn text(repo: &Repository, oid: Oid) -> Result<String> {
    let blob = repo.find_blob(oid)?;
    String::from_utf8(blob.content().to_vec())
        .map_err(|_| StoreError::BadLibrary("a file is not text".into()))
}

/// Whether a text says that it was made with an AI.
pub fn says_ai(repo: &Repository, path: &str, oid: Oid) -> bool {
    let Some(Place::Text { lang, .. }) = place::understand(path) else {
        return false;
    };
    let text = text(repo, oid).ok();
    text.is_some_and(|t| file::read(&t, lang).is_ok_and(|t| t.meta.ai_generated))
}

pub fn empty_tree(repo: &Repository) -> Result<Oid> {
    Ok(repo.treebuilder(None)?.write()?)
}

/// Whether a blob is text: everything in the format is.
pub fn is_text(repo: &Repository, oid: Oid) -> Result<bool> {
    Ok(std::str::from_utf8(repo.find_blob(oid)?.content()).is_ok())
}

/// A tree equal to `base` except in `changes` (`None` removes the file).
pub fn tree_with(
    repo: &Repository,
    base: Oid,
    changes: &BTreeMap<String, Option<Oid>>,
) -> Result<Oid> {
    let base = repo.find_tree(base)?;
    let changes: Vec<(&str, Option<Oid>)> = changes
        .iter()
        .map(|(path, to)| (path.as_str(), *to))
        .filter(|(path, to)| to.is_some() || base.get_path(Path::new(path)).is_ok())
        .collect();
    if changes.is_empty() {
        return Ok(base.id());
    }
    match folder_with(repo, Some(&base), "", &changes)? {
        Some(tree) => Ok(tree),
        None => empty_tree(repo),
    }
}

/// A folder with some changes in it; `None` if nothing is left. libgit2 has something similar, but it does not let a file
/// take the place of a folder, not even when the folder goes away in the same change.
fn folder_with(
    repo: &Repository,
    base: Option<&Tree>,
    above: &str,
    changes: &[(&str, Option<Oid>)],
) -> Result<Option<Oid>> {
    let mut entries = repo.treebuilder(base)?;
    let mut files = BTreeMap::new();
    let mut folders: BTreeMap<&str, Vec<(&str, Option<Oid>)>> = BTreeMap::new();
    for (path, to) in changes {
        match path.split_once('/') {
            Some((folder, rest)) => folders.entry(folder).or_default().push((rest, *to)),
            None => {
                files.insert(*path, *to);
            }
        }
    }
    // Something of others is there, usually a link to another folder. Taking it away would break it for them.
    let in_the_way = |name: &str| StoreError::BadLibrary(format!("`{above}{name}` is in the way"));
    // First what goes away, to leave its place free.
    for (name, _) in files.iter().filter(|(_, to)| to.is_none()) {
        if entries
            .get(name)?
            .is_some_and(|e| e.kind() != Some(ObjectType::Tree))
        {
            entries.remove(name)?;
        }
    }
    for (name, inside) in folders {
        let there = entries.get(name)?.map(|e| (e.id(), e.kind()));
        let under = match there {
            None => None,
            Some((id, Some(ObjectType::Tree))) => Some(repo.find_tree(id)?),
            Some(_) => return Err(in_the_way(name)),
        };
        match folder_with(repo, under.as_ref(), &format!("{above}{name}/"), &inside)? {
            Some(folder) => {
                entries.insert(name, folder, FileMode::Tree.into())?;
            }
            None if under.is_some() => entries.remove(name)?,
            None => {}
        }
    }
    for (name, to) in files {
        let Some(oid) = to else { continue };
        if entries
            .get(name)?
            .is_some_and(|e| e.kind() == Some(ObjectType::Tree))
        {
            return Err(in_the_way(name));
        }
        entries.insert(name, oid, FileMode::Blob.into())?;
    }
    if entries.is_empty() {
        return Ok(None);
    }
    Ok(Some(entries.write()?))
}

/// Writes a commit without moving any reference.
pub fn commit(
    repo: &Repository,
    parent: Option<Oid>,
    tree: Oid,
    who: &crate::Writer,
    message: &str,
) -> Result<Oid> {
    let signature = who.signature()?;
    let parent = parent.map(|p| repo.find_commit(p)).transpose()?;
    let parents: Vec<&git2::Commit> = parent.iter().collect();
    Ok(repo.commit(
        None,
        &signature,
        &signature,
        message,
        &repo.find_tree(tree)?,
        &parents,
    )?)
}
