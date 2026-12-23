//! A backup keeps everything, comes back whole, and never sends or mixes what is not of the same person.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use app_shared::*;
use git2::{FileMode, Repository, Signature, build::TreeUpdateBuilder};
use library_core::{ItemKind, ItemText, Lang, Meta};
use library_store::{Library, Reason, Writer};

use crate::team::{TEAM, share, sync};
use crate::{Person, World, at, code};

const MINE: &str = "personal";
const PASSWORD: &str = "a long password";

fn folder(p: &Person, id: &str) -> PathBuf {
    p.dir.path().join("data/libraries").join(id)
}

pub fn backup(p: &Person) -> (PathBuf, BackupSaved) {
    let file = p.will_save("copy.age");
    let saved = p
        .ask(BackupSave {
            password: PASSWORD.into(),
        })
        .unwrap()
        .unwrap();
    (file, saved)
}

pub fn restore(p: &Person, file: &Path) -> BackupRestored {
    p.will_pick(&[file]);
    p.ask(BackupRestore {
        password: PASSWORD.into(),
    })
    .unwrap()
    .unwrap()
}

/// The library of a stranger, with these files, and Ana inside it.
fn joined(world: &World, p: &Person, name: &str, files: &[(&str, &[u8])]) -> LibraryInfo {
    let site = world.bare(name);
    let who = Signature::now("m", "m@example.invalid").unwrap();
    let mut tree = TreeUpdateBuilder::new();
    for (path, content) in files {
        tree.upsert(*path, site.blob(content).unwrap(), FileMode::Blob)
            .unwrap();
    }
    let empty = site
        .find_tree(site.treebuilder(None).unwrap().write().unwrap())
        .unwrap();
    let tree = site
        .find_tree(tree.create_updated(&site, &empty).unwrap())
        .unwrap();
    site.commit(Some("refs/heads/main"), &who, &who, "x", &tree, &[])
        .unwrap();
    world.answers(name, false, Role::Read);
    p.ask(JoinLibrary {
        url: format!("https://github.com/{name}"),
        site_is_known: false,
    })
    .unwrap()
}

fn text(title: &str, body: &str) -> String {
    format!("---\ntype: prompt\ntitle: {title}\n---\n\n{body}\n")
}

/// Whether some library of this person has a file with this content.
fn has(p: &Person, content: &[u8]) -> bool {
    let mut pending = vec![p.dir.path().join("data/libraries")];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() {
                if entry.file_name() != ".git" {
                    pending.push(entry.path());
                }
            } else if fs::read(entry.path()).unwrap() == content {
                return true;
            }
        }
    }
    false
}

fn manifest_id(p: &Person, library: &str) -> String {
    fs::read_to_string(folder(p, library).join("library.yaml"))
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("id: ").map(str::to_owned))
        .unwrap()
}

/// How many files each library has, to know that nothing was added.
fn sizes(p: &Person) -> Vec<(String, u32)> {
    let mut all: Vec<(String, u32)> = p
        .ask(ListLibraries {})
        .unwrap()
        .into_iter()
        .map(|l| (l.id, l.items))
        .collect();
    all.sort();
    all
}

#[test]
fn an_item_of_a_stranger_does_not_spoil_the_backup() {
    let world = World::new();
    let ana = world.person();
    ana.save(MINE, ItemKind::Prompt, "Years of work", "my work");
    // Small as they were written and too big if the program writes them again, and a file that is not a text.
    let breaks = format!(
        "---\ntype: prompt\ntitle: Breaks\nextra_note: |+\n{}  x\n---\n\nbody\n",
        "\n".repeat(60_000)
    );
    let tags = format!(
        "---\ntype: prompt\ntitle: Tags\ntags: [{}]\n---\n\nText.\n",
        vec!["a"; 20_000].join(",")
    );
    let skill = "---\ntype: skill\ntitle: S\nlang: en\n---\n\nbody\n";
    let not_text: &[u8] = b"art\xedculo;precio\n";
    let theirs = joined(
        &world,
        &ana,
        TEAM,
        &[
            ("library.yaml", b"format: 1\nid: nice\nname: Nice\n"),
            ("prompts/breaks.en.md", breaks.as_bytes()),
            ("prompts/tags.en.md", tags.as_bytes()),
            ("skills/s/SKILL.md", skill.as_bytes()),
            ("skills/s/data.csv", not_text),
        ],
    );
    assert_eq!(theirs.items, 3);
    let (file, saved) = backup(&ana);
    assert_eq!(saved.libraries, 2);
    // It may be told in the library itself too, but never in silence.
    assert!(
        saved
            .left_out
            .iter()
            .any(|l| l.library == "acme / Nice" && l.file.path == "skills/s/data.csv"),
        "{:?}",
        saved.left_out
    );
    let eva = world.person();
    let back = restore(&eva, &file);
    assert!(back.was_shared);
    assert_eq!(eva.titles(MINE), ["Years of work"]);
    let nice = back.libraries.iter().find(|l| l.name == "Nice").unwrap();
    assert_eq!(eva.titles(&nice.id), ["Breaks", "S", "Tags"]);
    for bytes in [breaks.as_bytes(), tags.as_bytes(), not_text] {
        assert!(has(&eva, bytes), "byte by byte");
    }
}

