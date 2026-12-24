//! What must never happen to the folder of a library: a text lost, a deletion that nobody made, a library that does not
//! open again.

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use common::*;
use git2::{FileMode, Oid, Repository};
use library_core::manifest::CollectionFile;
use library_core::{ItemKind, ItemPath, ItemText, Lang, Meta, file};
use library_store::{Library, Problem, Reason, RemoteUrl, StoreError, add_apart, raw_files};
use tempfile::TempDir;

const MOST: u64 = 100_000_000;

fn skill() -> ItemPath {
    ItemPath {
        kind: ItemKind::Skill,
        slug: "s".into(),
    }
}

fn skill_text(lang: Lang, body: &str) -> ItemText {
    ItemText {
        lang,
        meta: Meta::new(ItemKind::Skill, "S"),
        body: body.into(),
    }
}

/// Ana shares some prompts, and Ben joins.
struct Team {
    site: TempDir,
    url: RemoteUrl,
    ana: Computer,
    ben: Computer,
    a: Library,
    b: Library,
}

fn team(slugs: &[&str]) -> Team {
    let (site, url) = site();
    let (ana, ben) = (Computer::new("Ana"), Computer::new("Ben"));
    let a = ana.create();
    for slug in slugs {
        ana.put(&a, slug, slug, "start");
    }
    let blocked = a
        .publish(&url, &ana.who, &[], "# T\n", access(), &|_| Ok(()))
        .unwrap();
    assert!(blocked.is_empty());
    let (b, _) = Library::join(&ben.dir(), &url, access()).unwrap();
    Team {
        site,
        url,
        ana,
        ben,
        a,
        b,
    }
}

/// Somebody adds files to the shared library with another program, which checks nothing.
fn others_add(site: &Path, files: &[(&str, FileMode, &[u8])]) {
    let repo = Repository::open(site).unwrap();
    let main = repo.refname_to_id("refs/heads/main").unwrap();
    let parent = repo.find_commit(main).unwrap();
    let mut update = git2::build::TreeUpdateBuilder::new();
    for (path, mode, content) in files {
        update
            .upsert(*path, repo.blob(content).unwrap(), *mode)
            .unwrap();
    }
    let tree = update
        .create_updated(&repo, &parent.tree().unwrap())
        .unwrap();
    let who = git2::Signature::now("Eva", "eva@example.invalid").unwrap();
    repo.commit(
        Some("refs/heads/main"),
        &who,
        &who,
        "x",
        &repo.find_tree(tree).unwrap(),
        &[&parent],
    )
    .unwrap();
}

/// The files of the shared library with their content.
fn at_the_site(site: &Path) -> BTreeMap<String, Vec<u8>> {
    let repo = Repository::open(site).unwrap();
    let tree = repo
        .find_reference("refs/heads/main")
        .unwrap()
        .peel_to_tree()
        .unwrap();
    let mut files = BTreeMap::new();
    tree.walk(git2::TreeWalkMode::PreOrder, |folder, entry| {
        if entry.kind() == Some(git2::ObjectType::Blob) {
            let blob = repo.find_blob(entry.id()).unwrap();
            let path = format!("{}{}", folder, entry.name().unwrap());
            files.insert(path, blob.content().to_vec());
        }
        git2::TreeWalkResult::Ok
    })
    .unwrap();
    files
}

fn problems(library: &Library) -> Vec<(String, &'static str)> {
    let problems = library.read(None).unwrap().problems;
    problems
        .into_iter()
        .map(|Problem { path, reason }| (path, reason))
        .collect()
}

fn told(library: &Library, path: &str, reason: &str) -> bool {
    problems(library)
        .iter()
        .any(|(p, r)| p == path && *r == reason)
}

/// The text of every version of a prompt, the newest first.
fn every_version(library: &Library, slug: &str) -> Vec<String> {
    let versions = library.versions(&path(slug), Lang::En).unwrap();
    versions
        .iter()
        .map(|v| library.version(&path(slug), Lang::En, &v.id).unwrap().body)
        .collect()
}

// ── Names that some disk mixes ───────────────────────────────────────────────────────────────────────────

#[test]
fn names_that_some_disk_mixes_are_told_and_never_sent_as_a_change() {
    let t = team(&["one"]);
    let s = file::write(&skill_text(Lang::En, "s"));
    others_add(
        t.site.path(),
        &[
            ("skills/s/SKILL.md", FileMode::Blob, s.as_bytes()),
            ("skills/s/Notes.md", FileMode::Blob, b"of Ana"),
            ("skills/s/notes.md", FileMode::Blob, b"of Eva"),
        ],
    );
    t.ben.sync(&t.b, &t.url);
    assert!(told(&t.b, "skills/s/notes.md", "same_name"));
    assert_eq!(
        t.b.read(None).unwrap().items[&skill()].support,
        ["Notes.md"]
    );
    assert_eq!(t.b.support_file(&skill(), "Notes.md").unwrap(), "of Ana");

    // What Windows and macOS do with two names like these: one file, with the name of the first and the last text.
    let folder = t.ben.dir().join("skills/s");
    let last = fs::read(folder.join("notes.md")).or_else(|_| fs::read(folder.join("Notes.md")));
    let _ = fs::remove_file(folder.join("notes.md"));
    fs::write(folder.join("Notes.md"), last.unwrap()).unwrap();
    for _ in 0..2 {
        assert_eq!(t.ben.sync(&t.b, &t.url).sent, 0);
    }
    let there = at_the_site(t.site.path());
    assert_eq!(there["skills/s/Notes.md"], b"of Ana");
    assert_eq!(there["skills/s/notes.md"], b"of Eva");
}

#[test]
fn a_disk_that_tells_capitals_apart_keeps_both_files() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    a.edit(&ana.who, Reason::Created, |d| {
        d.put(&skill(), &skill_text(Lang::En, "s"))?;
        d.put_support(&skill(), "notes.md", "the first one")
    })
    .unwrap();
    let second = ana.dir().join("skills/s/Notes.md");
    fs::write(&second, "the second one").unwrap();
    if fs::read_to_string(ana.dir().join("skills/s/notes.md")).unwrap() != "the first one" {
        return; // This disk does not tell them apart: there are no two files to keep.
    }
    assert!(told(&a, "skills/s/Notes.md", "same_name"));
    // The one that was here stays, and looking again does not make versions.
    let head = a.head().unwrap();
    for _ in 0..3 {
        assert_eq!(a.read(None).unwrap().items[&skill()].support, ["notes.md"]);
    }
    assert_eq!(a.head().unwrap(), head);
    assert_eq!(fs::read_to_string(second).unwrap(), "the second one");
    assert_eq!(
        a.support_file(&skill(), "notes.md").unwrap(),
        "the first one"
    );
}

