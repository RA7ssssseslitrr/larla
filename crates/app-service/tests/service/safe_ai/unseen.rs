//! What an AI wrote and nobody has looked at goes on being so wherever it goes, and it is said before it leaves.

use std::fs;

use app_shared::*;
use library_core::checks::Severity;
use library_core::{ItemKind, ItemText, Lang, Meta};
use library_mcp::{Correction, Shelf};
use library_store::{Draft, Library, Reason, Writer};

use super::{MINE, change, install, item_of, new, open_to_ai, seen, shelf_of};
use crate::safe_backup::{backup, restore};
use crate::safe_out::{origins::from_library, proposing, share_it};
use crate::team::sync;
use crate::{Person, World, at, code};

/// The texts of a library that nobody has looked at, as they are said before sharing it.
fn unseen(ana: &Person, library: &str) -> Vec<(String, String)> {
    let library = library.to_owned();
    let check = ana.ask(CheckSharing { library }).unwrap();
    assert!(check.blocked.is_empty());
    let mut found = Vec::new();
    let of_ai = |b: &Blocked| b.finding.code == "written_by_ai";
    for b in check.to_look_at.into_iter().filter(of_ai) {
        assert_eq!(b.finding.severity, Severity::Warning);
        assert!(!b.finding.blocks_sharing && !b.title.is_empty());
        assert_eq!(b.allow_id.len(), 16);
        found.push((b.item.unwrap().path.slug, b.finding.values[0].clone()));
    }
    found.sort_unstable();
    found
}

fn en(slugs: &[&str]) -> Vec<(String, String)> {
    slugs.iter().map(|s| (s.to_string(), "en".into())).collect()
}

#[test]
fn what_an_ai_wrote_and_nobody_looked_at_is_said_before_sharing() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    open_to_ai(&ana, &[&ours], Some(&ours)).unwrap();
    let shelf = shelf_of(&ana);
    let made = |title: &str| {
        let made = shelf
            .create(new(ItemKind::Prompt, title, "Of an AI."), "AI")
            .unwrap();
        ana.service.notice_changes();
        made
    };
    assert_eq!(unseen(&ana, &ours), []);

    let as_it_is = made("As it is");
    let good = made("Fine");
    ana.ask(LooksGood {
        item: item_of(&good.line.id),
        fingerprint: good.fingerprint,
    })
    .unwrap();
    let changed = made("Changed by her");
    ana.rewrite(&item_of(&changed.line.id), "Of Ana.");
    let renamed = made("Old name");
    let correction = Correction {
        title: Some("New name".into()),
        ..change(&renamed.line.id, &renamed.fingerprint)
    };
    shelf.correct(correction, "AI").unwrap();
    let hers = ana.save(&ours, ItemKind::Prompt, "Hers", "Of Ana.");
    ana.save(&ours, ItemKind::Prompt, "Only hers", "Of Ana.");
    let correction = Correction {
        text: Some("Of Ana, corrected.".into()),
        ..change(&format!("{ours}/prompts/hers"), &hers.fingerprint)
    };
    let corrected = shelf.correct(correction, "AI").unwrap();
    // The translation is of the person, and the text in English still of the AI.
    let item = item_of(&as_it_is.line.id);
    let mut meta = ana.item(&item).meta;
    meta.title = "Como está".into();
    let save = SaveItem {
        library: ours.clone(),
        path: Some(item.path),
        draft: ItemDraft {
            lang: Lang::Es,
            meta,
            body: "De Ana.".into(),
        },
        expected: None,
    };
    ana.ask(SaveItemOrder { save }).unwrap();
    // Asking is also what settles the names, and with its new one an item is still of an AI.
    assert_eq!(unseen(&ana, &ours), en(&["as-it-is", "hers", "new-name"]));

    // It is the same that each of them says of itself.
    assert!(seen(&ana, &corrected).written_by_ai);
    let good = LooksGood {
        item: item_of(&corrected.line.id),
        fingerprint: corrected.fingerprint,
    };
    ana.ask(good).unwrap();
    assert_eq!(unseen(&ana, &ours), en(&["as-it-is", "new-name"]));
    assert_eq!(unseen(&ana, "personal"), []);
}

