//! What the person is told of what happened while they did not look: about which library, and until when it is true.

use std::fs;
use std::path::PathBuf;

use app_shared::*;
use library_core::ItemKind;

use crate::team::TEAM;
use crate::{Person, World};

const MINE: &str = "personal";

fn folder(p: &Person, id: &str) -> PathBuf {
    p.dir.path().join("data/libraries").join(id)
}

/// What each one is about: the kind and the library.
fn about(p: &Person) -> Vec<(NoticeKind, Option<String>)> {
    let all = p.ask(ListNotices {}).unwrap();
    all.into_iter().map(|n| (n.what, n.library)).collect()
}

fn lose_the_versions(p: &Person, id: &str) {
    fs::remove_dir_all(folder(p, id).join(".git/objects")).unwrap();
}

#[test]
fn two_libraries_with_the_same_name_are_told_apart() {
    let world = World::new();
    let mut ana = world.person();
    let ids = [ana.new_library("Work", ""), ana.new_library("Work", "")];
    for id in &ids {
        ana.save(id, ItemKind::Prompt, "First", "one");
    }
    ana.service.stop();
    for id in &ids {
        lose_the_versions(&ana, id);
    }
    world.again(&mut ana);
    let mut told = about(&ana);
    told.sort_by_key(|(_, library)| library.clone());
    let mut each = ids.map(|id| (NoticeKind::LibraryRepaired, Some(id)));
    each.sort_by_key(|(_, library)| library.clone());
    assert_eq!(told, each);
}

#[test]
fn what_an_earlier_version_wrote_is_read_and_not_said_twice() {
    let world = World::new();
    let mut ana = world.person();
    let id = ana.new_library("Work", "");
    ana.save(&id, ItemKind::Prompt, "First", "one");
    ana.service.stop();
    let file = ana.dir.path().join("data/notices.json");
    let before = serde_json::json!([
        {"id": "a", "what": "library_repaired", "values": ["Work", "versions.damaged"]},
        {"id": "b", "what": "library_repaired", "values": ["Another", "versions.damaged"]},
        {"id": "c", "what": "library_closed", "values": ["personal"]},
        {"id": "d", "what": "library_closed", "values": ["Work"]},
    ]);
    fs::write(&file, before.to_string()).unwrap();
    world.again(&mut ana);
    let old = [
        (NoticeKind::LibraryRepaired, None),
        (NoticeKind::LibraryRepaired, None),
        // It opens now. And this is how it said that «My library» was empty.
        (NoticeKind::LibraryEmptied, None),
    ];
    assert_eq!(about(&ana), old);

    ana.service.stop();
    lose_the_versions(&ana, &id);
    fs::write(folder(&ana, &id).join(".git/index"), "x").unwrap();
    world.again(&mut ana);
    let list = ana.ask(ListNotices {}).unwrap();
    assert_eq!(list.len(), 3, "{list:?}");
    assert_eq!(list[0].id, "b");
    assert_eq!(list[2].library.as_deref(), Some(id.as_str()));
}

#[test]
fn a_library_that_was_emptied_is_not_one_that_does_not_open() {
    let world = World::new();
    let mut ana = world.person();
    ana.save(MINE, ItemKind::Prompt, "Mine", "x");
    ana.service.stop();
    fs::remove_dir_all(folder(&ana, MINE)).unwrap();
    world.again(&mut ana);
    let list = ana.ask(ListNotices {}).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].what, NoticeKind::LibraryEmptied);
    assert_eq!(list[0].library.as_deref(), Some(MINE));
    assert_eq!(list[0].values, ["My library"]);
}

#[test]
fn the_notices_of_a_library_go_away_with_it() {
    let world = World::new();
    let mut ana = world.person();
    let id = ana.new_library("Work", "");
    ana.service.stop();
    fs::remove_dir_all(folder(&ana, &id)).unwrap();
    world.again(&mut ana);
    let closed = (NoticeKind::LibraryClosed, Some(id.clone()));
    assert_eq!(about(&ana), [closed]);
    ana.ask(RemoveLibrary { library: id }).unwrap();
    assert_eq!(about(&ana), []);
}

#[test]
fn a_library_that_opens_again_is_told_to_the_windows_and_is_not_news() {
    let world = World::new();
    let mut ana = world.person();
    let id = ana.new_library("Work", "");
    ana.save(&id, ItemKind::Prompt, "First", "one");
    ana.service.stop();
    // Its disk is not connected.
    let away = ana.dir.path().join("away");
    fs::rename(folder(&ana, &id), &away).unwrap();
    world.again(&mut ana);
    ana.ask(ListLibraries {}).unwrap();
    let closed = (NoticeKind::LibraryClosed, Some(id.clone()));
    assert_eq!(about(&ana), [closed]);

    fs::rename(&away, folder(&ana, &id)).unwrap();
    ana.desk.changed.lock().unwrap().clear();
    ana.service.notice_changes();
    let changed = ana.desk.changed.lock().unwrap().clone();
    assert_eq!(changed, [Changed::Library { id }, Changed::Libraries]);
    assert_eq!(about(&ana), []);
}