#[test]
fn a_name_that_is_a_file_and_a_folder_does_not_close_the_library() {
    for (one, other) in [
        ("skills/s/A.md", "skills/s/a.md/b.md"),
        ("skills/s/x.md", "skills/s/X.md/b.md"),
    ] {
        let t = team(&["one"]);
        t.ben.put(&t.b, "mine", "Mine", "not sent yet");
        let s = file::write(&skill_text(Lang::En, "s"));
        others_add(
            t.site.path(),
            &[
                ("skills/s/SKILL.md", FileMode::Blob, s.as_bytes()),
                (one, FileMode::Blob, b"x"),
                (other, FileMode::Blob, b"y"),
            ],
        );
        t.ben.sync(&t.b, &t.url);
        assert_eq!(body(&t.b, "mine").unwrap(), "not sent yet");
        assert!(problems(&t.b).iter().any(|(_, r)| *r == "same_name"));
        t.ben.put(&t.b, "later", "Later", "x");
        assert_eq!(t.ben.sync(&t.b, &t.url).sent, 1);
        let there = at_the_site(t.site.path());
        assert!(there.contains_key(one) && there.contains_key(other));
    }
}

#[test]
fn the_program_does_not_make_two_names_that_some_disk_mixes() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    let try_with = |first: &str, second: &str| {
        a.edit(&ana.who, Reason::Created, |d| {
            d.put(&skill(), &skill_text(Lang::En, "s"))?;
            d.put_support(&skill(), first, "1")?;
            d.put_support(&skill(), second, "2")
        })
    };
    for (first, second) in [
        ("Notes.md", "notes.md"),
        ("ref/a.md", "Ref/b.md"),
        ("a.md", "A.md/b.md"),
        ("Guía.md", "GUÍA.md"),
        ("x.md", "SKILL.md/x.md"),
    ] {
        assert!(
            matches!(try_with(first, second), Err(StoreError::AlreadyExists)),
            "{first} and {second}"
        );
    }
    try_with("ref/a.md", "ref/b.md").unwrap();
    // The same one again is a change, and one that is taken away leaves its name free.
    try_with("ref/a.md", "ref/a.md").unwrap();
    a.edit(&ana.who, Reason::Edited, |d| {
        d.remove(&skill())?;
        d.put(&skill(), &skill_text(Lang::En, "s"))?;
        d.put_support(&skill(), "REF/a.md", "3")
    })
    .unwrap();
    assert_eq!(a.support_file(&skill(), "REF/a.md").unwrap(), "3");
}

// ── Files that are not text ──────────────────────────────────────────────────────────────────────────────

#[test]
fn a_file_that_is_not_text_is_told_and_stops_nothing() {
    let t = team(&["one"]);
    t.b.edit(&t.ben.who, Reason::Created, |d| {
        d.put(&skill(), &skill_text(Lang::En, "s"))
    })
    .unwrap();
    // How Excel saves in Spanish, and how Notepad did.
    let prices = t.ben.dir().join("skills/s/precios.csv");
    fs::write(&prices, b"art\xedculo;precio\n").unwrap();
    let one = t.ben.dir().join("prompts/one.en.md");
    fs::write(&one, b"\xff\xfe-\0-\0-\0").unwrap();
    assert!(told(&t.b, "skills/s/precios.csv", "not_text"));
    assert!(told(&t.b, "prompts/one.en.md", "not_text"));
    assert_eq!(
        body(&t.b, "one").unwrap(),
        "start",
        "the last good text stays"
    );
    assert!(t.b.secrets(&[]).unwrap().is_empty());
    assert_eq!(t.ben.sync(&t.b, &t.url).sent, 1);
    let there = at_the_site(t.site.path());
    assert!(there.contains_key("skills/s/SKILL.md"));
    assert!(!there.contains_key("skills/s/precios.csv"));
    assert_eq!(fs::read(&prices).unwrap(), b"art\xedculo;precio\n");
    // As soon as it is saved as text, it is one more file.
    fs::write(&prices, "artículo;precio\n").unwrap();
    assert_eq!(
        t.b.read(None).unwrap().items[&skill()].support,
        ["precios.csv"]
    );
}

#[test]
fn a_text_that_another_program_broke_stays_as_it_was_and_is_not_sent() {
    let t = team(&["one"]);
    t.b.edit(&t.ben.who, Reason::Edited, |d| {
        let mut list = CollectionFile::read("name: Mine\n").unwrap();
        list.items = vec!["prompts/one".into()];
        d.put_collection("mine", &list)
    })
    .unwrap();
    assert_eq!(t.ben.sync(&t.b, &t.url).sent, 1);
    let head = t.b.head().unwrap();
    // A colon, which for a header is something else.
    let one = t.ben.dir().join("prompts/one.en.md");
    let good = fs::read_to_string(&one).unwrap();
    let broken = good
        .replace("title: one", "title: One: the best")
        .replace("start", "mine");
    assert_ne!(broken, good.replace("start", "mine"));
    fs::write(&one, &broken).unwrap();
    let list = t.ben.dir().join("collections/mine.yaml");
    let good_list = fs::read_to_string(&list).unwrap();
    fs::write(&list, "name: [\n").unwrap();
    for _ in 0..2 {
        assert!(told(&t.b, "prompts/one.en.md", "unreadable"));
        assert!(told(&t.b, "collections/mine.yaml", "unreadable"));
    }
    assert_eq!(body(&t.b, "one").unwrap(), "start");
    assert_eq!(t.b.read(None).unwrap().collections["mine"].name, "Mine");
    assert_eq!(t.b.head().unwrap(), head, "it is not a version");
    assert_eq!(t.ben.sync(&t.b, &t.url).sent, 0);
    let there = at_the_site(t.site.path());
    assert!(!String::from_utf8_lossy(&there["prompts/one.en.md"]).contains("mine"));
    assert_eq!(fs::read_to_string(&one).unwrap(), broken);
    // Mended, it is one more change.
    fs::write(&one, broken.replace("One: the best", "The best")).unwrap();
    fs::write(&list, good_list.replace("Mine", "Ours")).unwrap();
    assert!(problems(&t.b).is_empty());
    assert_eq!(body(&t.b, "one").unwrap(), "mine");
    assert_eq!(t.b.read(None).unwrap().collections["mine"].name, "Ours");
    assert!(t.ben.sync(&t.b, &t.url).sent > 0);
}

