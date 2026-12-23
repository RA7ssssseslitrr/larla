//! One library on one computer: saving, versions, deleting, and what other programs do in its folder.

mod common;

use std::fs;

use common::*;
use library_core::{ItemKind, ItemPath, Lang, Meta};
use library_store::{Library, Reason, StoreError, Writer};

#[test]
fn a_new_library_is_a_folder_with_plain_files() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    ana.put(
        &library,
        "minutes",
        "Meeting minutes",
        "Write the minutes of {{meeting}}.",
    );
    let file = on_disk(&ana.dir(), "prompts/minutes.en.md").unwrap();
    assert!(file.contains("title: Meeting minutes"), "{file}");
    assert!(file.ends_with("Write the minutes of {{meeting}}.\n"));

    let snapshot = Library::open(&ana.dir()).unwrap().read(None).unwrap();
    assert_eq!(snapshot.manifest.name, "Team");
    assert_eq!(snapshot.items.len(), 1);
    assert!(snapshot.problems.is_empty());
    assert!(snapshot.items[&path("minutes")].texts[0].updated_at > 1_700_000_000);
}

#[test]
fn it_does_not_take_a_folder_with_things() {
    let ana = Computer::new("Ana");
    fs::create_dir_all(ana.dir()).unwrap();
    fs::write(ana.dir().join("photo.jpg"), "mine").unwrap();
    assert!(matches!(
        Library::create(&ana.dir(), &manifest("x"), &ana.who),
        Err(StoreError::AlreadyExists)
    ));
    assert_eq!(on_disk(&ana.dir(), "photo.jpg").unwrap(), "mine");
}

#[test]
fn every_change_is_a_version_that_can_come_back() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    ana.put(&library, "a", "A", "one");
    ana.put(&library, "a", "A", "two");
    ana.put(&library, "b", "B", "other");
    ana.put(&library, "a", "A", "three");
    // Saving the same again is not a version.
    ana.put(&library, "a", "A", "three");

    let versions = library.versions(&path("a"), Lang::En).unwrap();
    let seen: Vec<_> = versions
        .iter()
        .map(|v| (v.number, v.reason, v.author.as_str()))
        .collect();
    assert_eq!(
        seen,
        [
            (3, Reason::Edited, "Ana"),
            (2, Reason::Edited, "Ana"),
            (1, Reason::Created, "Ana")
        ]
    );
    assert_eq!(
        library
            .version(&path("a"), Lang::En, &versions[2].id)
            .unwrap()
            .body,
        "one"
    );

    library
        .restore_version(&ana.who, &path("a"), Lang::En, &versions[2].id)
        .unwrap();
    assert_eq!(body(&library, "a").unwrap(), "one");
    let versions = library.versions(&path("a"), Lang::En).unwrap();
    assert_eq!(
        (versions[0].number, versions[0].reason),
        (4, Reason::Restored)
    );
    assert!(matches!(
        library.version(&path("a"), Lang::En, "0".repeat(40).as_str()),
        Err(StoreError::NotFound)
    ));
    assert!(matches!(
        library.version(&path("a"), Lang::En, "--upload-pack"),
        Err(StoreError::NotFound)
    ));
}

#[test]
fn a_skill_whose_text_was_deleted_by_hand_can_get_it_back() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    let skill = ItemPath {
        kind: ItemKind::Skill,
        slug: "voice".into(),
    };
    library
        .edit(&ana.who, Reason::Created, |d| {
            let mut text = prompt("Your voice", "Write like me.");
            text.meta = Meta::new(ItemKind::Skill, "Your voice");
            d.put(&skill, &text)?;
            d.put_support(&skill, "one.md", "one")?;
            d.put_support(&skill, "two.md", "two")
        })
        .unwrap();
    assert!(library.deleted().unwrap().is_empty());
    let folder = ana.dir().join("skills/voice");
    fs::remove_file(folder.join("SKILL.md")).unwrap();
    assert!(library.read(None).unwrap().items.is_empty());
    // What was done later in its folder stays as it is now.
    fs::remove_file(folder.join("two.md")).unwrap();
    fs::remove_file(folder.join("one.md")).unwrap();
    fs::write(folder.join("ONE.md"), "better").unwrap();

    let deleted = library.deleted().unwrap();
    let found: Vec<_> = deleted
        .iter()
        .map(|d| (&d.path, d.title.as_str()))
        .collect();
    assert_eq!(found, [(&skill, "Your voice")]);
    library.restore_deleted(&ana.who, &skill).unwrap();
    let snapshot = library.read(None).unwrap();
    assert_eq!(snapshot.problems, []);
    let item = &snapshot.items[&skill];
    assert_eq!(item.texts[0].item.body, "Write like me.");
    assert_eq!(item.support, ["ONE.md", "two.md"]);
    assert_eq!(library.support_file(&skill, "ONE.md").unwrap(), "better");
    assert!(library.deleted().unwrap().is_empty());
    assert!(matches!(
        library.restore_deleted(&ana.who, &skill),
        Err(StoreError::NotFound)
    ));
}