#[test]
fn a_backup_keeps_that_nobody_looked_at_what_an_ai_wrote() {
    let world = World::new();
    let ana = world.person();
    open_to_ai(&ana, &[MINE], Some(MINE)).unwrap();
    let shelf = shelf_of(&ana);
    let made = |kind, title: &str| {
        let made = shelf.create(new(kind, title, "Of an AI."), "AI").unwrap();
        ana.service.notice_changes();
        made
    };
    made(ItemKind::Prompt, "One");
    made(ItemKind::Skill, "Tidy");
    let good = made(ItemKind::Prompt, "Fine");
    let good = LooksGood {
        item: item_of(&good.line.id),
        fingerprint: good.fingerprint,
    };
    ana.ask(good).unwrap();
    ana.save(MINE, ItemKind::Prompt, "Hers", "Of Ana.");
    let (file, _) = backup(&ana);

    let one = at(MINE, ItemKind::Prompt, "one");
    let tidy = at(MINE, ItemKind::Skill, "tidy");
    let ben = world.person();
    restore(&ben, &file);
    assert!(ben.item(&one).written_by_ai);
    for of_the_person in ["fine", "hers"] {
        let item = at(MINE, ItemKind::Prompt, of_the_person);
        assert!(!ben.item(&item).written_by_ai, "{of_the_person}");
    }
    let no = install(&ben, &tidy, "claude_code", false);
    assert_eq!(code(no), ErrorCode::NotAllowed);
    assert_eq!(unseen(&ben, MINE), en(&["one", "tidy"]));

    // The backup of a computer where it was restored says the same, and to restore it again changes nothing.
    let (again, _) = backup(&ben);
    restore(&ben, &again);
    let cal = world.person();
    restore(&cal, &again);
    assert_eq!(unseen(&cal, MINE), en(&["one", "tidy"]));

    // It is of that exact text: what the person writes there is theirs, and what they say is fine stays so.
    let first = cal.item(&one).fingerprint;
    assert!(!cal.rewrite(&one, "Of Cal.").written_by_ai);
    let versions = cal
        .ask(ListVersions {
            item: one.clone(),
            lang: None,
        })
        .unwrap();
    let back = RestoreVersion {
        item: one.clone(),
        lang: None,
        version: versions.last().unwrap().id.clone(),
    };
    assert!(cal.ask(back).unwrap().written_by_ai);
    let good = LooksGood {
        item: one.clone(),
        fingerprint: first,
    };
    assert!(!cal.ask(good).unwrap().written_by_ai);
    assert_eq!(unseen(&cal, MINE), en(&["tidy"]));
}

/// Saves a text of an item that already exists.
fn put(p: &Person, item: &ItemRef, title: &str, lang: Lang, expected: Option<String>) -> ItemRef {
    let save = SaveItem {
        library: item.library.clone(),
        path: Some(item.path.clone()),
        draft: ItemDraft {
            lang,
            meta: Meta::new(item.path.kind, title),
            body: format!("Of a person: {title}."),
        },
        expected,
    };
    p.ask(SaveItemOrder { save }).unwrap().card.item
}

