//! Several computers with the same library.

mod common;

use std::fs;
use std::sync::atomic::AtomicBool;

use common::*;
use git2::{FileMode, Repository};
use library_core::manifest::CollectionFile;
use library_core::{ItemPath, Lang};
use library_store::{
    Access, Choice, Destination, Library, Question, Reason, RemoteUrl, StoreError, SyncOutcome,
    SyncRequest, Writer,
};
use tempfile::TempDir;

struct Team {
    _site: TempDir,
    url: RemoteUrl,
    ana: Computer,
    ben: Computer,
    a: Library,
    b: Library,
}

/// Ana shares a library with two items and Ben joins it.
fn team() -> Team {
    let (site, url) = site();
    let (ana, ben) = (Computer::new("Ana"), Computer::new("Ben"));
    let a = ana.create();
    ana.put(&a, "one", "One", "first\n\nsecond\n\nthird");
    ana.put(&a, "two", "Two", "two");
    assert!(
        a.publish(&url, &ana.who, &[], "# Team\n", access(), &|_| Ok(()))
            .unwrap()
            .is_empty()
    );
    let (b, ignored) = Library::join(&ben.dir(), &url, access()).unwrap();
    assert!(ignored.is_empty(), "{ignored:?}");
    Team {
        _site: site,
        url,
        ana,
        ben,
        a,
        b,
    }
}

fn decide(t: &Team, who: &Writer, library: &Library, slug: &str, choice: Choice) -> SyncOutcome {
    // What the person is looking at when they choose.
    let mut decisions = answers(&library.sync(&request(&t.url, who)).unwrap(), choice);
    decisions.retain(|d| d.path == path(slug));
    library
        .sync(&SyncRequest {
            decisions: &decisions,
            ..request(&t.url, who)
        })
        .unwrap()
}

#[test]
fn what_one_writes_the_other_receives() {
    let t = team();
    assert_eq!(body(&t.b, "two").unwrap(), "two");
    assert!(t.b.read(None).unwrap().manifest.name == "Team");
    t.ana.put(&t.a, "three", "Three", "3");
    assert_eq!(t.a.pending().unwrap(), (1, 0));
    let sent = t.ana.sync(&t.a, &t.url);
    assert_eq!((sent.received, sent.sent), (0, 1));
    assert_eq!(t.a.pending().unwrap(), (0, 0));
    let got = t.ben.sync(&t.b, &t.url);
    assert_eq!((got.received, got.sent), (1, 0));
    assert_eq!(body(&t.b, "three").unwrap(), "3");
    assert_eq!(
        on_disk(&t.ben.dir(), "prompts/three.en.md").unwrap(),
        on_disk(&t.ana.dir(), "prompts/three.en.md").unwrap()
    );
    // Nothing new: nothing moves.
    let head = t.b.head().unwrap();
    assert_eq!(t.ben.sync(&t.b, &t.url), SyncOutcome::default());
    assert_eq!(t.b.head().unwrap(), head);
}

#[test]
fn a_library_knows_whether_something_came_from_others_and_how_each_item_was() {
    let t = team();
    let alone = Computer::new("Eva");
    let fresh = alone.create();
    alone.put(&fresh, "one", "One", "first");
    assert!(!fresh.was_joined());
    assert!(t.a.was_joined() && t.b.was_joined());

    let mut es = prompt("Uno", "primero");
    es.lang = Lang::Es;
    let add = |d: &mut library_store::Draft| d.put(&path("one"), &es);
    fresh.edit(&alone.who, Reason::Edited, add).unwrap();
    alone.put(&fresh, "two", "Two", "another item");
    alone.put(&fresh, "one", "One", "second");
    let states = fresh.every_state(&path("one")).unwrap();
    let bodies: Vec<Vec<&str>> = (states.iter())
        .map(|(texts, _)| texts.iter().map(|t| t.body.as_str()).collect())
        .collect();
    assert_eq!(
        bodies,
        [
            vec!["first"],
            vec!["first", "primero"],
            vec!["second", "primero"]
        ]
    );
}

