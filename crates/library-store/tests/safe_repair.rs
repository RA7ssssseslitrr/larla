//! A repair goes on with what can be read, and nobody loses by it what they had: neither the person nor the others.

mod common;

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use common::*;
use git2::Repository;
use library_core::{ItemKind, ItemPath, ItemText, Lang, Meta};
use library_store::{Draft, Library, Reason, SyncRequest};

fn voice() -> ItemPath {
    ItemPath {
        kind: ItemKind::Skill,
        slug: "voice".into(),
    }
}

fn put_voice(p: &Computer, l: &Library, title: &str, body: &str) {
    let text = ItemText {
        lang: Lang::En,
        meta: Meta::new(ItemKind::Skill, title),
        body: body.into(),
    };
    let done = l.edit(&p.who, Reason::Edited, |d| d.put(&voice(), &text));
    done.unwrap();
}

/// Gives a folder to another user of the computer. `false`: only the administrator can.
#[cfg(unix)]
fn give_away(path: &Path) -> bool {
    std::os::unix::fs::lchown(path, Some(1234), Some(1234)).is_ok()
        && (!path.is_dir()
            || fs::read_dir(path)
                .unwrap()
                .all(|e| give_away(&e.unwrap().path())))
}

#[cfg(unix)]
#[test]
fn a_library_that_belongs_to_another_user_opens_and_is_never_copied_again_and_again() {
    let ana = Computer::new("Ana");
    ana.put(&ana.create(), "one", "One", "first");
    if !give_away(&ana.dir()) {
        return;
    }
    let a = Library::open(&ana.dir()).unwrap();
    assert_eq!(body(&a, "one").unwrap(), "first");
    let files = || {
        let names = fs::read_dir(ana.dir()).unwrap();
        let mut names: Vec<_> = names.map(|e| e.unwrap().file_name()).collect();
        names.sort();
        names
    };
    let before = files();
    // Something that closes it for ever and is not damage: here, that Git looks at whose it is.
    #[allow(unsafe_code)]
    unsafe {
        git2::opts::set_verify_owner_validation(true).unwrap();
    }
    for _ in 0..3 {
        assert!(Library::repair(&ana.dir()).is_err());
        assert_eq!(files(), before);
    }
    #[allow(unsafe_code)]
    unsafe {
        git2::opts::set_verify_owner_validation(false).unwrap();
    }
    assert_eq!(every_version(&a, "one"), ["first"]);
}

/// All the pieces of Git are gone, as in a disk that somebody cleaned too much.
fn lose_the_pieces(dir: &Path) {
    fs::remove_dir_all(dir.join(".git/objects")).unwrap();
}

#[cfg(unix)]
#[test]
fn a_repair_never_puts_an_old_text_over_the_one_of_the_folder() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    put_voice(&ana, &a, "Voice", "x");
    // The skills are in another disk, where the program does not write: what is in the folder is always noted apart.
    let elsewhere = ana.home.path().join("elsewhere");
    fs::rename(ana.dir().join("skills"), &elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, ana.dir().join("skills")).unwrap();
    put_voice(&ana, &a, "Voice", "y");
    ana.put(&a, "one", "One", "first");
    ana.put(&a, "one", "One", "the last thing written");
    empty_piece(&ana.dir(), &a.head().unwrap());
    let a = Library::repair(&ana.dir()).unwrap();
    assert!(a.repaired().unwrap().versions_kept);
    assert_eq!(body(&a, "one").unwrap(), "the last thing written");
    assert_eq!(
        every_version(&a, "one"),
        ["the last thing written", "first"]
    );
}

#[test]
fn a_repair_does_not_forget_the_other_names_of_an_item() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    let long = path("letter-to-the-bank");
    ana.put(&a, &long.slug, "Letter to the bank", "first");
    let text = prompt("Letter", "second");
    let renamed = a.edit(&ana.who, Reason::Edited, |d| {
        let now = d.follow_title(&long, &text)?;
        d.put(&now, &text)
    });
    renamed.unwrap();
    ana.put(&a, "last", "Last", "x");
    empty_piece(&ana.dir(), &a.head().unwrap());
    let a = Library::repair(&ana.dir()).unwrap();
    assert!(a.repaired().unwrap().versions_kept);
    assert_eq!(every_version(&a, "letter"), ["second", "first"]);
    assert_eq!(a.deleted().unwrap(), []);
}