/// As a version it would be there, but nobody could open it.
#[test]
fn a_broken_text_is_put_beside_when_something_else_takes_its_place() {
    let t = team(&["one", "two", "gone"]);
    let (ben, b) = (&t.ben, &t.b);
    b.edit(&ben.who, Reason::Created, |d| {
        d.put(&skill(), &skill_text(Lang::En, "start"))
    })
    .unwrap();
    let there = |file: &str| on_disk(&ben.dir(), file);
    let break_it = |file: &str| -> String {
        let broken = there(file)
            .unwrap()
            .replace("title: ", "title: \"")
            .replace("start", "an afternoon of work");
        fs::write(ben.dir().join(file), &broken).unwrap();
        broken
    };
    let files = ["one", "two", "gone"].map(|slug| format!("prompts/{slug}.en.md"));
    let broken = files.each_ref().map(|file| break_it(file));
    let broken_skill = break_it("skills/s/SKILL.md");
    assert_eq!(body(b, "one").unwrap(), "start");

    // Somebody else changes one, and the person saves or deletes the others in the program.
    t.ana.put(&t.a, "two", "Two", "of Ana");
    t.ana.sync(&t.a, &t.url);
    ben.sync(b, &t.url);
    ben.put(b, "one", "One", "new");
    b.edit(&ben.who, Reason::Deleted, |d| d.remove(&path("gone")))
        .unwrap();
    b.edit(&ben.who, Reason::Edited, |d| {
        d.put(&skill(), &skill_text(Lang::En, "new"))
    })
    .unwrap();
    assert_eq!(body(b, "two").unwrap(), "of Ana");
    assert_eq!(body(b, "one").unwrap(), "new");
    assert!(there("prompts/one.en.md").unwrap().contains("new"));
    assert_eq!(every_version(b, "one"), ["new", "start"]);
    let mut beside = b.take_beside();
    beside.sort();
    let names = [
        "prompts/gone.en (2).md",
        "prompts/one.en (2).md",
        "prompts/two.en (2).md",
        "skills/s SKILL (2).md",
    ];
    assert_eq!(beside, names);
    let [one, two, gone] = broken;
    for (name, text) in names.iter().zip([gone, one, two, broken_skill]) {
        assert_eq!(there(name).unwrap(), text);
    }
    // It is of nobody else, and it is not one more file of the skill.
    assert_eq!(b.read(None).unwrap().items[&skill()].support.len(), 0);
    assert_eq!(ben.sync(b, &t.url).sent, 3);
    let sent = at_the_site(t.site.path());
    assert!(sent.keys().all(|file| !file.contains("(2)")), "{sent:?}");
}

#[test]
fn a_file_of_others_that_is_not_text_is_told_and_not_used() {
    let t = team(&["one"]);
    let s = file::write(&skill_text(Lang::En, "s"));
    others_add(
        t.site.path(),
        &[
            ("skills/s/SKILL.md", FileMode::Blob, s.as_bytes()),
            ("skills/s/data.csv", FileMode::Blob, b"\xff\xfe\0"),
        ],
    );
    t.ben.sync(&t.b, &t.url);
    let snapshot = t.b.read(None).unwrap();
    assert!(snapshot.items[&skill()].support.is_empty());
    assert!(told(&t.b, "skills/s/data.csv", "not_text"));
    // It is still theirs: this computer neither changes it nor deletes it.
    t.ben.put(&t.b, "two", "Two", "2");
    assert_eq!(t.ben.sync(&t.b, &t.url).sent, 1);
    assert_eq!(
        at_the_site(t.site.path())["skills/s/data.csv"],
        b"\xff\xfe\0"
    );
    // Copying the skill takes what can be read.
    t.b.edit(&t.ben.who, Reason::Edited, |d| {
        assert!(d.support(&skill())?.is_empty());
        Ok(())
    })
    .unwrap();
}

// ── What other programs save meanwhile ───────────────────────────────────────────────────────────────────

#[test]
fn what_another_editor_saves_in_the_middle_is_a_version() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "one", "One", "old");
    ana.put(&a, "two", "Two", "old");
    let by_hand = file::write(&prompt("One", "two hours of work"));
    // After the program looked at the folder and before it writes in it.
    a.edit(&ana.who, Reason::Edited, |d| {
        fs::write(ana.dir().join("prompts/one.en.md"), &by_hand).unwrap();
        fs::write(ana.dir().join("prompts/two.en.md"), &by_hand).unwrap();
        d.put(&path("one"), &prompt("One", "from the program"))?;
        d.remove(&path("two"))
    })
    .unwrap();
    assert_eq!(body(&a, "one").unwrap(), "from the program");
    assert_eq!(
        every_version(&a, "one"),
        ["from the program", "two hours of work", "old"]
    );
    // What was deleted comes back with the last thing that was written in it.
    assert_eq!(body(&a, "two"), None);
    a.restore_deleted(&ana.who, &path("two")).unwrap();
    assert_eq!(body(&a, "two").unwrap(), "two hours of work");
}

#[test]
fn a_file_that_cannot_be_a_version_is_put_beside_and_never_written_over() {
    let t = team(&["big", "strange", "gone"]);
    let big = "what Ben pasted with his editor\n".repeat(40_000);
    let folder = t.ben.dir().join("prompts");
    fs::write(folder.join("big.en.md"), &big).unwrap();
    fs::write(folder.join("strange.en.md"), b"\xff\xfeb\0").unwrap();
    fs::write(folder.join("gone.en.md"), &big).unwrap();
    // Another one with the name that it would take.
    fs::write(folder.join("big.en (2).md"), "mine").unwrap();
    assert!(told(&t.b, "prompts/big.en.md", "too_big"));

    t.ana.put(&t.a, "big", "Big", "of Ana");
    t.ana.put(&t.a, "strange", "Strange", "of Ana");
    t.a.edit(&t.ana.who, Reason::Deleted, |d| d.remove(&path("gone")))
        .unwrap();
    t.ana.sync(&t.a, &t.url);
    t.ben.sync(&t.b, &t.url);
    assert_eq!(body(&t.b, "big").unwrap(), "of Ana");
    assert_eq!(body(&t.b, "strange").unwrap(), "of Ana");
    let read = |name: &str| fs::read(folder.join(name)).unwrap();
    assert_eq!(read("big.en (2).md"), b"mine");
    assert_eq!(read("big.en (3).md"), big.as_bytes());
    assert_eq!(read("strange.en (2).md"), b"\xff\xfeb\0");
    assert_eq!(read("gone.en (2).md"), big.as_bytes());
    // It is told, it is not one more item, and nobody else gets it.
    assert!(told(&t.b, "prompts/big.en (3).md", "not_known"));
    assert_eq!(t.b.read(None).unwrap().items.len(), 2);
    assert_eq!(t.ben.sync(&t.b, &t.url).sent, 0);
}