#[test]
fn what_is_deleted_can_come_back_whole() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    let skill = ItemPath {
        kind: ItemKind::Skill,
        slug: "voice".into(),
    };
    library
        .edit(&ana.who, Reason::Created, |d| {
            let mut text = prompt("Your voice", "Write like me.");
            text.meta = Meta::new(ItemKind::Skill, "Your voice");
            d.put(&skill, &text)?;
            text.lang = Lang::Es;
            text.meta.title = "Tu voz".into();
            d.put(&skill, &text)?;
            d.put_support(&skill, "references/style.md", "Short sentences.")
        })
        .unwrap();
    assert!(ana.dir().join("skills/voice/SKILL.md").exists());
    assert!(ana.dir().join("skills/voice/SKILL.es.md").exists());
    library
        .edit(&ana.who, Reason::Deleted, |d| d.remove(&skill))
        .unwrap();
    assert!(
        !ana.dir().join("skills").exists(),
        "no empty folders are left"
    );
    assert!(library.read(None).unwrap().items.is_empty());

    let deleted = library.deleted().unwrap();
    assert_eq!(deleted.len(), 1);
    assert_eq!(
        (deleted[0].path.clone(), deleted[0].title.as_str()),
        (skill.clone(), "Your voice")
    );
    library.restore_deleted(&ana.who, &skill).unwrap();
    let snapshot = library.read(None).unwrap();
    assert_eq!(snapshot.items[&skill].texts.len(), 2);
    assert_eq!(snapshot.items[&skill].support, ["references/style.md"]);
    assert_eq!(
        library.support_file(&skill, "references/style.md").unwrap(),
        "Short sentences."
    );
    assert!(library.support_file(&skill, "../../library.yaml").is_err());
    assert!(library.deleted().unwrap().is_empty());
    assert!(matches!(
        library.restore_deleted(&ana.who, &path("nothing")),
        Err(StoreError::NotFound)
    ));
}

#[test]
fn a_change_happens_whole_or_not_at_all() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    let before = library.head().unwrap();
    let result: Result<(), _> = library.edit(&ana.who, Reason::Created, |d| {
        d.put(&path("a"), &prompt("A", "a"))?;
        Err(StoreError::ChangedMeanwhile)
    });
    assert!(matches!(result, Err(StoreError::ChangedMeanwhile)));
    assert_eq!(library.head().unwrap(), before);
    assert!(!ana.dir().join("prompts").exists());
}

#[test]
fn names_that_escape_from_the_folder_are_refused() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    for slug in ["../out", "..", "a/b", "CON", "con", ".git", "", "a b", "ñ"] {
        let result = library.edit(&ana.who, Reason::Created, |d| {
            d.put(&path(slug), &prompt("A", "a"))
        });
        assert!(result.is_err(), "{slug:?} was taken");
    }
    let skill = ItemPath {
        kind: ItemKind::Skill,
        slug: "voice".into(),
    };
    for file in [
        "../../../out.md",
        "/etc/passwd.md",
        "run.sh",
        ".git/config.md",
        "a\\b.md",
    ] {
        let result = library.edit(&ana.who, Reason::Created, |d| {
            d.put_support(&skill, file, "x")
        });
        assert!(result.is_err(), "{file:?} was taken");
    }
}

#[test]
fn a_new_item_never_replaces_another() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    let mut places = Vec::new();
    for _ in 0..3 {
        places.push(
            library
                .edit(&ana.who, Reason::Created, |d| {
                    let place = d.free_place(ItemKind::Prompt, "Redactar un acta");
                    d.put(&place, &prompt("Redactar un acta", "x"))?;
                    Ok(place.slug)
                })
                .unwrap(),
        );
    }
    assert_eq!(
        places,
        [
            "redactar-un-acta",
            "redactar-un-acta-2",
            "redactar-un-acta-3"
        ]
    );
}

