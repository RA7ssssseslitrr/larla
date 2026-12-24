//! What comes from a shared library waits apart, as Git does with what it receives, until it was measured and the person
//! agreed. Only then its pieces go with those of the library. If something fails or is not wanted, nothing is left.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::Duration;

use git2::{ObjectType, Oid, Repository, RepositoryInitOptions};
use library_core::file::MAX_FILE;
use tempfile::TempDir;

use crate::compare::folder;
use crate::error::{Result, StoreError};
use crate::git::{self, MAX_FILES, is_library_folder};
use crate::remote::{self, Access, Fetched, RemoteUrl, Watch};

/// The files of a shared library, all together: 200 MB. In the pieces of Git one text that is repeated is there only once,
/// so what is downloaded says nothing about what is written on the disk.
const MAX_TOTAL: u64 = 200 * 1024 * 1024;
/// How much a library that is already bigger can grow at once: only its own people made it so big.
const MAX_GROWTH: u64 = 20 * 1024 * 1024;
const MAX_VERSIONS: usize = 300_000;

const APART: &str = "arriving-";

pub(crate) struct Arriving {
    /// It sees the pieces of the library, and writes only in its own folder. It has none of the references of the library,
    /// so the site is not told about them. It goes before `apart` because Windows does not remove what is open.
    pub repo: Repository,
    apart: TempDir,
    pieces: PathBuf,
    known: Option<Oid>,
}

impl Arriving {
    /// `known`: what the site had the last time.
    pub fn start(library: &Path, known: Option<Oid>) -> Result<Arriving> {
        git::ready();
        let home = library.join(".git");
        remove_old(&home, APART);
        let apart = tempfile::Builder::new().prefix(APART).tempdir_in(&home)?;
        let mut options = RepositoryInitOptions::new();
        options
            .bare(true)
            .external_template(false)
            .initial_head("main")?;
        let repo = Repository::init_opts(apart.path(), &options)?;
        // What stays has to be on the disk before a reference says that it is there.
        repo.config()?.set_bool("core.fsyncObjectFiles", true)?;
        drop(repo);
        let info = apart.path().join("objects/info");
        fs::create_dir_all(&info)?;
        fs::write(info.join("alternates"), "../../objects\n")?;
        // Where the history of the library was cut, it is also cut here: the first name is what Git tells the site, and
        // forgets after receiving. The second one stays.
        if let Ok(cut) = fs::read(home.join(git::SHALLOW)) {
            let info = apart.path().join("info");
            fs::create_dir_all(&info)?;
            fs::write(apart.path().join(git::SHALLOW), &cut)?;
            fs::write(info.join("grafts"), &cut)?;
        }
        let arriving = Arriving {
            repo: git::open(apart.path())?,
            pieces: home.join("objects"),
            apart,
            known,
        };
        if let Some(known) = known {
            arriving.tell(known)?;
        }
        Ok(arriving)
    }

    /// The site has this version: from now on it only sends the rest.
    fn tell(&self, version: Oid) -> Result<()> {
        git::point(&self.repo, &format!("refs/heads/{version}"), version)
    }

    /// Brings what the site has under a name and measures it.
    pub fn bring(&self, url: &RemoteUrl, what: &str, access: Access) -> Result<Fetched> {
        let watch = Watch::new(access);
        let fetched = remote::fetch(&self.repo, url, what, &watch)?;
        if let Some(commit) = fetched.commit
            && Some(commit) != self.known
        {
            measure(&self.repo, commit, self.known, &watch)?;
            self.tell(commit)?;
        }
        Ok(fetched)
    }

    /// Puts everything with the pieces of the library.
    pub fn keep(self) -> Result<()> {
        let Arriving {
            repo,
            apart,
            pieces,
            ..
        } = self;
        drop(repo);
        let mut all = Vec::new();
        let mut folders = Vec::new();
        for folder in fs::read_dir(apart.path().join("objects"))? {
            let folder = folder?;
            if folder.file_name() == "info" || !folder.file_type()?.is_dir() {
                continue;
            }
            let to = pieces.join(folder.file_name());
            fs::create_dir_all(&to)?;
            for piece in fs::read_dir(folder.path())? {
                let piece = piece?;
                all.push((piece.path(), to.join(piece.file_name())));
            }
            folders.push(to);
        }
        // The index of a pack goes after it: without its pack it would announce pieces that are not there.
        all.sort_by_key(|(from, _)| from.extension().is_some_and(|e| e == "idx"));
        for (from, to) in all {
            if !to.exists() {
                fs::rename(from, to)?;
            }
        }
        for folder in folders {
            // So that a power cut does not forget the new names. Windows does not let a folder be opened, nor needs it.
            if let Ok(folder) = File::open(folder) {
                let _ = folder.sync_all();
            }
        }
        Ok(())
    }
}

