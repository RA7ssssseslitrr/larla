//! The folder of a library on the disk: what the person can see and open with any other program.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use library_core::file::MAX_FILE;
use library_core::place::{self, Place};

use crate::error::{Result, StoreError};
use crate::git::{MAX_FILES, is_library_folder};
use crate::library::Problem;

/// How the files that are still being written are called.
const WRITING: &str = ".writing-";
/// Something half written that is older than this was left by a crash.
const ABANDONED: Duration = Duration::from_secs(24 * 60 * 60);

pub struct Found {
    pub path: String,
    pub place: Place,
    pub len: u64,
    pub modified: Option<SystemTime>,
}

#[derive(Default)]
pub struct Scan {
    pub found: Vec<Found>,
    pub problems: Vec<Problem>,
    /// There were more files than the program looks at, so what is not in `found` can be there.
    pub cut: bool,
}

/// The files of the format that are in the folder. Links are never followed. What cannot be looked at is noted down and
/// the rest goes on. `known`: the files that the library already had.
pub fn scan(root: &Path, known: impl Fn(&str) -> bool) -> Result<Scan> {
    let mut scan = Scan::default();
    let mut seen = 0usize;
    let mut pending = vec![(String::new(), root.to_path_buf())];
    while let Some((folder, dir)) = pending.pop() {
        let top = folder.is_empty();
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if top => return Err(e.into()),
            Err(_) => {
                let folder = folder.trim_end_matches('/');
                scan.problems.push(Problem::new(folder, "unreadable"));
                continue;
            }
        };
        for entry in entries {
            let looked = entry.and_then(|e| Ok((e.file_name(), e.file_type()?, e.metadata()?)));
            let (name, kind, meta) = match looked {
                Ok(looked) => looked,
                Err(e) => {
                    // One that goes away while it is being looked at says nothing; the rest is a folder without permission.
                    if e.kind() != ErrorKind::NotFound {
                        let folder = folder.trim_end_matches('/');
                        scan.problems.push(Problem::new(folder, "unreadable"));
                    }
                    scan.cut = true;
                    continue;
                }
            };
            seen += 1;
            if seen > MAX_FILES {
                let limit = MAX_FILES.to_string();
                scan.problems.push(Problem::new(limit, "too_many"));
                scan.cut = true;
                return Ok(finish(scan, known));
            }
            let Some(name) = name.to_str() else {
                scan.problems.push(Problem::new(
                    format!("{folder}{}", name.to_string_lossy()),
                    "unsafe_path",
                ));
                continue;
            };
            if name.starts_with(WRITING) {
                remove_if_abandoned(&dir.join(name));
            }
            // Hidden files: ours while we write them, and those that systems leave everywhere (`.DS_Store`).
            if name.starts_with('.') || (top && !is_library_folder(name) && name != "library.yaml")
            {
                continue;
            }
            let name = usual_name(name, |usual| fs::symlink_metadata(dir.join(usual)).is_ok());
            let path = format!("{folder}{name}");
            if kind.is_symlink() {
                scan.problems.push(Problem::new(path, "link"));
            } else if kind.is_dir() {
                if path.matches('/').count() >= 4 {
                    scan.problems.push(Problem::new(path, "unsafe_path"));
                } else {
                    let at = dir.join(&name);
                    pending.push((format!("{path}/"), at));
                }
            } else if let Some(place) = place::understand(&path) {
                if meta.len() > MAX_FILE as u64 {
                    scan.problems.push(Problem::new(path, "too_big"));
                } else {
                    scan.found.push(Found {
                        path,
                        place,
                        len: meta.len(),
                        modified: meta.modified().ok(),
                    });
                }
            } else {
                scan.problems.push(Problem::new(path, "not_known"));
            }
        }
    }
    Ok(finish(scan, known))
}