#[test]
fn different_items_and_different_places_of_one_item_join_alone() {
    let t = team();
    t.ana.put(&t.a, "one", "One", "FIRST\n\nsecond\n\nthird");
    t.ben.put(&t.b, "one", "One", "first\n\nsecond\n\nTHIRD");
    t.ben.put(&t.b, "two", "Two", "deux");
    t.ana.sync(&t.a, &t.url);
    let ben = t.ben.sync(&t.b, &t.url);
    assert!(ben.conflicts.is_empty());
    assert_eq!((ben.received, ben.sent), (1, 2));
    t.ana.sync(&t.a, &t.url);
    for library in [&t.a, &t.b] {
        assert_eq!(body(library, "one").unwrap(), "FIRST\n\nsecond\n\nTHIRD");
        assert_eq!(body(library, "two").unwrap(), "deux");
    }
}

#[test]
fn a_change_of_somebody_without_a_name_has_no_author() {
    let mut t = team();
    t.ana.who = Writer::local("");
    t.ana.put(&t.a, "two", "Two", "from Ana");
    t.ben.put(&t.b, "two", "Two", "from Ben");
    t.ana.sync(&t.a, &t.url);
    let ben = t.ben.sync(&t.b, &t.url);
    assert_eq!(ben.conflicts[0].their_author, None);
}

#[test]
fn the_same_place_asks_and_the_rest_goes_on() {
    let t = team();
    t.ana.put(&t.a, "two", "Two", "from Ana");
    t.ben.put(&t.b, "two", "Two", "from Ben");
    t.ben.put(&t.b, "new", "New", "also");
    t.ana.sync(&t.a, &t.url);
    let ben = t.ben.sync(&t.b, &t.url);
    assert_eq!(ben.conflicts.len(), 1);
    let c = &ben.conflicts[0];
    assert_eq!(c.mine.as_ref().unwrap()[0].body, "from Ben");
    assert_eq!(c.theirs.as_ref().unwrap()[0].body, "from Ana");
    assert_eq!(c.their_author.as_deref(), Some("Ana"));
    assert_eq!(ben.sent, 1, "the other item was sent");
    // Mine is still there, and it stays there however many times it synchronizes without a decision.
    for _ in 0..3 {
        assert_eq!(body(&t.b, "two").unwrap(), "from Ben");
        assert_eq!(t.b.pending().unwrap(), (0, 1));
        assert_eq!(t.ben.sync(&t.b, &t.url).conflicts.len(), 1);
    }
    t.ana.sync(&t.a, &t.url);
    assert_eq!(
        body(&t.a, "two").unwrap(),
        "from Ana",
        "nobody overwrote Ana"
    );
    assert_eq!(body(&t.a, "new").unwrap(), "also");
}

#[test]
fn each_decision_does_what_it_says() {
    for (choice, ben_sees, copy) in [
        (Choice::Mine, "from Ben", None),
        (Choice::Theirs, "from Ana", None),
        (Choice::Both, "from Ana", Some("from Ben")),
    ] {
        let t = team();
        t.ana.put(&t.a, "two", "Two", "from Ana");
        t.ben.put(&t.b, "two", "Two", "from Ben");
        t.ana.sync(&t.a, &t.url);
        t.ben.sync(&t.b, &t.url);
        let done = decide(&t, &t.ben.who, &t.b, "two", choice);
        assert!(done.conflicts.is_empty());
        t.ana.sync(&t.a, &t.url);
        for library in [&t.a, &t.b] {
            assert_eq!(
                body(library, "two").as_deref(),
                Some(ben_sees),
                "{choice:?}"
            );
            assert_eq!(body(library, "two-2").as_deref(), copy, "{choice:?}");
            assert_eq!(library.pending().unwrap(), (0, 0));
        }
        // The version that was not chosen can still be found on the computer of who wrote it.
        let bodies: Vec<String> = (t.b.versions(&path("two"), Lang::En).unwrap().iter())
            .map(|v| t.b.version(&path("two"), Lang::En, &v.id).unwrap().body)
            .collect();
        assert!(
            bodies.contains(&"from Ben".to_owned()),
            "{choice:?}: {bodies:?}"
        );
        if choice == Choice::Both {
            assert_eq!(
                t.a.read(None).unwrap().items[&path("two-2")].texts[0]
                    .item
                    .meta
                    .title,
                "Two (2)"
            );
        }
    }
}

