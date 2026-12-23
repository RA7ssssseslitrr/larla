//! Two files of a skill that some disk takes for one: `Notes.md` and `notes.md`. One of them stays out, it is said, and
//! the rest goes on. And the ones that are too long for the name of their skill.

use std::fs;

use app_shared::*;
use git2::Repository;
use library_core::ItemKind;
use library_forge::testing::Reply;
use library_store::{Library, Reason, Writer};
use serde_json::json;

use crate::safe_backup::{backup, look_at, restore, zip};
use crate::team::{TEAM, sync};
use crate::{Person, World, at};

const MINE: &str = "personal";

fn support_of(p: &Person, item: &ItemRef) -> Vec<String> {
    let mut files = p.item(item).files;
    files.sort_unstable();
    files
}

fn skill() -> String {
    "---\ntype: skill\ntitle: Tidy\ndescription: Tidies\ntrigger: When asked\n---\n\nTidy it.\n"
        .into()
}

#[test]
fn one_of_them_stays_out_of_an_import_and_it_is_said() {
    let world = World::new();
    let ana = world.person();
    let texts = |skill_text: String, more: &[&str], folder: &str| {
        let mut files = vec![(format!("{folder}/SKILL.md"), skill_text)];
        for name in more {
            files.push((format!("{folder}/{name}"), format!("this is {name}")));
        }
        files
    };
    let names = [
        "Notes.md",
        "notes.md",
        "Refs/one.md",
        "refs/two.md",
        // The same word: with the accent in its letter, and apart as macOS writes it.
        "a\u{f1}o.md",
        "an\u{303}o.md",
        "bad~name.md",
    ];
    let standard = "---\nname: tidy\ndescription: Tidies\n---\n\nTidy it.\n".to_owned();
    let alone = texts(standard, &names, "tidy");
    let mut library = texts(skill(), &names[..4], "skills/tidy");
    library.push((
        "library.yaml".into(),
        "format: 1\nid: abc\nname: Mine\n".into(),
    ));
    for (files, folder, kept, left_out) in [
        (
            alone,
            "tidy",
            3,
            &[
                ("a\u{f1}o.md", "same_name"),
                ("bad~name.md", "not_known"),
                ("notes.md", "same_name"),
                ("refs/two.md", "same_name"),
            ][..],
        ),
        (
            library,
            "skills/tidy",
            2,
            &[("notes.md", "same_name"), ("refs/two.md", "same_name")][..],
        ),
    ] {
        let seen = look_at(&ana, &zip(files));
        let mut said: Vec<(String, String)> = seen
            .skipped
            .iter()
            .map(|s| (s.path.clone(), s.reason.clone()))
            .collect();
        said.sort_unstable();
        let mut expected: Vec<(String, String)> = left_out
            .iter()
            .map(|(name, why)| (format!("{folder}/{name}"), why.to_string()))
            .collect();
        expected.sort_unstable();
        assert_eq!(said, expected);
        let choice = ImportChoice {
            preview: seen.id,
            entries: vec![0],
            library: MINE.into(),
        };
        let brought = ana.ask(ImportConfirm { choice }).unwrap();
        let there = support_of(&ana, &brought[0]);
        assert_eq!(there[..2], ["Notes.md", "Refs/one.md"]);
        assert_eq!(there.len(), kept);
        ana.ask(DeleteItem {
            item: brought[0].clone(),
        })
        .unwrap();
    }
}

#[test]
fn a_skill_comes_with_all_its_files_also_when_their_names_are_long() {
    let world = World::new();
    let ana = world.person();
    let name = "the-voice-of-our-company-in-the-letters-to-customers";
    let text = format!("---\nname: {name}\ndescription: How we write\n---\n\nWrite well.\n");
    let long = format!("{}.md", "n".repeat(160));
    let files = [
        (format!("{name}/SKILL.md"), text),
        (format!("{name}/{long}"), "months of notes".to_owned()),
    ];
    // The second time its name is taken, and the number needs some room too.
    for _ in 0..2 {
        let seen = look_at(&ana, &zip(files.clone()));
        assert_eq!(seen.skipped, []);
        let choice = ImportChoice {
            preview: seen.id,
            entries: vec![0],
            library: MINE.into(),
        };
        let brought = ana.ask(ImportConfirm { choice }).unwrap();
        assert_eq!(support_of(&ana, &brought[0]), [long.as_str()]);
    }
}