/// Removing the library takes the folder away: what is only there has to be known, and to fit in a copy.
#[test]
fn what_is_only_in_the_folder_is_known_and_goes_in_a_copy() {
    let t = team(&["big", "mine"]);
    let dir = t.ben.dir();
    let apart = || -> Vec<String> { t.b.read(None).unwrap().apart.into_iter().collect() };
    assert!(apart().is_empty());
    // What the others have and this program does not use is theirs, and it is not in the folder.
    let photo = "prompts/photo.png";
    others_add(t.site.path(), &[(photo, FileMode::Blob, b"\xff\xd8")]);
    t.ben.sync(&t.b, &t.url);
    assert!(told(&t.b, photo, "not_known"));
    assert!(apart().is_empty());

    let big = "what Ben pasted with his editor\n".repeat(40_000);
    fs::write(dir.join("prompts/big.en.md"), &big).unwrap();
    fs::write(
        dir.join("prompts/mine.en.md"),
        "---\ntitle: \"Mine\n---\nhours",
    )
    .unwrap();
    fs::write(dir.join("prompts/mine.en (2).md"), "more hours").unwrap();
    fs::write(dir.join("notes.txt"), "to do").unwrap();
    // It is not of the person: a repair left it there.
    fs::create_dir(dir.join("versions.damaged")).unwrap();
    let mut wanted = vec![
        "notes.txt",
        "prompts/big.en.md",
        "prompts/mine.en (2).md",
        "prompts/mine.en.md",
    ];
    assert_eq!(apart(), wanted);
    let mut raw = raw_files(&dir, MOST).unwrap();
    assert_eq!(add_apart(&dir, &mut raw, MOST), 0);
    for (name, content) in [
        ("notes.txt", "to do"),
        ("prompts/mine.en (2).md", "more hours"),
        // With its own name goes the text that the library has.
        ("prompts/big.en (2).md", &big),
    ] {
        assert_eq!(raw.files[name], content.as_bytes(), "{name}");
    }
    let has = |text: &str| raw.files.values().any(|f| f.ends_with(text.as_bytes()));
    assert!(has("\nhours") && has("start\n"));

    // What cannot go in is counted.
    let mut small = raw_files(&dir, MOST).unwrap();
    let used: usize = small.files.values().map(Vec::len).sum();
    assert_eq!(add_apart(&dir, &mut small, used as u64 + 20), 1);
    fs::create_dir(dir.join("drafts")).unwrap();
    wanted.insert(0, "drafts");
    assert_eq!(apart(), wanted);
    let mut raw = raw_files(&dir, MOST).unwrap();
    assert_eq!(add_apart(&dir, &mut raw, MOST), 1);
    #[cfg(unix)]
    {
        let secret = t.ben.home.path().join("secret.txt");
        fs::write(&secret, "secret").unwrap();
        std::os::unix::fs::symlink(&secret, dir.join("prompts/link.txt")).unwrap();
        let mut raw = raw_files(&dir, MOST).unwrap();
        assert_eq!(add_apart(&dir, &mut raw, MOST), 2);
        assert!(
            !raw.files.values().any(|f| f == b"secret"),
            "links are not followed"
        );
    }
}

// ── Folders that are not there ───────────────────────────────────────────────────────────────────────────

#[cfg(unix)]
#[test]
fn a_folder_changed_for_a_link_is_not_a_deletion() {
    let t = team(&["p0", "p1", "p2"]);
    let away = t.ben.home.path().join("away");
    let prompts = t.ben.dir().join("prompts");
    fs::rename(&prompts, &away).unwrap();
    std::os::unix::fs::symlink(&away, &prompts).unwrap();
    assert!(told(&t.b, "prompts", "link"));
    assert_eq!(t.b.read(None).unwrap().items.len(), 3);
    assert_eq!(t.ben.sync(&t.b, &t.url).sent, 0);

    // What arrives stays in the library, and nothing is written through the link.
    t.ana.put(&t.a, "p0", "P", "newer");
    t.ana.put(&t.a, "p3", "P", "3");
    t.a.edit(&t.ana.who, Reason::Deleted, |d| d.remove(&path("p1")))
        .unwrap();
    t.ana.sync(&t.a, &t.url);
    for _ in 0..3 {
        assert_eq!(t.ben.sync(&t.b, &t.url).sent, 0);
    }
    assert_eq!(body(&t.b, "p0").unwrap(), "newer");
    assert_eq!(body(&t.b, "p3").unwrap(), "3");
    assert_eq!(body(&t.b, "p1"), None);
    assert!(
        fs::read_to_string(away.join("p0.en.md"))
            .unwrap()
            .contains("start")
    );
    assert!(!away.join("p3.en.md").exists());
    t.ben.put(&t.b, "p4", "P", "written with the link in place");
    assert_eq!(t.ben.sync(&t.b, &t.url).sent, 1);
    t.ana.sync(&t.a, &t.url);
    assert_eq!(t.a.read(None).unwrap().items.len(), 4);

    // When the folder comes back, it is brought up to date.
    fs::remove_file(&prompts).unwrap();
    fs::rename(&away, &prompts).unwrap();
    assert!(problems(&t.b).is_empty());
    assert!(
        fs::read_to_string(prompts.join("p0.en.md"))
            .unwrap()
            .contains("newer")
    );
    assert!(prompts.join("p3.en.md").exists() && prompts.join("p4.en.md").exists());
    assert!(!prompts.join("p1.en.md").exists());
    assert_eq!(t.ben.sync(&t.b, &t.url).sent, 0);
}

#[test]
fn what_could_not_be_written_is_told_and_is_not_a_deletion() {
    let t = team(&["one", "two"]);
    // In the place of one that is going to arrive there is a folder of the person with things inside.
    let in_the_way = t.ben.dir().join("prompts/new.en.md");
    fs::create_dir_all(&in_the_way).unwrap();
    fs::write(in_the_way.join("mine.txt"), "mine").unwrap();
    t.ana.put(&t.a, "new", "New", "from Ana");
    t.ana.put(&t.a, "one", "One", "newer");
    t.ana.sync(&t.a, &t.url);
    assert_eq!(t.ben.sync(&t.b, &t.url).received, 2);
    for _ in 0..2 {
        assert_eq!(body(&t.b, "new").unwrap(), "from Ana");
        assert_eq!(body(&t.b, "one").unwrap(), "newer");
        assert!(told(&t.b, "prompts/new.en.md", "not_written"));
        assert_eq!(t.ben.sync(&t.b, &t.url).sent, 0);
    }
    assert_eq!(on_disk(&in_the_way, "mine.txt").unwrap(), "mine");
    // The memory of it does not depend on what is noted down about sharing.
    t.b.stop_sharing().unwrap();
    assert_eq!(body(&t.b, "new").unwrap(), "from Ana");
    // A real deletion made meanwhile is still one.
    fs::remove_file(t.ben.dir().join("prompts/two.en.md")).unwrap();
    assert_eq!(body(&t.b, "two"), None);
    assert_eq!(body(&t.b, "new").unwrap(), "from Ana");
    // As soon as there is room, it is written.
    fs::remove_dir_all(&in_the_way).unwrap();
    assert_eq!(body(&t.b, "new").unwrap(), "from Ana");
    assert!(in_the_way.is_file() && problems(&t.b).is_empty());
}

#[test]
fn a_file_that_could_not_be_replaced_and_then_changes_does_not_undo_what_others_wrote() {
    let t = team(&["one"]);
    let one = t.ben.dir().join("prompts/one.en.md");
    let start = fs::read_to_string(&one).unwrap();
    // As with a file that another program has open in Windows: it cannot be replaced when the text of Ana arrives.
    fs::remove_file(&one).unwrap();
    fs::create_dir(&one).unwrap();
    fs::write(one.join("x"), "").unwrap();
    t.ana.put(&t.a, "one", "One", "a whole new text of Ana");
    t.ana.sync(&t.a, &t.url);
    t.ben.sync(&t.b, &t.url);
    fs::remove_dir_all(&one).unwrap();
    fs::write(&one, start.replace("start", "what Ben was writing")).unwrap();
    // Two people changed the same: it asks, and nothing of Ana is lost meanwhile.
    let asked = t.ben.sync(&t.b, &t.url);
    assert_eq!((asked.conflicts.len(), asked.sent), (1, 0));
    assert_eq!(body(&t.b, "one").unwrap(), "what Ben was writing");
    t.ana.sync(&t.a, &t.url);
    assert_eq!(body(&t.a, "one").unwrap(), "a whole new text of Ana");
}