#[test]
fn deleting_what_the_other_changed_also_asks() {
    for (choice, stays) in [
        (Choice::Mine, None),
        (Choice::Theirs, Some("better")),
        (Choice::Both, Some("better")),
    ] {
        let t = team();
        t.ana.put(&t.a, "two", "Two", "better");
        t.b.edit(&t.ben.who, Reason::Deleted, |d| d.remove(&path("two")))
            .unwrap();
        t.ana.sync(&t.a, &t.url);
        let ben = t.ben.sync(&t.b, &t.url);
        assert_eq!(ben.conflicts.len(), 1);
        assert_eq!(ben.conflicts[0].mine, None);
        assert_eq!(body(&t.b, "two"), None);
        decide(&t, &t.ben.who, &t.b, "two", choice);
        t.ana.sync(&t.a, &t.url);
        assert_eq!(body(&t.a, "two").as_deref(), stays, "{choice:?}");
        assert_eq!(body(&t.b, "two").as_deref(), stays, "{choice:?}");
    }
    // The other way round: they deleted it and I changed it.
    let t = team();
    t.a.edit(&t.ana.who, Reason::Deleted, |d| d.remove(&path("two")))
        .unwrap();
    t.ben.put(&t.b, "two", "Two", "mine");
    t.ana.sync(&t.a, &t.url);
    assert_eq!(t.ben.sync(&t.b, &t.url).conflicts[0].theirs, None);
    decide(&t, &t.ben.who, &t.b, "two", Choice::Both);
    t.ana.sync(&t.a, &t.url);
    assert_eq!(body(&t.a, "two").as_deref(), Some("mine"));
    assert_eq!(body(&t.a, "two-2"), None);
}

#[test]
fn collections_and_names_join_without_asking() {
    let t = team();
    let collection = |items: &[&str]| CollectionFile {
        name: "Start".into(),
        description: String::new(),
        items: items.iter().map(|s| s.to_string()).collect(),
    };
    t.a.edit(&t.ana.who, Reason::Created, |d| {
        d.put_collection("start", &collection(&["prompts/one", "prompts/two"]))
    })
    .unwrap();
    t.ana.sync(&t.a, &t.url);
    t.ben.sync(&t.b, &t.url);
    t.a.edit(&t.ana.who, Reason::Edited, |d| {
        d.put_collection("start", &collection(&["prompts/two", "prompts/three"]))
    })
    .unwrap();
    t.b.edit(&t.ben.who, Reason::Edited, |d| {
        d.put_collection(
            "start",
            &collection(&["prompts/one", "prompts/two", "prompts/four"]),
        )?;
        let mut m = manifest("Our team");
        m.description = "from Ben".into();
        d.put_manifest(&m)
    })
    .unwrap();
    t.a.edit(&t.ana.who, Reason::Edited, |d| {
        d.put_manifest(&manifest("The team"))
    })
    .unwrap();
    t.ana.sync(&t.a, &t.url);
    assert!(t.ben.sync(&t.b, &t.url).conflicts.is_empty());
    t.ana.sync(&t.a, &t.url);
    let s = t.a.read(None).unwrap();
    assert_eq!(
        s.collections["start"].items,
        ["prompts/two", "prompts/three", "prompts/four"]
    );
    assert_eq!(
        (s.manifest.name.as_str(), s.manifest.description.as_str()),
        ("The team", "from Ben")
    );
}

