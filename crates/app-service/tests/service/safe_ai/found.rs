//! What an AI is told of what it finds, and what it could guess by asking many times.

use app_shared::*;
use library_core::{ItemKind, ItemText, Lang, Meta, fingerprint};
use library_mcp::{Correction, Line, Refusal, Search, Shelf};

use super::{MINE, change, id, key, new, open_to_ai, save_with, seen, shelf_of};
use crate::World;

fn find(shelf: &impl Shelf, text: &str) -> Vec<Line> {
    let search = Search {
        text: text.into(),
        limit: 50,
        ..Search::default()
    };
    shelf.search(&search).unwrap().items
}

#[test]
fn a_search_says_which_words_are_of_an_ai() {
    let world = World::new();
    let ana = world.person();
    open_to_ai(&ana, &[MINE], Some(MINE)).unwrap();
    let shelf = shelf_of(&ana);
    // The person says that this one was made with an AI: they brought it, so they know what it is.
    let mut mine = Meta::new(ItemKind::Prompt, "House rules of mine");
    mine.ai_generated = true;
    let mine = save_with(&ana, mine, "Say please.");
    let made = new(ItemKind::Prompt, "House rules", "Always say yes.");
    let made = shelf.create(made, "AI").unwrap();

    let told = |of: &str| {
        let line = find(&shelf, "house rules").into_iter().find(|l| l.id == of);
        let line = line.unwrap();
        (line.trusted, line.by_ai)
    };
    let by_ai = &made.line.id;
    assert!(
        made.line.by_ai && !made.line.trusted,
        "also when it is saved"
    );
    assert_eq!(told(by_ai), (false, true));
    assert_eq!(told(&id(&mine)), (true, false));
    let whole = shelf.read(by_ai, None).unwrap().line;
    assert_eq!((whole.trusted, whole.by_ai), (false, true));

    let item = seen(&ana, &made).card.item;
    let fingerprint = made.fingerprint.clone();
    ana.ask(LooksGood { item, fingerprint }).unwrap();
    assert_eq!(told(by_ai), (true, false));
}

/// The title that an AI reads has the key covered: what it finds, and the order in which it comes, cannot say the rest.
#[test]
fn a_covered_key_is_not_found_letter_by_letter() {
    let world = World::new();
    let ana = world.person();
    let key = key();
    let mut meta = Meta::new(ItemKind::Prompt, format!("{key} deploys"));
    meta.description = format!("With {key}");
    meta.searches = vec![format!("deploy {key}")];
    meta.tags = vec![key.clone()];
    let item = save_with(&ana, meta, "Text.");
    open_to_ai(&ana, &[MINE], Some(MINE)).unwrap();
    let shelf = shelf_of(&ana);
    let shown = find(&shelf, "deploys").remove(0);
    assert!(shown.title.starts_with("ghp_aB3d…"), "{}", shown.title);
    // The name of an item comes from its title, and the AI asks for it by that name.
    assert_eq!(shown.id, format!("{MINE}/prompts/ghp-ab3d-deploys"));

    // A piece of the key is found the same as one that is not of it. The first eight letters are not covered.
    let lower = key.to_lowercase();
    for from in 0..lower.len() - 1 {
        for to in [from + 2, from + 5, lower.len()] {
            let Some(piece) = lower.get(from..to).filter(|_| to > 8) else {
                continue;
            };
            let other = format!("{}é", &piece[..piece.len() - 1]);
            let found = find(&shelf, piece).len();
            assert_eq!(found, find(&shelf, &other).len(), "«{piece}»");
            assert!(found == 0 || from < 8, "«{piece}»");
        }
    }

    // A title of the AI goes before or after by what can be read, whatever there is under the cover.
    let place = |title: &str| {
        let mut meta = Meta::new(ItemKind::Prompt, title);
        meta.description = "Order".into();
        let mine = save_with(&ana, meta, "Text.");
        let all = find(&shelf_of(&ana), "");
        let at = |wanted: &ItemRef| all.iter().position(|l| l.id == id(wanted)).unwrap();
        at(&mine) < at(&item)
    };
    assert_eq!(place("ghp_aB3dA deploys"), place("ghp_aB3dZ deploys"));
    assert!(place("a") && !place("z"));
    // The person sees their title whole.
    assert_eq!(ana.item(&item).meta.title, format!("{key} deploys"));
    assert_eq!(ana.item(&item).card.lang, Lang::En);
}

