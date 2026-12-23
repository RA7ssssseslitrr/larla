//! Bringing texts from files and folders: nothing is lost on the way, and what does not come is said.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use app_shared::*;
use library_core::{ItemKind, Lang, Level, License, Meta, Permission, PermissionId};

use crate::{Person, World};

const MINE: &str = "personal";

/// A folder with these files.
fn folder(p: &Person, files: &[(&str, &[u8])]) -> PathBuf {
    let dir = p.dir.path().join("notes");
    let _ = fs::remove_dir_all(&dir);
    for (name, content) in files {
        let file = dir.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, content).unwrap();
    }
    dir
}

fn look(p: &Person, from: ImportFrom) -> ImportPreview {
    let library = MINE.into();
    let seen = p.ask(ImportPreviewOrder { from, library });
    seen.unwrap().unwrap()
}

fn look_in(p: &Person, files: &[(&str, &[u8])]) -> ImportPreview {
    p.will_pick(&[&folder(p, files)]);
    look(p, ImportFrom::Folder)
}

fn bring(p: &Person, seen: ImportPreview) -> Vec<ItemRef> {
    let choice = ImportChoice {
        preview: seen.id,
        entries: seen.entries.iter().map(|e| e.index).collect(),
        library: MINE.into(),
    };
    p.ask(ImportConfirm { choice }).unwrap()
}

/// Each file with what is said of it.
fn left_out(seen: &ImportPreview) -> BTreeMap<&str, &str> {
    let said = seen.skipped.iter();
    said.map(|s| (s.path.as_str(), s.reason.as_str())).collect()
}

#[test]
fn a_text_saved_as_a_file_comes_back_as_it_was() {
    let world = World::new();
    let (ana, ben) = (world.person(), world.person());
    let drafts: Vec<ItemDraft> = ItemKind::ALL
        .iter()
        .map(|kind| {
            let mut meta = Meta::new(*kind, format!("Announce the cake ({kind})"));
            meta.description = "A message for the shop window.".into();
            meta.category = Some("marketing".into());
            meta.tags = vec!["cakes".into(), "messages".into()];
            meta.level = Some(Level::Beginner);
            meta.license = Some(License::CcBy4);
            meta.author = Some("Ana".into());
            meta.link = matches!(kind, ItemKind::Plugin | ItemKind::Flow)
                .then(|| "https://example.com/cakes".into());
            meta.trigger =
                (*kind == ItemKind::Skill).then(|| "When somebody asks for a cake.".into());
            meta.permissions = kind.declares_permissions().then(|| {
                vec![Permission {
                    id: PermissionId::ReadFiles,
                    purpose: "To read the orders.".into(),
                    sites: Vec::new(),
                }]
            });
            ItemDraft {
                lang: Lang::Es,
                meta,
                body: "# Otra cosa\n\nEscribe un mensaje.\n\n## Cómo usarlo\n\nPégalo.".into(),
            }
        })
        .collect();
    let mut files = Vec::new();
    for draft in &drafts {
        let save = SaveItem {
            library: MINE.into(),
            path: None,
            draft: draft.clone(),
            expected: None,
        };
        let item = ana.ask(SaveItemOrder { save }).unwrap().card.item;
        // Once with the name that the program gives, and once with another one.
        for name in [format!("{}.es.md", item.path.slug), "cake.md".into()] {
            let path = ana.will_save(&format!("out/{}/{name}", item.path.kind));
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let (lang, format) = (None, ExportFormat::Markdown);
            let item = item.clone();
            ana.ask(ExportItem { item, lang, format }).unwrap().unwrap();
            files.push((path, draft));
        }
    }
    let same = |found: &ItemDraft, draft: &ItemDraft| {
        let mut found = found.clone();
        // A skill says its own name and language in the file.
        found.meta.name.clone_from(&draft.meta.name);
        found.meta.lang.clone_from(&draft.meta.lang);
        assert_eq!(found, *draft);
    };
    for (path, draft) in &files {
        ben.will_pick(&[path]);
        let seen = look(&ben, ImportFrom::Files);
        same(&seen.entries[0].draft, draft);
        let item = ben.item(&bring(&ben, seen)[0]);
        assert_eq!(
            (&item.meta.title, item.meta.kind),
            (&draft.meta.title, draft.meta.kind)
        );
    }
    // The same from a folder.
    ben.will_pick(&[&ana.dir.path().join("out")]);
    let seen = look(&ben, ImportFrom::Folder);
    assert_eq!(seen.entries.len(), files.len());
    for entry in &seen.entries {
        let draft = drafts
            .iter()
            .find(|d| d.meta.title == entry.draft.meta.title);
        same(&entry.draft, draft.unwrap());
    }
}