fn finish(mut scan: Scan, known: impl Fn(&str) -> bool) -> Scan {
    let mixed = place::same_names(scan.found.iter().map(|f| f.path.as_str()), known);
    scan.found.retain(|f| !mixed.contains(&f.path));
    let mixed = mixed.into_iter().map(|p| Problem::new(p, "same_name"));
    scan.problems.extend(mixed);
    scan.problems.sort();
    scan
}

/// Old disks of macOS give back the accents apart from their letters, whatever way they were written. If the usual way
/// of writing the name opens the file too, it is the same one and that is its name.
fn usual_name(name: &str, opens: impl Fn(&str) -> bool) -> String {
    let usual = place::usual_spelling(name);
    if usual != name && opens(&usual) {
        usual
    } else {
        name.to_owned()
    }
}

/// Where a file of the format goes. Fails if a folder on the way is a link, because it would write somewhere else.
fn inside(root: &Path, path: &str) -> Result<PathBuf> {
    let mut at = root.to_path_buf();
    let mut parts = path.split('/').peekable();
    while let Some(part) = parts.next() {
        at.push(part);
        if parts.peek().is_some() {
            match fs::symlink_metadata(&at) {
                Ok(m) if m.is_dir() => {}
                Ok(_) => {
                    return Err(StoreError::BadLibrary(format!(
                        "`{path}` goes through a link"
                    )));
                }
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
    }
    Ok(at)
}

/// Whether a file is not there for sure. A folder that is a link, or a disk that does not answer, say nothing about what
/// was in them.
pub fn is_gone(root: &Path, path: &str) -> bool {
    inside(root, path).is_ok_and(
        |at| matches!(fs::symlink_metadata(at), Err(e) if e.kind() == ErrorKind::NotFound),
    )
}

/// What there is in the place of a file, just before touching it.
pub enum There {
    Nothing,
    Text(Vec<u8>),
    /// Too big or not a text: it cannot be a version.
    Other,
    /// A link or a folder with things: it is of the person, and the reason why it is left alone.
    NotOurs(&'static str),
}

pub fn look(root: &Path, path: &str) -> There {
    let at = match inside(root, path) {
        Ok(at) => at,
        Err(StoreError::BadLibrary(_)) => return There::NotOurs("link"),
        Err(_) => return There::NotOurs("not_written"),
    };
    let meta = match fs::symlink_metadata(&at) {
        Ok(meta) => meta,
        Err(e) if e.kind() == ErrorKind::NotFound => return There::Nothing,
        Err(_) => return There::NotOurs("not_written"),
    };
    if meta.is_symlink() {
        return There::NotOurs("link");
    }
    if meta.is_dir() {
        // An empty one is only what was left of something else.
        return match fs::remove_dir(&at) {
            Ok(()) => There::Nothing,
            Err(_) => There::NotOurs("not_written"),
        };
    }
    if meta.len() > MAX_FILE as u64 {
        return There::Other;
    }
    match fs::read(&at) {
        Ok(bytes) if std::str::from_utf8(&bytes).is_ok() => There::Text(bytes),
        Ok(_) => There::Other,
        Err(e) if e.kind() == ErrorKind::NotFound => There::Nothing,
        Err(_) => There::NotOurs("not_written"),
    }
}

/// Writes a whole file or nothing: first beside it, then in its place. It is not sure in the disk until
/// [`flush_folders`].
pub fn write(root: &Path, path: &str, bytes: &[u8]) -> Result<()> {
    put(&inside(root, path)?, bytes)
}

/// Writes a file of the program, making its folder if needed: whole, or nothing.
pub fn write_whole(to: &Path, bytes: &[u8]) -> Result<()> {
    put(to, bytes)?;
    if let Some(folder) = to.parent() {
        flush_folder(folder);
    }
    Ok(())
}

fn put(to: &Path, bytes: &[u8]) -> Result<()> {
    let folder = to.parent().ok_or(StoreError::Invalid("path"))?;
    fs::create_dir_all(folder)?;
    let (file, beside) = new_beside(folder)?;
    let done = fill(file, to, bytes).and_then(|()| put_in_place(&beside, to));
    if done.is_err() {
        let _ = fs::remove_file(&beside);
    }
    Ok(done?)
}

/// A new file in a folder, that only its owner can read. With the functions of the standard library, which are the ones
/// that know how to write a path of more than 260 letters in Windows.
fn new_beside(folder: &Path) -> io::Result<(File, PathBuf)> {
    static NUMBER: AtomicU32 = AtomicU32::new(0);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    loop {
        let number = NUMBER.fetch_add(1, Ordering::Relaxed);
        let beside = folder.join(format!("{WRITING}{}-{number}", std::process::id()));
        match options.open(&beside) {
            // Left by another process that had this number.
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            opened => return Ok((opened?, beside)),
        }
    }
}

fn fill(mut file: File, to: &Path, bytes: &[u8]) -> io::Result<()> {
    file.write_all(bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Whoever could read what was there can read it now, and nobody else.
        let mode = fs::metadata(to)
            .map(|m| m.permissions().mode() & 0o777)
            .unwrap_or(0o644);
        file.set_permissions(fs::Permissions::from_mode(mode))?;
    }
    #[cfg(not(unix))]
    let _ = to;
    file.sync_all()
}

/// In Windows an antivirus or a search program can have the file, or one of a folder, open for an instant: like npm and VS Code, it is tried
/// again for a while.
pub(crate) fn put_in_place(beside: &Path, to: &Path) -> io::Result<()> {
    let mut wait = Duration::from_millis(10);
    loop {
        match fs::rename(beside, to) {
            Err(e)
                if cfg!(windows)
                    && e.kind() == ErrorKind::PermissionDenied
                    && wait < Duration::from_millis(500) =>
            {
                std::thread::sleep(wait);
                wait *= 2;
            }
            done => return done,
        }
    }
}

/// Forces the names of a folder to the disk: until then, a power cut can take away a file that was just written, or give
/// back one that was removed. Windows does it by itself.
pub fn flush_folder(folder: &Path) {
    #[cfg(unix)]
    if let Ok(folder) = File::open(folder) {
        let _ = folder.sync_all();
    }
    #[cfg(not(unix))]
    let _ = folder;
}

/// The same for all the folders of some files, up to the one of the library.
pub fn flush_folders<'a>(root: &Path, paths: impl IntoIterator<Item = &'a str>) {
    let mut folders = BTreeSet::new();
    for path in paths {
        folders.insert("");
        folders.extend(path.match_indices('/').map(|(at, _)| &path[..at]));
    }
    for folder in folders {
        flush_folder(&root.join(folder));
    }
}

/// When a file was written, in Unix seconds.
pub fn date(root: &Path, path: &str) -> i64 {
    let at = fs::metadata(root.join(path)).and_then(|m| m.modified());
    let since = at.ok().and_then(|at| at.duration_since(UNIX_EPOCH).ok());
    since.map_or(0, |s| s.as_secs() as i64)
}

pub fn read(root: &Path, path: &str) -> Result<Vec<u8>> {
    Ok(fs::read(inside(root, path)?)?)
}

/// The bytes of a file, if it is one of at most `most`. A link is not followed.
pub fn read_file(root: &Path, path: &str, most: u64) -> Option<Vec<u8>> {
    let at = inside(root, path).ok()?;
    let meta = fs::symlink_metadata(&at).ok()?;
    let fits = meta.is_file() && meta.len() <= most;
    fits.then(|| fs::read(&at).ok())?
}

/// Removes a file, and the folders that are left empty.
pub fn remove(root: &Path, path: &str) -> Result<()> {
    let at = inside(root, path)?;
    match fs::remove_file(&at) {
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(e.into()),
        _ => {}
    }
    let mut folder = at.parent();
    while let Some(f) = folder.filter(|f| *f != root && f.starts_with(root)) {
        if fs::remove_dir(f).is_err() {
            break;
        }
        folder = f.parent();
    }
    Ok(())
}

/// Gives a file another name in the same folder, to leave its place free without losing it. Returns its new path. Every
/// text in the folder of a skill is part of it, so one from there goes next to that folder.
pub fn put_beside(root: &Path, path: &str) -> Result<String> {
    let at = inside(root, path)?;
    let in_a_skill = path.strip_prefix("skills/").map(|p| p.replace('/', " "));
    let (folder, name) = match &in_a_skill {
        Some(name) => ("skills", name.as_str()),
        None => path.rsplit_once('/').unwrap_or(("", path)),
    };
    for number in 2..1_000 {
        let beside = beside_name(name, number);
        let to = root.join(folder).join(&beside);
        if matches!(fs::symlink_metadata(&to), Err(e) if e.kind() == ErrorKind::NotFound) {
            fs::rename(&at, &to)?;
            return Ok(match folder {
                "" => beside,
                folder => format!("{folder}/{beside}"),
            });
        }
    }
    Err(StoreError::AlreadyExists)
}

/// `x.en.md` → `x.en (2).md`, as the systems do when they copy a file: it is opened with the same program, and it is not
/// the name of an item.
pub fn beside_name(name: &str, number: u32) -> String {
    match name.rsplit_once('.') {
        Some((stem, extension)) => format!("{stem} ({number}).{extension}"),
        None => format!("{name} ({number})"),
    }
}

/// Removes the files that a crash left half written in a folder. Only if they are old: another window can be working on a
/// recent one.
pub fn clean(folder: &Path) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        if entry.file_name().to_string_lossy().starts_with(WRITING) {
            remove_if_abandoned(&entry.path());
        }
    }
}