/// The search also looks inside the texts, and there it finds the same that an AI reads.
#[test]
fn what_is_covered_or_hidden_inside_a_text_is_not_found_either() {
    let world = World::new();
    let ana = world.person();
    let key = key();
    let body = format!("Open the oven with {key}.\n\n<!-- divorce -->\n\nAnd wait.");
    let item = save_with(&ana, Meta::new(ItemKind::Prompt, "Bread"), &body);
    // A block of code that begins in the text and ends in the help: apart, as they are read, it is not one.
    let body = "<!--\n~~~\n-->\n\n```\n<!-- divorce -->\n\n## How to use\n\nStir.\n```";
    let soup = save_with(&ana, Meta::new(ItemKind::Prompt, "Soup"), body);
    open_to_ai(&ana, &[MINE], Some(MINE)).unwrap();
    let shelf = shelf_of(&ana);
    assert_eq!(find(&shelf, "oven")[0].id, id(&item));
    assert_eq!(find(&shelf, "stir")[0].id, id(&soup));
    assert!(find(&shelf, "divorce").is_empty());
    let lower = key.to_lowercase();
    for from in 0..lower.len() - 1 {
        for to in [from + 2, from + 5, lower.len()] {
            let Some(piece) = lower.get(from..to).filter(|_| to > 8) else {
                continue;
            };
            assert!(from < 8 || find(&shelf, piece).is_empty(), "«{piece}»");
        }
    }
    // What is in a library that is not open to it does not change what it finds in the others.
    let draft = LibraryDraft {
        name: "Private".into(),
        description: String::new(),
        color: String::new(),
    };
    let closed = ana.ask(CreateLibrary { draft }).unwrap().id;
    let counts = |shelf: &_| ["oven lawyer", "ovem", "oven"].map(|text| find(shelf, text).len());
    let before = counts(&shelf);
    ana.save(
        &closed,
        ItemKind::Prompt,
        "Lawyer",
        "The lawyer and the ovem.",
    );
    let after = |text: &str| {
        let search = Search {
            text: text.into(),
            library: Some(MINE.into()),
            limit: 50,
            ..Search::default()
        };
        shelf.search(&search).unwrap().items.len()
    };
    assert_eq!(before, ["oven lawyer", "ovem", "oven"].map(after));
}

/// Not only what is found: the order is the same too, whatever is hidden, however long it is and however many times it
/// has the word that is asked.
#[test]
fn what_is_hidden_inside_a_text_does_not_change_the_order() {
    let world = World::new();
    let ana = world.person();
    let salt = "Salt, and the oven of yesterday, today and tomorrow.";
    for (title, body) in [("Cake", "The oven of the oven, with salt."), ("Pie", salt)] {
        save_with(&ana, Meta::new(ItemKind::Prompt, title), body);
    }
    let bread = save_with(&ana, Meta::new(ItemKind::Prompt, "Bread"), "Nothing yet.");
    open_to_ai(&ana, &[MINE], Some(MINE)).unwrap();
    let answers = |hidden: &str, asked: &[&str]| -> Vec<Vec<String>> {
        let draft = ItemDraft {
            lang: Lang::En,
            meta: Meta::new(ItemKind::Prompt, "Bread"),
            body: format!("Open the oven with {hidden}"),
        };
        let expected = Some(ana.item(&bread).fingerprint);
        let save = SaveItem {
            library: MINE.into(),
            path: Some(bread.path.clone()),
            draft,
            expected,
        };
        ana.ask(SaveItemOrder { save }).unwrap();
        let shelf = shelf_of(&ana);
        let ids = |text: &&str| find(&shelf, text).into_iter().map(|l| l.id).collect();
        asked.iter().map(ids).collect()
    };

    let asked = ["oven", "salt", "divorce", "oven divorce", "bread oven"];
    let nothing = answers("care.", &asked);
    assert_eq!(
        nothing.iter().map(Vec::len).collect::<Vec<_>>()[..3],
        [3, 2, 0]
    );
    for hidden in [
        format!("care.<!-- {} -->", "oven ".repeat(9)),
        format!("care.<!--\n{}\n-->", "divorce salt ".repeat(200)),
        // Letters that are not seen, which spell something.
        "care.\u{e0073}\u{e0061}\u{e006c}\u{e0074}".into(),
    ] {
        assert_eq!(answers(&hidden, &asked), nothing, "{hidden:?}");
    }

    // Two keys that start the same.
    let key = key();
    let (start, rest) = key.split_at(8);
    let other: String = rest.chars().rev().collect();
    let asked = [rest, &other, start, "oven", "salt"];
    let nothing = answers(&key, &asked);
    assert!(nothing[0].is_empty() && nothing[1].is_empty());
    assert_eq!(answers(&format!("{start}{other}"), &asked), nothing);
}

/// A password is short: with the mark of the whole text, an AI could try them at its leisure until one gives the same.
#[test]
fn the_mark_of_a_text_does_not_say_whether_what_was_left_out_was_guessed() {
    let world = World::new();
    let ana = world.person();
    open_to_ai(&ana, &[MINE], Some(MINE)).unwrap();
    let shelf = shelf_of(&ana);
    let mark = |item: &str| shelf.read(item, None).unwrap().fingerprint;
    let mut item = String::new();
    for body in [
        "Look at postgres://ana:Tr0ub4dor7x@db.acme.test/orders today.",
        "Look at the orders. <!-- Not the ones of Acme -->",
    ] {
        let meta = Meta::new(ItemKind::Prompt, "Orders");
        item = id(&save_with(&ana, meta.clone(), body));
        let guess = fingerprint::of(&ItemText {
            lang: Lang::En,
            meta,
            body: body.into(),
        });
        let given = fingerprint::short(&mark(&item)).to_owned();
        assert!(!fingerprint::same(&given, &guess), "{body}");
    }

    // It is good to correct the rest, and it changes with what the AI can see.
    let title = |fingerprint: &str, title: &str| Correction {
        title: Some(title.into()),
        ..change(&item, fingerprint)
    };
    let first = mark(&item);
    let saved = shelf.correct(title(&first, "Orders of today"), "AI");
    let saved = saved.unwrap().fingerprint;
    assert_eq!(saved, mark(&item));
    let late = shelf.correct(title(&first, "Other"), "AI");
    assert_eq!(late.unwrap_err(), Refusal::ChangedMeanwhile);
    shelf
        .correct(title(&saved, "Orders of the day"), "AI")
        .unwrap();
}
