//! Where an item comes from and what it was called before are of the person until they decide to tell it.

use library_core::BasedOn;

use super::*;
use crate::at;
use crate::team::sync;

const MAIN: &str = "refs/heads/main";
const PRIVATE: &str = "Firing Juan Perez in March";

/// Everything that can be read in the shared library, also in the names and in its history.
fn all_there(world: &World) -> String {
    let site = Repository::open(world.site.path().join(TEAM)).unwrap();
    let mut walk = site.revwalk().unwrap();
    walk.push_ref(MAIN).unwrap();
    let mut all = String::new();
    for id in walk {
        let commit = site.find_commit(id.unwrap()).unwrap();
        all.push_str(commit.message().unwrap());
        let tree = commit.tree().unwrap();
        tree.walk(git2::TreeWalkMode::PreOrder, |root, e| {
            all.push_str(&format!("\n{root}{}\n", e.name().unwrap()));
            if let Ok(blob) = site.find_blob(e.id()) {
                all.push_str(&String::from_utf8_lossy(blob.content()));
            }
            git2::TreeWalkResult::Ok
        })
        .unwrap();
    }
    all
}

pub fn retitle(who: &Person, item: &ItemRef, title: &str) -> ItemDetail {
    let now = who.item(item);
    change(who, item, |m| m.title = title.into(), &now.body)
}

fn change(
    who: &Person,
    item: &ItemRef,
    change: impl FnOnce(&mut library_core::Meta),
    body: &str,
) -> ItemDetail {
    let now = who.item(item);
    let mut meta = now.meta;
    change(&mut meta);
    let draft = ItemDraft {
        lang: now.card.lang,
        meta,
        body: body.into(),
    };
    let save = SaveItem {
        library: item.library.clone(),
        path: Some(item.path.clone()),
        draft,
        expected: Some(now.fingerprint),
    };
    who.ask(SaveItemOrder { save }).unwrap()
}

fn copy(who: &Person, from: &ItemRef, to: &str, as_my_version: bool) -> ItemDetail {
    who.ask(CopyItemOrder {
        copy: CopyItem {
            from: from.clone(),
            to_library: to.into(),
            as_my_version,
            remove_original: false,
        },
    })
    .unwrap()
}

/// An origin that names a library.
pub fn from_library(id: &str) -> BasedOn {
    BasedOn {
        title: PRIVATE.into(),
        author: "Ana".into(),
        library: id.into(),
        path: "prompts/firing-juan-perez-in-march".into(),
        fingerprint: "sha256:0".into(),
        license: None,
    }
}

/// The identifier that a library writes in its own page and in the items that come from it.
fn id_of(who: &Person, library: &str) -> String {
    let folder = who.dir.path().join("data/libraries").join(library);
    let library = Library::open(&folder).unwrap();
    library.read(None).unwrap().manifest.id.clone()
}

#[test]
fn a_copy_in_a_public_library_does_not_tell_the_private_title() {
    let world = World::new();
    let ana = world.person();
    let ours = world.shared_by(&ana, false);
    let private = ana
        .save("personal", ItemKind::Prompt, PRIVATE, "Write a letter.")
        .card
        .item;
    let mine = copy(&ana, &private, &ours, true);
    assert_eq!(mine.meta.based_on, None);
    let done = retitle(&ana, &mine.card.item, "A difficult letter");
    assert_eq!(
        done.card.item,
        at(&ours, ItemKind::Prompt, "a-difficult-letter")
    );
    assert_eq!(sync(&ana, &ours, vec![]).sent, 1);
    let all = all_there(&world);
    assert!(all.contains("prompts/a-difficult-letter.en.md"), "{all}");
    for word in ["Juan", "juan", &id_of(&ana, "personal")] {
        assert!(!all.contains(word), "{word}: {all}");
    }
}

#[test]
fn an_origin_of_before_does_not_go_with_a_copy() {
    let world = World::new();
    let ana = world.person();
    let ours = world.shared_by(&ana, false);
    let draft = ana.new_library("Team", "");
    let first = ana.save(&draft, ItemKind::Prompt, PRIVATE, "Write a letter.");
    // In «My library» it is kept, because from there the original can be improved.
    let mine = copy(&ana, &first.card.item, "personal", true);
    let origin = mine.meta.based_on.clone().unwrap();
    assert_eq!(
        (origin.library, origin.title),
        (id_of(&ana, &draft), PRIVATE.into())
    );
    let mine = retitle(&ana, &mine.card.item, "A difficult letter")
        .card
        .item;
    assert_eq!(copy(&ana, &mine, &ours, false).meta.based_on, None);
    assert!(
        copy(&ana, &mine, &draft, false).meta.based_on.is_some(),
        "it names that library"
    );
}

