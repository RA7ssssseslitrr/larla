//! Looking at a folder that a stranger may have made: nothing is followed, nothing is opened until its size and its type
//! are known, and there is a limit for everything.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use library_core::ItemKind;
use library_core::file::MAX_FILE;
use library_core::place::{MAX_LEVELS, Place, understand};
use library_core::safety::hidden;

/// More files than any real library has, counting folders.
const MAX_ENTRIES: usize = 100_000;
/// Everything that is read, together (200 MB): what the program accepts of a library that it did not have
/// (`MAX_TOTAL` in `library-store/src/arriving.rs`).
pub const MAX_TOTAL: u64 = 200 * 1024 * 1024;

/// What the public repository of a library has besides the library itself.
const HOUSEKEEPING: &[&str] = &[
    ".editorconfig",
    ".gitattributes",
    ".github",
    ".gitignore",
    "CODE_OF_CONDUCT.md",
    "CONTRIBUTING.md",
    "LICENSE",
    "LICENSE-CONTENT",
    "LICENSE.md",
    "README.es.md",
    "README.ja.md",
    "README.md",
    "README.pt-BR.md",
    "SECURITY.md",
];

/// A file of the format, not read yet.
#[derive(Debug)]
pub struct Found {
    pub path: String,
    pub place: Place,
    pub len: u64,
    full: PathBuf,
}

/// What is wrong with a file or folder without reading it.
#[derive(Debug, PartialEq, Eq)]
pub struct Problem {
    pub path: String,
    pub code: &'static str,
}

#[derive(Debug, Default)]
pub struct Contents {
    pub files: Vec<Found>,
    pub problems: Vec<Problem>,
}

impl Contents {
    fn problem(&mut self, path: impl Into<String>, code: &'static str) {
        self.problems.push(Problem {
            path: path.into(),
            code,
        });
    }
}

/// Why a library cannot be checked at all.
#[derive(Debug)]
pub enum Refusal {
    Folder(io::Error),
    TooManyFiles,
    TooMuchText,
}

/// The files of a folder. `strict`: also says what does not belong to a library at all; without it, that is left alone,
/// as the program does.
pub fn look(root: &Path, strict: bool) -> Result<Contents, Refusal> {
    let mut contents = Contents::default();
    let mut seen = 0usize;
    let mut pending = vec![(String::new(), root.to_path_buf())];
    while let Some((folder, dir)) = pending.pop() {
        let top = folder.is_empty();
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if top => return Err(Refusal::Folder(e)),
            Err(_) => {
                contents.problem(folder.trim_end_matches('/'), "cannot_open");
                continue;
            }
        };
        for entry in entries {
            seen += 1;
            if seen > MAX_ENTRIES {
                return Err(Refusal::TooManyFiles);
            }
            let Ok(entry) = entry else {
                contents.problem(folder.trim_end_matches('/'), "cannot_open");
                continue;
            };
            let name = entry.file_name();
            let is_text = name.to_str().is_some();
            let name = name.to_string_lossy();
            // The history of Git is not part of what is checked.
            if top && name == ".git" {
                continue;
            }
            let known = !top || name == "library.yaml" || is_library_folder(&name);
            if !strict && (!known || name.starts_with('.')) {
                continue;
            }
            let path = format!("{folder}{name}");
            let Ok(kind) = entry.file_type() else {
                contents.problem(path, "cannot_open");
                continue;
            };
            let is_housekeeping = top && is_housekeeping(&name);
            if kind.is_symlink() {
                contents.problem(path, "link");
            } else if !is_text || hidden::find(&name).is_some() {
                contents.problem(path, "strange_name");
            } else if is_housekeeping || folder.starts_with(".github/") {
                if kind.is_dir() {
                    pending.push((format!("{path}/"), entry.path()));
                }
            } else if !known {
                // Once for the whole folder.
                contents.problem(path, "not_in_format");
            } else if kind.is_dir() {
                if path.split('/').count() >= MAX_LEVELS {
                    contents.problem(path, "too_deep");
                } else {
                    pending.push((format!("{path}/"), entry.path()));
                }
            } else if !kind.is_file() {
                contents.problem(path, "not_a_file");
            } else if let Some(place) = understand(&path) {
                match entry.metadata() {
                    Ok(meta) if meta.len() > MAX_FILE as u64 => contents.problem(path, "too_big"),
                    Ok(meta) => contents.files.push(Found {
                        path,
                        place,
                        len: meta.len(),
                        full: entry.path(),
                    }),
                    Err(_) => contents.problem(path, "cannot_open"),
                }
            } else {
                contents.problem(path, "not_in_format");
            }
        }
    }
    contents.files.sort_by(|a, b| a.path.cmp(&b.path));
    contents
        .problems
        .sort_by(|a, b| (&a.path, a.code).cmp(&(&b.path, b.code)));
    contents.problems.dedup();
    Ok(contents)
}

/// Whether a path is of how a repository is looked after, also if the file is no longer there.
pub fn is_housekeeping(path: &str) -> bool {
    let top = path.split_once('/').map_or(path, |(top, _)| top);
    HOUSEKEEPING.contains(&top)
}

fn is_library_folder(name: &str) -> bool {
    name == "collections" || ItemKind::from_folder(name).is_some()
}