#[test]
fn one_of_them_does_not_stop_a_library_from_coming_back() {
    let world = World::new();
    let ana = world.person();
    let choice = |p: &Person, notes: &str| {
        let files = [
            (
                "tidy/SKILL.md",
                "---\nname: tidy\ndescription: Tidies\n---\n\nTidy it.\n",
            ),
            (notes, "the notes"),
        ];
        let seen = look_at(p, &zip(files.map(|(n, c)| (n.to_owned(), c.to_owned()))));
        let choice = ImportChoice {
            preview: seen.id,
            entries: vec![0],
            library: MINE.into(),
        };
        p.ask(ImportConfirm { choice }).unwrap();
    };
    choice(&ana, "tidy/notes.md");
    ana.save(MINE, ItemKind::Prompt, "Greeting", "Hello.");
    let tidy = at(MINE, ItemKind::Skill, "tidy");
    let folder = |p: &Person| p.dir.path().join("data/libraries/personal/skills/tidy");
    // Not every disk can have the two.
    fs::write(folder(&ana).join("Notes.md"), "others").unwrap();
    if fs::read(folder(&ana).join("notes.md")).unwrap() == b"others" {
        return;
    }
    let (file, _) = backup(&ana);

    let ben = world.person();
    let back = restore(&ben, &file);
    assert_eq!((back.added, back.beside), (2, 0));
    let said: Vec<(&str, &str)> = back
        .left_out
        .iter()
        .map(|l| (l.file.path.as_str(), l.file.reason.as_str()))
        .collect();
    assert_eq!(said, [("skills/tidy/notes.md", "same_name")]);
    assert_eq!(ben.titles(MINE), ["Greeting", "Tidy"]);
    assert_eq!(support_of(&ben, &tidy), ["Notes.md"]);
    let again = restore(&ben, &file);
    assert_eq!((again.added, again.beside), (0, 0));

    // Written in another way it is the same file: with something else in it, the skill goes beside.
    let cal = world.person();
    choice(&cal, "tidy/NOTES.md");
    let back = restore(&cal, &file);
    assert_eq!((back.added, back.beside), (1, 1));
    assert_eq!(support_of(&cal, &tidy), ["NOTES.md"]);
}

#[test]
fn a_proposal_changes_the_file_that_the_original_has() {
    let world = World::new();
    let ana = world.person();
    let ours = world.shared_by(&ana, false);
    let library = Library::open(&ana.dir.path().join("data/libraries").join(&ours)).unwrap();
    let made = ana
        .save(&ours, ItemKind::Skill, "Tidy", "Tidy it.")
        .card
        .item;
    library
        .edit(&Writer::local("Ana"), Reason::Edited, |d| {
            d.put_support(&made.path, "Refs/Notes.md", "the notes")
        })
        .unwrap();
    world.answers(TEAM, false, Role::Admin);
    sync(&ana, &ours, vec![]);
    let copy = CopyItem {
        from: made,
        to_library: MINE.into(),
        as_my_version: true,
        remove_original: false,
    };
    let mine = ana.ask(CopyItemOrder { copy }).unwrap().card.item;
    let folder = ana.dir.path().join("data/libraries/personal/skills/tidy");
    fs::remove_dir_all(folder.join("Refs")).unwrap();
    fs::create_dir(folder.join("refs")).unwrap();
    fs::write(folder.join("refs/notes.md"), "better notes").unwrap();
    fs::write(folder.join("refs/more.md"), "more").unwrap();
    ana.service.notice_changes();
    assert_eq!(support_of(&ana, &mine), ["refs/more.md", "refs/notes.md"]);

    world.github.on(
        "POST /api/repos/acme/team/pulls",
        Reply::json(
            201,
            json!({
                "number": 1, "title": "x", "body": "", "state": "open", "draft": false,
                "user": { "login": "ana", "id": 1 }, "created_at": "2026-12-22T10:20:30Z", "closed_at": null,
                "merged_at": null, "html_url": "https://github.com/acme/team/pull/1",
                "head": { "ref": "x", "sha": "a".repeat(40), "repo": { "full_name": TEAM } },
                "base": { "ref": "main", "sha": "b".repeat(40), "repo": { "full_name": TEAM } },
                "mergeable": true, "changed_files": 1,
            }),
        ),
    );
    let proposal = ProposeItem {
        item: mine,
        to_library: ours,
        message: String::new(),
        improve_original: true,
        allow: vec![],
    };
    ana.ask(Propose { proposal }).unwrap();

    let site = Repository::open(world.site.path().join(TEAM)).unwrap();
    let mut branches = site.references_glob("refs/heads/proposal/*").unwrap();
    let sent = branches.next().unwrap().unwrap().peel_to_tree().unwrap();
    let there = sent.get_path("skills/tidy".as_ref()).unwrap();
    let there = site.find_tree(there.id()).unwrap();
    let names: Vec<_> = there.iter().map(|e| e.name().unwrap().to_owned()).collect();
    assert_eq!(names, ["Refs", "SKILL.md"]);
    let text = |path: &str| {
        let entry = there.get_path(path.as_ref()).unwrap();
        site.find_blob(entry.id()).unwrap().content().to_vec()
    };
    assert_eq!(text("Refs/Notes.md"), b"better notes");
    assert_eq!(text("Refs/more.md"), b"more");
}