#[test]
fn what_another_program_changes_becomes_a_version() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    ana.put(&library, "a", "A", "one");
    ana.put(&library, "b", "B", "bye");
    let file = ana.dir().join("prompts/a.en.md");
    fs::write(
        &file,
        fs::read_to_string(&file)
            .unwrap()
            .replace("one", "written in Notepad"),
    )
    .unwrap();
    fs::remove_file(ana.dir().join("prompts/b.en.md")).unwrap();
    fs::write(
        ana.dir().join("prompts/c.en.md"),
        "---\ntype: prompt\ntitle: C\n---\nnew\n",
    )
    .unwrap();

    let snapshot = library.read(None).unwrap();
    assert_eq!(
        snapshot
            .items
            .keys()
            .map(|p| p.slug.as_str())
            .collect::<Vec<_>>(),
        ["a", "c"]
    );
    let versions = library.versions(&path("a"), Lang::En).unwrap();
    assert_eq!(versions[0].reason, Reason::Outside);
    assert_eq!(
        library
            .version(&path("a"), Lang::En, &versions[1].id)
            .unwrap()
            .body,
        "one"
    );
    assert_eq!(library.deleted().unwrap()[0].title, "B");
    // Nothing else changed: reading again does not make another version.
    let head = library.head().unwrap();
    library.read(Some(&snapshot)).unwrap();
    assert_eq!(library.head().unwrap(), head);
}

#[test]
fn files_that_cannot_be_used_are_told_and_not_lost() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    fs::create_dir_all(ana.dir().join("prompts")).unwrap();
    fs::write(
        ana.dir().join("prompts/broken.en.md"),
        "---\ntype: [\n---\nx",
    )
    .unwrap();
    fs::write(ana.dir().join("prompts/program.exe"), "MZ").unwrap();
    fs::write(
        ana.dir().join("prompts/guide.en.md"),
        "---\ntype: guide\ntitle: G\n---\nx",
    )
    .unwrap();
    fs::write(
        ana.dir().join("prompts/huge.en.md"),
        "x".repeat(2 * 1024 * 1024),
    )
    .unwrap();
    let snapshot = library.read(None).unwrap();
    assert!(snapshot.items.is_empty());
    let problems: Vec<_> = snapshot
        .problems
        .iter()
        .map(|p| (p.path.as_str(), p.reason))
        .collect();
    assert_eq!(
        problems,
        [
            ("prompts/broken.en.md", "unreadable"),
            ("prompts/guide.en.md", "unreadable"),
            ("prompts/huge.en.md", "too_big"),
            ("prompts/program.exe", "not_known"),
        ]
    );
    assert!(ana.dir().join("prompts/program.exe").exists());
}

#[cfg(unix)]
#[test]
fn links_are_neither_read_nor_written_through() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    let outside = ana.home.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(
        outside.join("secret.en.md"),
        "---\ntype: prompt\ntitle: Secret\n---\nx",
    )
    .unwrap();
    std::os::unix::fs::symlink(&outside, ana.dir().join("prompts")).unwrap();
    let snapshot = library.read(None).unwrap();
    assert!(snapshot.items.is_empty());
    assert_eq!(snapshot.problems[0].reason, "link");
    // What is saved is in the library, and it is told that it is not in the folder.
    ana.put(&library, "a", "A", "a");
    assert_eq!(body(&library, "a").unwrap(), "a");
    let problems = library.read(None).unwrap().problems;
    assert!(problems.iter().any(|p| p.path == "prompts/a.en.md"));
    assert!(!outside.join("a.en.md").exists());
}

#[test]
fn an_empty_folder_is_damage_and_not_a_decision() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    ana.put(&library, "a", "A", "one");
    fs::remove_dir_all(ana.dir().join("prompts")).unwrap();
    fs::remove_file(ana.dir().join("library.yaml")).unwrap();
    assert_eq!(body(&library, "a").unwrap(), "one");
    assert!(ana.dir().join("prompts/a.en.md").exists());
}