#[test]
fn what_is_public_is_still_named() {
    let world = World::new();
    let ana = world.person();
    let ours = world.shared_by(&ana, false);
    let greeting = at(&ours, ItemKind::Prompt, "greeting");
    let other = ana.new_library("Team", "");
    let mine = copy(&ana, &greeting, &other, true);
    let origin = mine.meta.based_on.unwrap();
    assert_eq!(
        (origin.library, origin.title),
        (id_of(&ana, &ours), "Greeting".into())
    );
}

#[test]
fn a_private_origin_is_not_sent_when_the_library_is_shared_later() {
    let world = World::new();
    let ana = world.person();
    let personal = id_of(&ana, "personal");
    let ours = ana.new_library("Team", "");
    let origin = |title: &str| {
        let item = ana.save(&ours, ItemKind::Prompt, title, "Text.").card.item;
        change(
            &ana,
            &item,
            |m| m.based_on = Some(from_library(&personal)),
            "Text.",
        );
    };
    origin("One");
    share_it(&world, &ana, &ours, vec![]).unwrap();
    // And what is written afterwards, by hand or by an AI.
    origin("Two");
    assert_eq!(sync(&ana, &ours, vec![]).sent, 1);
    let all = all_there(&world);
    assert!(all.contains("prompts/one.en.md") && all.contains("prompts/two.en.md"));
    for word in ["Juan", "juan", &personal] {
        assert!(!all.contains(word), "{word}: {all}");
    }
}

#[test]
fn a_version_does_not_tell_the_title_that_its_original_had_before() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    let private = |title: &str| {
        let text = format!("Write a letter. {title}");
        let first = ana.save(&ours, ItemKind::Prompt, PRIVATE, &text).card.item;
        let mine = copy(&ana, &first, &ours, true).card.item;
        let mine = retitle(&ana, &mine, title).card.item;
        (first, mine)
    };
    let said = |item: &ItemRef| {
        let origin = ana.item(item).meta.based_on;
        origin.map(|o| (o.title, o.path))
    };
    // One original is deleted before sharing, and another one gets another name when it is already shared.
    let (first, mine) = private("A difficult letter");
    ana.ask(DeleteItem { item: first }).unwrap();
    share_it(&world, &ana, &ours, vec![]).unwrap();
    assert_eq!(said(&mine), None);

    let (first, mine) = private("A hard letter");
    let first = retitle(&ana, &first, "Another letter").card.item;
    assert_eq!(sync(&ana, &ours, vec![]).sent, 2);
    assert_eq!(
        said(&mine),
        Some(("Another letter".into(), first.path.to_string()))
    );
    let all = all_there(&world);
    assert!(all.contains("prompts/a-hard-letter.en.md"), "{all}");
    assert!(!all.to_lowercase().contains("juan"), "{all}");

    // What was already sent stays as it is, and nothing goes again because of it.
    retitle(&ana, &first, "Last letter");
    assert_eq!(sync(&ana, &ours, vec![]).sent, 1);
}

/// What `CheckSharing` says of where the items come from.
fn told_of(who: &Person, library: &str) -> Vec<(String, Vec<String>)> {
    let library = library.to_owned();
    let check = who.ask(CheckSharing { library }).unwrap();
    assert!(check.blocked.is_empty());
    let said = check.to_look_at.into_iter();
    said.map(|b| {
        assert_eq!(b.allow_id, "", "it stops nothing");
        (b.finding.code, b.finding.values)
    })
    .collect()
}

#[test]
fn the_credit_of_somebody_else_is_not_lost_without_saying_it() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    let says = |title: &str, library: &str| {
        let item = ana.save(&ours, ItemKind::Prompt, title, "Text.").card.item;
        let mut origin = from_library(library);
        origin.author = "Bea".into();
        change(&ana, &item, |m| m.based_on = Some(origin), "Text.");
        item
    };
    let values = vec![PRIVATE.to_owned(), "Bea".to_owned()];
    // The original was of that same library, and nobody can put it back: who wrote it stays.
    let item = says("One", &id_of(&ana, &ours));
    let said = [("original_missing".to_owned(), values.clone())];
    assert_eq!(told_of(&ana, &ours), said);
    ana.ask(DeleteItem { item }).unwrap();
    // It is of a library that perhaps is only for some.
    let item = says("Two", "one-that-is-not-here");
    let said = [("credit_taken_out".to_owned(), values)];
    assert_eq!(told_of(&ana, &ours), said);

    share_it(&world, &ana, &ours, vec![]).unwrap();
    assert_eq!(ana.item(&item).meta.based_on, None);
    assert_eq!(told_of(&ana, &ours), []);
}