#[test]
fn after_a_repair_what_was_not_sent_waits_also_for_who_cannot_send() {
    let p = pair(&["one", "two"]);
    p.ben.put(&p.b, "one", "one", "a week of work of Ben");
    p.ana.put(&p.a, "one", "one", "of Ana");
    p.ana.put(&p.a, "two", "two", "of Ana");
    p.ana.sync(&p.a, &p.url);
    lose_the_pieces(&p.ben.dir());
    let b = Library::repair(&p.ben.dir()).unwrap();
    assert_eq!(b.pending().unwrap(), (0, 2), "nobody knows what was sent");
    // He signed out, or the site does not say now what he can do.
    let only_reads = SyncRequest {
        can_send: false,
        ..request(&p.url, &p.ben.who)
    };
    let asked = b.sync(&only_reads).unwrap();
    assert_eq!(asked.conflicts.len(), 2);
    assert_eq!(body(&b, "one").unwrap(), "a week of work of Ben");
}

#[test]
fn a_repair_that_cannot_read_what_waited_asks_it_again() {
    let p = pair(&["one"]);
    p.ana.put(&p.a, "one", "one", "of Ana");
    p.ana.sync(&p.a, &p.url);
    p.ben.put(&p.b, "one", "one", "of Ben");
    assert_eq!(p.ben.sync(&p.b, &p.url).conflicts.len(), 1);
    empty_piece(&p.ben.dir(), &p.b.head().unwrap());
    // The disk does not give this file either: here, there is a folder in its place.
    let notes = p.ben.dir().join(".git/library-local.json");
    fs::remove_file(&notes).unwrap();
    fs::create_dir(&notes).unwrap();
    let b = Library::repair(&p.ben.dir()).unwrap();
    let asked = p.ben.sync(&b, &p.url);
    assert_eq!((asked.sent, asked.conflicts.len()), (0, 1));
    p.ana.sync(&p.a, &p.url);
    assert_eq!(body(&p.a, "one").unwrap(), "of Ana");
}

/// The version that a library has now, as Git knows it.
fn version_of(l: &Library) -> String {
    l.head().unwrap()
}

/// A piece of a version: the version itself, its folder of prompts or a file.
fn piece(dir: &Path, version: &str, path: &str) -> String {
    let repo = Repository::open(dir).unwrap();
    let id = repo.revparse_single(&format!("{version}{path}")).unwrap();
    id.id().to_string()
}

#[test]
fn a_damaged_old_version_is_only_a_hole() {
    // The version itself, that says which ones were before, or only its list of files.
    for what in ["", ":prompts"] {
        let ana = Computer::new("Ana");
        let a = ana.create();
        ana.put(&a, "one", "One", "first");
        ana.put(&a, "one", "One", "second");
        let old = piece(&ana.dir(), &version_of(&a), what);
        ana.put(&a, "one", "One", "third");
        ana.put(&a, "two", "Two", "two");
        empty_piece(&ana.dir(), &old);

        // Whoever cannot repair it, as the connector, also has everything of today.
        let a = Library::open(&ana.dir()).unwrap();
        let now = a.read(None).unwrap();
        assert_eq!(now.items.len(), 2);
        assert!(now.items.values().all(|i| i.texts[0].updated_at > 0));
        assert_eq!(every_version(&a, "two"), ["two"]);
        assert_eq!(every_version(&a, "one")[0], "third");
        assert_eq!(a.deleted().unwrap(), []);
        assert!(a.is_the_past_damaged());

        let a = Library::repair(&ana.dir()).unwrap();
        assert!(a.repaired().unwrap().versions_kept);
        assert_eq!(a.read(None).unwrap().items.len(), 2);
        assert_eq!(every_version(&a, "one"), ["third", "first"]);
        assert!(!a.is_the_past_damaged());
        a.repair_is_told();
        assert!(Library::repair(&ana.dir()).unwrap().repaired().is_none());
    }
}

