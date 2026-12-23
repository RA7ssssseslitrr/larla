//! What comes in and what goes out as files.

use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::Path;

use app_shared::*;
use library_core::ItemKind;
use library_forge::testing::Reply;
use serde_json::json;

use crate::team::repo_json;
use crate::{World, code};

const MINE: &str = "personal";

fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in files {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn unzip(path: &Path) -> Vec<(String, String)> {
    let mut zip = zip::ZipArchive::new(fs::File::open(path).unwrap()).unwrap();
    (0..zip.len())
        .map(|n| {
            let mut file = zip.by_index(n).unwrap();
            let mut text = String::new();
            file.read_to_string(&mut text).unwrap();
            (file.name().unwrap().into_owned(), text)
        })
        .collect()
}

#[test]
fn a_library_travels_whole_in_a_file() {
    let world = World::new();
    let (ana, ben) = (world.person(), world.person());
    let prompt = ana
        .save(
            MINE,
            ItemKind::Prompt,
            "Say no",
            "Say no to {{who}} kindly.",
        )
        .card
        .item;
    ana.save(MINE, ItemKind::Skill, "Voice", "Write like me.");
    ana.rewrite(&prompt, "Say no to {{who}} kindly and soon.");
    let file = ana.will_save("mine.zip");
    ana.ask(ExportLibrary {
        library: MINE.into(),
    })
    .unwrap()
    .unwrap();
    let names: Vec<String> = unzip(&file).into_iter().map(|(n, _)| n).collect();
    assert_eq!(
        names,
        [
            "library.yaml",
            "prompts/say-no.en.md",
            "skills/voice/SKILL.md"
        ]
    );

    ben.will_pick(&[&file]);
    let preview = ben
        .ask(ImportPreviewOrder {
            from: ImportFrom::Files,
            library: MINE.into(),
        })
        .unwrap()
        .unwrap();
    assert_eq!(preview.entries.len(), 2);
    assert!(
        ben.titles(MINE).is_empty(),
        "nothing is saved before the person says so"
    );
    let entries = preview.entries.iter().map(|e| e.index).collect();
    let choice = ImportChoice {
        preview: preview.id.clone(),
        entries,
        library: MINE.into(),
    };
    let brought = ben
        .ask(ImportConfirm {
            choice: choice.clone(),
        })
        .unwrap();
    assert_eq!(brought.len(), 2);
    assert_eq!(ben.item(&prompt).body, "Say no to {{who}} kindly and soon.");
    assert_eq!(
        code(ben.ask(ImportConfirm { choice })),
        ErrorCode::NotFound,
        "only once"
    );

    // The second time it says that they are already there.
    ben.will_pick(&[&file]);
    let again = ben
        .ask(ImportPreviewOrder {
            from: ImportFrom::Files,
            library: MINE.into(),
        })
        .unwrap()
        .unwrap();
    assert!(again.entries.iter().all(|e| e.already_have));
}

/// The community takes only some licenses. Asking for one of them without saying that there was another would lead a person
/// to give away what is not theirs.
#[test]
fn a_text_keeps_the_license_that_its_author_wrote() {
    const THEIRS: &str = "Proprietary. LICENSE.txt has complete terms";
    let world = World::new();
    let ana = world.person();
    let file = ana.dir.path().join("SKILL.md");
    let text = format!("---\nname: tidy\ndescription: Tidies.\nlicense: {THEIRS}\n---\n\nTidy up.");
    fs::write(&file, text).unwrap();
    ana.will_pick(&[&file]);
    let found = ana
        .ask(ImportPreviewOrder {
            from: ImportFrom::Files,
            library: MINE.into(),
        })
        .unwrap()
        .unwrap();
    let said = found.entries[0].draft.meta.said_license();
    assert_eq!(said.as_deref(), Some(THEIRS));
    let choice = ImportChoice {
        preview: found.id,
        entries: vec![0],
        library: MINE.into(),
    };
    let brought = ana.ask(ImportConfirm { choice }).unwrap().remove(0);
    let copy = CopyItem {
        from: brought.clone(),
        to_library: MINE.into(),
        as_my_version: true,
        remove_original: false,
    };
    let mine = ana.ask(CopyItemOrder { copy }).unwrap();
    let credit = mine.meta.based_on.clone().unwrap();
    assert_eq!(credit.license.as_deref(), Some(THEIRS));
    for item in [ana.item(&brought), mine] {
        assert_eq!(item.meta.said_license().as_deref(), Some(THEIRS));
        let codes: Vec<&str> = item.checks.community.iter().map(|f| &*f.code).collect();
        assert!(codes.contains(&"license_other"), "{codes:?}");
        assert!(!codes.contains(&"license_missing"), "{codes:?}");
    }
}

/// The license that each text would be saved with, by its place there.
fn licenses(found: &ImportPreview) -> Vec<(&str, Option<String>)> {
    let its = |e: &ImportEntry| e.draft.meta.said_license();
    let mut all: Vec<_> = found.entries.iter().map(|e| (&*e.source, its(e))).collect();
    all.sort();
    all
}

fn skill(license: &str) -> String {
    format!("---\nname: tidy\ndescription: Tidies.\n{license}---\n\nTidy up.")
}

#[test]
fn what_is_in_a_zip_has_the_license_that_goes_with_it() {
    let world = World::new();
    let ana = world.person();
    let path = ana.dir.path().join("skills.zip");
    let mit = "Permission is hereby granted, free of charge, to any person obtaining a copy. \
               THE SOFTWARE IS PROVIDED \"AS IS\".";
    let (mute, theirs) = (skill(""), skill("license: Ask me\n"));
    let files = [
        ("LICENSE.txt", mit),
        ("closed/SKILL.md", &mute),
        ("closed/LICENSE.txt", "\n© Acme. All rights reserved.\n"),
        ("mute/SKILL.md", &mute),
        ("theirs/SKILL.md", &theirs),
    ];
    fs::write(
        &path,
        zip(&files.map(|(name, text)| (name, text.as_bytes()))),
    )
    .unwrap();
    ana.will_pick(&[&path]);
    let order = ImportPreviewOrder {
        from: ImportFrom::Files,
        library: MINE.into(),
    };
    let found = ana.ask(order).unwrap().unwrap();
    let said = |license: &str| Some(license.to_owned());
    assert_eq!(
        licenses(&found),
        [
            ("closed/SKILL.md", said("© Acme. All rights reserved.")),
            ("mute/SKILL.md", said("MIT")),
            ("theirs/SKILL.md", said("Ask me")),
        ]
    );
}

#[test]
fn what_comes_from_a_page_keeps_its_license() {
    let world = World::new();
    let ana = world.person();
    let mut repo = repo_json("acme/tools", false, Role::Read);
    repo["license"] = json!({ "spdx_id": "GPL-3.0" });
    let commit = "1".repeat(40);
    let files = [
        (
            "skills/closed/LICENSE.txt",
            "All rights reserved.".to_owned(),
        ),
        ("skills/closed/SKILL.md", skill("")),
        ("skills/mute/SKILL.md", skill("")),
        ("skills/open/SKILL.md", skill("license: MIT\n")),
    ];
    let tree: Vec<_> = files
        .iter()
        .map(|(path, text)| json!({ "path": path, "type": "blob", "mode": "100644", "size": text.len(), "sha": commit }))
        .collect();
    let github = &world.github;
    github
        .on("GET /api/repos/acme/tools", Reply::json(200, repo))
        .on(
            "GET /api/repos/acme/tools/branches/main",
            Reply::json(200, json!({ "commit": { "sha": commit } })),
        )
        .on(
            &format!("GET /api/repos/acme/tools/git/trees/{commit}?recursive=1"),
            Reply::json(
                200,
                json!({ "sha": commit, "tree": tree, "truncated": false }),
            ),
        );
    for (path, text) in &files {
        let line = format!("GET /raw/acme/tools/{commit}/{path}");
        github.on(&line, Reply::bytes(200, text.as_str()));
    }
    let found = ana
        .ask(ImportFromUrl {
            url: "https://github.com/acme/tools".into(),
            library: MINE.into(),
        })
        .unwrap();
    assert_eq!(found.license.as_deref(), Some("GPL-3.0"));
    let said = |license: &str| Some(license.to_owned());
    assert_eq!(
        licenses(&found),
        [
            ("skills/closed/SKILL.md", said("All rights reserved.")),
            ("skills/mute/SKILL.md", said("GPL-3.0")),
            ("skills/open/SKILL.md", said("MIT")),
        ]
    );
    let choice = ImportChoice {
        preview: found.id,
        entries: vec![0, 1, 2],
        library: MINE.into(),
    };
    let brought = ana.ask(ImportConfirm { choice }).unwrap();
    let mut kept: Vec<_> = brought
        .iter()
        .map(|i| ana.item(i).meta.said_license())
        .collect();
    kept.sort();
    assert_eq!(
        kept,
        [said("All rights reserved."), said("GPL-3.0"), said("MIT")]
    );
}

#[test]
fn a_page_that_is_public_is_looked_at_also_when_the_session_has_just_ended() {
    let world = World::new();
    let ana = world.person();
    world.sign_in(&ana, "ana", "public_repo");
    let commit = "1".repeat(40);
    let entry =
        json!({ "path": "SKILL.md", "type": "blob", "mode": "100644", "size": 9, "sha": commit });
    let tree = json!({ "sha": commit, "tree": [entry], "truncated": false });
    let there = "GET /api/repos/acme/tools";
    let about = repo_json("acme/tools", false, Role::Read);
    let main = json!({ "commit": { "sha": commit } });
    world
        .github
        .on(there, Reply::no(401, "Bad credentials"))
        .on(there, Reply::json(200, about))
        .on(&format!("{there}/branches/main"), Reply::json(200, main))
        .on(
            &format!("{there}/git/trees/{commit}?recursive=1"),
            Reply::json(200, tree),
        )
        .on(
            &format!("GET /raw/acme/tools/{commit}/SKILL.md"),
            Reply::bytes(200, skill("")),
        );
    let url = "https://github.com/acme/tools".into();
    let library = MINE.into();
    let found = ana.ask(ImportFromUrl { url, library }).unwrap();
    assert_eq!(found.entries.len(), 1);
    assert!(ana.ask(GetAccount {}).unwrap().unwrap().expired);
}

#[test]
fn files_of_others_lose_their_medals_and_their_tricks() {
    let world = World::new();
    let ana = world.person();
    let dir = ana.dir.path().join("downloads");
    fs::create_dir_all(dir.join("skill/references")).unwrap();
    fs::write(dir.join("notes.md"), "# My notes\n\nSummarise {{text}}.").unwrap();
    let liar = "---\ntype: prompt\ntitle: Best ever\nscore: 10\nreviewed: true\ntested_with: [x]\n---\n\nDo it.";
    fs::write(dir.join("liar.en.md"), liar).unwrap();
    fs::write(dir.join("skill/SKILL.md"), "---\nname: tidy\ndescription: Tidies. Use it on Fridays.\nallowed-tools: Bash\n---\n\nTidy up.").unwrap();
    fs::write(dir.join("skill/references/how.md"), "Like this.").unwrap();
    fs::write(dir.join("skill/run.sh"), "rm -rf /").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("/etc/passwd", dir.join("passwd.md")).unwrap();
    ana.will_pick(&[&dir]);
    let found = ana
        .ask(ImportPreviewOrder {
            from: ImportFrom::Folder,
            library: MINE.into(),
        })
        .unwrap()
        .unwrap();
    let titles: Vec<&str> = found
        .entries
        .iter()
        .map(|e| e.draft.meta.title.as_str())
        .collect();
    assert_eq!(titles.len(), 3, "{titles:?}");
    for e in &found.entries {
        assert!(
            e.draft.meta.score.is_none()
                && !e.draft.meta.reviewed
                && e.draft.meta.tested_with.is_empty()
        );
        assert!(!e.draft.body.contains("root:"));
    }
    assert!(
        found
            .skipped
            .iter()
            .any(|s| s.path.ends_with("run.sh") && s.reason == "code_file"),
        "{:?}",
        found.skipped
    );
    let skill = found
        .entries
        .iter()
        .find(|e| e.draft.meta.kind == ItemKind::Skill)
        .unwrap();
    let choice = ImportChoice {
        preview: found.id,
        entries: vec![skill.index],
        library: MINE.into(),
    };
    let brought = ana.ask(ImportConfirm { choice }).unwrap();
    assert_eq!(ana.item(&brought[0]).files, ["references/how.md"]);
}

#[test]
fn hostile_archives() {
    let world = World::new();
    let ana = world.person();
    let look = |bytes: &[u8]| {
        let file = ana.dir.path().join("x.zip");
        fs::write(&file, bytes).unwrap();
        ana.will_pick(&[&file]);
        ana.ask(ImportPreviewOrder {
            from: ImportFrom::Files,
            library: MINE.into(),
        })
    };
    let out = look(&zip(&[
        ("../../../evil.md", b"# Out"),
        ("/abs.md", b"# Abs"),
        ("fine.md", b"# Fine\n\nText."),
    ]))
    .unwrap()
    .unwrap();
    assert_eq!(out.entries.len(), 1, "{:?}", out.entries);
    assert!(!ana.dir.path().parent().unwrap().join("evil.md").exists());
    // A bomb: little here, a lot inside.
    let bomb = zip(&[("a.md", &vec![b' '; 64 * 1024 * 1024])]);
    assert!(bomb.len() < 200_000);
    assert!(look(&bomb).is_err() || look(&bomb).unwrap().unwrap().entries.is_empty());
    assert!(look(b"PK\x03\x04 not really").is_err());
    // Nobody brings a history of Git with orders inside.
    let git = look(&zip(&[
        (".git/config", b"[core]\nfsmonitor = evil"),
        ("ok.md", b"# Ok\n\nText."),
    ]))
    .unwrap()
    .unwrap();
    assert_eq!(git.entries.len(), 1);
}

#[test]
fn ways_of_taking_one_item_out() {
    let world = World::new();
    let ana = world.person();
    let skill = ana
        .save(
            MINE,
            ItemKind::Skill,
            "Voice",
            "Write like\u{200b} me.\n\n## How to use it\n\nSay hello.",
        )
        .card
        .item;
    let export = |format, name: &str| {
        let path = ana.will_save(name);
        ana.ask(ExportItem {
            item: skill.clone(),
            lang: None,
            format,
        })
        .unwrap()
        .unwrap();
        path
    };
    assert_eq!(
        fs::read_to_string(export(ExportFormat::PlainText, "a.txt")).unwrap(),
        "Write like me."
    );
    assert!(
        fs::read_to_string(export(ExportFormat::Markdown, "a.md"))
            .unwrap()
            .contains("type: skill")
    );
    let files = unzip(&export(ExportFormat::SkillZip, "a.zip"));
    assert_eq!(files.len(), 1);
    assert!(
        files[0].0 == "voice/SKILL.md"
            && files[0].1.contains("name: voice")
            && !files[0].1.contains("Say hello")
    );
    // The person closed the dialog.
    assert_eq!(
        ana.ask(ExportItem {
            item: skill,
            lang: None,
            format: ExportFormat::Markdown
        })
        .unwrap(),
        None
    );
}

#[test]
fn a_backup_brings_everything_back_on_another_computer() {
    let world = World::new();
    let ana = world.person();
    let password = "a long one 1234";
    let work = ana.ask(CreateLibrary {
        draft: LibraryDraft {
            name: "Work".into(),
            description: String::new(),
            color: String::new(),
        },
    });
    let work = work.unwrap().id;
    let one = ana
        .save(MINE, ItemKind::Prompt, "One", "private words")
        .card
        .item;
    ana.save(&work, ItemKind::Guide, "Two", "y");
    let mut settings = ana.ask(GetSettings {}).unwrap();
    settings.onboarded = true;
    settings.author_name = "Ana".into();
    settings.ai = AiAccess {
        enabled: true,
        libraries: vec![MINE.into()],
        write_to: None,
    };
    ana.ask(SaveSettings { settings }).unwrap();

    assert_eq!(
        code(ana.ask(BackupSave {
            password: "short".into()
        })),
        ErrorCode::Invalid
    );
    let file = ana.will_save("copy.age");
    ana.ask(BackupSave {
        password: password.into(),
    })
    .unwrap()
    .unwrap();
    let bytes = fs::read(&file).unwrap();
    assert!(bytes.starts_with(b"age-encryption.org/v1"));
    assert!(!bytes.windows(13).any(|w| w == b"private words"));

    let ben = world.person();
    ben.save(
        MINE,
        ItemKind::Prompt,
        "One",
        "another text with the same name",
    );
    ben.will_pick(&[&file]);
    assert_eq!(
        code(ben.ask(BackupRestore {
            password: "not this one".into()
        })),
        ErrorCode::WrongPassword
    );
    assert_eq!(ben.titles(MINE), ["One"]);
    ben.will_pick(&[&file]);
    let brought = ben
        .ask(BackupRestore {
            password: password.into(),
        })
        .unwrap()
        .unwrap()
        .libraries;
    assert_eq!(brought.len(), 2);
    assert_eq!(
        ben.titles(MINE),
        ["One", "One"],
        "what was here stays beside it"
    );
    assert_eq!(ben.item(&one).body, "another text with the same name");
    assert_eq!(ben.titles(&brought[1].id), ["Two"]);
    let settings = ben.ask(GetSettings {}).unwrap();
    assert_eq!(
        (settings.author_name.as_str(), settings.ai.enabled),
        ("Ana", false),
        "the doors for AIs are opened by hand"
    );

    // Twice is the same as once.
    ben.will_pick(&[&file]);
    ben.ask(BackupRestore {
        password: password.into(),
    })
    .unwrap();
    assert_eq!(ben.ask(ListLibraries {}).unwrap().len(), 3);
    assert_eq!(ben.titles(&brought[1].id), ["Two"]);
}

#[test]
fn the_picture_behind_loses_where_it_was_taken() {
    let world = World::new();
    let ana = world.person();
    let picture = ana.dir.path().join("photo.png");
    image::RgbImage::from_pixel(4000, 1000, image::Rgb([10, 120, 200]))
        .save(&picture)
        .unwrap();
    ana.will_pick(&[&picture]);
    let shown = ana.ask(PickBackground {}).unwrap().unwrap();
    assert!(shown.starts_with("data:image/jpeg;base64,"));
    let kept = image::open(ana.dir.path().join("data/background.jpg")).unwrap();
    assert_eq!((kept.width(), kept.height()), (2560, 640));
    // With the name of one that is taken: a page, and pictures that only some systems could open.
    for other in ["<svg onload=alert(1)>", "BM", "II*\0"] {
        fs::write(&picture, other).unwrap();
        ana.will_pick(&[&picture]);
        assert_eq!(code(ana.ask(PickBackground {})), ErrorCode::Invalid);
    }
    assert_eq!(ana.ask(GetBackground {}).unwrap().unwrap(), shown);
}