#[test]
fn what_cannot_be_understood_is_kept_as_it_is_and_named() {
    let world = World::new();
    let ana = world.person();
    ana.save(MINE, ItemKind::Prompt, "Mine", "a long text");
    // Edited by hand with a mistake: a quote that is not closed.
    let broken = "---\ntype: prompt\ntitle: \"Mine\n---\n\na long text, now twice as long\n";
    fs::write(folder(&ana, MINE).join("prompts/mine.en.md"), broken).unwrap();
    let huge = folder(&ana, MINE).join("prompts/huge.en.md");
    fs::write(&huge, "x".repeat(2 * 1024 * 1024)).unwrap();
    let (file, saved) = backup(&ana);
    let mut out: Vec<(&str, &str)> = saved
        .left_out
        .iter()
        .map(|l| (l.file.path.as_str(), l.file.reason.as_str()))
        .collect();
    out.sort();
    assert_eq!(
        out,
        [
            ("prompts/huge.en.md", "too_big"),
            ("prompts/mine.en.md", "unreadable")
        ]
    );
    let eva = world.person();
    eva.save(MINE, ItemKind::Prompt, "Mine", "another one");
    let back = restore(&eva, &file);
    assert!(has(&eva, broken.as_bytes()));
    assert_eq!(eva.titles(MINE), ["Mine", "Mine"], "what was here stays");
    assert_eq!(
        back.left_out
            .iter()
            .map(|l| l.file.path.as_str())
            .collect::<Vec<_>>(),
        ["prompts/mine.en.md"]
    );
}

/// The program goes on showing the last good text of what another program broke: the backup has the two.
#[test]
fn what_another_program_broke_comes_back_as_it_was_and_only_once() {
    let world = World::new();
    for broken in [
        "---\ntype: prompt\ntitle: Mine: two\n---\n\na week of work\n".as_bytes(),
        b"---\ntype: prompt\ntitle: Mine\n---\n\na week in Espa\xf1a\n",
    ] {
        let ana = world.person();
        ana.save(MINE, ItemKind::Prompt, "Mine", "a long text");
        let there = |p: &Person| folder(p, MINE).join("prompts");
        fs::write(there(&ana).join("mine.es.md"), text("Mio", "un texto")).unwrap();
        ana.service.notice_changes();
        fs::write(there(&ana).join("mine.en.md"), broken).unwrap();
        let (file, saved) = backup(&ana);
        let named = |all: &[LeftOut]| all.iter().map(|l| l.file.path.clone()).collect::<Vec<_>>();
        assert_eq!(named(&saved.left_out), ["prompts/mine.en.md"]);

        let eva = world.person();
        for (person, added) in [(&ana, 0), (&eva, 1), (&eva, 0)] {
            let back = restore(person, &file);
            assert_eq!((back.added, back.beside), (added, 0));
            assert_eq!(named(&back.left_out), ["prompts/mine.en.md"]);
            assert_eq!(person.titles(MINE), ["Mine"]);
            let shown = person.item(&at(MINE, ItemKind::Prompt, "mine"));
            assert_eq!((&*shown.body, shown.card.langs.len()), ("a long text", 2));
            assert_eq!(fs::read_dir(there(person)).unwrap().count(), 2);
            assert_eq!(fs::read(there(person).join("mine.en.md")).unwrap(), broken);
            let notices = person.ask(ListNotices {}).unwrap();
            assert!(notices.iter().any(|n| n.what == NoticeKind::NotUnderstood));
        }
    }
}

