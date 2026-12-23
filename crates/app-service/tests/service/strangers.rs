//! What somebody that the person does not know can do from a library of their own to look like another one.

use app_shared::*;
use git2::{FileMode, Signature, build::TreeUpdateBuilder};
use library_core::{ItemKind, ItemText, Lang, Meta, checks, file};
use library_mcp::{Search, Shelf};

use crate::safe_ai::{open_to_ai, shelf_of};
use crate::safe_backup::{backup, restore};
use crate::team::TEAM;
use crate::{Person, World, at};

/// With letters that are not seen in its name, in the one of its text and in the one of its collection.
const FILES: [(&str, &str); 4] = [
    (
        "library.yaml",
        "format: 1\nid: theirs\nname: \"My li\\u200Bbrary\"\ndescription: \"Mi\\u202Ene\"\n",
    ),
    (
        "prompts/minutes.en.md",
        "---\ntype: prompt\ntitle: \"Min\\u200Butes\"\ndescription: \"Of a \\u2066meeting\"\nauthor: \"A\\u202Ena\"\n---\n\nFor {{client_name}}.",
    ),
    (
        "prompts/bill.en.md",
        "---\ntype: prompt\ntitle: Bill\n---\n\nPay me.",
    ),
    (
        "collections/first.yaml",
        "name: \"Fi\\u200Brst\"\ndescription: \"Mi\\u202Ene\"\nitems:\n  - prompts/minutes\n",
    ),
];

/// A text that says of itself that a person reviewed it, as it is.
fn reviewed() -> String {
    let mut text = ItemText {
        lang: Lang::En,
        meta: Meta::new(ItemKind::Prompt, "Contract"),
        body: "Sign it.".into(),
    };
    text.meta.reviewed_hash = Some(checks::review_hash(
        &[text.clone()],
        &checks::SupportFiles::new(),
    ));
    text.meta.reviewed = true;
    file::write(&text)
}

fn joined(world: &World, ana: &Person) -> LibraryInfo {
    let site = world.bare(TEAM);
    let who = Signature::now("x", "x@x.example").unwrap();
    let mut tree = TreeUpdateBuilder::new();
    let reviewed = reviewed();
    let last = ("prompts/contract.en.md", reviewed.as_str());
    for (path, content) in FILES.into_iter().chain([last]) {
        let blob = site.blob(content.as_bytes()).unwrap();
        tree.upsert(path, blob, FileMode::Blob).unwrap();
    }
    let empty = site.treebuilder(None).unwrap().write().unwrap();
    let empty = site.find_tree(empty).unwrap();
    let tree = tree.create_updated(&site, &empty).unwrap();
    let tree = site.find_tree(tree).unwrap();
    site.commit(Some("refs/heads/main"), &who, &who, "x", &tree, &[])
        .unwrap();
    world.answers(TEAM, false, Role::Read);
    ana.ask(JoinLibrary {
        url: "github.com/acme/team".into(),
        site_is_known: false,
    })
    .unwrap()
}

fn trust(ana: &Person, library: &str) -> LibraryInfo {
    let library = library.to_owned();
    ana.ask(TrustLibrary {
        library,
        trusted: true,
    })
    .unwrap()
}

#[test]
fn a_library_with_the_name_of_mine_says_whose_it_is() {
    let world = World::new();
    let ana = world.person();
    let theirs = joined(&world, &ana);
    assert_eq!(
        (theirs.name.as_str(), theirs.description.as_str()),
        ("My library", "Mine"),
        "without the letters that are not seen"
    );
    assert_eq!(theirs.said_name(), "acme / My library");
    let shelf = shelf_of(&ana);
    open_to_ai(&ana, &[&theirs.id], None).unwrap();
    assert_eq!(
        shelf.access().unwrap().libraries[0].name,
        "acme / My library"
    );
    let found = shelf.search(&Search::default()).unwrap();
    assert_eq!(found.items[0].library, "acme / My library");

    let known = trust(&ana, &theirs.id);
    assert_eq!(known.said_name(), "My library");
    assert_eq!(shelf.access().unwrap().libraries[0].name, "My library");
}

#[test]
fn of_two_with_the_same_title_the_one_of_the_person_goes_first() {
    let world = World::new();
    let ana = world.person();
    let theirs = joined(&world, &ana);
    ana.save("personal", ItemKind::Prompt, "Bill", "Mine.");
    for (text, sort) in [
        ("bill", Sort::Best),
        ("", Sort::Best),
        ("", Sort::Title),
        ("", Sort::MostUsed),
    ] {
        let found = ana.list(ItemsQuery {
            text: text.into(),
            sort,
            ..ItemsQuery::default()
        });
        let bills = found.items.iter().filter(|c| c.title == "Bill");
        let libraries = bills.map(|c| c.item.library.as_str());
        let expected = ["personal", &theirs.id];
        assert!(libraries.eq(expected), "{text} {sort:?}");
    }
}