#[test]
fn a_path_as_long_as_the_format_allows_is_written() {
    // Windows stops at 260 letters unless it is asked in a special way. The folder of the library alone has to be much
    // shorter: Git also writes in it, and it does not ask.
    let home = TempDir::new().unwrap();
    let dir = home.path().join("d".repeat(60));
    let ana = Computer::new("Ana");
    let a = Library::create(&dir, &manifest("Team"), &ana.who).unwrap();
    let long = format!("{}/{}.md", "f".repeat(80), "g".repeat(107));
    assert_eq!(format!("skills/s/{long}").len(), 200);
    a.edit(&ana.who, Reason::Created, |d| {
        d.put(&skill(), &skill_text(Lang::En, "s"))?;
        d.put_support(&skill(), &long, "a long path")
    })
    .unwrap();
    assert!(problems(&a).is_empty());
    let on_disk = dir.join("skills/s").join(&long);
    assert_eq!(fs::read_to_string(&on_disk).unwrap(), "a long path");
    a.edit(&ana.who, Reason::Deleted, |d| d.remove(&skill()))
        .unwrap();
    assert!(!on_disk.exists());
}

// ── Things of others in the way ──────────────────────────────────────────────────────────────────────────

#[test]
fn a_link_in_the_place_of_a_folder_is_explained_and_respected() {
    let t = team(&["one"]);
    others_add(
        t.site.path(),
        &[("skills", FileMode::Link, b".claude/skills")],
    );
    t.ben.sync(&t.b, &t.url);
    let result = t.b.edit(&t.ben.who, Reason::Created, |d| {
        d.put(&skill(), &skill_text(Lang::En, "s"))
    });
    match result {
        Err(StoreError::BadLibrary(why)) => assert!(why.contains("`skills`"), "{why}"),
        other => panic!("{other:?}"),
    }
    // Made by hand in the folder, it is told, and the rest goes on.
    fs::create_dir_all(t.ben.dir().join("skills/s")).unwrap();
    let by_hand = t.ben.dir().join("skills/s/SKILL.md");
    fs::write(&by_hand, file::write(&skill_text(Lang::En, "s"))).unwrap();
    t.ben.put(&t.b, "one", "One", "changed");
    assert!(told(&t.b, "skills/s/SKILL.md", "link"));
    assert_eq!(t.ben.sync(&t.b, &t.url).sent, 1);
    assert!(by_hand.exists());
    let there = at_the_site(t.site.path());
    assert_eq!(there["skills"], b".claude/skills");
    assert!(!there.contains_key("skills/s/SKILL.md"));
}

#[test]
fn a_file_can_take_the_place_of_a_folder_and_the_other_way_round() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    a.edit(&ana.who, Reason::Created, |d| {
        d.put(&skill(), &skill_text(Lang::En, "s"))?;
        d.put_support(&skill(), "a.md/b.md", "inside")
    })
    .unwrap();
    let place = ana.dir().join("skills/s/a.md");
    fs::remove_dir_all(&place).unwrap();
    fs::write(&place, "a file now").unwrap();
    assert_eq!(a.read(None).unwrap().items[&skill()].support, ["a.md"]);
    assert_eq!(a.support_file(&skill(), "a.md").unwrap(), "a file now");
    fs::remove_file(&place).unwrap();
    fs::create_dir(&place).unwrap();
    fs::write(place.join("c.md"), "a folder again").unwrap();
    assert_eq!(a.read(None).unwrap().items[&skill()].support, ["a.md/c.md"]);
    assert!(problems(&a).is_empty());
}