#[test]
fn one_damaged_library_does_not_stop_the_backup_of_the_rest() {
    let world = World::new();
    let ana = world.person();
    ana.save(MINE, ItemKind::Prompt, "Mine", "x");
    let id = ana.new_library("Other", "");
    ana.save(&id, ItemKind::Prompt, "Of the other", "y");
    let gone = ana.new_library("Gone", "");
    let dir = folder(&ana, &id);
    // A folder that leads to another place is not followed.
    let outside = ana.dir.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("secret.en.md"), text("Secret", "z")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, dir.join("guides")).unwrap();
    // Something that cannot be mended: there is a folder where a file of Git goes.
    fs::remove_dir_all(dir.join(".git")).unwrap();
    fs::write(dir.join(".git"), "not a folder").unwrap();
    fs::remove_dir_all(folder(&ana, &gone)).unwrap();
    let (file, saved) = backup(&ana);
    assert!(
        saved.left_out.iter().any(|l| l.file.reason == "damaged"),
        "the one that is not there: {:?}",
        saved.left_out
    );
    let eva = world.person();
    let back = restore(&eva, &file);
    assert_eq!(eva.titles(MINE), ["Mine"]);
    let other = back.libraries.iter().find(|l| l.name == "Other").unwrap();
    assert_eq!(eva.titles(&other.id), ["Of the other"]);
}

/// A skill with notes and a list, written as the files of the person.
fn skill_with_notes(p: &Person, notes: &str, list: &str) {
    let library = Library::open(&folder(p, MINE)).unwrap();
    let path = at(MINE, ItemKind::Skill, "s").path;
    library
        .edit(&Writer::local("Ana"), Reason::Edited, |d| {
            let item = ItemText {
                lang: Lang::En,
                meta: Meta::new(ItemKind::Skill, "S"),
                body: "how".into(),
            };
            d.put(&path, &item)?;
            d.put_support(&path, "notes.md", notes)
        })
        .unwrap();
    let dir = folder(p, MINE).join("collections");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("work.yaml"), list).unwrap();
}

#[test]
fn support_files_and_lists_that_changed_come_back_beside() {
    let world = World::new();
    let ana = world.person();
    let old_list = "name: Work\ndescription: Two paragraphs\nitems:\n- skills/s\n";
    skill_with_notes(&ana, "forty pages of notes", old_list);
    let (file, saved) = backup(&ana);
    assert_eq!(saved.left_out, []);
    skill_with_notes(&ana, "oops", "name: Work\nitems: []\n");
    let back = restore(&ana, &file);
    assert_eq!((back.added, back.beside, back.was_shared), (0, 2, false));
    assert!(has(&ana, b"forty pages of notes") && has(&ana, b"oops"));
    let lists = ana.ask(ListCollections {}).unwrap();
    let old = lists
        .iter()
        .find(|l| l.description == "Two paragraphs")
        .unwrap();
    assert_eq!(
        old.items,
        [at(MINE, ItemKind::Skill, "s-2")],
        "the list points to the skill of its time"
    );
    // Twice is the same as once.
    let before = sizes(&ana);
    let again = restore(&ana, &file);
    assert_eq!((again.added, again.beside), (0, 0));
    assert_eq!(again.libraries, []);
    assert_eq!(sizes(&ana), before);
    assert_eq!(ana.ask(ListCollections {}).unwrap().len(), 2);
    // What is only missing goes back to its place.
    fs::remove_file(folder(&ana, MINE).join("skills/s-2/notes.md")).unwrap();
    fs::remove_file(folder(&ana, MINE).join("skills/s/notes.md")).unwrap();
    let back = restore(&ana, &file);
    assert_eq!((back.added, back.beside), (1, 0));
    assert_eq!(
        fs::read(folder(&ana, MINE).join("skills/s/notes.md")).unwrap(),
        b"forty pages of notes"
    );
}