#[test]
fn what_comes_back_with_another_name_is_still_of_an_ai() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    open_to_ai(&ana, &[MINE, &ours], Some(MINE)).unwrap();
    let one = new(ItemKind::Prompt, "One", "Of an AI.");
    shelf_of(&ana).create(one, "AI").unwrap();
    // The text in English is hers, and the one in Spanish of an AI.
    let two = ana
        .save(&ours, ItemKind::Prompt, "Two", "Of Ana.")
        .card
        .item;
    put(&ana, &two, "Dos", Lang::Es, None);
    open_to_ai(&ana, &[MINE, &ours], Some(&ours)).unwrap();
    let shelf = shelf_of(&ana);
    let id = format!("{ours}/prompts/two");
    let correction = Correction {
        lang: Some(Lang::Es),
        text: Some("De una IA.".into()),
        ..change(&id, &shelf.read(&id, Some(Lang::Es)).unwrap().fingerprint)
    };
    shelf.correct(correction, "AI").unwrap();
    let (file, _) = backup(&ana);

    let ben = world.person();
    let his = ben.save(MINE, ItemKind::Prompt, "One", "Of Ben.").card.item;
    let answer = restore(&ben, &file);
    assert_eq!((answer.added, answer.beside), (1, 1));
    assert!(!ben.item(&his).written_by_ai);
    assert_eq!(unseen(&ben, MINE), en(&["one-2"]));
    let team = &answer.libraries.iter().find(|l| l.id != MINE).unwrap().id;
    let es = |slug: &str| vec![(slug.to_owned(), "es".to_owned())];
    assert_eq!(unseen(&ben, team), es("two"), "in a library made now");

    // Another title in English gives another name to the item.
    let two = at(team, ItemKind::Prompt, "two");
    let now = ben.item(&two).fingerprint;
    let second = put(&ben, &two, "Second", Lang::En, Some(now));
    assert_eq!(second.path.slug, "second");
    assert_eq!(unseen(&ben, team), es("second"));
    let copy = CopyItem {
        from: at(MINE, ItemKind::Prompt, "one-2"),
        to_library: team.clone(),
        as_my_version: false,
        remove_original: false,
    };
    assert!(ben.ask(CopyItemOrder { copy }).unwrap().written_by_ai);
}

#[test]
fn a_skill_that_gets_another_name_does_not_become_of_the_person() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    let tidy = ana
        .save(&ours, ItemKind::Skill, "Tidy", "Tidy it.")
        .card
        .item;
    put(&ana, &tidy, "Ordenar", Lang::Es, None);
    put(&ana, &tidy, "Arrumar", Lang::PtBr, None);
    open_to_ai(&ana, &[&ours], Some(&ours)).unwrap();
    let shelf = shelf_of(&ana);
    let id = format!("{ours}/skills/tidy");
    for lang in [Lang::Es, Lang::PtBr] {
        let now = shelf.read(&id, Some(lang)).unwrap().fingerprint;
        let correction = Correction {
            lang: Some(lang),
            text: Some("De una IA.".into()),
            ..change(&id, &now)
        };
        let saved = shelf.correct(correction, "AI").unwrap();
        if lang == Lang::PtBr {
            ana.service.notice_changes();
            ana.ask(LooksGood {
                item: tidy.clone(),
                fingerprint: saved.fingerprint,
            })
            .unwrap();
        }
    }
    let es = |slug: &str| vec![(slug.to_owned(), "es".to_owned())];
    assert_eq!(unseen(&ana, &ours), es("tidy"));
    // Each text of a skill says its name, so the ones in the other languages change too.
    let now = ana.item(&tidy).fingerprint;
    let clean = put(&ana, &tidy, "Clean", Lang::En, Some(now));
    assert_eq!(clean.path.slug, "clean");
    assert_eq!(unseen(&ana, &ours), es("clean"));
}

fn copy_to(who: &Person, from: &ItemRef, to: &str, remove_original: bool) -> ApiResult<ItemDetail> {
    let copy = CopyItem {
        from: from.clone(),
        to_library: to.into(),
        as_my_version: true,
        remove_original,
    };
    who.ask(CopyItemOrder { copy })
}

fn is_by_ai<T: std::fmt::Debug>(answer: ApiResult<T>) {
    let no = answer.unwrap_err();
    let said = (no.code, no.field.as_deref());
    assert_eq!(said, (ErrorCode::NotAllowed, Some("by_ai")));
}

