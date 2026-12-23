//! An item can get another name, or make room for another one, without losing anything of anybody.

mod common;

use common::*;
use library_core::{ItemKind, ItemPath, ItemText, Lang, Meta};
use library_store::{Choice, Library, Reason, SyncRequest};

/// Saves a text as the program does: the name follows the title.
fn save(p: &Computer, l: &Library, item: &ItemPath, text: &ItemText) -> ItemPath {
    let saved = l.edit(&p.who, Reason::Edited, |d| {
        let now = d.follow_title(item, text)?;
        d.put(&now, text)?;
        Ok(now)
    });
    saved.unwrap()
}

fn remove(p: &Computer, l: &Library, slug: &str) {
    let done = l.edit(&p.who, Reason::Deleted, |d| d.remove(&path(slug)));
    done.unwrap();
}

fn deleted(l: &Library) -> Vec<String> {
    let all = l.deleted().unwrap();
    all.into_iter().map(|d| d.path.slug).collect()
}

fn voice() -> ItemPath {
    ItemPath {
        kind: ItemKind::Skill,
        slug: "voice".into(),
    }
}

fn skill_text(title: &str, body: &str) -> ItemText {
    ItemText {
        lang: Lang::En,
        meta: Meta::new(ItemKind::Skill, title),
        body: body.into(),
    }
}

#[test]
fn a_title_does_not_take_the_name_of_a_deleted_item() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "plan", "Plan", "a year of work");
    ana.put(&a, "plan-new", "Plan new", "the new one");
    remove(&ana, &a, "plan");
    let now = save(&ana, &a, &path("plan-new"), &prompt("Plan", "the new one"));
    assert_eq!(now, path("plan-2"));
    assert_eq!(every_version(&a, "plan-2"), ["the new one"; 2]);
    a.restore_deleted(&ana.who, &path("plan")).unwrap();
    assert_eq!(body(&a, "plan").unwrap(), "a year of work");
    // A name that was only of this item is still its own.
    let away = save(&ana, &a, &now, &prompt("Agenda", "the new one"));
    assert_eq!(away, path("agenda"));
    let back = save(&ana, &a, &away, &prompt("Plan 2", "the new one"));
    assert_eq!(back, path("plan-2"));
    assert_eq!(deleted(&a), Vec::<String>::new());
}

#[test]
fn another_name_does_not_hide_an_older_deletion_of_the_same_one() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "minutes", "Minutes", "the first one");
    ana.put(&a, "minutes", "Minutes", "the old one");
    remove(&ana, &a, "minutes");
    ana.put(&a, "minutes", "Minutes", "another thing");
    let now = save(&ana, &a, &path("minutes"), &prompt("Agenda", "a new text"));
    assert_eq!(now, path("agenda"));
    assert_eq!(deleted(&a), ["minutes"]);
    assert_eq!(every_version(&a, "agenda"), ["a new text", "another thing"]);
    a.restore_deleted(&ana.who, &path("minutes")).unwrap();
    assert_eq!(
        every_version(&a, "minutes"),
        ["the old one", "the first one"]
    );
}

#[test]
fn another_name_never_loses_a_support_file() {
    let ana = Computer::new("Ana");
    let a = ana.create();
    let file = format!("references/{}.md", "n".repeat(140));
    let made = a.edit(&ana.who, Reason::Created, |d| {
        d.put(&voice(), &skill_text("Voice", "x"))?;
        d.put_support(&voice(), &file, "months of notes")
    });
    made.unwrap();
    let title = "The voice of our company in the letters to customers";
    let now = save(&ana, &a, &voice(), &skill_text(title, "x"));
    assert_eq!(a.support_file(&now, &file).unwrap(), "months of notes");
    assert_eq!(
        a.read(None).unwrap().items[&now].texts[0].item.meta.title,
        title
    );
}