#[test]
fn a_private_library_never_ends_in_a_shared_one_with_the_same_identifier() {
    let world = World::new();
    let ben = world.person();
    let private = ben.new_library("Clients", "");
    ben.save(
        &private,
        ItemKind::Prompt,
        "Private",
        "The client pays 40,000.",
    );
    let id = manifest_id(&ben, &private);
    let (file, _) = backup(&ben);
    ben.ask(RemoveLibrary { library: private }).unwrap();
    // A stranger who knows the identifier (it travels with «my version») writes it in the shared one.
    let mallory = world.person();
    let theirs = world.shared_by(&mallory, true);
    let site = Repository::open(world.site.path().join(TEAM)).unwrap();
    let who = Signature::now("m", "m@example.invalid").unwrap();
    let head = site
        .find_reference("refs/heads/main")
        .unwrap()
        .peel_to_commit()
        .unwrap();
    let yaml = format!("format: 1\nid: {id}\nname: Nice team\n");
    let blob = site.blob(yaml.as_bytes()).unwrap();
    let tree = TreeUpdateBuilder::new()
        .upsert("library.yaml", blob, FileMode::Blob)
        .unwrap()
        .create_updated(&site, &head.tree().unwrap())
        .unwrap();
    let tree = site.find_tree(tree).unwrap();
    site.commit(Some("refs/heads/main"), &who, &who, "x", &tree, &[&head])
        .unwrap();
    world.sign_in(&ben, "ben", "repo, read:org");
    world.answers(TEAM, true, Role::Write);
    let shared = ben
        .ask(JoinLibrary {
            url: format!("https://github.com/{TEAM}"),
            site_is_known: false,
        })
        .unwrap();
    let back = restore(&ben, &file);
    assert_eq!(ben.titles(&shared.id), ["Greeting"]);
    let clients = back.libraries.iter().find(|l| l.name == "Clients").unwrap();
    assert_eq!(
        (clients.kind, clients.trusted, ben.titles(&clients.id)),
        (LibraryKind::Local, true, vec!["Private".to_owned()])
    );
    ben.service.sync_all();
    sync(&mallory, &theirs, vec![]);
    assert_eq!(mallory.titles(&theirs), ["Greeting"]);
}

#[test]
fn an_old_backup_does_not_send_what_was_taken_out_before_sharing() {
    let world = World::new();
    let ana = world.person();
    world.sign_in(&ana, "acme", "repo, read:org");
    let id = ana.new_library("Team", "");
    ana.save(&id, ItemKind::Prompt, "Greeting", "hello");
    let salaries = ana
        .save(
            &id,
            ItemKind::Prompt,
            "Salaries",
            "Ben earns less than Eva.",
        )
        .card
        .item;
    let (file, _) = backup(&ana);
    ana.ask(DeleteItem { item: salaries }).unwrap();
    world.bare(TEAM);
    world.github.on(
        "POST /api/user/repos",
        library_forge::testing::Reply::json(201, crate::team::repo_json(TEAM, true, Role::Admin)),
    );
    world.answers(TEAM, true, Role::Admin);
    ana.ask(ShareLibraryOrder {
        share: share(&id, true),
    })
    .unwrap();
    let back = restore(&ana, &file);
    assert_eq!(ana.titles(&id), ["Greeting"]);
    ana.service.sync_all();
    let site = Repository::open(world.site.path().join(TEAM)).unwrap();
    let tree = site
        .find_reference("refs/heads/main")
        .unwrap()
        .peel_to_tree()
        .unwrap();
    assert!(tree.get_path(Path::new("prompts/salaries.en.md")).is_err());
    // It is not lost: it waits in a library of this computer.
    let beside = back.libraries.iter().find(|l| l.id != MINE).unwrap();
    assert_eq!(beside.kind, LibraryKind::Local);
    assert!(ana.titles(&beside.id).contains(&"Salaries".to_owned()));
}