#[test]
fn a_shared_library_that_is_gone_is_told_with_the_name_of_its_address() {
    let world = World::new();
    let mut ana = world.person();
    let id = world.shared_by(&ana, true);
    ana.service.stop();
    fs::remove_dir_all(folder(&ana, &id)).unwrap();
    world.again(&mut ana);
    let name = TEAM.split_once('/').unwrap().1;
    assert_eq!(ana.ask(ListNotices {}).unwrap()[0].values, [name]);
    assert_eq!(ana.library(&id).name, name);
}

#[test]
fn keys_that_do_not_work_are_told_until_they_do() {
    let world = World::new();
    let mut ana = world.person();
    let told = [(NoticeKind::QuickKeysDoNotWork, None)];
    ana.service.quick_keys_work(true);
    assert_eq!(about(&ana), []);
    ana.service.quick_keys_work(false);
    ana.service.quick_keys_work(false);
    assert_eq!(about(&ana), told);
    let keys = Settings::default().shortcuts.quick_window;
    assert_eq!(ana.ask(ListNotices {}).unwrap()[0].values, [keys]);

    // Another setting changes nothing of this.
    let mut settings = ana.ask(GetSettings {}).unwrap();
    settings.running.keep_in_background = !settings.running.keep_in_background;
    let mut settings = ana.ask(SaveSettings { settings }).unwrap();
    assert_eq!(about(&ana), told);

    // Others that the system accepts.
    settings.shortcuts.quick_window = "Ctrl+Alt+K".into();
    ana.ask(SaveSettings { settings }).unwrap();
    assert_eq!(about(&ana), []);

    // The other program was closed and they are tried again.
    ana.service.quick_keys_work(false);
    assert_eq!(about(&ana), told);
    ana.ask(TryQuickKeys {}).unwrap();
    assert_eq!(about(&ana), []);

    // Or the other program is not there today.
    ana.service.quick_keys_work(false);
    world.again(&mut ana);
    assert_eq!(about(&ana), told);
    ana.service.quick_keys_work(true);
    world.again(&mut ana);
    assert_eq!(about(&ana), []);
}

#[test]
fn a_text_that_another_program_broke_is_told_and_goes_on_there() {
    let world = World::new();
    let mut ana = world.person();
    let saved = ana.save(MINE, ItemKind::Prompt, "Bread", "Flour and water");
    let item = saved.card.item;
    let file = folder(&ana, MINE).join("prompts/bread.en.md");
    let good = fs::read_to_string(&file).unwrap();
    let broken = good.replace("title: Bread", "title: Bread: the best");
    assert_ne!(good, broken);
    fs::write(&file, &broken).unwrap();
    let is_told = |p: &Person| {
        let all = p.ask(ListNotices {}).unwrap();
        let values: Vec<_> = all.iter().map(|n| (n.what, n.values.clone())).collect();
        let values: Vec<(NoticeKind, Vec<&str>)> = values
            .iter()
            .map(|(what, v)| (*what, v.iter().map(String::as_str).collect()))
            .collect();
        let wanted = (
            NoticeKind::NotUnderstood,
            vec!["Bread", "prompts/bread.en.md"],
        );
        assert!(values.iter().all(|v| *v == wanted), "{values:?}");
        assert!(values.len() < 2, "{values:?}");
        values.len() == 1
    };
    ana.service.notice_changes();
    assert!(is_told(&ana));
    let shown = ana.ask(GetItem {
        item: item.clone(),
        lang: None,
    });
    assert!(shown.unwrap().body.contains("Flour"));
    let versions = ana.ask(ListVersions {
        item: item.clone(),
        lang: None,
    });
    assert_eq!(versions.unwrap().len(), 1);

    // Read, it does not come back with the next change of another text.
    let id = ana.ask(ListNotices {}).unwrap()[0].id.clone();
    ana.ask(DismissNotice { id }).unwrap();
    ana.save(MINE, ItemKind::Prompt, "Soup", "Water");
    ana.service.notice_changes();
    assert!(!is_told(&ana));
    // It does in another day, while it is broken. Mended, there is nothing to say.
    ana.service.stop();
    world.again(&mut ana);
    ana.service.notice_changes();
    assert!(is_told(&ana));
    fs::write(&file, good.replace("Flour", "Rye")).unwrap();
    ana.service.notice_changes();
    assert!(!is_told(&ana));
    let shown = ana.ask(GetItem { item, lang: None });
    assert!(shown.unwrap().body.contains("Rye"));

    // Saved with an old editor, in the letters of Windows, and one that does not fit.
    let old = [good.as_bytes(), b"\nAl ba\xf1o"].concat();
    for bytes in [old, "x".repeat(2 * 1024 * 1024).into_bytes()] {
        fs::write(&file, bytes).unwrap();
        ana.service.notice_changes();
        assert!(is_told(&ana));
        fs::write(&file, &good).unwrap();
        ana.service.notice_changes();
        assert!(!is_told(&ana));
    }
}