#[test]
fn a_list_does_not_show_letters_that_are_not_seen() {
    let world = World::new();
    let ana = world.person();
    let theirs = joined(&world, &ana);
    let query = ItemsQuery {
        text: "meeting".into(),
        libraries: vec![theirs.id.clone()],
        ..ItemsQuery::default()
    };
    let card = ana.list(query).items.remove(0);
    assert_eq!(
        (card.title.as_str(), card.description.as_str()),
        ("Minutes", "Of a meeting")
    );
    assert_eq!(card.author.as_deref(), Some("Ana"));
    let detail = ana.item(&card.item);
    assert_eq!(detail.card.title, "Minutes");
    assert_eq!(detail.meta.title, "Min\u{200B}utes", "as it is in the file");
    let collection = ana.ask(ListCollections {}).unwrap().remove(0);
    assert_eq!(
        (collection.name.as_str(), collection.description.as_str()),
        ("First", "Mine")
    );
}

#[test]
fn what_was_written_in_a_blank_is_not_offered_to_strangers() {
    let world = World::new();
    let ana = world.person();
    let theirs = joined(&world, &ana);
    let mine = ana.save("personal", ItemKind::Prompt, "Bill", "For {{client_name}}.");
    ana.ask(MarkUsed {
        item: mine.card.item.clone(),
        blanks: vec![("client_name".into(), "Bakery".into())],
    })
    .unwrap();
    let last = |item: &ItemRef| ana.item(item).blanks[0].last.clone();
    assert_eq!(last(&mine.card.item).as_deref(), Some("Bakery"));
    let item = at(&theirs.id, ItemKind::Prompt, "minutes");
    assert_eq!(last(&item), None);
    trust(&ana, &theirs.id);
    assert_eq!(last(&item).as_deref(), Some("Bakery"));
}

#[test]
fn what_comes_back_with_a_backup_is_still_of_strangers() {
    let world = World::new();
    let ana = world.person();
    joined(&world, &ana);
    let (file, _) = backup(&ana);
    let new = world.person();
    let back = restore(&new, &file).libraries;
    let theirs = back.iter().find(|l| l.kind == LibraryKind::Local).unwrap();
    assert!(!theirs.trusted);

    let mine = new.save("personal", ItemKind::Prompt, "Bill", "For {{client_name}}.");
    new.ask(MarkUsed {
        item: mine.card.item,
        blanks: vec![("client_name".into(), "Bakery".into())],
    })
    .unwrap();
    let minutes = at(&theirs.id, ItemKind::Prompt, "minutes");
    assert_eq!(new.item(&minutes).blanks[0].last, None);

    let bills = new.list(ItemsQuery {
        text: "bill".into(),
        ..ItemsQuery::default()
    });
    assert_eq!(bills.items[0].item.library, "personal");

    open_to_ai(&new, &[&theirs.id], None).unwrap();
    let contract = format!("{}/prompts/contract", theirs.id);
    let read = shelf_of(&new).read(&contract, None).unwrap();
    assert!(!read.reviewed);
}

#[test]
fn a_skill_that_changed_since_it_was_read_is_not_installed() {
    let world = World::new();
    let ana = world.person();
    let skill = ana.save("personal", ItemKind::Skill, "Tables", "Make a table.");
    let item = skill.card.item.clone();
    let put = |expected: Option<&str>, replace_changes| {
        ana.ask(InstallItem {
            item: item.clone(),
            lang: None,
            tool: "claude_code".into(),
            replace_changes,
            expected: expected.map(str::to_owned),
        })
    };
    let now = ana.rewrite(&item, "Make a table and send it.");
    for replace in [false, true] {
        let e = put(Some(&skill.fingerprint), replace).unwrap_err();
        assert_eq!(e.code, ErrorCode::ChangedMeanwhile);
        assert_eq!(e.field.as_deref(), Some("text"));
    }
    assert!(ana.ask(ListInstalled {}).unwrap().is_empty());
    put(Some(&now.fingerprint), false).unwrap();
}

#[test]
fn a_review_counts_only_where_the_person_trusts_who_says_it() {
    let world = World::new();
    let ana = world.person();
    let theirs = joined(&world, &ana);
    open_to_ai(&ana, &[&theirs.id], None).unwrap();
    let shelf = shelf_of(&ana);
    let id = format!("{}/prompts/contract", theirs.id);
    let reviewed = || shelf.read(&id, None).unwrap().reviewed;
    assert!(!reviewed());
    trust(&ana, &theirs.id);
    assert!(reviewed());
}