#[test]
fn an_interruption_does_not_undo_the_last_change() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    ana.put(&library, "a", "A", "one");
    ana.put(&library, "gone", "Gone", "x");
    let repo = git2::Repository::open(ana.dir()).unwrap();
    let before = repo.refname_to_id("refs/heads/main").unwrap();
    library
        .edit(&ana.who, Reason::Edited, |d| {
            d.remove(&path("gone"))?;
            d.put(&path("a"), &prompt("A", "two"))?;
            d.put(&path("b"), &prompt("B", "new"))
        })
        .unwrap();
    // As if the light had gone off after noting the change down and before writing the files.
    repo.reference("refs/local/shown", before, true, "")
        .unwrap();
    let old = "---\ntype: prompt\ntitle: A\n---\n\none\n";
    let a = ana.dir().join("prompts/a.en.md");
    let written = fs::read_to_string(&a).unwrap();
    fs::write(&a, written.replace("two", "one")).unwrap();
    fs::remove_file(ana.dir().join("prompts/b.en.md")).unwrap();
    assert_ne!(written, old);

    let library = Library::open(&ana.dir()).unwrap();
    assert_eq!(body(&library, "a").unwrap(), "two");
    assert_eq!(body(&library, "b").unwrap(), "new");
    assert_eq!(body(&library, "gone"), None);
    assert!(a.exists() && fs::read_to_string(&a).unwrap().contains("two"));
}

#[test]
fn two_windows_that_write_at_once_do_not_step_on_each_other() {
    let ana = Computer::new("Ana");
    ana.create();
    let dir = ana.dir();
    std::thread::scope(|s| {
        for t in 0..4 {
            let dir = &dir;
            s.spawn(move || {
                let library = Library::open(dir).unwrap();
                let who = Writer::local(&format!("w{t}"));
                for n in 0..8 {
                    library
                        .edit(&who, Reason::Created, |d| {
                            d.put(&path(&format!("p{t}-{n}")), &prompt("P", "x"))
                        })
                        .unwrap();
                }
            });
        }
    });
    let library = Library::open(&dir).unwrap();
    assert_eq!(library.read(None).unwrap().items.len(), 32);
    assert_eq!(library.versions(&path("p3-7"), Lang::En).unwrap().len(), 1);
}

#[test]
fn the_git_settings_of_the_computer_do_not_matter() {
    // The address of the person in their own Git must never end up in a library.
    let ana = Computer::new("Ana <ana@example.com>\nEvil: yes");
    let library = ana.create();
    ana.put(&library, "a", "A", "one");
    let repo = git2::Repository::open(ana.dir()).unwrap();
    let commit = repo.head().unwrap().peel_to_commit().unwrap();
    assert_eq!(commit.author().email().unwrap(), "local@computer.invalid");
    assert_eq!(
        commit.author().name().unwrap(),
        "Ana ana@example.comEvil: yes"
    );
}

#[test]
fn who_has_not_said_their_name_has_none_in_the_versions() {
    let ana = Computer::new(" ");
    let library = ana.create();
    ana.put(&library, "a", "A", "one");
    // Somebody can be called like that. They have an account, so their address is another one.
    let real = Writer {
        name: "Someone".into(),
        email: "7+someone@users.noreply.github.com".into(),
    };
    library
        .edit(&real, Reason::Edited, |d| {
            d.put(&path("a"), &prompt("A", "two"))
        })
        .unwrap();
    let versions = library.versions(&path("a"), Lang::En).unwrap();
    let names: Vec<_> = versions.iter().map(|v| v.author.as_str()).collect();
    assert_eq!(names, ["Someone", ""]);
}

#[test]
fn a_skill_with_thousands_of_files_is_written_in_a_moment() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    let voice = ItemPath {
        kind: ItemKind::Skill,
        slug: "voice".into(),
    };
    let start = std::time::Instant::now();
    a.edit(&ana.who, Reason::Imported, |d| {
        let file = |n: usize| format!("references/{n}.md");
        (0..5_000).try_for_each(|n| d.put_support(&voice, &file(n), "x"))?;
        assert!(d.put_support(&voice, "References/new.md", "x").is_err());
        // The name of one that goes away is free.
        d.remove(&voice)?;
        d.put_support(&voice, "References/new.md", "x")
    })
    .unwrap();
    assert!(start.elapsed().as_secs() < 10, "{:?}", start.elapsed());
}