/// Removes what a program that was closed in the middle left more than a day ago.
pub(crate) fn remove_old(folder: &Path, prefix: &str) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|at| at.elapsed().is_ok_and(|e| e > Duration::from_secs(86_400)));
        if old && entry.file_name().to_string_lossy().starts_with(prefix) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

/// Refuses what is too big before anything of it is used. A few hundred bytes can say that the same text is there a
/// million times.
fn measure(repo: &Repository, commit: Oid, known: Option<Oid>, watch: &Watch) -> Result<()> {
    let mut walk = repo.revwalk()?;
    walk.push(commit)?;
    if let Some(known) = known {
        walk.hide(known)?;
    }
    for (n, version) in walk.enumerate() {
        version.map_err(|_| StoreError::BadLibrary("a version is missing".into()))?;
        if n >= MAX_VERSIONS {
            return Err(StoreError::TooBig);
        }
        if n % 1_000 == 0 {
            watch.check()?;
        }
    }
    fits(repo, commit, known, watch)
}

/// Refuses the files of a version that are too big all together. The same is asked of what is about to be sent: the
/// others would not receive it.
pub(crate) fn fits(
    repo: &Repository,
    commit: Oid,
    known: Option<Oid>,
    watch: &Watch,
) -> Result<()> {
    let size = size_of(repo, commit, watch)?;
    if size > MAX_TOTAL {
        let before = known.map(|k| size_of(repo, k, watch)).transpose()?;
        if size > most(before.unwrap_or(0)) {
            return Err(StoreError::TooBig);
        }
    }
    Ok(())
}

/// The biggest that a library can be, if it was already `before`.
fn most(before: u64) -> u64 {
    if before > MAX_TOTAL {
        before.saturating_add(MAX_GROWTH)
    } else {
        MAX_TOTAL
    }
}

/// What the files of the format of a version take on the disk.
fn size_of(repo: &Repository, commit: Oid, watch: &Watch) -> Result<u64> {
    let odb = repo.odb()?;
    let (mut size, mut seen) = (0u64, 0usize);
    let mut pending = vec![(0, repo.find_commit(commit)?.tree_id())];
    while let Some((depth, id)) = pending.pop() {
        watch.check()?;
        for entry in folder(repo, id)?.iter() {
            seen += 1;
            if seen > MAX_FILES {
                return Err(StoreError::TooBig);
            }
            match entry.kind() {
                Some(ObjectType::Tree)
                    if depth > 0 || entry.name().is_ok_and(is_library_folder) =>
                {
                    // Deeper than this there is nothing of the format.
                    if depth < 4 {
                        pending.push((depth + 1, entry.id()));
                    }
                }
                Some(ObjectType::Blob)
                    if depth > 0 || entry.name().is_ok_and(|n| n == "library.yaml") =>
                {
                    let (len, _) = odb.read_header(entry.id())?;
                    // Those that are bigger are never written.
                    if len <= MAX_FILE {
                        size += len as u64;
                    }
                }
                _ => {}
            }
        }
    }
    Ok(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_big_library_of_ones_own_goes_on_working() {
        const MB: u64 = 1024 * 1024;
        assert_eq!(most(0), 200 * MB);
        assert_eq!(most(150 * MB), 200 * MB);
        // It could only get there by what its own people wrote: it is not refused because somebody corrected a text.
        assert_eq!(most(500 * MB), 520 * MB);
    }

    #[test]
    fn what_was_left_in_the_middle_is_cleaned_only_when_it_is_old() {
        let dir = TempDir::new().unwrap();
        for name in ["arriving-old", "arriving-new", "objects"] {
            fs::create_dir(dir.path().join(name)).unwrap();
            fs::write(dir.path().join(name).join("x"), "x").unwrap();
        }
        for name in ["arriving-old", "objects"] {
            let old = std::time::SystemTime::now() - Duration::from_secs(100_000);
            let mut options = File::options();
            options.read(true);
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                // FILE_FLAG_BACKUP_SEMANTICS: without it, Windows does not open a folder.
                options.write(true).custom_flags(0x0200_0000);
            }
            let folder = options.open(dir.path().join(name)).unwrap();
            folder.set_modified(old).unwrap();
        }
        remove_old(dir.path(), APART);
        assert!(!dir.path().join("arriving-old").exists());
        assert!(dir.path().join("arriving-new").exists());
        assert!(dir.path().join("objects").exists());
    }
}
