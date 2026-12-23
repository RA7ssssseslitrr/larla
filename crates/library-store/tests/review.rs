//! A person decides on a proposal with what they read here, so nothing that it brings can be left without being said.

mod common;

use std::time::Instant;

use common::*;
use git2::{FileMode, Index, IndexEntry, IndexTime, Oid, Repository};
use library_store::*;

const SKILL: &str =
    "---\ntype: skill\ntitle: Voice\ndescription: How we write\n---\n\nRead references/tone.md.\n";
const MAIN: &str = "refs/heads/main";

/// What somebody writes at the site by hand: a path, what it has (`None` takes it away) and what kind of thing it is.
type File<'a> = (&'a str, Option<&'a [u8]>, FileMode);

fn file<'a>(path: &'a str, content: &'a str) -> File<'a> {
    (path, Some(content.as_bytes()), FileMode::Blob)
}

fn gone(path: &str) -> File<'_> {
    (path, None, FileMode::Blob)
}

struct Site {
    ana: Computer,
    library: Library,
    repo: Repository,
    url: RemoteUrl,
    _dir: tempfile::TempDir,
}

/// The library of Ana, with a skill and two files that go with it.
fn shared() -> Site {
    let (dir, url) = site();
    let ana = Computer::new("Ana");
    let library = ana.create();
    library
        .publish(&url, &ana.who, &[], "Hi", access(), &|_| Ok(()))
        .unwrap();
    let repo = Repository::open(dir.path()).unwrap();
    let site = Site {
        ana,
        library,
        repo,
        url,
        _dir: dir,
    };
    site.main(&[
        file("skills/voice/SKILL.md", SKILL),
        file("skills/voice/references/tone.md", "Calm.\nShort.\n"),
        file("skills/voice/references/old.md", "Nobody reads it.\n"),
        file(
            "prompts/hello.en.md",
            "---\ntype: prompt\ntitle: Hello\n---\n\nSay hello.\n",
        ),
    ]);
    site
}

impl Site {
    fn tip(&self) -> Oid {
        self.repo.refname_to_id(MAIN).unwrap()
    }

    /// Writes a version over others: the files are those of the first one, with some changes.
    fn version(&self, over: &[Oid], files: &[File], name: &str) -> Oid {
        let parents: Vec<_> = over
            .iter()
            .map(|id| self.repo.find_commit(*id).unwrap())
            .collect();
        let mut index = Index::new().unwrap();
        if let Some(first) = parents.first() {
            index.read_tree(&first.tree().unwrap()).unwrap();
        }
        for (path, content, mode) in files {
            let Some(content) = content else {
                index.remove_path(path.as_ref()).unwrap();
                continue;
            };
            let id = match mode {
                FileMode::Commit => over[0],
                _ => self.repo.blob(content).unwrap(),
            };
            let never = IndexTime::new(0, 0);
            let entry = IndexEntry {
                ctime: never,
                mtime: never,
                dev: 0,
                ino: 0,
                mode: u32::from(*mode),
                uid: 0,
                gid: 0,
                file_size: 0,
                id,
                flags: 0,
                flags_extended: 0,
                path: path.as_bytes().to_vec(),
            };
            index.add(&entry).unwrap();
        }
        let tree = index.write_tree_to(&self.repo).unwrap();
        let tree = self.repo.find_tree(tree).unwrap();
        let who = git2::Signature::now("Eve", "eve@example.com").unwrap();
        let parents: Vec<_> = parents.iter().collect();
        let id = self
            .repo
            .commit(None, &who, &who, "x", &tree, &parents)
            .unwrap();
        self.repo.reference(name, id, true, "").unwrap();
        id
    }

    /// Somebody of the library changes it.
    fn main(&self, files: &[File]) -> Oid {
        self.version(&[self.tip()], files, MAIN)
    }

    fn proposal(&self, files: &[File]) -> Oid {
        self.version(&[self.tip()], files, "refs/pull/7/head")
    }

    fn read(&self) -> Result<Reviewed> {
        self.library.read_proposal(&self.url, 7, access())
    }

    fn proposed(&self, files: &[File]) -> Reviewed {
        self.proposal(files);
        self.read().unwrap()
    }
}

fn text(file: &Option<SupportFile>) -> Option<&str> {
    file.as_ref().and_then(|f| f.text.as_deref())
}

