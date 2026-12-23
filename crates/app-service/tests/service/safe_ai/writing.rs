//! Where an AI writes, looked at again when it is its turn, and what its changes do not take from the person.

use std::fs;
use std::time::Duration;

use app_shared::*;
use library_core::ItemKind;
use library_forge::testing::Reply;
use library_mcp::{Correction, Refusal, Shelf};
use library_store::{Library, Reason, Writer};

use super::{MINE, change, data, id, install, item_of, new, open_to_ai, shelf_of};
use crate::team::{TEAM, repo_json, share};
use crate::{Person, World};

/// The names of what a library has at the other place.
fn sent_names(there: &git2::Repository, kind: ItemKind) -> Vec<String> {
    let main = there.find_reference("refs/heads/main").unwrap();
    let tree = main.peel_to_tree().unwrap();
    let Some(folder) = tree.get_name(kind.folder()) else {
        return Vec::new();
    };
    let folder = folder.to_object(there).unwrap().peel_to_tree().unwrap();
    let names = folder.iter().map(|e| e.name().unwrap().to_owned());
    names.collect()
}

/// A library of Ana at her computer and at the other place, which is still empty.
fn about_to_share(world: &World, ana: &Person) -> (String, git2::Repository) {
    world.sign_in(ana, "acme", "repo, read:org");
    let ours = ana.new_library("Team", "");
    let there = world.bare(TEAM);
    let made = Reply::json(201, repo_json(TEAM, true, Role::Admin));
    world.github.on("POST /api/user/repos", made);
    world.answers(TEAM, true, Role::Admin);
    (ours, there)
}

/// Sending holds the library, and the list of the libraries says that it is shared a moment later: an AI that was waiting
/// writes in between.
#[test]
fn an_ai_that_waited_while_the_library_was_shared_does_not_write_in_it() {
    let world = World::new();
    let ana = world.person();
    let (ours, there) = about_to_share(&world, &ana);
    ana.save(&ours, ItemKind::Prompt, "Mine", "Of Ana.");
    open_to_ai(&ana, &[&ours], Some(&ours)).unwrap();
    let files = ["libraries.json", "settings.json"].map(|f| data(&ana).join(f));
    let before = files.clone().map(|f| fs::read(f).unwrap());
    let share = share(&ours, true);
    ana.ask(ShareLibraryOrder { share }).unwrap();
    for (file, text) in files.iter().zip(before) {
        fs::write(file, text).unwrap();
    }

    let secret = new(ItemKind::Prompt, "Secret", "What Ana told me.");
    let written = shelf_of(&ana).create(secret, "AI").unwrap_err();
    assert_eq!(written, Refusal::ReadOnly);
    assert_eq!(sent_names(&there, ItemKind::Prompt), ["mine.en.md"]);
}

#[test]
fn a_library_that_is_closed_while_an_ai_waits_is_closed_for_it() {
    let world = World::new();
    let ana = world.person();
    open_to_ai(&ana, &[MINE], Some(MINE)).unwrap();
    let library = Library::open(&data(&ana).join("libraries").join(MINE)).unwrap();
    let who = Writer {
        name: "Ana".into(),
        email: "ana@example.invalid".into(),
    };
    let shelf = shelf_of(&ana);
    let late = new(ItemKind::Prompt, "Late", "Text.");
    let mut ai = None;
    let busy = library.edit(&who, Reason::Edited, |_| {
        ai = Some(std::thread::spawn(move || shelf.create(late, "AI")));
        std::thread::sleep(Duration::from_millis(700));
        open_to_ai(&ana, &[MINE], None).unwrap();
        Ok(())
    });
    busy.unwrap();
    let written = ai.unwrap().join().unwrap().unwrap_err();
    assert_eq!(written, Refusal::ReadOnly);
}

/// The connector cannot change the list of what is installed nor the stars, so what it corrects stays where it is.
#[test]
fn a_new_title_by_an_ai_keeps_the_star_and_what_is_installed() {
    let world = World::new();
    let ana = world.person();
    let (ours, there) = about_to_share(&world, &ana);
    let item = ana.save(&ours, ItemKind::Skill, "For Acme only", "Tidy it.");
    let item = item.card.item;
    let star = |item: &ItemRef| {
        let item = item.clone();
        let favorite = true;
        ana.ask(SetFavorite { item, favorite }).unwrap();
    };
    star(&item);
    install(&ana, &item, "claude_code", false).unwrap();
    open_to_ai(&ana, &[&ours], Some(&ours)).unwrap();
    let shelf = shelf_of(&ana);
    let now = shelf.read(&id(&item), None).unwrap();
    let title = Correction {
        title: Some("Tidy my desk".into()),
        ..change(&id(&item), &now.fingerprint)
    };
    let saved = shelf.correct(title, "AI").unwrap();
    ana.service.notice_changes();
    assert_eq!(item_of(&saved.line.id), item);
    let fine = LooksGood {
        item: item.clone(),
        fingerprint: saved.fingerprint,
    };
    assert!(ana.ask(fine).unwrap().card.favorite);
    let installed = ana.ask(ListInstalled {}).unwrap();
    assert!(installed[0].item == item && installed[0].outdated);

    // The first title is still in the name: it does not go with the library, and the star and the rest follow the item.
    // A skill says its name in its text: what is sent is what the person looked at before.
    let library = ours.clone();
    ana.ask(CheckSharing { library }).unwrap();
    let now = || {
        let item = ana.ask(ListInstalled {}).unwrap().remove(0).item;
        ana.item(&item)
    };
    let looked_at = now();
    let share = share(&ours, true);
    ana.ask(ShareLibraryOrder { share }).unwrap();
    assert_eq!(sent_names(&there, ItemKind::Skill), ["tidy-my-desk"]);
    let now = now();
    assert_eq!(now.card.item.path.slug, "tidy-my-desk");
    assert_eq!(now.fingerprint, looked_at.fingerprint);
    assert!(now.card.favorite && !now.written_by_ai);
}