#[test]
fn keeping_both_never_loses_a_support_file() {
    let p = pair(&["one"]);
    // The longest path that there can be.
    let file = format!("{}.md", "n".repeat(200 - "skills/voice/.md".len()));
    let write = |who: &Computer, l: &Library, body: &str, notes: &str| {
        let done = l.edit(&who.who, Reason::Edited, |d| {
            d.put(&voice(), &skill_text("Voice", body))?;
            d.put_support(&voice(), &file, notes)
        });
        done.unwrap();
    };
    write(&p.ana, &p.a, "start", "start");
    p.ana.sync(&p.a, &p.url);
    p.ben.sync(&p.b, &p.url);
    write(&p.ana, &p.a, "of Ana", "start");
    p.ana.sync(&p.a, &p.url);
    write(&p.ben, &p.b, "of Ben", "notes of Ben");
    let asked = p.ben.sync(&p.b, &p.url);
    let decided = SyncRequest {
        decisions: &answers(&asked, Choice::Both),
        ..request(&p.url, &p.ben.who)
    };
    assert_eq!(p.b.sync(&decided).unwrap().conflicts.len(), 0);
    let now = p.b.read(None).unwrap();
    assert_eq!(now.problems, []);
    let mut skills = now.items.keys().filter(|i| i.kind == ItemKind::Skill);
    let beside = skills.find(|i| **i != voice()).unwrap();
    assert_eq!(now.items[beside].texts[0].item.meta.title, "Voice (2)");
    assert_eq!(p.b.support_file(beside, &file).unwrap(), "notes of Ben");
    assert_eq!(p.b.support_file(&voice(), &file).unwrap(), "start");
}

#[test]
fn a_name_that_others_can_have_does_not_change() {
    let p = pair(&["one"]);
    p.ana.put(&p.a, "plan", "Plan", "x");
    // It was sent and the site did not say that all was well: nobody knows if it is there.
    let busy = p.site.path().join("refs/heads/main.lock");
    std::fs::write(&busy, "").unwrap();
    assert!(p.a.sync(&request(&p.url, &p.ana.who)).is_err());
    let title = "Another title";
    let now = save(&p.ana, &p.a, &path("plan"), &prompt(title, "x"));
    assert_eq!(now, path("plan"));
    std::fs::remove_file(&busy).unwrap();
    p.ana.sync(&p.a, &p.url);
    p.ben.sync(&p.b, &p.url);
    let his = p.b.read(None).unwrap();
    assert_eq!(his.items[&now].texts[0].item.meta.title, title);
    // One that never left this computer still follows its title.
    p.ana.put(&p.a, "notes", "Notes", "x");
    let now = save(&p.ana, &p.a, &path("notes"), &prompt("Agenda", "x"));
    assert_eq!(now, path("agenda"));
}

#[test]
fn after_a_repair_a_name_that_others_can_have_does_not_change() {
    let p = pair(&["one"]);
    // The last version is also what the others have.
    empty_piece(p.a.dir(), &p.a.head().unwrap());
    let a = Library::repair(p.a.dir()).unwrap();
    let now = save(&p.ana, &a, &path("one"), &prompt("Another title", "start"));
    assert_eq!(now, path("one"));
}

#[test]
fn another_name_does_not_touch_the_item_of_another_person() {
    let p = pair(&["one"]);
    p.ben.put(&p.b, "plan", "Plan", "of Ben");
    p.ana.put(&p.a, "plan", "Plan", "of Ana");
    p.ana.sync(&p.a, &p.url);
    // The change of name is the last thing that happens.
    std::thread::sleep(std::time::Duration::from_millis(1_100));
    let now = save(&p.ben, &p.b, &path("plan"), &prompt("Agenda", "new of Ben"));
    assert_eq!(now, path("agenda"));
    p.ben.sync(&p.b, &p.url);
    assert_eq!(every_version(&p.b, "plan"), ["of Ana"]);
    assert_eq!(every_version(&p.b, "agenda"), ["new of Ben", "of Ben"]);
}