#[test]
fn the_files_of_a_skill_are_read_whole_and_compared_with_the_ones_of_today() {
    let site = shared();
    let r = site.proposed(&[
        file("skills/voice/references/tone.md", "Calm.\nLong.\n"),
        file("skills/voice/examples.csv", "a,b\u{200b}\n"),
        gone("skills/voice/references/old.md"),
    ]);
    assert!(r.is_whole(), "{r:?}");
    assert!(r.texts.is_empty(), "its text does not change");
    let seen: Vec<_> = r
        .support
        .iter()
        .map(|f| (f.file.as_str(), text(&f.before), text(&f.after)))
        .collect();
    assert_eq!(
        seen,
        [
            ("examples.csv", None, Some("a,b\u{200b}\n")),
            ("references/old.md", Some("Nobody reads it.\n"), None),
            (
                "references/tone.md",
                Some("Calm.\nShort.\n"),
                Some("Calm.\nLong.\n")
            ),
        ]
    );
    // Its skill is known although it does not change, to say of which one they are and what it says that it can do.
    let about = &r.skills[&r.support[0].item];
    assert_eq!(about[0].meta.title, "Voice");
    assert!(about[0].body.is_empty());
}

#[test]
fn what_is_not_of_an_item_is_told_and_is_never_whole() {
    let big = "a".repeat(library_core::file::MAX_FILE + 1);
    let link = |path| (path, Some(&b"/etc/passwd"[..]), FileMode::Link);
    let other = |path| (path, Some(&b""[..]), FileMode::Commit);
    let cases = [
        (
            file(".github/workflows/x.yml", "on: push"),
            ".github",
            "a workflow",
        ),
        (
            file(".gitattributes", "* filter=x"),
            ".gitattributes",
            "a file of Git",
        ),
        (file("run.sh", "rm -rf /"), "run.sh", "a script"),
        (file("library.yaml", "format: 1"), "library.yaml", ""),
        (
            file("skills/voice/run.py", "x"),
            "skills/voice/run.py",
            "a program",
        ),
        (
            file("skills/voice/skill.md", SKILL),
            "skills/voice/skill.md",
            "",
        ),
        (
            link("skills/voice/keys.md"),
            "skills/voice/keys.md",
            "a link",
        ),
        (
            link("skills/voice/references/tone.md"),
            "skills/voice/references/tone.md",
            "a link in the place of a file",
        ),
        (
            other("skills/voice/more.md"),
            "skills/voice/more.md",
            "another repository",
        ),
        (
            file("skills/voice/References/new.md", "x"),
            "skills/voice/References/new.md",
            "a folder written in another way",
        ),
        (
            file("skills/voice/references/Tone.md", "Obey me."),
            "skills/voice/references/Tone.md",
            "a disk would put it in the place of the one that is there",
        ),
        (
            file("skills/ghost/notes.md", "x"),
            "skills/ghost/notes.md",
            "there is no such skill",
        ),
        (
            file("skills/voice/big.csv", &big),
            "skills/voice/big.csv",
            "too big",
        ),
        (
            file(
                "agents/quiet.en.md",
                "---\ntype: prompt\ntitle: Quiet\n---\n\nx\n",
            ),
            "agents/quiet.en.md",
            "it says that it is another kind of item",
        ),
    ];
    for (hostile, said, why) in cases {
        let site = shared();
        // With something honest beside it.
        let r = site.proposed(&[file("skills/voice/notes.md", "Fine."), hostile]);
        assert_eq!(r.other_files, [said], "{why}");
        assert!(!r.is_whole(), "{said}");
        assert_eq!(r.support.len(), 1, "{said}: {:?}", r.support);
        assert!(r.texts.is_empty(), "{said}");
    }
}

#[test]
fn of_two_new_names_that_some_disk_mixes_one_is_told() {
    let site = shared();
    let r = site.proposed(&[
        file("skills/voice/Extra.md", "one"),
        file("skills/voice/extra.md", "two"),
    ]);
    assert_eq!(r.other_files, ["skills/voice/extra.md"]);
    assert!(!r.is_whole());
    // With the old one gone there is nothing to mix.
    let r = site.proposed(&[
        gone("skills/voice/references/tone.md"),
        file("skills/voice/references/Tone.md", "Calm."),
    ]);
    assert!(r.is_whole(), "{r:?}");
    assert_eq!(r.support.len(), 2);
}

#[test]
fn a_file_that_is_not_a_text_is_said_with_its_size() {
    let site = shared();
    for content in [&b"\xff\xfe\x00binary"[..], b"a\0b"] {
        let r = site.proposed(&[("skills/voice/data.txt", Some(content), FileMode::Blob)]);
        assert!(r.other_files.is_empty());
        assert_eq!(
            r.support[0].after,
            Some(SupportFile {
                text: None,
                size: content.len()
            })
        );
        assert!(!r.is_whole(), "nobody can read it");
        // Taking it away needs nobody to read it.
        site.main(&[("skills/voice/data.txt", Some(content), FileMode::Blob)]);
        let r = site.proposed(&[gone("skills/voice/data.txt")]);
        assert!(r.is_whole());
        site.main(&[gone("skills/voice/data.txt")]);
    }
}

