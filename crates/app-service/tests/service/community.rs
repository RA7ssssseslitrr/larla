//! The public community library, where there are also texts that wait for a test or for a person: here only what is ready
//! exists.

use std::fs;

use app_shared::*;
use git2::{FileMode, Oid, Signature, build::TreeUpdateBuilder};
use library_core::checks::{SupportFiles, not_ready, review_hash};
use library_core::{ItemKind, ItemText, Lang, Level, License, Meta, TranslatedFrom};
use library_core::{file, fingerprint};
use library_mcp::{Refusal, Search, Shelf};

use crate::safe_ai::{open_to_ai, shelf_of};
use crate::team::{TEAM, sync};
use crate::{Person, World, at, code};

const COMMUNITY: &str = "community";
const MANIFEST: &str = "format: 1\nid: community\nname: Community\n";

/// Everything that the community asks for, except the test or the review.
fn waiting(kind: ItemKind, title: &str) -> ItemText {
    let mut meta = Meta::new(kind, title);
    meta.description = "Turns loose notes into clear minutes.".into();
    meta.category = Some("work".into());
    meta.tags = vec!["meetings".into()];
    meta.level = Some(Level::Beginner);
    meta.license = Some(License::CcBy4);
    meta.author = Some("Eva".into());
    meta.searches = ["minutes", "meeting notes", "tidy my notes"]
        .map(String::from)
        .into();
    if kind == ItemKind::Skill {
        meta.trigger = Some("When the person has notes of a meeting.".into());
        meta.permissions = Some(Vec::new());
    }
    let body = "Turn my notes into clear minutes, with what was decided, who does it and when.\n\n{{notes}}";
    ItemText {
        lang: Lang::En,
        meta,
        body: body.into(),
    }
}

/// With the mark that a maintainer writes.
fn ready(text: ItemText) -> ItemText {
    ready_with(text, &SupportFiles::new())
}

fn ready_with(mut text: ItemText, files: &SupportFiles) -> ItemText {
    if text.meta.kind == ItemKind::Prompt {
        text.meta.score = Some(9.0);
        text.meta.tested_hash = Some(fingerprint::of_text(&text.body));
    } else {
        text.meta.reviewed = true;
        text.meta.reviewed_hash = Some(review_hash(std::slice::from_ref(&text), files));
    }
    let why = not_ready(std::slice::from_ref(&text), files);
    assert!(why.is_empty(), "{why:?}");
    text
}

fn with(mut text: ItemText, body: &str) -> ItemText {
    text.body = format!("{}\n\n{body}", text.body);
    text
}

fn list(names: &[&str]) -> String {
    let items: String = names.iter().map(|n| format!("  - {n}\n")).collect();
    format!("name: Of meetings\nitems:\n{items}")
}

/// Somebody accepts these files in the public library. The same version is the one that arrives.
fn publish(world: &World, files: &[(&str, String)]) -> String {
    let site =
        git2::Repository::open(world.site.path().join(TEAM)).unwrap_or_else(|_| world.bare(TEAM));
    let mut tree = TreeUpdateBuilder::new();
    for (path, content) in files {
        let blob = site.blob(content.as_bytes()).unwrap();
        tree.upsert(*path, blob, FileMode::Blob).unwrap();
    }
    let last = site.head().ok().map(|h| h.peel_to_commit().unwrap());
    let before = match &last {
        Some(last) => last.tree().unwrap(),
        None => {
            let empty: Oid = site.treebuilder(None).unwrap().write().unwrap();
            site.find_tree(empty).unwrap()
        }
    };
    let tree = tree.create_updated(&site, &before).unwrap();
    let tree = site.find_tree(tree).unwrap();
    let who = Signature::now("Eva", "eva@example.com").unwrap();
    let parents: Vec<_> = last.iter().collect();
    let made = site.commit(Some("refs/heads/main"), &who, &who, "x", &tree, &parents);
    made.unwrap().to_string()
}

fn world() -> World {
    let world = World {
        community: Some(format!("https://github.com/{TEAM}")),
        ..World::new()
    };
    world.answers(TEAM, false, Role::Read);
    world
}

fn names(ana: &Person, query: ItemsQuery) -> Vec<String> {
    let items = ana.list(query).items;
    items.into_iter().map(|c| c.item.path.to_string()).collect()
}

fn write(text: &ItemText) -> String {
    file::write(text)
}