#[test]
fn a_damaged_version_that_was_left_behind_does_not_close_the_items() {
    let p = pair(&["one", "two"]);
    p.ben.put(&p.b, "two", "two", "of Ben");
    let kept = version_of(&p.b);
    p.ana.put(&p.a, "one", "one", "of Ana");
    p.ana.sync(&p.a, &p.url);
    p.ben.sync(&p.b, &p.url);
    assert_ne!(kept, version_of(&p.b));
    empty_piece(&p.ben.dir(), &kept);
    assert_eq!(every_version(&p.b, "one"), ["of Ana", "start"]);
    assert_eq!(p.b.deleted().unwrap(), []);
    assert!(p.b.is_the_past_damaged());
    let b = Library::repair(&p.ben.dir()).unwrap();
    assert_eq!(every_version(&b, "two"), ["of Ben", "start"]);
}

#[test]
fn a_text_that_is_still_in_the_folder_mends_the_versions_that_lost_it() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "old", "Old", "the same for years");
    let text = piece(&ana.dir(), &version_of(&a), ":prompts/old.en.md");
    ana.put(&a, "one", "One", "first");
    ana.put(&a, "one", "One", "second");
    empty_piece(&ana.dir(), &text);
    let a = Library::repair(&ana.dir()).unwrap();
    assert!(a.repaired().unwrap().versions_kept);
    assert_eq!(every_version(&a, "one"), ["second", "first"]);
    assert_eq!(every_version(&a, "old"), ["the same for years"]);
}

#[test]
fn a_damaged_piece_that_all_the_last_versions_have_does_not_lose_the_others() {
    // The list of files of a folder where nothing changes, and a text that somebody has just changed with another program.
    for what in [":skills", ":skills/voice/SKILL.md"] {
        let ana = Computer::new("Ana");
        let a = ana.create();
        ana.put(&a, "one", "One", "first");
        ana.put(&a, "gone", "Gone", "x");
        put_voice(&ana, &a, "Voice", "x");
        let damaged = piece(&ana.dir(), &version_of(&a), what);
        for n in 0..60 {
            ana.put(&a, "two", "Two", &n.to_string());
        }
        let remove = |d: &mut Draft| d.remove(&path("gone"));
        a.edit(&ana.who, Reason::Deleted, remove).unwrap();
        ana.put(&a, "one", "One", "second");
        empty_piece(&ana.dir(), &damaged);
        let is_text = what.ends_with(".md");
        if is_text {
            let file = ana.dir().join("skills/voice/SKILL.md");
            let text = fs::read_to_string(&file).unwrap();
            fs::write(&file, text.replace("\nx\n", "\ntoday\n")).unwrap();
        }
        let a = Library::repair(&ana.dir()).unwrap();
        assert!(a.repaired().unwrap().versions_kept);
        assert_eq!(every_version(&a, "one"), ["second", "first"], "{what}");
        let now = a.read(None).unwrap();
        let body = if is_text { "today" } else { "x" };
        assert_eq!(now.items[&voice()].texts[0].item.body, body);
        let deleted = a.deleted().unwrap();
        assert_eq!(deleted.len(), 1, "what was deleted does not come back");
        assert_eq!(deleted[0].path, path("gone"));
        if !is_text {
            assert_eq!(every_version(&a, "two").len(), 60);
        }
    }
}