// The pretend site is a folder called `https:`, a name that Windows does not allow.
#[cfg(unix)]
#[test]
fn what_is_public_at_another_known_site_is_still_named() {
    let world = World::new();
    let ana = world.person();
    let ours = world.shared_by(&ana, false);
    let bea = world.person();
    let lib = bea.new_library("Lessons", "");
    bea.save(&lib, ItemKind::Prompt, "Lesson plan", "Plan a lesson.");
    let from = Repository::open(bea.dir.path().join("data/libraries").join(&lib)).unwrap();
    let head = from.head().unwrap().name().unwrap().to_owned();
    // Only at a site that somebody looks after is what can be read without a session of everybody. Another one can be of a
    // company.
    for (host, is_named) in [("gitlab.com", true), ("git.example.com", false)] {
        let there = world.site.path().join(format!("https:/{host}/bea/lib"));
        std::fs::create_dir_all(there.parent().unwrap()).unwrap();
        let site = Repository::init_bare(&there).unwrap();
        site.set_head(MAIN).unwrap();
        let mut remote = from.remote_anonymous(there.to_str().unwrap()).unwrap();
        remote.push(&[format!("{head}:{MAIN}")], None).unwrap();
        let join = JoinLibrary {
            url: format!("https://{host}/bea/lib"),
            site_is_known: true,
        };
        let theirs = ana.ask(join).unwrap().id;
        let plan = at(&theirs, ItemKind::Prompt, "lesson-plan");
        let mine = copy(&ana, &plan, &ours, true).meta.based_on;
        assert_eq!(mine.is_some(), is_named, "{host}");
        let library = theirs;
        ana.ask(RemoveLibrary { library }).unwrap();
    }
}

#[test]
fn what_others_say_of_their_items_is_not_touched() {
    let world = World::new();
    let (ana, ben, ours, his) = world.team();
    // Ana names a public library that Ben does not have.
    let shared = Library::open(&ana.dir.path().join("data/libraries").join(&ours)).unwrap();
    let path = at(&ours, ItemKind::Prompt, "greeting").path;
    shared
        .edit(&Writer::local("Ana"), Reason::Edited, |d| {
            let mut text = d.text(&path, library_core::Lang::En)?.unwrap();
            text.meta.based_on = Some(from_library("another-public-one"));
            d.put(&path, &text)
        })
        .unwrap();
    let site = Repository::open(shared.dir()).unwrap();
    let url = world.site.path().join(TEAM);
    let mut remote = site.remote_anonymous(url.to_str().unwrap()).unwrap();
    remote
        .push(&["refs/heads/main:refs/heads/main"], None)
        .unwrap();
    assert_eq!(sync(&ben, &his, vec![]).received, 1);
    assert_eq!(sync(&ben, &his, vec![]).sent, 0);
    assert!(all_there(&world).contains("another-public-one"));
}

#[test]
fn a_proposal_does_not_tell_where_the_item_comes_from() {
    let p = proposing();
    let team = p.bea.new_library("Team", "");
    let first = p
        .bea
        .save(&team, ItemKind::Prompt, PRIVATE, "Do this.")
        .card
        .item;
    let mine = copy(&p.bea, &first, "personal", true).card.item;
    let item = retitle(&p.bea, &mine, "A difficult letter").card.item;
    p.pulls(Reply::json(201, pull("open", "x")));
    let p = Proposing { item, ..p };
    p.propose("", vec![]).unwrap();
    let [branch] = p.branches().try_into().unwrap();
    let files = there(&p.world, "bea/team", &branch);
    let (path, text) = files.iter().find(|(p, _)| p.contains("letter")).unwrap();
    assert_eq!(path, "prompts/a-difficult-letter.en.md");
    assert!(
        !text.contains("based_on") && !text.contains("Juan"),
        "{text}"
    );
}

#[test]
fn a_key_taken_out_of_the_title_is_not_left_in_the_name() {
    let world = World::new();
    let ana = world.person();
    let ours = world.shared_by(&ana, false);
    let key = "sk-3f9a2c71b0de4586a7c1e2d3b4f50697";
    let item = ana
        .save(&ours, ItemKind::Prompt, &format!("Deepseek {key}"), "Text.")
        .card
        .item;
    assert!(!sync(&ana, &ours, vec![]).blocked.is_empty());
    let done = retitle(&ana, &item, "Deepseek").card.item;
    assert_eq!(done, at(&ours, ItemKind::Prompt, "deepseek"));
    let report = sync(&ana, &ours, vec![]);
    assert_eq!((report.blocked.len(), report.sent), (0, 1));
    assert!(!all_there(&world).contains("3f9a2c71b0de"));

    // Others already use it: from here on it keeps its name.
    assert_eq!(retitle(&ana, &done, "Another thing").card.item, done);
}