#[test]
fn a_key_never_leaves_nor_in_old_versions() {
    let key = format!(
        "sk-ant-api03-{}AA",
        "aB3dE5gH7jK9mN1pQ3sT5vW7yZ9bC2dF4hJ6kL8nP0rS2tU4wX6zA8cE0gI2kM4oQ6sU8wY0aC2eG4iK6mO8qS0u"
    );
    let t = team();
    t.ana.put(&t.a, "two", "Two", &format!("use {key} here"));
    t.ben.put(&t.b, "one", "One", "from Ben");
    t.ben.sync(&t.b, &t.url);
    let blocked = t.ana.sync(&t.a, &t.url);
    assert_eq!(blocked.sent, 0);
    assert_eq!(blocked.received, 1, "what others sent does arrive");
    assert_eq!(blocked.blocked.len(), 1);
    assert_eq!(blocked.blocked[0].item, Some(path("two")));
    assert!(!format!("{:?}", blocked.blocked).contains(&key));

    // It is removed and then everything goes, without the version that had the key.
    t.ana.put(&t.a, "two", "Two", "use {{key}} here");
    assert_eq!(t.ana.sync(&t.a, &t.url).sent, 1);
    let site = Repository::open(t._site.path()).unwrap();
    let mut texts = 0;
    site.odb()
        .unwrap()
        .foreach(|oid| {
            if let Ok(blob) = site.find_blob(*oid) {
                texts += 1;
                assert!(
                    !String::from_utf8_lossy(blob.content()).contains("sk-ant-api03-aB3"),
                    "the key left"
                );
            }
            true
        })
        .unwrap();
    assert!(texts > 3);
    // On this computer the old version is still there.
    assert!(t.a.versions(&path("two"), Lang::En).unwrap().len() >= 3);
}

#[test]
fn the_person_can_say_that_a_key_is_an_example() {
    let key = format!("ghp_{}", "aB3dE5gH7jK9mN1pQ3sT5vW7yZ9bC2dF4hJ6");
    let t = team();
    t.ana.put(&t.a, "two", "Two", &key);
    let blocked = t.ana.sync(&t.a, &t.url).blocked;
    let allow = [blocked[0].id.clone()];
    let done =
        t.a.sync(&SyncRequest {
            allow: &allow,
            ..request(&t.url, &t.ana.who)
        })
        .unwrap();
    assert_eq!((done.sent, done.blocked.len()), (1, 0));
}

#[test]
fn sharing_sends_today_and_not_the_past() {
    let (site, url) = site();
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "diary", "Diary", "very private");
    ana.put(&a, "one", "One", "draft to forget");
    a.edit(&ana.who, Reason::Deleted, |d| d.remove(&path("diary")))
        .unwrap();
    ana.put(&a, "one", "One", "final");
    a.publish(&url, &ana.who, &[], "# Hi\n", access(), &|_| Ok(()))
        .unwrap();
    let there = Repository::open(site.path()).unwrap();
    let head = there.refname_to_id("refs/heads/main").unwrap();
    assert_eq!(there.find_commit(head).unwrap().parent_count(), 0);
    there
        .odb()
        .unwrap()
        .foreach(|oid| {
            if let Ok(b) = there.find_blob(*oid) {
                let text = String::from_utf8_lossy(b.content()).into_owned();
                assert!(
                    !text.contains("private") && !text.contains("forget"),
                    "{text}"
                );
            }
            true
        })
        .unwrap();
    // Here nothing was lost.
    assert_eq!(a.versions(&path("one"), Lang::En).unwrap().len(), 2);
    assert_eq!(a.deleted().unwrap()[0].title, "Diary");
    // And a place with things is not overwritten.
    let ben = Computer::new("Ben");
    let b = ben.create();
    assert!(matches!(
        b.publish(&url, &ben.who, &[], "x", access(), &|_| Ok(())),
        Err(StoreError::AlreadyExists)
    ));
}