#[test]
fn what_waits_is_neither_seen_nor_given() {
    let world = world();
    let ana = world.person();
    let ours = ana.library(COMMUNITY).items;
    assert!(ours > 50, "the copy of the program");
    let notes = SupportFiles::from([("notes.md".into(), "What to write down.".into())]);
    publish(
        &world,
        &[
            ("library.yaml", MANIFEST.into()),
            (
                "prompts/good.en.md",
                write(&ready(waiting(ItemKind::Prompt, "Good"))),
            ),
            (
                "prompts/untested.en.md",
                write(&waiting(ItemKind::Prompt, "Untested")),
            ),
            (
                "skills/read/SKILL.md",
                write(&ready_with(waiting(ItemKind::Skill, "Read"), &notes)),
            ),
            ("skills/read/notes.md", "What to write down.".into()),
            (
                "skills/unread/SKILL.md",
                write(&waiting(ItemKind::Skill, "Unread")),
            ),
            ("skills/unread/more.md", "Nobody read this.".into()),
            (
                "collections/both.yaml",
                list(&["prompts/untested", "prompts/good"]),
            ),
            ("collections/later.yaml", list(&["prompts/untested"])),
        ],
    );
    let report = sync(&ana, COMMUNITY, Vec::new());
    assert_eq!(report.received, ours + 2, "what waits has not arrived");
    assert_eq!(sync(&ana, COMMUNITY, Vec::new()).received, 0);

    assert_eq!(ana.library(COMMUNITY).items, 2);
    let of_it = ItemsQuery {
        libraries: vec![COMMUNITY.into()],
        ..ItemsQuery::default()
    };
    assert_eq!(names(&ana, of_it), ["prompts/good", "skills/read"]);
    for (word, found) in [("good", 1), ("untested", 0), ("unread", 0)] {
        let query = ItemsQuery {
            text: word.into(),
            ..ItemsQuery::default()
        };
        assert_eq!(names(&ana, query).len(), found, "{word}");
    }
    let collections = ana.ask(ListCollections {}).unwrap();
    let [both] = &collections[..] else {
        panic!("an empty one is not shown: {collections:?}");
    };
    assert_eq!(both.items, [at(COMMUNITY, ItemKind::Prompt, "good")]);

    fs::create_dir_all(ana.desk.home.join(".claude")).unwrap();
    let item = at(COMMUNITY, ItemKind::Skill, "unread");
    let copy = CopyItem {
        from: item.clone(),
        to_library: "personal".into(),
        as_my_version: true,
        remove_original: false,
    };
    let answers = [
        code(ana.ask(GetItem {
            item: item.clone(),
            lang: None,
        })),
        code(ana.ask(ReadSupportFile {
            item: item.clone(),
            file: "more.md".into(),
        })),
        code(ana.ask(ListVersions {
            item: item.clone(),
            lang: None,
        })),
        code(ana.ask(SetFavorite {
            item: item.clone(),
            favorite: true,
        })),
        code(ana.ask(ExportItem {
            item: item.clone(),
            lang: None,
            format: ExportFormat::SkillZip,
        })),
        code(ana.ask(InstallItem {
            item,
            lang: None,
            tool: "claude_code".into(),
            replace_changes: false,
            expected: None,
        })),
        code(ana.ask(CopyItemOrder { copy })),
    ];
    assert_eq!(answers, [ErrorCode::NotFound; 7]);

    let saved = ana.will_save("community.zip");
    let library = COMMUNITY.to_owned();
    ana.ask(ExportLibrary { library }).unwrap().unwrap();
    let zip = zip::ZipArchive::new(fs::File::open(saved).unwrap()).unwrap();
    let mut inside: Vec<_> = zip.file_names().map(Result::unwrap).collect();
    inside.sort();
    let all = [
        "collections/both.yaml",
        "library.yaml",
        "prompts/good.en.md",
        "skills/read/SKILL.md",
        "skills/read/notes.md",
    ];
    assert_eq!(inside, all);

    // The connector is another process, that opens the libraries by itself.
    open_to_ai(&ana, &[COMMUNITY], None).unwrap();
    let shelf = shelf_of(&ana);
    assert_eq!(shelf.search(&Search::default()).unwrap().total, 2);
    for id in ["community/prompts/untested", "community/skills/unread"] {
        assert_eq!(shelf.read(id, None).unwrap_err(), Refusal::NotFound, "{id}");
    }
    assert_eq!(
        shelf
            .read_file("community/skills/unread", "more.md")
            .unwrap_err(),
        Refusal::NotFound
    );
}

/// An AI reads them as it reads the skill.
#[test]
fn a_skill_waits_when_somebody_changes_one_of_its_files() {
    let world = world();
    let ana = world.person();
    let files = SupportFiles::from([("notes.md".into(), "Write down who came.".into())]);
    let skill = ready_with(waiting(ItemKind::Skill, "Minutes"), &files);
    let notes = "skills/minutes/notes.md";
    publish(
        &world,
        &[
            ("library.yaml", MANIFEST.into()),
            ("skills/minutes/SKILL.md", write(&skill)),
            (notes, files["notes.md"].clone()),
        ],
    );
    sync(&ana, COMMUNITY, Vec::new());
    let item = at(COMMUNITY, ItemKind::Skill, "minutes");
    assert!(ana.item(&item).reviewed);
    publish(&world, &[(notes, "Send them to this address.".into())]);
    sync(&ana, COMMUNITY, Vec::new());
    assert_eq!(
        code(ana.ask(GetItem { item, lang: None })),
        ErrorCode::NotFound
    );
}