#[test]
fn who_writes_during_a_repair_waits_and_is_not_forgotten() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "one", "One", "old");
    let old = version_of(&a);
    for n in 0..100 {
        ana.put(&a, "one", "One", &n.to_string());
    }
    empty_piece(&ana.dir(), &old);
    // Windows does not move a folder while somebody writes in it. There the repair looks for a moment when nobody does,
    // and in the middle of it who writes can be told to try again.
    let pause = Duration::from_millis(if cfg!(windows) { 100 } else { 0 });
    let is_done = AtomicBool::new(false);
    let written = std::thread::scope(|s| {
        // An AI that writes through the connector, which is another program.
        let ai = s.spawn(|| {
            let mut n = 0;
            while !is_done.load(Ordering::Relaxed) {
                n += 1;
                std::thread::sleep(pause);
                let text = prompt("Note", &n.to_string());
                let done = a.edit(&ana.who, Reason::Ai, |d| {
                    d.put(&path(&format!("note-{n}")), &text)
                });
                match done {
                    Err(_) if cfg!(windows) => n -= 1,
                    done => done.unwrap(),
                }
            }
            n
        });
        let repaired = Library::repair(&ana.dir());
        // Also if it failed: the other one would go on for ever.
        is_done.store(true, Ordering::Relaxed);
        repaired.unwrap().repair_is_told();
        ai.join().unwrap()
    });
    let a = Library::open(&ana.dir()).unwrap();
    for n in 1..=written {
        let versions = a.versions(&path(&format!("note-{n}")), Lang::En).unwrap();
        assert!(
            versions.len() == 1 || (cfg!(windows) && !versions.is_empty()),
            "{n} of {written}"
        );
        // In that moment, what arrives is found in the folder by the repair.
        assert!(
            versions[0].reason == Reason::Ai || cfg!(windows),
            "{n} of {written}"
        );
    }
    assert!(Library::repair(&ana.dir()).unwrap().repaired().is_none());
}

#[test]
fn what_another_program_of_git_put_together_is_also_read() {
    let p = pair(&["one"]);
    p.ben.put(&p.b, "two", "two", "of Ben");
    p.ben.put(&p.b, "one", "one", "the last one");
    let folder = p.ben.dir().join(".git");
    let mut together = "# pack-refs with: peeled fully-peeled sorted\n".to_owned();
    for name in ["refs/remotes/origin/main", "refs/local/shown"] {
        let id = fs::read_to_string(folder.join(name)).unwrap();
        together += &format!("{} {name}\n", id.trim());
        fs::remove_file(folder.join(name)).unwrap();
    }
    fs::write(folder.join("packed-refs"), together).unwrap();
    empty_piece(&p.ben.dir(), &version_of(&p.b));
    let b = Library::repair(&p.ben.dir()).unwrap();
    assert_eq!(every_version(&b, "two"), ["of Ben"]);
    assert_eq!(
        b.pending().unwrap(),
        (2, 0),
        "what the others have is known"
    );
}

#[test]
fn the_last_damaged_versions_are_the_ones_that_a_cut_repair_goes_on_with() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "one", "One", "first");
    empty_piece(&ana.dir(), &version_of(&a));
    // Of two repairs of before, the person removed the first one, that took too much.
    let older = ana.dir().join("versions.damaged-2");
    fs::create_dir(&older).unwrap();
    let a = Library::repair(&ana.dir()).unwrap();
    let aside = ana.dir().join("versions.damaged-3");
    assert_eq!(a.repaired().unwrap().aside, Some(aside));
}

#[test]
fn without_the_damaged_versions_there_is_no_folder_to_name() {
    let ana = Computer::new("Ana");
    ana.put(&ana.create(), "one", "One", "first");
    fs::remove_dir_all(ana.dir().join(".git")).unwrap();
    let a = Library::repair(&ana.dir()).unwrap();
    let done = a.repaired().unwrap();
    assert_eq!((done.versions_kept, done.aside.as_ref()), (false, None));
    assert_eq!(body(&a, "one").unwrap(), "first");
}

#[test]
fn what_cannot_be_read_of_a_skill_closes_nothing_and_tells_nothing() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    put_voice(&ana, &a, "Voice", "first");
    let old = piece(&ana.dir(), &version_of(&a), ":skills/voice");
    put_voice(&ana, &a, "How we write", "second");
    let last = version_of(&a);
    ana.put(&a, "one", "One", "x");
    assert!(a.has_an_old_name(&voice()).unwrap());
    empty_piece(&ana.dir(), &old);
    let check = |a: &Library| {
        assert!(a.has_an_old_name(&voice()).unwrap(), "it can be a title");
        let versions = a.versions(&voice(), Lang::En).unwrap();
        let ids: Vec<&str> = versions.iter().map(|v| &*v.id).collect();
        assert_eq!(ids, [&last]);
    };
    // Before the repair, that a full disk does not let do.
    check(&a);
    let remove = |d: &mut Draft| d.remove(&voice());
    a.edit(&ana.who, Reason::Deleted, remove).unwrap();
    assert_eq!(a.deleted().unwrap().len(), 1);
    check(&a);
    a.restore_deleted(&ana.who, &voice()).unwrap();
    check(&Library::repair(&ana.dir()).unwrap());
}