#[test]
fn an_item_with_another_name_is_the_same_one() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    let old = ana
        .save(&ours, ItemKind::Prompt, "Old name", "One.")
        .card
        .item;
    ana.rewrite(&old, "Two.");
    let favorite = true;
    ana.ask(SetFavorite {
        item: old.clone(),
        favorite,
    })
    .unwrap();
    let draft = CollectionDraft {
        id: None,
        library: ours.clone(),
        name: "Mine".into(),
        description: String::new(),
        items: vec![old.clone()],
        expected: None,
    };
    ana.ask(SaveCollection { draft }).unwrap();

    let new = retitle(&ana, &old, "New name").card;
    assert_eq!(new.item, at(&ours, ItemKind::Prompt, "new-name"));
    assert!(new.favorite);
    assert_eq!(
        ana.ask(ListCollections {}).unwrap()[0].items.as_slice(),
        std::slice::from_ref(&new.item)
    );
    let library = ours.clone();
    assert_eq!(ana.ask(ListDeleted { library }).unwrap(), []);

    // Its versions go on being its own, and one of before can come back.
    let versions = |item: &ItemRef| {
        ana.ask(ListVersions {
            item: item.clone(),
            lang: None,
        })
        .unwrap()
    };
    let all = versions(&new.item);
    let reasons: Vec<&str> = all.iter().map(|v| v.reason.as_str()).collect();
    assert_eq!(reasons, ["edited", "edited", "created"]);
    let first = RestoreVersion {
        item: new.item.clone(),
        lang: None,
        version: all[2].id.clone(),
    };
    let back = ana.ask(first).unwrap();
    assert_eq!((back.body.trim(), &back.card.item), ("One.", &new.item));

    // The old name is free, and whoever takes it does not get the past of another.
    let other = ana
        .save(&ours, ItemKind::Prompt, "Old name", "Mine.")
        .card
        .item;
    assert_eq!(other, old);
    assert_eq!(versions(&other).len(), 1);
    assert_eq!(versions(&new.item).len(), 4);

    // Deleted, it is there to come back with everything.
    ana.ask(DeleteItem {
        item: new.item.clone(),
    })
    .unwrap();
    let library = ours.clone();
    let gone = ana.ask(ListDeleted { library }).unwrap();
    assert_eq!(
        gone.iter().map(|d| &d.item).collect::<Vec<_>>(),
        [&new.item]
    );
    ana.ask(RestoreDeleted {
        item: new.item.clone(),
    })
    .unwrap();
    assert!(versions(&new.item).len() >= 4);
}

#[test]
fn a_name_stays_while_a_title_in_another_language_gives_it() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    let item = ana.save(&ours, ItemKind::Prompt, "Chat", "One.").card.item;
    let in_spanish = |title: &str, expected| {
        let save = SaveItem {
            library: ours.clone(),
            path: Some(item.path.clone()),
            draft: ItemDraft {
                lang: library_core::Lang::Es,
                meta: library_core::Meta::new(ItemKind::Prompt, title),
                body: "Uno.".into(),
            },
            expected,
        };
        let saved = ana.ask(SaveItemOrder { save }).unwrap();
        (saved.card.item, Some(saved.fingerprint))
    };
    let (same, first) = in_spanish("Chat", None);
    assert_eq!(same, item);
    assert_eq!(in_spanish("Charla", first).0, item);
    // Both languages go together to the new name.
    let new = retitle(&ana, &item, "Talk").card.item;
    assert_eq!(new, at(&ours, ItemKind::Prompt, "talk"));
    let detail = ana.item(&new);
    assert_eq!(detail.card.langs.len(), 2, "{detail:?}");
}

#[test]
fn a_skill_does_not_leave_with_the_name_of_an_old_title() {
    let world = World::new();
    let ana = world.person();
    let ours = world.shared_by(&ana, false);
    let text = "Write the letter.";
    let skill = ana
        .save("personal", ItemKind::Skill, PRIVATE, text)
        .card
        .item;
    assert_eq!(
        copy(&ana, &skill, &ours, false).card.item.path.slug,
        skill.path.slug
    );
    let same = retitle(&ana, &skill, "Difficult letters").card.item;
    assert_eq!(
        same, skill,
        "in «My library» others may call it by its name"
    );
    let copied = copy(&ana, &skill, &ours, false);
    assert_eq!(copied.card.item.path.slug, "difficult-letters");
    assert_eq!(copied.meta.name.as_deref(), Some("difficult-letters"));

    // In the library where it goes, the name also changes with the title until it is sent.
    let last = retitle(&ana, &copied.card.item, "Letters");
    assert_eq!(last.card.item.path.slug, "letters");
    assert_eq!(last.meta.name.as_deref(), Some("letters"));
}