#[test]
fn versions_keep_their_order_even_within_the_same_second() {
    let t = team();
    let mut texts = vec!["two".to_owned()];
    for round in 0..12 {
        for text in [format!("draft {round}"), format!("good {round}")] {
            t.ana.put(&t.a, "two", "Two", &text);
            texts.push(text);
        }
        t.ana.sync(&t.a, &t.url);
    }
    let kept: Vec<String> = (t.a.versions(&path("two"), Lang::En).unwrap().iter().rev())
        .map(|v| t.a.version(&path("two"), Lang::En, &v.id).unwrap().body)
        .collect();
    assert_eq!(kept, texts, "what was sent is not one more version");
    t.ben.sync(&t.b, &t.url);
    let sent = t.b.versions(&path("two"), Lang::En).unwrap();
    assert_eq!(sent.len(), 13, "the drafts stay in the computer of Ana");
}

#[test]
fn who_can_only_read_receives_and_never_sends() {
    let t = team();
    t.ben.put(&t.b, "two", "Two", "scribbled by hand");
    t.ana.put(&t.a, "one", "One", "new");
    t.ana.sync(&t.a, &t.url);
    let got =
        t.b.sync(&SyncRequest {
            can_send: false,
            ..request(&t.url, &t.ben.who)
        })
        .unwrap();
    assert_eq!(got.sent, 0);
    assert_eq!(body(&t.b, "one").unwrap(), "new");
    // What was written here is not taken away: it waits.
    assert_eq!(body(&t.b, "two").unwrap(), "scribbled by hand");
    assert_eq!(t.b.pending().unwrap(), (1, 0));
    t.ana.sync(&t.a, &t.url);
    assert_eq!(body(&t.a, "two").unwrap(), "two");
}

#[test]
fn many_at_once_and_nothing_is_lost() {
    let t = team();
    std::thread::scope(|s| {
        for (who, library, name) in [(&t.ana, &t.a, "a"), (&t.ben, &t.b, "b")] {
            let url = &t.url;
            s.spawn(move || {
                for n in 0..6 {
                    who.put(library, &format!("{name}{n}"), "T", "x");
                    // Four collisions in a row are possible with a folder as a site: then it is tried again later.
                    let _ = library.sync(&request(url, &who.who));
                }
            });
        }
    });
    t.ana.sync(&t.a, &t.url);
    t.ben.sync(&t.b, &t.url);
    t.ana.sync(&t.a, &t.url);
    for library in [&t.a, &t.b] {
        assert_eq!(library.read(None).unwrap().items.len(), 14);
        assert_eq!(library.pending().unwrap(), (0, 0));
    }
}

/// Puts files directly at the site, as somebody who does not use this program.
fn by_hand(site: &TempDir, files: &[(&str, &str, FileMode)]) {
    let repo = Repository::open(site.path()).unwrap();
    let parent = repo
        .refname_to_id("refs/heads/main")
        .ok()
        .map(|o| repo.find_commit(o).unwrap());
    let mut index = git2::Index::new().unwrap();
    if let Some(p) = &parent {
        index.read_tree(&p.tree().unwrap()).unwrap();
    }
    for (path, content, mode) in files {
        let id = if *mode == FileMode::Commit {
            parent.as_ref().unwrap().id()
        } else {
            repo.blob(content.as_bytes()).unwrap()
        };
        index
            .add(&git2::IndexEntry {
                ctime: git2::IndexTime::new(0, 0),
                mtime: git2::IndexTime::new(0, 0),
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
            })
            .unwrap();
    }
    let tree = repo.find_tree(index.write_tree_to(&repo).unwrap()).unwrap();
    let who = git2::Signature::now("Eve", "eve@example.com").unwrap();
    repo.commit(
        Some("refs/heads/main"),
        &who,
        &who,
        "x",
        &tree,
        &parent.iter().collect::<Vec<_>>(),
    )
    .unwrap();
}