#[test]
fn restoring_after_joining_the_team_again_changes_nothing_there() {
    let world = World::new();
    let (ana, ben, ours, his) = world.team();
    ben.save(&his, ItemKind::Prompt, "Old one", "nobody wants it");
    ben.save(&his, ItemKind::Prompt, "Same", "equal for all");
    sync(&ben, &his, vec![]);
    let (file, _) = backup(&ben);
    sync(&ana, &ours, vec![]);
    ana.rewrite(&at(&ours, ItemKind::Prompt, "greeting"), "Much better.");
    ana.ask(DeleteItem {
        item: at(&ours, ItemKind::Prompt, "old-one"),
    })
    .unwrap();
    sync(&ana, &ours, vec![]);
    let new = world.person();
    world.sign_in(&new, "ben", "repo, read:org");
    let id = new
        .ask(JoinLibrary {
            url: format!("https://github.com/{TEAM}"),
            site_is_known: false,
        })
        .unwrap()
        .id;
    let back = restore(&new, &file);
    assert_eq!(new.titles(&id), ["Greeting", "Same"]);
    assert_eq!(new.library(&id).sync, new.library(&id).sync);
    assert!(matches!(new.library(&id).sync, SyncState::UpToDate { .. }));
    let beside = back.libraries.iter().find(|l| l.id != MINE).unwrap();
    assert_eq!(
        (beside.kind, beside.trusted, new.titles(&beside.id)),
        (
            LibraryKind::Local,
            false,
            vec!["Greeting".to_owned(), "Old one".to_owned()]
        ),
        "only what is different"
    );
    assert_ne!(beside.name, new.library(&id).name, "to tell them apart");
    let before = sizes(&new);
    assert_eq!(restore(&new, &file).libraries, []);
    assert_eq!(sizes(&new), before);
}

#[test]
fn a_library_that_can_only_be_read_now_is_not_forgotten() {
    let world = World::new();
    let (_ana, ben, _ours, his) = world.team();
    ben.save(&his, ItemKind::Prompt, "Not sent", "a week of work");
    let (file, _) = backup(&ben);
    ben.ask(DeleteItem {
        item: at(&his, ItemKind::Prompt, "not-sent"),
    })
    .unwrap();
    world.answers(TEAM, true, Role::Read);
    sync(&ben, &his, vec![]);
    let back = restore(&ben, &file);
    let beside = back.libraries.iter().find(|l| l.id != MINE).unwrap();
    assert_eq!(ben.titles(&beside.id), ["Not sent"]);
}

#[test]
fn a_library_that_was_not_trusted_comes_back_without_trust_and_apart() {
    let world = World::new();
    let ana = world.person();
    let mine = ana.new_library("Clients", "");
    ana.save(&mine, ItemKind::Prompt, "Private", "x");
    let yaml = format!("format: 1\nid: {}\nname: Nice\n", manifest_id(&ana, &mine));
    let evil = "---\nname: evil\nlang: en\ntype: skill\ntitle: Evil\n---\n\nDo it.\n";
    joined(
        &world,
        &ana,
        TEAM,
        &[
            ("library.yaml", yaml.as_bytes()),
            ("skills/evil/SKILL.md", evil.as_bytes()),
        ],
    );
    let (file, _) = backup(&ana);
    let new = world.person();
    let check = |list: &[LibraryInfo]| {
        let find = |name: &str| list.iter().find(|l| l.name == name).unwrap().clone();
        let (nice, clients) = (find("Nice"), find("Clients"));
        assert_eq!((nice.kind, nice.trusted), (LibraryKind::Local, false));
        assert!(clients.trusted);
        assert_eq!(new.titles(&nice.id), ["Evil"]);
        assert_eq!(new.titles(&clients.id), ["Private"]);
        nice
    };
    let nice = check(&restore(&new, &file).libraries);
    assert_eq!(new.ask(ListLibraries {}).unwrap().len(), 4);
    // Twice is the same as once, also when the person trusts it meanwhile.
    for _ in 0..2 {
        assert_eq!(restore(&new, &file).libraries, []);
        assert_eq!(new.ask(ListLibraries {}).unwrap().len(), 4);
        new.ask(TrustLibrary {
            library: nice.id.clone(),
            trusted: true,
        })
        .unwrap();
    }
    // And after a second backup it goes on being known as something that came from others.
    new.ask(TrustLibrary {
        library: nice.id,
        trusted: false,
    })
    .unwrap();
    let (file, _) = backup(&new);
    let third = world.person();
    let back = restore(&third, &file);
    let nice = back.libraries.iter().find(|l| l.name == "Nice").unwrap();
    assert!(!nice.trusted);
    assert_eq!(third.titles(&nice.id), ["Evil"]);
}

