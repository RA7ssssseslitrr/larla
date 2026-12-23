//! The list of libraries, collections and what is remembered between one day and the next.

use app_shared::*;
use library_core::{ItemKind, Lang};

use crate::{World, at, code};

fn draft(name: &str) -> LibraryDraft {
    LibraryDraft {
        name: name.into(),
        description: "For work".into(),
        color: "#336699".into(),
    }
}

#[test]
fn make_rename_and_take_away() {
    let world = World::new();
    let mut ana = world.person();
    let made = ana
        .ask(CreateLibrary {
            draft: draft(" Work "),
        })
        .unwrap();
    assert_eq!(
        (made.name.as_str(), made.kind, made.trusted),
        ("Work", LibraryKind::Local, true)
    );
    let item = ana
        .save(&made.id, ItemKind::Guide, "How we answer", "Like this.")
        .card
        .item;
    ana.ask(SetFavorite {
        item,
        favorite: true,
    })
    .unwrap();
    ana.ask(UpdateLibrary {
        library: made.id.clone(),
        draft: draft("Office"),
    })
    .unwrap();
    world.again(&mut ana);
    assert_eq!(
        (
            ana.library(&made.id).name.as_str(),
            ana.library(&made.id).items
        ),
        ("Office", 1)
    );

    for bad in [
        draft(""),
        draft(&"x".repeat(101)),
        LibraryDraft {
            color: "red; }".into(),
            ..draft("x")
        },
    ] {
        assert_eq!(
            code(ana.ask(CreateLibrary { draft: bad })),
            ErrorCode::Invalid
        );
    }
    for fixed in ["personal", "community"] {
        assert_eq!(
            code(ana.ask(RemoveLibrary {
                library: fixed.into()
            })),
            ErrorCode::NotAllowed
        );
    }
    ana.ask(RemoveLibrary {
        library: made.id.clone(),
    })
    .unwrap();
    assert_eq!(ana.ask(ListLibraries {}).unwrap().len(), 2);
    assert!(
        ana.list(ItemsQuery {
            favorites: true,
            ..ItemsQuery::default()
        })
        .items
        .is_empty()
    );
    let trash = ana.desk.home.join("trash/0/guides/how-we-answer.en.md");
    assert!(trash.exists(), "it can be brought back from the trash");
}

#[test]
fn collections_join_items_of_several_libraries_only_where_it_makes_sense() {
    let world = World::new();
    let ana = world.person();
    let one = ana.save("personal", ItemKind::Prompt, "One", "x").card.item;
    let two = ana.save("personal", ItemKind::Prompt, "Two", "y").card.item;
    let new = |id: Option<String>, items: Vec<ItemRef>| CollectionDraft {
        id,
        library: "personal".into(),
        name: "Mondays".into(),
        description: String::new(),
        items,
        expected: None,
    };
    let made = ana
        .ask(SaveCollection {
            draft: new(None, vec![two.clone(), one.clone()]),
        })
        .unwrap();
    assert_eq!(made.items, [two.clone(), one.clone()]);
    // The order is the one that the person chose.
    let query = ItemsQuery {
        collection: Some(made.id.clone()),
        ..ItemsQuery::default()
    };
    let titles: Vec<String> = ana.list(query).items.into_iter().map(|c| c.title).collect();
    assert_eq!(titles, ["Two", "One"]);
    let changed = ana
        .ask(SaveCollection {
            draft: new(Some(made.id.clone()), vec![one]),
        })
        .unwrap();
    assert_eq!((&changed.id, changed.items.len()), (&made.id, 1));
    ana.ask(DeleteItem {
        item: at("personal", ItemKind::Prompt, "one"),
    })
    .unwrap();
    assert!(
        ana.ask(ListCollections {})
            .unwrap()
            .iter()
            .find(|c| c.id == changed.id)
            .unwrap()
            .items
            .is_empty()
    );
    let delete = |id: &str, seen: &str| {
        ana.ask(DeleteCollection {
            id: id.into(),
            expected: Some(seen.into()),
        })
    };
    // What the person had in front is not what there is now.
    assert_eq!(
        code(delete(&changed.id, &made.fingerprint)),
        ErrorCode::ChangedMeanwhile
    );
    delete(&changed.id, &changed.fingerprint).unwrap();
    assert_eq!(
        code(delete(&changed.id, &changed.fingerprint)),
        ErrorCode::NotFound
    );
    assert_eq!(code(delete("../../x", "")), ErrorCode::NotFound);
}

fn a_theme() -> Theme {
    let palette = Palette {
        ground: "#ffffff".into(),
        surface: "#ffffff".into(),
        raised: "#ffffff".into(),
        line: "#cccccc".into(),
        text: "#111111".into(),
        muted: "#555555".into(),
        accent: "#0055aa".into(),
        on_accent: "#ffffff".into(),
        good: "#007700".into(),
        warn: "#885500".into(),
        bad: "#aa0000".into(),
    };
    Theme {
        id: "mine".into(),
        name: "Mine".into(),
        light: palette.clone(),
        dark: palette,
    }
}

