//! What a list says of before does not leave with the library.

use super::*;
use crate::team::sync;

const PRIVATE: &str = "Firing Juan Perez in March";

fn list(who: &Person, of: Option<&Collection>, name: &str, items: &[&ItemRef]) -> Collection {
    let draft = CollectionDraft {
        id: of.map(|c| c.id.clone()),
        library: items[0].library.clone(),
        name: name.into(),
        description: String::new(),
        items: items.iter().copied().cloned().collect(),
        expected: of.map(|c| c.fingerprint.clone()),
    };
    who.ask(SaveCollection { draft }).unwrap()
}

fn lists_there(world: &World) -> Vec<(String, String)> {
    let all = there(world, TEAM, "refs/heads/main");
    all.into_iter()
        .filter(|(path, _)| path.starts_with("collections/"))
        .collect()
}

#[test]
fn the_file_of_a_list_follows_its_name_until_it_is_sent() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    let item = ana.save(&ours, ItemKind::Prompt, "A letter", "Text.").card;
    let first = list(&ana, None, PRIVATE, &[&item.item]);
    let other = list(&ana, None, "Letters", &[&item.item]);
    // The window goes on with the identifier of the answer.
    let now = list(&ana, Some(&first), "Letters", &[&item.item]);
    assert_eq!(
        (first.id, now.id.as_str()),
        (
            format!("{ours}/firing-juan-perez-in-march"),
            format!("{ours}/letters-2").as_str(),
        )
    );
    assert_eq!(ana.ask(ListCollections {}).unwrap().len(), 2);

    share_it(&world, &ana, &ours, vec![]).unwrap();
    let names: Vec<_> = lists_there(&world).into_iter().map(|(p, _)| p).collect();
    assert_eq!(
        names,
        ["collections/letters-2.yaml", "collections/letters.yaml"]
    );
    // Others already have it: from here on it keeps its name.
    assert_eq!(list(&ana, Some(&other), "Post", &[&item.item]).id, other.id);
}

#[test]
fn a_list_does_not_tell_the_items_that_were_deleted_before_sending_it() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    let save = |title: &str| ana.save(&ours, ItemKind::Prompt, title, "Text.").card.item;
    let (letter, private) = (save("A letter"), save(PRIVATE));
    let c = list(&ana, None, "Letters", &[&letter, &private]);
    let gone = |item: &ItemRef| ana.ask(DeleteItem { item: item.clone() }).unwrap();
    gone(&private);
    // It can come back to its place while nothing was sent.
    let back = RestoreDeleted {
        item: private.clone(),
    };
    ana.ask(back).unwrap();
    let id = c.id.clone();
    let now = || {
        ana.ask(ListCollections {})
            .unwrap()
            .into_iter()
            .find(|c| c.id == id)
            .unwrap()
    };
    assert_eq!(now().items, [letter.clone(), private.clone()]);
    gone(&private);
    share_it(&world, &ana, &ours, vec![]).unwrap();
    let says = |what: &str| lists_there(&world)[0].1.contains(what);
    assert!(says("a-letter") && !says("juan"));

    // The same in what is sent afterwards.
    let private = save(PRIVATE);
    let hello = save("Hello");
    list(&ana, Some(&now()), "Letters", &[&letter, &private, &hello]);
    gone(&private);
    sync(&ana, &ours, vec![]);
    assert!(says("hello") && !says("juan"));
    // What others already know is not touched.
    gone(&hello);
    sync(&ana, &ours, vec![]);
    assert!(says("hello"));
    assert_eq!(now().items, [letter]);
}