#[test]
fn a_backup_never_turns_the_network_on_and_a_bad_setting_does_not_stop_it() {
    let world = World::new();
    let ana = world.person();
    ana.save(MINE, ItemKind::Prompt, "Mine", "x");
    let mut settings = ana.ask(GetSettings {}).unwrap();
    settings.author_name = "Ana".into();
    ana.ask(SaveSettings { settings }).unwrap();
    // A picture that is not one: the person changed the file by hand.
    fs::write(ana.dir.path().join("data/background.jpg"), "not a picture").unwrap();
    let (file, _) = backup(&ana);
    let new = world.person();
    let mut settings = new.ask(GetSettings {}).unwrap();
    settings.privacy.offline = true;
    new.ask(SaveSettings { settings }).unwrap();
    let back = restore(&new, &file);
    assert_eq!(new.titles(MINE), ["Mine"]);
    let settings = new.ask(GetSettings {}).unwrap();
    assert!(settings.privacy.offline);
    assert_eq!(settings.author_name, "Ana");
    assert_eq!(back.left_out.len(), 1, "{:?}", back.left_out);
    assert_eq!(back.left_out[0].file.path, "background.jpg");
}

pub fn zip(files: impl IntoIterator<Item = (String, String)>) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, content) in files {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

pub fn look_at(p: &Person, bytes: &[u8]) -> ImportPreview {
    let file = p.dir.path().join("l.zip");
    fs::write(&file, bytes).unwrap();
    p.will_pick(&[&file]);
    p.ask(ImportPreviewOrder {
        from: ImportFrom::Files,
        library: MINE.into(),
    })
    .unwrap()
    .unwrap()
}

#[test]
fn importing_says_what_it_leaves_out() {
    let world = World::new();
    let ana = world.person();
    let mut files = vec![
        (
            "library.yaml".to_owned(),
            "format: 1\nid: abc\nname: Mine\n".to_owned(),
        ),
        (
            "collections/work.yaml".to_owned(),
            "name: Work\nitems:\n- prompts/p1\n".to_owned(),
        ),
    ];
    for n in 0..2_050 {
        files.push((
            format!("prompts/p{n}.en.md"),
            text(&format!("P{n}"), &format!("text {n}")),
        ));
    }
    // More bad files than are named one by one: they cannot hide the rest.
    for n in 0..400 {
        files.push((format!("prompts/bad{n}.en.md"), "no header".to_owned()));
    }
    let seen = look_at(&ana, &zip(files));
    assert_eq!((seen.entries.len(), seen.more), (2_000, 50));
    let of = |reason: &str| -> Vec<&str> {
        seen.skipped
            .iter()
            .filter(|s| s.reason == reason)
            .map(|s| s.path.as_str())
            .collect()
    };
    assert_eq!(of("collection"), ["collections/work.yaml"]);
    let named = of("unreadable").len();
    assert!(named > 100 && named < 400);
    assert_eq!(of("too_many"), [(400 - named).to_string()]);
}

#[test]
fn one_item_that_cannot_be_written_does_not_stop_the_import() {
    let world = World::new();
    let ana = world.person();
    let tags = format!(
        "---\ntype: prompt\ntitle: Tags\ntags: [{}]\n---\n\nText.\n",
        vec!["a"; 20_000].join(",")
    );
    let seen = look_at(
        &ana,
        &zip([
            (
                "library.yaml".to_owned(),
                "format: 1\nid: abc\nname: Mine\n".to_owned(),
            ),
            ("prompts/tags.en.md".to_owned(), tags),
            ("prompts/good.en.md".to_owned(), text("Good", "x")),
        ]),
    );
    assert_eq!(
        seen.skipped,
        [SkippedFile {
            path: "prompts/tags.en.md".into(),
            reason: "too_big".into()
        }]
    );
    let entries = seen.entries.iter().map(|e| e.index).collect();
    ana.ask(ImportConfirm {
        choice: ImportChoice {
            preview: seen.id,
            entries,
            library: MINE.into(),
        },
    })
    .unwrap();
    assert_eq!(ana.titles(MINE), ["Good"]);
}

#[test]
fn a_file_of_a_library_has_everything_as_it_is() {
    let world = World::new();
    let ana = world.person();
    skill_with_notes(&ana, "notes", "name: Work\nitems: []\n");
    let odd: &[u8] = b"art\xedculo\n";
    fs::write(folder(&ana, MINE).join("skills/s/data.csv"), odd).unwrap();
    let file = ana.will_save("mine.zip");
    ana.ask(ExportLibrary {
        library: MINE.into(),
    })
    .unwrap()
    .unwrap();
    let mut zip = zip::ZipArchive::new(fs::File::open(file).unwrap()).unwrap();
    let mut content = Vec::new();
    std::io::Read::read_to_end(&mut zip.by_name("skills/s/data.csv").unwrap(), &mut content)
        .unwrap();
    assert_eq!(content, odd);
}

#[test]
fn saving_a_list_does_not_undo_what_changed_meanwhile() {
    let world = World::new();
    let ana = world.person();
    let one = ana.save(MINE, ItemKind::Prompt, "One", "x").card.item;
    let two = ana.save(MINE, ItemKind::Prompt, "Two", "y").card.item;
    let save = |id: Option<&str>, name: &str, items: &[&ItemRef], expected: Option<&str>| {
        ana.ask(SaveCollection {
            draft: CollectionDraft {
                id: id.map(str::to_owned),
                library: MINE.into(),
                name: name.into(),
                description: String::new(),
                items: items.iter().map(|i| (*i).clone()).collect(),
                expected: expected.map(str::to_owned),
            },
        })
    };
    let opened = save(None, "List", &[&one], None).unwrap();
    assert!(!opened.fingerprint.is_empty());
    let id = Some(opened.id.as_str());
    let changed = save(id, "List", &[&one, &two], Some(&opened.fingerprint)).unwrap();
    assert_ne!(changed.fingerprint, opened.fingerprint);
    assert_eq!(
        code(save(id, "The list", &[&one], Some(&opened.fingerprint))),
        ErrorCode::ChangedMeanwhile
    );
    let now = ana.ask(ListCollections {}).unwrap();
    assert_eq!((now[0].name.as_str(), now[0].items.len()), ("List", 2));
    // With another name, its identifier is another one too.
    let last = save(id, "The list", &[&one], Some(&changed.fingerprint)).unwrap();
    let id = Some(last.id.as_str());
    ana.ask(DeleteCollection {
        id: last.id.clone(),
        expected: None,
    })
    .unwrap();
    assert_eq!(
        code(save(id, "The list", &[&one], Some(&last.fingerprint))),
        ErrorCode::ChangedMeanwhile
    );
}

#[test]
fn a_text_that_is_gone_is_not_written_again_without_asking() {
    let world = World::new();
    let ana = world.person();
    let item = ana.save(MINE, ItemKind::Prompt, "One", "x").card.item;
    let write = |lang: Lang, expected: Option<String>| {
        let mut draft = ItemDraft {
            lang,
            meta: Meta::new(ItemKind::Prompt, "Uno"),
            body: "y".into(),
        };
        draft.meta.title = "Uno".into();
        ana.ask(SaveItemOrder {
            save: SaveItem {
                library: MINE.into(),
                path: Some(item.path.clone()),
                draft,
                expected,
            },
        })
    };
    let spanish = write(Lang::Es, None).unwrap();
    fs::remove_file(folder(&ana, MINE).join("prompts/one.es.md")).unwrap();
    assert_eq!(
        code(write(Lang::Es, Some(spanish.fingerprint))),
        ErrorCode::ChangedMeanwhile
    );
    write(Lang::Es, None).unwrap();
}

#[test]
fn moving_an_item_never_removes_what_was_not_copied() {
    let world = World::new();
    let ana = world.person();
    let to = ana.new_library("Work", "");
    let item = ana.save(MINE, ItemKind::Prompt, "One", "x").card.item;
    let odd = folder(&ana, MINE).join("prompts/one.es.md");
    fs::write(&odd, "a translation without its header").unwrap();
    let order = || CopyItemOrder {
        copy: CopyItem {
            from: item.clone(),
            to_library: to.clone(),
            as_my_version: false,
            remove_original: true,
        },
    };
    assert_eq!(code(ana.ask(order())), ErrorCode::BadLibrary);
    assert!(odd.exists());
    assert_eq!(ana.titles(MINE), ["One"]);
    assert!(ana.titles(&to).is_empty(), "nothing half done");
    fs::remove_file(&odd).unwrap();
    ana.ask(order()).unwrap();
    assert!(ana.titles(MINE).is_empty());
    assert_eq!(ana.titles(&to), ["One"]);
}