#[test]
fn a_translation_never_takes_the_place_of_a_text_that_cannot_be_read() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    let main = ana.dir().join("skills/s/SKILL.md");
    // It never could be read. If it could, the last good one stays.
    let broken = "---\ntype: skill\ntitle: \"S\nlang: en\n---\n\nenglish with a long new part\n";
    fs::create_dir_all(ana.dir().join("skills/s")).unwrap();
    fs::write(&main, broken).unwrap();
    let spanish = file::write(&skill_text(Lang::Es, "español"));
    fs::write(ana.dir().join("skills/s/SKILL.es.md"), spanish).unwrap();
    assert!(told(&a, "skills/s/SKILL.md", "unreadable"));
    let save = || {
        a.edit(&ana.who, Reason::Edited, |d| {
            d.put(&skill(), &skill_text(Lang::Es, "español 2"))
        })
    };
    match save() {
        Err(StoreError::BadLibrary(why)) => assert!(why.contains("skills/s/SKILL.md"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(fs::read_to_string(&main).unwrap(), broken);
    // With the main text mended, or without it, the translation is saved again, and only once.
    fs::write(&main, broken.replace("\"S", "S")).unwrap();
    save().unwrap();
    assert!(
        on_disk(&ana.dir(), "skills/s/SKILL.es.md")
            .unwrap()
            .contains("español 2")
    );
    fs::remove_file(&main).unwrap();
    save().unwrap();
    assert!(fs::read_to_string(&main).unwrap().contains("español 2"));
    assert!(!ana.dir().join("skills/s/SKILL.es.md").exists());
    assert_eq!(a.read(None).unwrap().items[&skill()].texts.len(), 1);
}

// ── Crashes and power cuts ───────────────────────────────────────────────────────────────────────────────

#[test]
fn the_locks_that_a_crash_leaves_do_not_close_the_library() {
    let t = team(&["one"]);
    let refs = t.ben.dir().join(".git/refs");
    let head = t.b.head().unwrap();
    fs::create_dir_all(refs.join("local/kept")).unwrap();
    for left in [
        "heads/main.lock".to_owned(),
        "local/shown.lock".to_owned(),
        "remotes/origin/main.lock".to_owned(),
        format!("local/kept/{head}.lock"),
    ] {
        fs::write(refs.join(&left), "").unwrap();
        t.ben.put(&t.b, "one", "One", &format!("after {left}"));
        assert_eq!(body(&t.b, "one").unwrap(), format!("after {left}"));
        assert_eq!(t.ben.sync(&t.b, &t.url).sent, 1, "{left}");
        assert!(!refs.join(&left).exists(), "{left}");
    }
}

#[test]
fn everything_that_git_keeps_is_forced_to_the_disk() {
    let t = team(&["one"]);
    let asked = |dir: &Path| {
        let config = Repository::open(dir).unwrap().config().unwrap();
        config.get_bool("core.fsyncObjectFiles").unwrap_or(false)
    };
    assert!(asked(&t.ana.dir()) && asked(&t.ben.dir()));
    // Also in one that was made without it.
    let mut config = Repository::open(t.ben.dir()).unwrap().config().unwrap();
    config.remove("core.fsyncObjectFiles").unwrap();
    assert!(!asked(&t.ben.dir()));
    t.ben.put(&t.b, "one", "One", "x");
    assert!(asked(&t.ben.dir()));
}

#[test]
fn a_library_is_made_whole_or_not_at_all() {
    let ana = Computer::new("Ana");
    // An empty folder is a good place, and nothing is left beside it.
    fs::create_dir_all(ana.dir()).unwrap();
    ana.create();
    let left: Vec<_> = fs::read_dir(ana.home.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(left, ["library"]);
    // If it cannot be made, the folder is as it was.
    let other = ana.home.path().join("other");
    let bad = library_store::Writer::local("x");
    fs::write(&other, "a file").unwrap();
    assert!(Library::create(&other, &manifest("x"), &bad).is_err());
    assert_eq!(fs::read_to_string(&other).unwrap(), "a file");
}

#[test]
fn what_a_crash_left_half_written_is_cleaned_when_it_is_old() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "one", "One", "1");
    let old = [
        ana.dir().join("prompts/.writing-1-2"),
        ana.dir().join(".git/.writing-1-2"),
    ];
    let recent = ana.dir().join("prompts/.writing-1-3");
    let hidden = ana.dir().join("prompts/.hidden");
    let days = std::time::SystemTime::now() - Duration::from_secs(3 * 24 * 60 * 60);
    for file in old.iter().chain([&recent, &hidden]) {
        fs::write(file, "a whole text").unwrap();
        if *file != recent {
            let file = fs::File::options().write(true).open(file).unwrap();
            file.set_modified(days).unwrap();
        }
    }
    drop(a);
    Library::open(&ana.dir()).unwrap().read(None).unwrap();
    for left in &old {
        assert!(!left.exists(), "{}", left.display());
    }
    assert!(recent.exists(), "another window can be writing it");
    assert!(hidden.exists(), "it is not ours");
}

// ── Many items ───────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn many_items_with_one_title_do_not_make_the_program_wait() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    let start = Instant::now();
    let last = a
        .edit(&ana.who, Reason::Imported, |d| {
            let mut last = path("x");
            for _ in 0..600 {
                last = d.free_place(ItemKind::Prompt, "Note");
                d.put(&last, &prompt("Note", "x"))?;
            }
            Ok(last)
        })
        .unwrap();
    assert_eq!(last.slug, "note-600");
    // It took hours for 2,000.
    assert!(
        start.elapsed() < Duration::from_secs(60),
        "{:?}",
        start.elapsed()
    );
    a.edit(&ana.who, Reason::Deleted, |d| {
        d.remove(&path("note"))?;
        for n in 2..=600 {
            d.remove(&path(&format!("note-{n}")))?;
        }
        Ok(())
    })
    .unwrap();
    let start = Instant::now();
    assert_eq!(a.deleted().unwrap().len(), 600);
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
}

// ── What is deleted, and who did it ──────────────────────────────────────────────────────────────────────

/// Makes `to` the current version, with its files in the folder, as an older program or another computer would.
fn go_to(dir: &Path, to: Oid) {
    let repo = Repository::open(dir).unwrap();
    for name in ["refs/heads/main", "refs/local/shown"] {
        repo.reference(name, to, true, "").unwrap();
    }
    let _ = fs::remove_dir_all(dir.join("prompts"));
    let tree = repo.find_commit(to).unwrap().tree().unwrap();
    tree.walk(git2::TreeWalkMode::PreOrder, |folder, entry| {
        if entry.kind() == Some(git2::ObjectType::Blob) {
            let to = dir.join(folder);
            fs::create_dir_all(&to).unwrap();
            let blob = repo.find_blob(entry.id()).unwrap();
            fs::write(to.join(entry.name().unwrap()), blob.content()).unwrap();
        }
        git2::TreeWalkResult::Ok
    })
    .unwrap();
}

#[test]
fn the_last_text_written_here_is_the_one_that_comes_back() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "one", "One", "start");
    let start: Oid = a.head().unwrap().parse().unwrap();
    ana.put(&a, "one", "One", "a week of work");
    ana.put(&a, "new", "New", "never sent");
    let mine: Oid = a.head().unwrap().parse().unwrap();
    // The others deleted it, and what was here stays only among the versions of this computer.
    let repo = Repository::open(ana.dir()).unwrap();
    let kept = format!("refs/local/kept/{mine}");
    repo.reference(&kept, mine, true, "").unwrap();
    go_to(&ana.dir(), start);
    a.edit(&ana.who, Reason::Deleted, |d| d.remove(&path("one")))
        .unwrap();
    let mut deleted: Vec<_> = a
        .deleted()
        .unwrap()
        .into_iter()
        .map(|d| d.path.slug)
        .collect();
    deleted.sort();
    // What was only in the other line was never deleted by anybody, but it is not here either.
    assert_eq!(deleted, ["new", "one"]);
    a.restore_deleted(&ana.who, &path("one")).unwrap();
    assert_eq!(body(&a, "one").unwrap(), "a week of work");
    a.restore_deleted(&ana.who, &path("new")).unwrap();
    assert_eq!(body(&a, "new").unwrap(), "never sent");
    assert!(a.deleted().unwrap().is_empty());
}

#[test]
fn the_name_of_an_author_is_short_and_hides_nothing() {
    let t = team(&["one"]);
    let repo = Repository::open(t.site.path()).unwrap();
    let main = repo.refname_to_id("refs/heads/main").unwrap();
    let parent = repo.find_commit(main).unwrap();
    let text = repo
        .blob(file::write(&prompt("One", "2")).as_bytes())
        .unwrap();
    let mut update = git2::build::TreeUpdateBuilder::new();
    update
        .upsert("prompts/one.en.md", text, FileMode::Blob)
        .unwrap();
    let tree = update
        .create_updated(&repo, &parent.tree().unwrap())
        .unwrap();
    let name = format!("Eva\u{202e}\u{200b} {}", "a".repeat(5_000));
    let who = git2::Signature::now(&name, "x@example.invalid").unwrap();
    let tree = repo.find_tree(tree).unwrap();
    repo.commit(Some("refs/heads/main"), &who, &who, "x", &tree, &[&parent])
        .unwrap();
    t.ben.sync(&t.b, &t.url);
    let author = &t.b.versions(&path("one"), Lang::En).unwrap()[0].author;
    assert!(author.starts_with("Eva aaa"), "{author:?}");
    assert_eq!(author.chars().count(), 100);
}

// ── A library whose versions cannot be read ──────────────────────────────────────────────────────────────

/// Leaves a piece of Git empty, as a power cut does when nobody forced it to the disk.
fn empty_piece(dir: &Path, id: &str) {
    let piece = dir.join(".git/objects").join(&id[..2]).join(&id[2..]);
    fs::remove_file(&piece).unwrap();
    fs::write(&piece, "").unwrap();
}