/// Whether there is something of a library in a folder.
pub fn has_files(root: &Path) -> bool {
    scan(root, |_| true).is_ok_and(|s| !s.found.is_empty() || !s.problems.is_empty())
}

fn remove_if_abandoned(path: &Path) {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return;
    };
    let old = meta
        .modified()
        .is_ok_and(|m| m.elapsed().is_ok_and(|e| e > ABANDONED));
    if old {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_comes_back_with_its_accents_apart_is_the_same_file() {
        let apart = "gui\u{301}a.md";
        // An old disk of macOS opens it written in both ways.
        assert_eq!(usual_name(apart, |_| true), "guía.md");
        // For any other disk they are two names, and the usual one is not there.
        assert_eq!(usual_name(apart, |_| false), apart);
        assert_eq!(usual_name("guía.md", |_| true), "guía.md");
        assert_eq!(usual_name("a.md", |_| true), "a.md");
    }

    #[test]
    fn the_name_beside_is_opened_with_the_same_program_and_is_not_of_the_library() {
        let root = tempfile::tempdir().unwrap();
        for (path, beside) in [
            ("prompts/x.en.md", "prompts/x.en (2).md"),
            ("library.yaml", "library (2).yaml"),
            ("skills/s/SKILL.md", "skills/s SKILL (2).md"),
            ("skills/s/more/a.md", "skills/s more a (2).md"),
        ] {
            let at = root.path().join(path);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(&at, path).unwrap();
            assert_eq!(put_beside(root.path(), path).unwrap(), beside);
            assert_eq!(fs::read_to_string(root.path().join(beside)).unwrap(), path);
            assert!(!at.exists());
            assert_eq!(place::understand(beside), None);
        }
    }

    #[test]
    fn only_a_file_that_is_surely_missing_is_gone() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("prompts")).unwrap();
        fs::write(root.path().join("prompts/a.en.md"), "x").unwrap();
        fs::write(root.path().join("guides"), "a file").unwrap();
        assert!(!is_gone(root.path(), "prompts/a.en.md"));
        assert!(is_gone(root.path(), "prompts/b.en.md"));
        assert!(is_gone(root.path(), "agents/b.en.md"));
        assert!(!is_gone(root.path(), "guides/b.en.md"));
    }
}
