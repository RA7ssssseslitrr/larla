//! What the person finds after the versions of a library were damaged, or when it seemed so.

use std::fs;
#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;

use app_shared::*;
use library_core::ItemKind;

use crate::team::{TEAM, sync};
use crate::{Person, World, at};

fn folder(p: &Person, id: &str) -> PathBuf {
    p.dir.path().join("data/libraries").join(id)
}

fn notices(p: &Person) -> Vec<(NoticeKind, Vec<String>)> {
    let all = p.ask(ListNotices {}).unwrap();
    all.into_iter().map(|n| (n.what, n.values)).collect()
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

/// It came from the disk of another computer, or the system was installed again.
#[cfg(unix)]
#[test]
fn a_library_that_belongs_to_another_user_is_a_library_as_any_other() {
    let world = World::new();
    let mut ana = world.person();
    let id = ana.new_library("Work", "");
    ana.save(&id, ItemKind::Prompt, "Mine", "years of work");
    ana.service.stop();
    if !give_away(&folder(&ana, &id)) {
        return;
    }
    world.again(&mut ana);
    assert_eq!(ana.titles(&id), ["Mine"]);
    ana.save(&id, ItemKind::Prompt, "Another", "x");
    assert_eq!(notices(&ana), []);
    assert!(!folder(&ana, &id).join("versions.damaged").exists());
}

#[test]
fn what_was_not_sent_waits_after_a_repair_also_without_a_session() {
    let world = World::new();
    let (ana, mut ben) = (world.person(), world.person());
    let ours = world.shared_by(&ana, false);
    let hers = at(&ours, ItemKind::Prompt, "greeting");
    world.sign_in(&ben, "ben", "repo, read:org");
    world.answers(TEAM, false, Role::Write);
    let his = ben
        .ask(JoinLibrary {
            url: format!("https://github.com/{TEAM}"),
            site_is_known: false,
        })
        .unwrap()
        .id;
    let item = at(&his, ItemKind::Prompt, "greeting");
    ben.rewrite(&item, "A week of work of Ben.");
    ben.ask(SignOut {}).unwrap();
    ana.rewrite(&hers, "Ana changed this.");
    sync(&ana, &ours, Vec::new());
    ben.service.stop();
    fs::remove_dir_all(folder(&ben, &his).join(".git/objects")).unwrap();
    world.again(&mut ben);
    ben.service.sync_all();
    assert_eq!(ben.item(&item).body.trim(), "A week of work of Ben.");
    assert_eq!(
        ben.library(&his).sync,
        SyncState::NeedsDecision { items: 1 }
    );
}

#[test]
fn a_damaged_old_version_closes_nothing_and_the_person_is_told() {
    let world = World::new();
    let mut ana = world.person();
    let id = ana.new_library("Work", "");
    ana.save(&id, ItemKind::Prompt, "First", "one");
    let first = at(&id, ItemKind::Prompt, "first");
    let old = library_store::Library::open(&folder(&ana, &id)).unwrap();
    let old = old.head().unwrap();
    ana.rewrite(&first, "two");
    ana.save(&id, ItemKind::Prompt, "Second", "x");
    ana.service.stop();
    let objects = folder(&ana, &id).join(".git/objects");
    let piece = objects.join(&old[..2]).join(&old[2..]);
    fs::remove_file(&piece).unwrap();
    fs::write(&piece, "").unwrap();
    world.again(&mut ana);
    assert_eq!(ana.titles(&id), ["First", "Second"]);
    assert_eq!(ana.item(&first).body.trim(), "two");
    let told = notices(&ana);
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].0, NoticeKind::LibraryRepaired);
    assert_eq!(told[0].1, ["Work", "versions.damaged"]);
    assert!(folder(&ana, &id).join("versions.damaged").exists());
}

#[test]
fn a_repair_is_told_also_if_the_program_was_closed_before_saying_it() {
    let world = World::new();
    let mut ana = world.person();
    let id = ana.new_library("Work", "");
    ana.save(&id, ItemKind::Prompt, "First", "one");
    ana.service.stop();
    let dir = folder(&ana, &id);
    fs::remove_dir_all(dir.join(".git/objects")).unwrap();
    library_store::Library::repair(&dir).unwrap();
    world.again(&mut ana);
    assert_eq!(ana.titles(&id), ["First"]);
    let list = ana.ask(ListNotices {}).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].what, NoticeKind::LibraryRepaired);
    ana.ask(DismissNotice {
        id: list[0].id.clone(),
    })
    .unwrap();
    world.again(&mut ana);
    assert_eq!(ana.titles(&id), ["First"]);
    assert_eq!(notices(&ana), []);
}

#[test]
fn a_notice_does_not_name_a_folder_that_does_not_exist() {
    let world = World::new();
    let mut ana = world.person();
    let id = ana.new_library("Work", "");
    ana.save(&id, ItemKind::Prompt, "First", "one");
    ana.service.stop();
    fs::remove_dir_all(folder(&ana, &id).join(".git")).unwrap();
    world.again(&mut ana);
    assert_eq!(ana.titles(&id), ["First"]);
    let told = (NoticeKind::LibraryRepaired, vec!["Work".to_owned()]);
    assert_eq!(notices(&ana), [told]);
}

/// A disk that goes on breaking what it keeps: each repair copies all the versions, and leaves another folder.
#[test]
fn a_library_is_repaired_only_once_until_the_program_opens_again() {
    let world = World::new();
    let mut ana = world.person();
    let id = ana.new_library("Work", "");
    let dir = folder(&ana, &id);
    ana.save(&id, ItemKind::Prompt, "First", "one");
    let first = at(&id, ItemKind::Prompt, "first");
    let break_an_old_version = |ana: &Person, text: &str| {
        ana.rewrite(&first, text);
        let head = library_store::Library::open(&dir).unwrap().head().unwrap();
        let piece = dir.join(".git/objects").join(&head[..2]).join(&head[2..]);
        ana.rewrite(&first, &head);
        fs::remove_file(&piece).unwrap();
        fs::write(&piece, "").unwrap();
    };
    break_an_old_version(&ana, "two");
    world.again(&mut ana);
    assert_eq!(ana.titles(&id), ["First"]);
    assert!(dir.join("versions.damaged").exists());
    break_an_old_version(&ana, "three");
    for _ in 0..3 {
        ana.ask(ListVersions {
            item: first.clone(),
            lang: None,
        })
        .unwrap();
        ana.service.notice_changes();
    }
    assert!(!dir.join("versions.damaged-2").exists());
    world.again(&mut ana);
    assert_eq!(ana.titles(&id), ["First"]);
    assert!(dir.join("versions.damaged-2").exists());
    assert_eq!(notices(&ana).len(), 2);
}