fn is_damaged(dir: &Path) -> bool {
    matches!(Library::open(dir), Err(StoreError::Damaged(_)))
}

#[test]
fn after_a_power_cut_the_library_opens_with_its_texts_and_its_versions() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "one", "One", "first");
    ana.put(&a, "one", "One", "second");
    ana.put(&a, "two", "Two", "the last thing written");
    let last = a.head().unwrap();
    empty_piece(&ana.dir(), &last);
    // The one that was open says it too, instead of an error that nobody understands.
    assert!(matches!(a.read(None), Err(StoreError::Damaged(_))));
    drop(a);
    assert!(is_damaged(&ana.dir()));

    let a = Library::repair(&ana.dir()).unwrap();
    let done = a.repaired().unwrap().clone();
    assert!(done.versions_kept);
    let aside = ana.dir().join("versions.damaged");
    assert_eq!(done.aside.as_ref(), Some(&aside));
    let there = aside.join("objects").join(&last[..2]);
    assert!(there.join(&last[2..]).exists(), "nothing is deleted");
    assert_eq!(body(&a, "two").unwrap(), "the last thing written");
    assert_eq!(every_version(&a, "one"), ["second", "first"]);
    assert!(problems(&a).is_empty());

    // It goes on as any other, and repairing one that is well does nothing.
    ana.put(&a, "one", "One", "third");
    drop(a);
    // The program can be closed before saying it.
    let a = Library::open(&ana.dir()).unwrap();
    assert_eq!(a.repaired(), Some(&done));
    a.repair_is_told();
    drop(a);
    let a = Library::repair(&ana.dir()).unwrap();
    assert!(a.repaired().is_none());
    assert_eq!(every_version(&a, "one"), ["third", "second", "first"]);
    assert!(!ana.dir().join("versions.damaged-2").exists());
    assert!(!ana.dir().join(".repairing").exists());
}

#[test]
fn whatever_is_damaged_the_texts_of_the_folder_are_there() {
    type Damage = fn(&Path);
    let damages: [(&str, bool, Damage); 8] = [
        ("the reference", true, |git| {
            fs::write(git.join("refs/heads/main"), "").unwrap()
        }),
        ("the reference and its notes", true, |git| {
            fs::write(git.join("refs/heads/main"), "\0\0\0").unwrap();
            fs::remove_dir_all(git.join("logs")).unwrap();
        }),
        ("the settings", true, |git| {
            fs::write(git.join("config"), "[core\n\0\0").unwrap()
        }),
        ("the file that says where the versions are", true, |git| {
            fs::write(git.join("HEAD"), "").unwrap()
        }),
        ("the pieces", false, |git| {
            fs::remove_dir_all(git.join("objects")).unwrap();
        }),
        ("everything but the folder", false, |git| {
            fs::remove_dir_all(git).unwrap();
            fs::create_dir(git).unwrap();
        }),
        ("the whole hidden folder", false, |git| {
            fs::remove_dir_all(git).unwrap()
        }),
        ("a file in the place of the folder", false, |git| {
            fs::remove_dir_all(git).unwrap();
            fs::write(git, "x").unwrap();
        }),
    ];
    for (what, versions_kept, damage) in damages {
        let ana = Computer::new("Ana");
        let a = ana.create();
        ana.put(&a, "one", "One", "first");
        ana.put(&a, "one", "One", "second");
        drop(a);
        damage(&ana.dir().join(".git"));
        assert!(is_damaged(&ana.dir()), "{what}");
        let a = Library::repair(&ana.dir()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        assert_eq!(a.repaired().unwrap().versions_kept, versions_kept, "{what}");
        assert_eq!(body(&a, "one").unwrap(), "second", "{what}");
        assert_eq!(a.read(None).unwrap().manifest.name, "Team", "{what}");
        let versions = if versions_kept { 2 } else { 1 };
        assert_eq!(every_version(&a, "one").len(), versions, "{what}");
        ana.put(&a, "one", "One", "third");
        assert_eq!(
            body(&Library::open(&ana.dir()).unwrap(), "one").unwrap(),
            "third"
        );
    }
}

#[test]
fn a_damaged_text_is_found_although_the_rest_is_well() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "one", "One", "first");
    let repo = Repository::open(ana.dir()).unwrap();
    let tree = repo.head().unwrap().peel_to_tree().unwrap();
    let blob = tree.get_path(Path::new("prompts/one.en.md")).unwrap().id();
    // Its first letters are good, so it only fails when it is read whole.
    let id = blob.to_string();
    let piece = ana.dir().join(".git/objects").join(&id[..2]).join(&id[2..]);
    let bytes = fs::read(&piece).unwrap();
    fs::remove_file(&piece).unwrap();
    fs::write(&piece, &bytes[..bytes.len() - 6]).unwrap();
    assert!(matches!(a.read(None), Err(StoreError::Damaged(_))));
    let a = Library::repair(&ana.dir()).unwrap();
    assert!(a.repaired().is_some());
    assert_eq!(body(&a, "one").unwrap(), "first");
}

#[test]
fn a_repaired_library_goes_on_sharing_without_undoing_what_others_did() {
    let t = team(&["one", "two", "gone", "clash"]);
    // Something waits for a decision, and something was not sent yet.
    t.ana.put(&t.a, "clash", "Clash", "of Ana");
    t.ana.sync(&t.a, &t.url);
    t.ben.put(&t.b, "clash", "Clash", "of Ben");
    assert_eq!(t.ben.sync(&t.b, &t.url).conflicts.len(), 1);
    t.ben.put(&t.b, "two", "Two", "not sent yet");
    empty_piece(&t.ben.dir(), &t.b.head().unwrap());
    t.a.edit(&t.ana.who, Reason::Deleted, |d| d.remove(&path("gone")))
        .unwrap();
    t.ana.put(&t.a, "one", "One", "newer");
    t.ana.sync(&t.a, &t.url);

    let b = Library::repair(&t.ben.dir()).unwrap();
    assert_eq!(b.pending().unwrap(), (1, 1));
    let synced = t.ben.sync(&b, &t.url);
    assert_eq!(synced.conflicts.len(), 1, "it still waits");
    assert_eq!((synced.sent, body(&b, "one").unwrap()), (1, "newer".into()));
    assert_eq!(
        body(&b, "gone"),
        None,
        "what others deleted does not come back"
    );
    assert_eq!(body(&b, "clash").unwrap(), "of Ben");
    t.ana.sync(&t.a, &t.url);
    assert_eq!(body(&t.a, "two").unwrap(), "not sent yet");
    assert_eq!(body(&t.a, "clash").unwrap(), "of Ana");
}