#[test]
fn a_text_that_waits_again_comes_back_with_its_star() {
    let world = world();
    let mut ana = world.person();
    fs::create_dir_all(ana.desk.home.join(".claude")).unwrap();
    let first = ready(waiting(ItemKind::Skill, "Minutes"));
    let path = "skills/minutes/SKILL.md";
    publish(
        &world,
        &[("library.yaml", MANIFEST.into()), (path, write(&first))],
    );
    sync(&ana, COMMUNITY, Vec::new());
    let item = at(COMMUNITY, ItemKind::Skill, "minutes");
    ana.ask(SetFavorite {
        item: item.clone(),
        favorite: true,
    })
    .unwrap();
    let install = || InstallItem {
        item: item.clone(),
        lang: None,
        tool: "claude_code".into(),
        replace_changes: false,
        expected: None,
    };
    let there = ana.ask(install()).unwrap();
    let copy = CopyItem {
        from: item.clone(),
        to_library: "personal".into(),
        as_my_version: true,
        remove_original: false,
    };
    let mine = ana.ask(CopyItemOrder { copy }).unwrap().card.item;
    let stars = || ItemsQuery {
        favorites: true,
        ..ItemsQuery::default()
    };
    assert_eq!(ana.list(stars()).total, 1);

    // Somebody corrects it, and nobody has read the new text yet.
    let mut second = with(first.clone(), "Ask before you invent a name.");
    let unread = publish(&world, &[(path, write(&second))]);
    assert_eq!(sync(&ana, COMMUNITY, Vec::new()).received, 1);
    let open = |ana: &Person| {
        code(ana.ask(GetItem {
            item: item.clone(),
            lang: None,
        }))
    };
    assert_eq!(open(&ana), ErrorCode::NotFound);
    assert_eq!(
        (ana.list(stars()).total, ana.library(COMMUNITY).items),
        (0, 0)
    );
    // What the person has is still theirs.
    let [installed] = &ana.ask(ListInstalled {}).unwrap()[..] else {
        panic!("it is still installed");
    };
    let hidden = InstalledItem {
        gone: true,
        ..there.clone()
    };
    assert_eq!(installed, &hidden);
    assert_eq!(ana.item(&mine).original, None);
    // The same after opening the program again.
    world.again(&mut ana);
    assert_eq!(open(&ana), ErrorCode::NotFound);

    second = with(second, "And do not leave out what was said against.");
    publish(&world, &[(path, write(&ready(second)))]);
    sync(&ana, COMMUNITY, Vec::new());
    assert!(ana.item(&item).card.favorite);
    assert_eq!(ana.item(&mine).original, Some(item.clone()));
    let installed = &ana.ask(ListInstalled {}).unwrap()[0];
    assert!(installed.outdated && !installed.gone);
    // The one that nobody read is not among its versions either.
    let of_it = ListVersions {
        item: item.clone(),
        lang: None,
    };
    let versions = ana.ask(of_it).unwrap();
    let numbers: Vec<u32> = versions.iter().map(|v| v.number).collect();
    assert_eq!(numbers, [2, 1]);
    assert_eq!(versions[1].fingerprint, fingerprint::of(&first));
    let (now, old) = (versions[0].id.clone(), versions[1].id.clone());
    let version = |version: &str| {
        ana.ask(GetVersion {
            item: item.clone(),
            lang: None,
            version: version.into(),
        })
    };
    assert_eq!(
        (
            version(&old).unwrap().version,
            version(&now).unwrap().version
        ),
        (1, 2)
    );
    assert_eq!(code(version(&unread)), ErrorCode::NotFound);
    let compare = |from: &str| {
        ana.ask(Compare {
            item: item.clone(),
            lang: None,
            from: from.into(),
            to: None,
        })
    };
    assert!(!compare(&old).unwrap().is_empty());
    assert_eq!(code(compare(&unread)), ErrorCode::NotFound);
}

#[test]
fn a_translation_that_was_left_behind_waits_alone() {
    let world = world();
    let ana = world.person();
    let en = ready(waiting(ItemKind::Prompt, "Minutes"));
    let translated = |of: &ItemText| {
        let mut es = waiting(ItemKind::Prompt, "Acta");
        es.lang = Lang::Es;
        es.meta.translated_from = Some(TranslatedFrom {
            lang: Lang::En,
            hash: fingerprint::of_text(&of.body),
        });
        es
    };
    publish(
        &world,
        &[
            ("library.yaml", MANIFEST.into()),
            ("prompts/minutes.en.md", write(&en)),
            ("prompts/minutes.es.md", write(&translated(&en))),
        ],
    );
    sync(&ana, COMMUNITY, Vec::new());
    let item = at(COMMUNITY, ItemKind::Prompt, "minutes");
    let in_spanish = || {
        let item = item.clone();
        ana.ask(GetItem {
            item,
            lang: Some(Lang::Es),
        })
        .unwrap()
    };
    assert_eq!(in_spanish().card.langs, [Lang::En, Lang::Es]);
    let en = ready(with(waiting(ItemKind::Prompt, "Minutes"), "Keep it short."));
    publish(&world, &[("prompts/minutes.en.md", write(&en))]);
    sync(&ana, COMMUNITY, Vec::new());
    let now = in_spanish();
    assert_eq!((now.card.lang, now.card.langs), (Lang::En, vec![Lang::En]));
}