#[test]
fn a_note_keeps_what_its_header_says() {
    let world = World::new();
    let ana = world.person();
    let seen = look_in(
        &ana,
        &[
            (
                "obsidian.md",
                b"---\ntitle: Carta a los Reyes\ntags: [navidad, familia]\nauthor: Ana\nlicense: MIT\n---\n\nQueridos Reyes.",
            ),
            ("turnos.md", b"---\ntags: trabajo\ndescription: Lo que hace esta nota.\ntitle: Turnos\n---\n\nOrdena los turnos."),
            ("sin-titulo.md", b"---\nauthor: Ben\n---\n\nHola."),
        ],
    );
    let of = |source: &str| {
        let entry = seen.entries.iter().find(|e| e.source == source);
        entry.unwrap().draft.meta.clone()
    };
    let letter = of("obsidian.md");
    assert_eq!(
        (letter.title.as_str(), letter.kind),
        ("Carta a los Reyes", ItemKind::Prompt)
    );
    assert_eq!(letter.tags, ["navidad", "familia"]);
    assert_eq!(
        (letter.author.as_deref(), letter.license),
        (Some("Ana"), Some(License::Mit))
    );
    let shifts = of("turnos.md");
    assert_eq!(
        (shifts.title.as_str(), shifts.description.as_str()),
        ("Turnos", "Lo que hace esta nota.")
    );
    assert_eq!(shifts.tags, ["trabajo"]);
    let nameless = of("sin-titulo.md");
    assert_eq!(
        (nameless.title.as_str(), nameless.author.as_deref()),
        ("Sin titulo", Some("Ben"))
    );
}

#[test]
fn of_every_file_of_a_folder_something_is_said() {
    let world = World::new();
    let ana = world.person();
    let files: &[(&str, &[u8])] = &[
        ("one.md", b"Write a letter."),
        ("Support.md", b"Help this client."),
        ("dist/two.md", b"Write another letter."),
        (".notes/three.txt", b"And another one."),
        ("target/four.md", b"Write to these clients."),
        (
            "rule.mdc",
            b"---\ndescription: How we write.\nglobs: '*'\n---\nWrite short sentences.",
        ),
        ("list.csv", b"a,b"),
        ("prompts.json", b"[]"),
        ("photo.png", b"\x89PNG"),
        ("LICENSE", b"MIT License"),
        ("empty.md", b" \n"),
        ("old.txt", b"Escribe una canci\xf3n."),
        (
            "skill/SKILL.md",
            b"---\nname: tidy\ndescription: Tidies.\n---\nTidy up.",
        ),
        ("skill/how.csv", b"a,b"),
        // Without its text, nobody brings what goes with it.
        ("lost/SKILL.md", b"---\nname: lost\n---\nEn Espa\xf1a."),
        ("lost/prices.csv", b"a,b"),
    ];
    let seen = look_in(&ana, files);
    let mut sources: Vec<&str> = seen.entries.iter().map(|e| e.source.as_str()).collect();
    sources.sort_unstable();
    assert_eq!(sources, ["one.md", "rule.mdc", "skill/SKILL.md"]);
    let said = [
        (".notes/three.txt", "not_used"),
        ("LICENSE", "code_file"),
        ("Support.md", "not_used"),
        ("dist/two.md", "not_used"),
        ("empty.md", "empty"),
        ("list.csv", "code_file"),
        ("lost/SKILL.md", "not_text"),
        ("lost/prices.csv", "not_used"),
        ("old.txt", "not_text"),
        ("photo.png", "code_file"),
        ("prompts.json", "code_file"),
        ("target/", "not_used"),
    ];
    assert_eq!(left_out(&seen), BTreeMap::from(said));
    // Whoever wants one of them chooses it by itself.
    let dir = ana.dir.path().join("notes");
    ana.will_pick(&[&dir.join("Support.md"), &dir.join("empty.md")]);
    let seen = look(&ana, ImportFrom::Files);
    assert_eq!(seen.entries[0].source, "Support.md");
    assert_eq!(left_out(&seen), BTreeMap::from([("empty.md", "empty")]));

    let seen = look_in(
        &ana,
        &[
            ("library.yaml", b"format: 1\nid: abc\nname: Mine\n"),
            (
                "prompts/a.en.md",
                b"---\ntype: prompt\ntitle: A\n---\nText.",
            ),
            ("my notes.md", b"Text."),
            (
                "skills/s/SKILL.md",
                b"---\ntype: skill\ntitle: S: two\n---\nText.",
            ),
            ("skills/s/data/prices.csv", b"a,b"),
        ],
    );
    let said = [
        ("my notes.md", "not_known"),
        ("skills/s/SKILL.md", "unreadable"),
        ("skills/s/data/prices.csv", "not_used"),
    ];
    assert_eq!(left_out(&seen), BTreeMap::from(said));
}