#[test]
fn settings_survive_a_damaged_file_and_strange_values() {
    let world = World::new();
    let mut ana = world.person();
    *ana.desk.language.lock().unwrap() = Some("pt_PT.UTF-8".into());
    assert_eq!(
        ana.ask(AppInfoOrder {}).unwrap().system_language,
        Lang::PtBr
    );
    let mut settings = ana.ask(GetSettings {}).unwrap();
    settings.author_name = "Ana".into();
    settings.look.text_size = 9999;
    settings.look.accent = Some("url(https://x.example)".into());
    let long = "a".repeat(1_000_000);
    settings.look.theme = long.clone();
    settings.look.background.name = long.clone();
    settings.layout.hidden_kinds = vec![ItemKind::Guide; 100_000];
    settings.shortcuts.search = long.clone();
    settings.ai.libraries = vec!["personal".into(); 100_000];
    settings.privacy.sync_every_minutes = u16::MAX;
    let mut theme = Theme {
        id: "mine".into(),
        name: "Ni\u{202E}ght".into(),
        ..a_theme()
    };
    settings.look.custom_themes.push(theme.clone());
    theme.name = long;
    settings.look.custom_themes.push(theme);
    let kept = ana.ask(SaveSettings { settings }).unwrap();
    assert!(serde_json::to_string(&kept).unwrap().len() < 5_000);
    assert_eq!(kept.look.theme, "default");
    assert_eq!(kept.look.custom_themes.len(), 1);
    assert_eq!(kept.look.custom_themes[0].name, "Night");
    assert_eq!(kept.shortcuts, Shortcuts::default());
    assert_eq!(kept.layout.hidden_kinds, [ItemKind::Guide]);
    assert_eq!(kept.ai.libraries, ["personal"]);
    assert!(kept.look.text_size <= 160);
    assert_ne!(kept.look.accent.as_deref(), Some("url(https://x.example)"));
    world.again(&mut ana);
    assert_eq!(ana.ask(GetSettings {}).unwrap(), kept);
    assert_eq!(
        ana.save("personal", ItemKind::Prompt, "One", "x")
            .meta
            .author
            .as_deref(),
        Some("Ana")
    );

    let file = ana.dir.path().join("data/settings.json");
    std::fs::write(&file, "{ broken").unwrap();
    world.again(&mut ana);
    // Nobody knows any more if the person wanted to work without internet, so it is on until they say.
    let mut usual = Settings::default();
    usual.privacy.offline = true;
    assert_eq!(ana.ask(GetSettings {}).unwrap(), usual);
    assert!(ana.dir.path().join("data/settings.json.damaged").exists());
    assert_eq!(
        ana.titles("personal"),
        ["One"],
        "the libraries do not depend on it"
    );
}

#[test]
fn links_that_a_browser_should_not_open() {
    let world = World::new();
    let ana = world.person();
    ana.ask(OpenLink {
        url: "https://example.com/a?b=1".into(),
    })
    .unwrap();
    for bad in [
        "javascript:alert(1)",
        "file:///etc/passwd",
        "ms-settings:",
        "\\\\server\\share",
        "",
        "https://",
    ] {
        assert_eq!(
            code(ana.ask(OpenLink { url: bad.into() })),
            ErrorCode::BadAddress,
            "{bad}"
        );
    }
    assert_eq!(
        *ana.desk.opened.lock().unwrap(),
        ["https://example.com/a?b=1"]
    );
}

#[test]
fn what_cannot_be_used_in_the_folder_of_a_library_is_told() {
    let world = World::new();
    let ana = world.person();
    let id = ana.new_library("Work", "");
    ana.save(&id, ItemKind::Prompt, "First", "one");
    let problems = || {
        let order = LibraryProblems {
            library: id.clone(),
        };
        ana.ask(order).unwrap()
    };
    assert_eq!(problems(), []);

    let folder = ana.dir.path().join("data/libraries").join(&id);
    std::fs::write(folder.join("prompts/photo.png"), [0u8, 159, 146]).unwrap();
    std::fs::write(folder.join("prompts/second.en.md"), [0xff, 0xfe, 0x41]).unwrap();
    // The folder is looked at again when the window comes back.
    ana.service.notice_changes();
    let told = problems();
    let told: Vec<_> = told.iter().map(|f| (&*f.path, &*f.reason)).collect();
    assert_eq!(
        told,
        [
            ("prompts/photo.png", "not_known"),
            ("prompts/second.en.md", "not_text")
        ]
    );
    assert_eq!(ana.titles(&id), ["First"]);

    // Taking it out of the folder is told too, although no text changes.
    std::fs::remove_file(folder.join("prompts/photo.png")).unwrap();
    ana.desk.changed.lock().unwrap().clear();
    ana.service.notice_changes();
    let changed = ana.desk.changed.lock().unwrap().clone();
    assert_eq!(changed, [Changed::Library { id: id.clone() }]);
    assert_eq!(problems().len(), 1);

    // It opens that folder, and not the one where all the libraries are.
    ana.ask(ShowInFolder {
        library: id.clone(),
        item: None,
    })
    .unwrap();
    let shown = ana.desk.revealed.lock().unwrap().clone();
    assert_eq!(shown, [folder.join("library.yaml")]);
}