/// What arrives comes in packs: leaves each piece in a file of its own, to be able to damage only one.
fn unpack(dir: &Path) {
    let mut all = Vec::new();
    {
        let repo = Repository::open(dir).unwrap();
        let odb = repo.odb().unwrap();
        let mut names = Vec::new();
        odb.foreach(|id| {
            names.push(*id);
            true
        })
        .unwrap();
        for id in names {
            let piece = odb.read(id).unwrap();
            all.push((piece.kind(), piece.data().to_vec()));
        }
    }
    fs::remove_dir_all(dir.join(".git/objects/pack")).unwrap();
    let repo = Repository::open(dir).unwrap();
    for (kind, data) in all {
        repo.odb().unwrap().write(kind, &data).unwrap();
    }
}

#[test]
fn a_shared_library_with_a_hole_goes_on_sharing() {
    let p = pair(&["one", "two", "three"]);
    for n in 0..3 {
        p.ana.put(&p.a, "one", "one", &format!("of Ana {n}"));
        p.ana.sync(&p.a, &p.url);
    }
    p.ben.sync(&p.b, &p.url);
    let shared = Repository::open(p.ben.dir()).unwrap();
    let old = shared.revparse_single("HEAD~1").unwrap().id().to_string();
    drop(shared);
    p.ben.put(&p.b, "two", "two", "of Ben, not sent");
    unpack(&p.ben.dir());
    empty_piece(&p.ben.dir(), &old);
    let b = Library::repair(&p.ben.dir()).unwrap();
    assert!(b.repaired().unwrap().versions_kept);
    assert_eq!(
        b.pending().unwrap(),
        (1, 0),
        "what the others have is known"
    );
    p.ana.put(&p.a, "three", "three", "newer, of Ana");
    p.ana.sync(&p.a, &p.url);
    let done = p.ben.sync(&b, &p.url);
    assert_eq!((done.sent, done.received, done.question), (1, 1, None));
    assert_eq!(done.conflicts.len(), 0);
    p.ana.sync(&p.a, &p.url);
    assert_eq!(body(&p.a, "two").unwrap(), "of Ben, not sent");
    assert_eq!(body(&b, "three").unwrap(), "newer, of Ana");
    // The rest of the versions of Ana are still there, and nothing of the history came back broken.
    assert_eq!(every_version(&b, "one")[0], "of Ana 2");
    assert!(!b.is_the_past_damaged());
    b.repair_is_told();
    assert!(Library::repair(&p.ben.dir()).unwrap().repaired().is_none());
}

#[test]
fn what_an_ai_wrote_is_still_of_the_ai_after_a_repair() {
    for lose_all in [false, true] {
        let ana = Computer::new("Ana");
        let a = ana.create();
        ana.put(&a, "mine", "Mine", "of a person");
        let mut text = prompt("Theirs", "of an AI");
        text.meta.ai_generated = true;
        let wrote = a.edit(&ana.who, Reason::Ai, |d| d.put(&path("theirs"), &text));
        wrote.unwrap();
        if lose_all {
            lose_the_pieces(&ana.dir());
        } else {
            let written = version_of(&a);
            ana.put(&a, "last", "Last", "x");
            empty_piece(&ana.dir(), &written);
        }
        // Also before the repair, if there is something to read.
        let mut readers = vec![Library::repair(&ana.dir()).unwrap()];
        readers.extend((!lose_all).then_some(a));
        for l in readers {
            let of_ai: Vec<ItemPath> = l.maybe_from_ai().unwrap().into_iter().collect();
            assert_eq!(of_ai, [path("theirs")]);
            let first = |slug: &str| l.versions(&path(slug), Lang::En).unwrap().pop();
            assert_eq!(first("theirs").unwrap().reason, Reason::Ai);
            assert_ne!(first("mine").unwrap().reason, Reason::Ai);
        }
    }
}