/// An AI writes an item that says that it comes from a library that is only here: that is taken out before sending it.
fn write_with_an_origin(ana: &Person, library: &str, title: &str) -> ItemRef {
    let folder = ana.dir.path().join("data/libraries").join(library);
    let mut meta = Meta::new(ItemKind::Prompt, title);
    meta.based_on = Some(from_library("one-that-is-only-here"));
    let text = ItemText {
        lang: Lang::En,
        meta,
        body: "Of an AI.".into(),
    };
    let item = at(library, ItemKind::Prompt, title);
    let put = |d: &mut Draft| d.put(&item.path, &text);
    let library = Library::open(&folder).unwrap();
    library.edit(&Writer::local("AI"), Reason::Ai, put).unwrap();
    ana.service.notice_changes();
    item
}

#[test]
fn a_library_is_not_shared_until_what_an_ai_wrote_is_fine_for_the_person() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    let write = |title: &str| write_with_an_origin(&ana, &ours, title);
    let (first, second) = (write("one"), write("two"));
    let library = ours.clone();
    let check = ana.ask(CheckSharing { library }).unwrap();
    is_by_ai(share_it(
        &world,
        &ana,
        &ours,
        vec![check.to_look_at[1].allow_id.clone()],
    ));
    assert!(!world.github.lines().iter().any(|l| l.starts_with("POST")));

    // It is of that exact text, and what was accepted is not asked again.
    assert_eq!(unseen(&ana, &ours), en(&["one"]));
    let changed = ana.rewrite(&first, "Of Ana.");
    assert!(!changed.written_by_ai);
    share_it(&world, &ana, &ours, vec![]).unwrap();
    let there = ana.item(&second);
    assert_eq!(there.meta.based_on, None);
    assert!(there.written_by_ai, "to accept it is not to have read it");
}

#[test]
fn it_is_still_of_an_ai_if_the_disk_fails_while_its_origin_is_taken_out() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    write_with_an_origin(&ana, &ours, "one");
    let library = ours.clone();
    let check = ana.ask(CheckSharing { library }).unwrap();
    let fine = |b: &Blocked| b.allow_id.clone();
    let allow: Vec<String> = check.to_look_at.iter().map(fine).collect();
    let in_the_way = ana.dir.path().join("data/looked_at.json");
    fs::create_dir(&in_the_way).unwrap();
    assert_eq!(
        code(share_it(&world, &ana, &ours, allow)),
        ErrorCode::DiskFailed
    );
    fs::remove_dir(&in_the_way).unwrap();
    // Nobody has read it.
    assert!(ana.item(&at(&ours, ItemKind::Prompt, "one")).written_by_ai);
}

#[test]
fn what_an_ai_wrote_does_not_go_with_the_others_until_the_person_looks_at_it() {
    let p = proposing();
    open_to_ai(&p.bea, &[MINE], Some(MINE)).unwrap();
    let made = shelf_of(&p.bea)
        .create(new(ItemKind::Prompt, "Of an AI", "Of an AI."), "AI")
        .unwrap();
    p.bea.service.notice_changes();
    let item = item_of(&made.line.id);
    let propose = |allow| p.propose_item(&item, "", allow);
    is_by_ai(propose(vec![]));
    is_by_ai(propose(vec!["0123456789abcdef".into()]));
    assert_eq!(p.branches(), [""; 0]);

    p.world.answers(crate::team::TEAM, false, Role::Write);
    sync(&p.bea, &p.hers, vec![]);
    for moves in [false, true] {
        is_by_ai(copy_to(&p.bea, &item, &p.hers, moves));
    }
    let good = LooksGood {
        item: item.clone(),
        fingerprint: made.fingerprint,
    };
    assert!(!p.bea.ask(good).unwrap().written_by_ai);
    let copy = copy_to(&p.bea, &item, &p.hers, true).unwrap();
    assert!(!copy.written_by_ai);
}