impl Found {
    /// The text of the file, or the code of what is wrong with it.
    pub fn read(&self) -> Result<String, &'static str> {
        read_text(&self.full)
    }
}

/// Reads a file of text. It never keeps more than one of the biggest files, even if it grew since it was measured.
pub fn read_text(path: &Path) -> Result<String, &'static str> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|f| f.take(MAX_FILE as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| "cannot_open")?;
    if bytes.len() > MAX_FILE {
        return Err("too_big");
    }
    String::from_utf8(bytes).map_err(|_| "not_text")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, path: &str, bytes: &[u8]) {
        let to = root.join(path);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::write(to, bytes).unwrap();
    }

    fn codes(root: &Path, strict: bool) -> Vec<(String, &'static str)> {
        let found = look(root, strict).unwrap();
        found
            .problems
            .into_iter()
            .map(|p| (p.path, p.code))
            .collect()
    }

    #[test]
    fn only_the_places_of_the_format_are_files() {
        let dir = tempfile::tempdir().unwrap();
        for path in [
            "library.yaml",
            "prompts/a.en.md",
            "skills/s/SKILL.md",
            "skills/s/references/a.csv",
            ".git/config",
            ".git/hooks/pre-commit",
            "README.md",
            ".github/workflows/check.yml",
            "notes/a.txt",
            "prompts/B.en.md",
            "prompts/.DS_Store",
            "skills/s/run.sh",
            "skills/s/a/b/c/d.md",
        ] {
            write(dir.path(), path, b"x");
        }
        let found = look(dir.path(), true).unwrap();
        let files: Vec<&str> = found.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            files,
            [
                "library.yaml",
                "prompts/a.en.md",
                "skills/s/SKILL.md",
                "skills/s/references/a.csv"
            ]
        );
        assert_eq!(
            codes(dir.path(), true),
            [
                ("notes".into(), "not_in_format"),
                ("prompts/.DS_Store".into(), "not_in_format"),
                ("prompts/B.en.md".into(), "not_in_format"),
                ("skills/s/a/b".into(), "too_deep"),
                ("skills/s/run.sh".into(), "not_in_format"),
            ]
        );
        // What the program does not even look at is not a problem of a library of one's own.
        assert_eq!(
            codes(dir.path(), false),
            [
                ("prompts/B.en.md".into(), "not_in_format"),
                ("skills/s/a/b".into(), "too_deep"),
                ("skills/s/run.sh".into(), "not_in_format"),
            ]
        );
    }

    #[test]
    fn a_huge_file_is_not_read() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("prompts")).unwrap();
        // It says that it is 1 GB. Outside Windows it takes nothing on the disk.
        let huge = File::create(dir.path().join("prompts/a.en.md")).unwrap();
        huge.set_len(1 << 30).unwrap();
        assert_eq!(
            codes(dir.path(), false),
            [("prompts/a.en.md".into(), "too_big")]
        );
        assert_eq!(
            read_text(&dir.path().join("prompts/a.en.md")),
            Err("too_big")
        );
    }

    #[cfg(unix)]
    #[test]
    fn links_and_pipes_are_never_opened() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("prompts")).unwrap();
        symlink("/etc/passwd", dir.path().join("prompts/a.en.md")).unwrap();
        symlink("..", dir.path().join("prompts/loop")).unwrap();
        symlink("/", dir.path().join("skills")).unwrap();
        symlink("/etc", dir.path().join(".github")).unwrap();
        // Opening it would wait forever.
        let pipe = dir.path().join("prompts/b.en.md");
        assert!(
            std::process::Command::new("mkfifo")
                .arg(&pipe)
                .status()
                .unwrap()
                .success()
        );
        assert_eq!(
            codes(dir.path(), true),
            [
                (".github".into(), "link"),
                ("prompts/a.en.md".into(), "link"),
                ("prompts/b.en.md".into(), "not_a_file"),
                ("prompts/loop".into(), "link"),
                ("skills".into(), "link"),
            ]
        );
        assert!(look(dir.path(), true).unwrap().files.is_empty());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn names_that_are_not_text() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let dir = tempfile::tempdir().unwrap();
        let prompts = dir.path().join("prompts");
        fs::create_dir(&prompts).unwrap();
        fs::write(prompts.join(OsStr::from_bytes(b"\xff\xfe.en.md")), "x").unwrap();
        fs::write(prompts.join("a\u{202e}dm.en.md"), "x").unwrap();
        fs::write(prompts.join("a\n::error::x.en.md"), "x").unwrap();
        let found = codes(dir.path(), false);
        assert_eq!(found.len(), 3);
        assert_eq!(
            found
                .iter()
                .filter(|(_, code)| *code == "strange_name")
                .count(),
            2
        );
    }

    #[test]
    fn what_is_not_a_folder() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(
            look(&dir.path().join("nothing"), true),
            Err(Refusal::Folder(_))
        ));
        write(dir.path(), "a", b"x");
        assert!(matches!(
            look(&dir.path().join("a"), true),
            Err(Refusal::Folder(_))
        ));
        write(dir.path(), "b", b"\xff\x00");
        assert_eq!(read_text(&dir.path().join("b")), Err("not_text"));
        assert_eq!(read_text(&dir.path().join("none")), Err("cannot_open"));
    }
}