#[test]
fn the_old_notepad_and_short_texts() {
    let world = World::new();
    let ana = world.person();
    *ana.desk.language.lock().unwrap() = Some("es".into());
    let text = "Escribe una canción: 日本";
    let utf16 = |mark: [u8; 2], bytes: fn(u16) -> [u8; 2]| -> Vec<u8> {
        mark.into_iter()
            .chain(text.encode_utf16().flat_map(bytes))
            .collect()
    };
    let (little, big) = (
        utf16([0xff, 0xfe], u16::to_le_bytes),
        utf16([0xfe, 0xff], u16::to_be_bytes),
    );
    let seen = look_in(
        &ana,
        &[
            ("little.txt", &little),
            ("big.txt", &big),
            ("precio.md", "Precio: {{precio}}".as_bytes()),
            ("preco.pt-BR.md", b"{{valor}}"),
            ("english.md", b"Write the letter for the client."),
            ("cut.txt", b"\xff\xfe\x00\xd8"),
        ],
    );
    let of = |source: &str| {
        let entry = seen.entries.iter().find(|e| e.source == source);
        let draft = entry.unwrap().draft.clone();
        (draft.body, draft.lang)
    };
    assert_eq!(of("little.txt"), (text.into(), Lang::Es));
    assert_eq!(of("big.txt"), (text.into(), Lang::Es));
    // It has no word that says its language: the one of the person.
    assert_eq!(of("precio.md").1, Lang::Es);
    assert_eq!(of("preco.pt-BR.md").1, Lang::PtBr);
    assert_eq!(of("english.md").1, Lang::En);
    assert_eq!(left_out(&seen), BTreeMap::from([("cut.txt", "not_text")]));
}

#[test]
fn a_folder_with_too_many_texts_comes_in_two_times() {
    let world = World::new();
    let ana = world.person();
    let dir = folder(&ana, &[]);
    fs::create_dir_all(&dir).unwrap();
    for n in 0..2_100 {
        fs::write(dir.join(format!("{n:04}.md")), format!("Text {n}")).unwrap();
    }
    ana.will_pick(&[&dir]);
    let seen = look(&ana, ImportFrom::Folder);
    assert_eq!((seen.entries.len(), seen.more), (2_000, 100));
    assert!(seen.skipped.is_empty());
    bring(&ana, seen);
    ana.will_pick(&[&dir]);
    let seen = look(&ana, ImportFrom::Folder);
    assert_eq!((seen.entries.len(), seen.more), (2_000, 100));
    let new: Vec<&ImportEntry> = seen.entries.iter().filter(|e| !e.already_have).collect();
    assert_eq!(new.len(), 100, "the ones that were missing are offered now");
    assert_eq!(new[0].index, 0);
}