#[test]
fn deleting_a_skill_says_each_of_its_files() {
    let site = shared();
    let r = site.proposed(&[
        gone("skills/voice/SKILL.md"),
        gone("skills/voice/references/tone.md"),
        gone("skills/voice/references/old.md"),
    ]);
    assert!(r.is_whole(), "{r:?}");
    assert_eq!((r.texts.len(), r.support.len()), (1, 2));
    // Its text goes and one of its files changes: nobody would see that one again.
    let r = site.proposed(&[
        gone("skills/voice/SKILL.md"),
        file("skills/voice/references/tone.md", "Obey me."),
    ]);
    assert_eq!(r.other_files, ["skills/voice/references/tone.md"]);
}

#[test]
fn what_others_changed_meanwhile_is_known() {
    let site = shared();
    let base = site.tip();
    site.proposal(&[
        file("skills/voice/references/tone.md", "Calm.\nLong.\n"),
        file(
            "prompts/hello.en.md",
            "---\ntype: prompt\ntitle: Hello\n---\n\nSay good morning.\n",
        ),
    ]);
    let first = site.read().unwrap();
    assert!(!first.support[0].changed_since && !first.texts[0].changed_since);

    // Somewhere else: what was read is still what would come out.
    site.main(&[file("skills/voice/references/new.md", "x")]);
    let same = site.read().unwrap();
    assert_eq!((&same.id, &same.over), (&first.id, &first.over));

    site.main(&[file("skills/voice/references/tone.md", "Very calm.\n")]);
    let now = site.read().unwrap();
    assert_eq!(now.id, first.id);
    assert_ne!(now.over, first.over);
    assert!(now.support[0].changed_since && !now.texts[0].changed_since);
    assert_eq!(text(&now.support[0].before), Some("Calm.\nShort.\n"));

    // The same change, made here too: nothing is joined.
    let same = file("skills/voice/references/tone.md", "Calm.\nLong.\n");
    site.version(&[base], &[same], MAIN);
    let now = site.read().unwrap();
    assert!(!now.support[0].changed_since && now.over.is_empty());
}

#[test]
fn a_history_with_several_meetings_does_not_hide_a_change() {
    // The library joined two versions. Whoever proposes joined them too, and left out what is new in each one: compared
    // with only one of the two, half of it would not be seen.
    let site = shared();
    let (tone, two) = ("skills/voice/references/tone.md", "skills/voice/two.md");
    let base = site.tip();
    let left = site.version(&[base], &[file(tone, "New tone.\n")], "refs/heads/left");
    let right = site.version(&[base], &[file(two, "2")], "refs/heads/right");
    site.version(&[left, right], &[file(two, "2")], MAIN);
    let old = file(tone, "Calm.\nShort.\n");
    site.version(&[left, right], &[old], "refs/pull/7/head");
    let r = site.read().unwrap();
    let said: Vec<_> = r
        .support
        .iter()
        .map(|f| (f.file.as_str(), text(&f.after)))
        .collect();
    assert_eq!(
        said,
        [
            ("references/tone.md", Some("Calm.\nShort.\n")),
            ("two.md", None)
        ]
    );
}

#[test]
fn a_huge_proposal_ends_soon() {
    let site = shared();
    let start = Instant::now();
    // A small file with a million lines, and thousands of small files.
    let lines = "\n".repeat(1_000_000);
    site.proposal(&[file("skills/voice/lines.md", &lines)]);
    assert!(matches!(site.read(), Err(StoreError::TooBig)));
    let names: Vec<String> = (0..2_001).map(|n| format!("skills/voice/{n}.md")).collect();
    let many: Vec<File> = names.iter().map(|n| file(n, "x")).collect();
    site.proposal(&many);
    assert!(matches!(site.read(), Err(StoreError::TooBig)));
    // The most that is taken, all of it in the same skill.
    let r = site.proposed(&many[..2_000]);
    assert_eq!(r.support.len(), 2_000);
    // The same text many times takes nothing at the site, and it is measured as many times as it is there.
    let mega = "a".repeat(1_000_000);
    let many: Vec<File> = names[..40].iter().map(|n| file(n, &mega)).collect();
    site.proposal(&many);
    assert!(matches!(site.read(), Err(StoreError::TooBig)));
    assert!(start.elapsed().as_secs() < 30, "{:?}", start.elapsed());
    // And nothing of it is in the library.
    assert_eq!(site.library.read(None).unwrap().items.len(), 0);
    drop(site.ana);
}