#[test]
fn a_repaired_library_without_versions_asks_before_putting_its_texts_over_others() {
    let t = team(&["same", "other"]);
    t.ana.put(&t.a, "other", "Other", "of Ana");
    t.ana.sync(&t.a, &t.url);
    fs::remove_dir_all(t.ben.dir().join(".git/objects")).unwrap();
    let b = Library::repair(&t.ben.dir()).unwrap();
    let synced = t.ben.sync(&b, &t.url);
    assert_eq!((synced.sent, synced.conflicts.len()), (0, 1));
    assert_eq!(synced.conflicts[0].path, path("other"));
}

#[test]
fn a_repair_that_was_cut_goes_on_where_it_was() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "one", "One", "first");
    ana.put(&a, "one", "One", "second");
    drop(a);
    // The damaged part was already aside when the power went.
    let aside = ana.dir().join("versions.damaged");
    fs::rename(ana.dir().join(".git"), &aside).unwrap();
    let half = ana.dir().join(".repairing-half");
    fs::create_dir_all(half.join(".git/objects")).unwrap();
    assert!(is_damaged(&ana.dir()));
    let a = Library::repair(&ana.dir()).unwrap();
    assert_eq!(a.repaired().unwrap().aside, Some(aside));
    assert_eq!(every_version(&a, "one"), ["second", "first"]);
    assert!(!half.exists(), "it can be as big as the library");
}

#[test]
fn what_was_saved_is_not_said_to_have_failed() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "one", "One", "first");
    // Nothing more can be noted down after saving, as when the disk fills up.
    let full = ana.dir().join(".git/refs/local/shown.lock");
    fs::create_dir_all(full.join("x")).unwrap();
    ana.put(&a, "one", "One", "second");
    assert_eq!(body(&a, "one").unwrap(), "second");
    fs::remove_dir_all(full).unwrap();
    let file = ana.dir().join("prompts/one.en.md");
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replace("second", "third")).unwrap();
    assert_eq!(every_version(&a, "one"), ["third", "second", "first"]);
}

#[test]
fn a_folder_that_was_taken_away_is_not_made_again() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    let (writing, wait) = std::sync::mpsc::channel();
    std::thread::scope(|s| {
        s.spawn(|| {
            let written = a.edit(&ana.who, Reason::Edited, |d| {
                writing.send(()).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(200));
                d.put(&path("one"), &prompt("One", "x"))
            });
            written.unwrap();
        });
        wait.recv().unwrap();
        a.close();
        fs::rename(ana.dir(), ana.home.path().join("trash")).unwrap();
    });
    let late = a.edit(&ana.who, Reason::Edited, |d| {
        d.put(&path("two"), &prompt("Two", "x"))
    });
    assert!(late.is_err());
    assert!(!ana.dir().exists());
}

#[test]
fn a_folder_without_a_library_is_not_a_damaged_one() {
    let home = TempDir::new().unwrap();
    let missing = home.path().join("missing");
    assert!(matches!(Library::open(&missing), Err(StoreError::NotFound)));
    assert!(matches!(
        Library::repair(&missing),
        Err(StoreError::NotFound)
    ));
    assert!(matches!(
        Library::open(home.path()),
        Err(StoreError::NotFound)
    ));
}

// ── Killed at any moment ─────────────────────────────────────────────────────────────────────────────────

const VICTIM: &str = "LIBRARY_STORE_VICTIM";

/// Not a test by itself: the process that the next ones start and kill.
#[test]
fn the_process_that_is_killed() {
    let Some(dir) = std::env::var_os(VICTIM) else {
        return;
    };
    let dir = Path::new(&dir);
    let who = library_store::Writer::local("Victim");
    println!("\nready");
    let library = match Library::open(dir) {
        Ok(library) => library,
        Err(StoreError::NotFound) => Library::create(dir, &manifest("Team"), &who).unwrap(),
        Err(e) => panic!("{e:?}"),
    };
    let first = body(&library, "a").map_or(0, |n| n.parse::<u32>().unwrap());
    for n in first + 1.. {
        // Always the two, so that half of a change can be told; another one comes and goes.
        let change = |d: &mut library_store::Draft| {
            d.put(&path("a"), &prompt("A", &n.to_string()))?;
            d.put(&path("b"), &prompt("B", &n.to_string()))?;
            if d.exists(&path("c")) {
                d.remove(&path("c"))
            } else {
                d.put(&path("c"), &prompt("C", &n.to_string()))
            }
        };
        library.edit(&who, Reason::Edited, change).unwrap();
    }
}

/// Starts the victim and kills it some time after it begins to work.
fn kill_after(dir: &Path, time: Duration) {
    use std::io::{BufRead, BufReader};
    let mut victim = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "the_process_that_is_killed", "--nocapture"])
        .env(VICTIM, dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let said = BufReader::new(victim.stdout.take().unwrap());
    assert!(said.lines().any(|l| l.unwrap() == "ready"));
    std::thread::sleep(time);
    victim.kill().unwrap();
    victim.wait().unwrap();
}

#[test]
fn killed_while_it_is_made_there_is_a_library_or_there_is_nothing() {
    let home = TempDir::new().unwrap();
    for n in 0..25u64 {
        let dir = home.path().join(n.to_string());
        kill_after(&dir, Duration::from_micros(n * 1_500));
        match Library::open(&dir) {
            Ok(library) => assert_eq!(library.read(None).unwrap().manifest.name, "Team"),
            Err(StoreError::NotFound) => assert!(!dir.exists()),
            Err(e) => panic!("{e:?}"),
        }
    }
}

#[test]
fn killed_at_any_moment_a_library_has_the_old_texts_or_the_new_ones() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    ana.put(&library, "still", "Still", "nobody touches this one");
    drop(library);
    let mut last = 0;
    let mut n = 0u64;
    // On a slow disk the first change needs more time.
    while n < 60 || (last == 0 && n < 3_000) {
        kill_after(&ana.dir(), Duration::from_micros(n * 1_700));
        let library = Library::open(&ana.dir()).unwrap();
        let snapshot = library.read(None).unwrap();
        assert!(snapshot.problems.is_empty(), "{:?}", snapshot.problems);
        assert_eq!(body(&library, "still").unwrap(), "nobody touches this one");
        let number = |slug: &str| body(&library, slug).map(|b| b.parse::<u32>().unwrap());
        let now = number("a").unwrap_or(0);
        assert_eq!(number("b").unwrap_or(0), now, "half of a change");
        assert!(now >= last, "{now} after {last}");
        last = now;
        // The folder says the same.
        let there = on_disk(&ana.dir(), "prompts/a.en.md").unwrap_or_default();
        assert!(now == 0 || there.ends_with(&format!("\n{now}\n")));
        assert_eq!(
            on_disk(&ana.dir(), "prompts/c.en.md").is_some(),
            number("c").is_some()
        );
        // And nothing of what the program left half done was taken for a change of the person.
        if now > 0 {
            let versions = library.versions(&path("a"), Lang::En).unwrap();
            assert!(versions.iter().all(|v| v.reason != Reason::Outside));
        }
        n += if n < 60 { 1 } else { 60 };
    }
    // How many depends on the computer; without any, nothing was tried.
    assert!(last > 0, "it was always killed before the first change");
}