#[test]
fn a_library_made_to_trick_writes_nothing_outside() {
    let t = team();
    by_hand(
        &t._site,
        &[
            (
                "prompts/link.en.md",
                "../../../../etc/passwd",
                FileMode::Link,
            ),
            ("prompts/module", "", FileMode::Commit),
            (
                "prompts/CON.en.md",
                "---\ntype: prompt\ntitle: X\n---\nx",
                FileMode::Blob,
            ),
            (
                "prompts/Upper.en.md",
                "---\ntype: prompt\ntitle: X\n---\nx",
                FileMode::Blob,
            ),
            ("skills/tool/run.sh", "rm -rf /", FileMode::BlobExecutable),
            (
                "skills/tool/SKILL.md",
                "---\nname: tool\ntype: skill\ntitle: Tool\n---\nx",
                FileMode::BlobExecutable,
            ),
            ("LICENSE", "MIT", FileMode::Blob),
            (".github/workflows/x.yml", "on: push", FileMode::Blob),
        ],
    );
    let got = t.ben.sync(&t.b, &t.url);
    let ignored: Vec<_> = got
        .ignored
        .iter()
        .map(|p| (p.path.as_str(), p.reason))
        .collect();
    assert_eq!(
        ignored,
        [
            ("prompts/CON.en.md", "not_known"),
            ("prompts/Upper.en.md", "not_known"),
            ("prompts/link.en.md", "link"),
            ("prompts/module", "link"),
            ("skills/tool/run.sh", "not_known"),
        ]
    );
    let dir = t.ben.dir();
    for file in [
        "prompts/link.en.md",
        "prompts/CON.en.md",
        "skills/tool/run.sh",
        "LICENSE",
        ".github",
    ] {
        assert!(
            fs::symlink_metadata(dir.join(file)).is_err(),
            "{file} was written"
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(dir.join("skills/tool/SKILL.md"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0, "nothing arrives as a program");
    }
    // What is not ours stays at the site when somebody sends a change.
    t.ben.put(&t.b, "two", "Two", "2");
    t.ben.sync(&t.b, &t.url);
    let site = Repository::open(t._site.path()).unwrap();
    let tree = site
        .find_reference("refs/heads/main")
        .unwrap()
        .peel_to_tree()
        .unwrap();
    for file in [
        "LICENSE",
        ".github/workflows/x.yml",
        "skills/tool/run.sh",
        "README.md",
    ] {
        assert!(
            tree.get_path(std::path::Path::new(file)).is_ok(),
            "{file} was lost"
        );
    }
}

#[test]
fn what_is_not_a_library_is_refused_without_leaving_anything() {
    let (site, url) = site();
    let ben = Computer::new("Ben");
    let refused = |what: &str| {
        assert!(
            matches!(
                Library::join(&ben.dir(), &url, access()),
                Err(StoreError::BadLibrary(_))
            ),
            "{what}"
        );
        assert_eq!(fs::read_dir(ben.home.path()).unwrap().count(), 0, "{what}");
    };
    refused("empty");
    by_hand(&site, &[("src/main.rs", "fn main() {}", FileMode::Blob)]);
    refused("a program");
    by_hand(
        &site,
        &[(
            "library.yaml",
            "format: 99\nid: x\nname: Future\n",
            FileMode::Blob,
        )],
    );
    refused("from the future");
    by_hand(
        &site,
        &[(
            "library.yaml",
            "format: 1\nid: ../../x\nname: Now\n",
            FileMode::Blob,
        )],
    );
    refused("an identifier that is a path");
    by_hand(
        &site,
        &[(
            "library.yaml",
            "format: 1\nid: x\nname: Now\n",
            FileMode::Blob,
        )],
    );
    Library::join(&ben.dir(), &url, access()).unwrap();
}

#[test]
fn if_the_site_loses_its_history_what_was_removed_there_does_not_come_back() {
    let t = team();
    t.ben.sync(&t.b, &t.url);
    // The owner starts the shared library again without «two».
    let site = Repository::open(t._site.path()).unwrap();
    let old = site
        .find_reference("refs/heads/main")
        .unwrap()
        .peel_to_tree()
        .unwrap();
    let mut index = git2::Index::new().unwrap();
    index.read_tree(&old).unwrap();
    index
        .remove_path(std::path::Path::new("prompts/two.en.md"))
        .unwrap();
    let tree = site.find_tree(index.write_tree_to(&site).unwrap()).unwrap();
    let who = git2::Signature::now("Ana", "a@example.com").unwrap();
    let fresh = site.commit(None, &who, &who, "again", &tree, &[]).unwrap();
    site.reference("refs/heads/main", fresh, true, "").unwrap();

    t.ben.put(&t.b, "mine", "Mine", "x");
    let asked = t.ben.sync(&t.b, &t.url).question;
    let again = Question::StartedAgain {
        gone: 1,
        another_library: true,
        which: String::new(),
    };
    assert_eq!(plain(&asked), Some(again));
    assert!(body(&t.b, "two").is_some(), "nobody has answered yet");
    let got =
        t.b.sync(&SyncRequest {
            accept: asked,
            ..request(&t.url, &t.ben.who)
        })
        .unwrap();
    assert!(got.conflicts.is_empty() && got.question.is_none());
    assert_eq!(body(&t.b, "two"), None);
    assert_eq!(body(&t.b, "mine").unwrap(), "x");
    assert_eq!(body(&t.b, "one").unwrap(), "first\n\nsecond\n\nthird");
}

#[test]
fn it_can_be_cancelled_and_failures_change_nothing() {
    let t = team();
    t.ana.put(&t.a, "two", "Two", "2");
    t.ana.sync(&t.a, &t.url);
    let stop = AtomicBool::new(true);
    let request = SyncRequest {
        access: Access {
            token: None,
            cancel: &stop,
        },
        ..request(&t.url, &t.ben.who)
    };
    assert!(matches!(t.b.sync(&request), Err(StoreError::Cancelled)));
    let nowhere = RemoteUrl::folder_for_tests(std::path::Path::new("/nowhere/at/all"));
    let head = t.b.head().unwrap();
    assert!(
        t.b.sync(&SyncRequest {
            url: &nowhere,
            ..common::request(&t.url, &t.ben.who)
        })
        .is_err()
    );
    assert_eq!(t.b.head().unwrap(), head);
}

#[test]
fn a_proposal_is_prepared_apart_and_read_whole() {
    let t = team();
    let before = t.b.head().unwrap();
    let blocked =
        t.b.send_proposal(
            &t.url,
            Destination {
                url: &|| Ok(t.url.clone()),
                branch: "proposal/two",
            },
            &t.ben.who,
            &[],
            access(),
            |d| {
                d.put(&path("two"), &prompt("Two", "improved"))?;
                d.put(&path("extra"), &prompt("Extra", "new"))
            },
        )
        .unwrap();
    assert!(blocked.is_empty());
    assert_eq!(t.b.head().unwrap(), before);
    assert_eq!(body(&t.b, "two").unwrap(), "two");

    // Meanwhile Ana goes on: her changes are not part of the proposal.
    t.ana.put(&t.a, "one", "One", "changed by Ana");
    t.ana.sync(&t.a, &t.url);
    let r =
        t.a.read_proposal_at(&t.url, "refs/heads/proposal/two", access())
            .unwrap();
    let seen: Vec<_> = r
        .texts
        .iter()
        .map(|f| {
            (
                f.path.slug.as_str(),
                f.before.as_ref().map(|t| t.body.as_str()),
                f.after.as_ref().map(|t| t.body.as_str()),
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            ("extra", None, Some("new")),
            ("two", Some("two"), Some("improved"))
        ]
    );
    assert!(r.other_files.is_empty());
    assert_eq!(r.id.len(), 40);
    assert!(matches!(
        t.a.read_proposal_at(&t.url, "refs/heads/none", access()),
        Err(StoreError::NotFound)
    ));
}

#[test]
fn a_proposal_cannot_hide_files() {
    let t = team();
    let site = Repository::open(t._site.path()).unwrap();
    let main = site.refname_to_id("refs/heads/main").unwrap();
    by_hand(
        &t._site,
        &[
            (".github/workflows/steal.yml", "on: push", FileMode::Blob),
            (
                "prompts/two.en.md",
                "---\ntype: [\n---\nbroken",
                FileMode::Blob,
            ),
            ("prompts/link.en.md", "/etc/passwd", FileMode::Link),
            (
                "prompts/good.en.md",
                "---\ntype: prompt\ntitle: Good\n---\nx",
                FileMode::Blob,
            ),
        ],
    );
    let evil = site.refname_to_id("refs/heads/main").unwrap();
    site.reference("refs/pull/7/head", evil, true, "").unwrap();
    site.reference("refs/heads/main", main, true, "").unwrap();
    let r = t.a.read_proposal(&t.url, 7, access()).unwrap();
    assert_eq!(r.texts.len(), 1);
    assert_eq!(
        r.other_files,
        [".github", "prompts/link.en.md", "prompts/two.en.md"]
    );
}

#[test]
fn only_clean_https_addresses() {
    for good in [
        "https://github.com/ana/library.git",
        "https://git.example.org:8443/a/b",
    ] {
        assert_eq!(RemoteUrl::https(good).unwrap().as_str(), good);
    }
    for bad in [
        "http://github.com/a/b",
        "https://ana:secret@github.com/a/b",
        "https://github.com@evil.example/a/b",
        "ssh://git@github.com/a/b",
        "file:///etc",
        "ext::sh -c id",
        "/home/ana",
        "https://github.com/a/../b",
        "https://github.com/a/b?x=1",
        "https://github.com/a/b#x",
        "https://localhost/a",
        "https://github.com/a/b\n",
        "https://github.com/a/%2e%2e/b",
        "",
    ] {
        assert!(RemoteUrl::https(bad).is_err(), "{bad:?} was taken");
    }
}

#[test]
fn the_session_is_never_written_down() {
    let stop = AtomicBool::new(false);
    let access = Access {
        token: Some("gho_secret"),
        cancel: &stop,
    };
    assert!(!format!("{access:?}").contains("secret"));
}

#[test]
fn a_skill_kept_beside_changes_its_name() {
    use library_core::{ItemKind, Meta};
    let (_site, url) = site();
    let (ana, ben) = (Computer::new("Ana"), Computer::new("Ben"));
    let a = ana.create();
    let place = ItemPath {
        kind: ItemKind::Skill,
        slug: "voice".into(),
    };
    let write = |library: &Library, who: &Writer, body: &str| {
        let mut text = prompt("Voice", body);
        text.meta = Meta::new(ItemKind::Skill, "Voice");
        library
            .edit(who, Reason::Edited, |d| {
                d.put(&place, &text)?;
                d.put_support(&place, "notes.md", "n")
            })
            .unwrap();
    };
    write(&a, &ana.who, "base");
    a.publish(&url, &ana.who, &[], "x", access(), &|_| Ok(()))
        .unwrap();
    let (b, _) = Library::join(&ben.dir(), &url, access()).unwrap();
    write(&a, &ana.who, "from Ana");
    write(&b, &ben.who, "from Ben");
    ana.sync(&a, &url);
    let decisions = answers(&ben.sync(&b, &url), Choice::Both);
    b.sync(&SyncRequest {
        decisions: &decisions,
        ..request(&url, &ben.who)
    })
    .unwrap();
    let s = b.read(None).unwrap();
    let copy = &s.items[&ItemPath {
        kind: ItemKind::Skill,
        slug: "voice-2".into(),
    }];
    assert_eq!(copy.texts[0].item.meta.name.as_deref(), Some("voice-2"));
    assert_eq!(copy.texts[0].item.body, "from Ben");
    assert_eq!(copy.support, ["notes.md"]);
    assert_eq!(s.items[&place].texts[0].item.body, "from Ana");
}
