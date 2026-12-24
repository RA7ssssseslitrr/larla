//! AI programs: connecting them, giving them skills, and what they can see and do.

use std::fs;

use app_service::connector;
use app_shared::*;
use library_core::ItemKind;
use library_mcp::{Correction, NewItem, Refusal, Search, Shelf};

use crate::{PROGRAM, Person, World, code};

const MINE: &str = "personal";

fn tool(ana: &Person, id: &str) -> AiTool {
    ana.ask(ListAiTools {})
        .unwrap()
        .into_iter()
        .find(|t| t.id == id)
        .unwrap()
}

#[test]
fn connecting_only_touches_what_is_ours() {
    let world = World::new();
    let ana = world.person();
    assert!(
        ana.ask(ListAiTools {})
            .unwrap()
            .iter()
            .all(|t| !t.found && !t.connected)
    );
    assert_eq!(
        code(ana.ask(ConnectAiTool {
            tool: "cursor".into(),
            connect: true
        })),
        ErrorCode::NotFound
    );

    let file = ana.desk.home.join(".cursor/mcp.json");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let before = "{\n  // mine\n  \"mcpServers\": { \"other\": { \"command\": \"x\" } }\n}\n";
    fs::write(&file, before).unwrap();
    let on = ana
        .ask(ConnectAiTool {
            tool: "cursor".into(),
            connect: true,
        })
        .unwrap();
    assert!(on.found && on.connected);
    assert!(
        on.snippet.contains(PROGRAM),
        "the person sees exactly what will run"
    );
    let after = fs::read_to_string(&file).unwrap();
    assert!(after.contains("// mine") && after.contains("\"other\"") && after.contains(PROGRAM));
    // What there was is kept with us, not beside the file.
    let copies = fs::read_dir(on.copies.unwrap()).unwrap();
    let copy = copies.map(|c| c.unwrap().path()).next().unwrap();
    assert_eq!(fs::read_to_string(copy).unwrap(), before);
    assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
    let off = ana
        .ask(ConnectAiTool {
            tool: "cursor".into(),
            connect: false,
        })
        .unwrap();
    assert!(!off.connected && fs::read_to_string(&file).unwrap().contains("\"other\""));

    // A file that it does not understand is left as it is.
    fs::write(&file, "{ broken").unwrap();
    assert_eq!(
        code(ana.ask(ConnectAiTool {
            tool: "cursor".into(),
            connect: true
        })),
        ErrorCode::Unsupported
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), "{ broken");
    // This one writes its own settings: the person gets the order to paste.
    assert_eq!(
        code(ana.ask(ConnectAiTool {
            tool: "claude_code".into(),
            connect: true
        })),
        ErrorCode::Unsupported
    );
    // The one that the terminals of each system understand.
    let quote = if cfg!(windows) { '"' } else { '\'' };
    assert_eq!(
        tool(&ana, "claude_code").snippet,
        format!("claude mcp add --scope user {APP_COMMAND} -- {quote}{PROGRAM}{quote} mcp")
    );
}

#[cfg(unix)]
#[test]
fn settings_that_are_a_link_stay_a_link_and_private() {
    use std::os::unix::fs::PermissionsExt;
    let world = World::new();
    let ana = world.person();
    let real = ana.desk.home.join("dotfiles/codex.toml");
    fs::create_dir_all(real.parent().unwrap()).unwrap();
    fs::create_dir_all(ana.desk.home.join(".codex")).unwrap();
    fs::write(&real, "model = \"x\"\n").unwrap();
    fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).unwrap();
    let link = ana.desk.home.join(".codex/config.toml");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    assert!(
        ana.ask(ConnectAiTool {
            tool: "codex".into(),
            connect: true
        })
        .unwrap()
        .connected
    );
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(
        fs::read_to_string(&real)
            .unwrap()
            .contains(&format!("[mcp_servers.{APP_COMMAND}]"))
    );
    assert_eq!(
        fs::metadata(&real).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[test]
fn a_skill_is_installed_updated_and_taken_away() {
    let world = World::new();
    let ana = world.person();
    let skill = ana
        .save(MINE, ItemKind::Skill, "Voice", "Write like me.")
        .card
        .item;
    let agent = ana
        .save(MINE, ItemKind::Agent, "Reviewer", "You review.")
        .card
        .item;
    let prompt = ana.save(MINE, ItemKind::Prompt, "Hello", "Hi.").card.item;
    let put = |item: &ItemRef, tool: &str, replace| {
        ana.ask(InstallItem {
            item: item.clone(),
            lang: None,
            tool: tool.into(),
            replace_changes: replace,
            expected: None,
        })
    };
    let done = put(&skill, "claude_code", false).unwrap();
    let skills = ana.desk.home.join(".claude").join("skills");
    let file = skills.join("voice").join("SKILL.md");
    assert_eq!(done.path, file.parent().unwrap().display().to_string());
    let folder = tool(&ana, "claude_code").skills_folder.unwrap();
    assert!(
        done.path.starts_with(&folder),
        "the person was told where before"
    );
    assert!(
        fs::read_to_string(&file)
            .unwrap()
            .contains("Write like me.")
    );
    put(&agent, "claude_code", false).unwrap();
    assert!(ana.desk.home.join(".claude/agents/reviewer.md").exists());
    assert_eq!(
        code(put(&prompt, "claude_code", false)),
        ErrorCode::Unsupported
    );
    assert_eq!(code(put(&agent, "codex", false)), ErrorCode::Unsupported);

    ana.rewrite(&skill, "Write like me, but shorter.");
    let state = || {
        ana.ask(ListInstalled {})
            .unwrap()
            .into_iter()
            .find(|i| i.item == skill)
            .unwrap()
    };
    assert!(state().outdated && !state().changed_outside);
    assert_eq!(
        state().lang,
        done.lang,
        "updating can keep the same language"
    );
    fs::write(&file, "my own changes").unwrap();
    assert!(state().changed_outside);
    assert_eq!(
        code(put(&skill, "claude_code", false)),
        ErrorCode::ChangedMeanwhile
    );
    put(&skill, "claude_code", true).unwrap();
    assert!(!state().outdated && !state().changed_outside);

    // Deleting it from the library does not take it out of the program: it is said, and it can still be taken away.
    ana.ask(DeleteItem {
        item: skill.clone(),
    })
    .unwrap();
    assert!(state().gone && !state().outdated);
    ana.ask(RestoreDeleted {
        item: skill.clone(),
    })
    .unwrap();
    assert!(!state().gone && !state().outdated);
    ana.ask(DeleteItem {
        item: skill.clone(),
    })
    .unwrap();
    ana.ask(UninstallItem {
        item: skill.clone(),
        tool: "claude_code".into(),
    })
    .unwrap();
    assert!(!file.exists() && ana.desk.home.join("trash/0/SKILL.md").exists());
    assert_eq!(
        code(ana.ask(UninstallItem {
            item: skill,
            tool: "claude_code".into()
        })),
        ErrorCode::NotFound
    );
}

#[test]
fn what_is_installed_from_a_library_that_does_not_open_is_not_said_to_be_deleted() {
    let world = World::new();
    let mut ana = world.person();
    let id = ana.new_library("Work", "");
    let item = ana.save(&id, ItemKind::Skill, "Voice", "Write like me.");
    ana.ask(InstallItem {
        item: item.card.item,
        lang: None,
        tool: "claude_code".into(),
        replace_changes: false,
        expected: None,
    })
    .unwrap();
    let gone = |ana: &Person| ana.ask(ListInstalled {}).unwrap()[0].gone;
    ana.service.stop();
    // Its disk is not connected.
    let folder = ana.dir.path().join("data/libraries").join(&id);
    let away = ana.dir.path().join("away");
    fs::rename(&folder, &away).unwrap();
    world.again(&mut ana);
    assert!(!gone(&ana) && !gone(&ana));
    fs::rename(&away, &folder).unwrap();
    assert!(!gone(&ana));
    let library = id.clone();
    ana.ask(RemoveLibrary { library }).unwrap();
    assert!(gone(&ana));
}

#[test]
fn what_was_there_is_not_replaced() {
    let world = World::new();
    let ana = world.person();
    let mine = ana.desk.home.join(".claude/skills/voice");
    fs::create_dir_all(&mine).unwrap();
    fs::write(mine.join("SKILL.md"), "the one I made").unwrap();
    let skill = ana
        .save(MINE, ItemKind::Skill, "Voice", "Write like me.")
        .card
        .item;
    let put = |tool: &str| {
        ana.ask(InstallItem {
            item: skill.clone(),
            lang: None,
            tool: tool.into(),
            replace_changes: true,
            expected: None,
        })
    };
    assert_eq!(code(put("claude_code")), ErrorCode::AlreadyExists);
    assert_eq!(
        fs::read_to_string(mine.join("SKILL.md")).unwrap(),
        "the one I made"
    );

    // Two programs that look in the same folder share the files, until the last one leaves them.
    let shared = ana.desk.home.join(".agents/skills/voice/SKILL.md");
    put("codex").unwrap();
    put("gemini").unwrap();
    ana.ask(UninstallItem {
        item: skill.clone(),
        tool: "codex".into(),
    })
    .unwrap();
    assert!(shared.exists());
    ana.ask(UninstallItem {
        item: skill.clone(),
        tool: "gemini".into(),
    })
    .unwrap();
    assert!(!shared.exists());
}

fn open_to_ai(ana: &Person, libraries: &[&str], write_to: Option<&str>) {
    let mut settings = ana.ask(GetSettings {}).unwrap();
    settings.ai = AiAccess {
        enabled: true,
        libraries: libraries.iter().map(|l| l.to_string()).collect(),
        write_to: write_to.map(str::to_owned),
    };
    ana.ask(SaveSettings { settings }).unwrap();
}

fn new(title: &str, text: &str) -> NewItem {
    NewItem {
        kind: ItemKind::Prompt,
        title: title.into(),
        description: "Something".into(),
        lang: library_core::Lang::En,
        text: text.into(),
        category: None,
        level: None,
        tags: Vec::new(),
        searches: Vec::new(),
        country: None,
        link: None,
        trigger: None,
        permissions: None,
        based_on: None,
    }
}

#[test]
fn an_ai_sees_only_what_the_person_opens() {
    let world = World::new();
    let ana = world.person();
    let private = ana
        .save(MINE, ItemKind::Prompt, "Secret plan", "Only for me.")
        .card
        .item;
    let shelf = connector(&ana.dir.path().join("data"), None);
    assert_eq!(shelf.access().unwrap_err(), Refusal::Closed);
    assert_eq!(
        shelf.search(&Search::default()).unwrap_err(),
        Refusal::Closed
    );

    open_to_ai(&ana, &["community"], None);
    let all = shelf
        .search(&Search {
            limit: 50,
            ..Search::default()
        })
        .unwrap();
    assert!(all.total > 50 && all.items.iter().all(|l| l.id.starts_with("community/")));
    assert!(
        shelf
            .search(&Search {
                text: "secret plan".into(),
                limit: 50,
                ..Search::default()
            })
            .unwrap()
            .items
            .iter()
            .all(|l| l.title != "Secret plan")
    );
    let id = format!("personal/{}", private.path);
    assert_eq!(
        shelf.read(&id, None).unwrap_err(),
        Refusal::NotFound,
        "the same as if it did not exist"
    );
    for id in [
        "",
        "personal",
        "../personal/prompts/x",
        "community/../personal/prompts/secret-plan",
        "community/prompts/../x",
    ] {
        assert_eq!(shelf.read(id, None).unwrap_err(), Refusal::NotFound, "{id}");
    }
    let item = shelf.read(&all.items[0].id, None).unwrap();
    assert!(!item.text.is_empty());
    assert_eq!(
        shelf.create(new("X", "y"), "Some AI").unwrap_err(),
        Refusal::ReadOnly
    );

    // Closing it takes effect at once, without starting the connector again.
    let mut settings = ana.ask(GetSettings {}).unwrap();
    settings.ai.enabled = false;
    ana.ask(SaveSettings { settings }).unwrap();
    assert_eq!(
        shelf.read(&all.items[0].id, None).unwrap_err(),
        Refusal::Closed
    );
    assert!(world.github.lines().is_empty());
}

#[test]
fn an_ai_writes_only_where_it_may_and_leaves_its_mark() {
    let world = World::new();
    let ana = world.person();
    let work = LibraryDraft {
        name: "Work".into(),
        description: String::new(),
        color: String::new(),
    };
    let work = ana.ask(CreateLibrary { draft: work }).unwrap().id;
    let other = ana
        .save(MINE, ItemKind::Prompt, "Mine", "Do not touch.")
        .card
        .item;
    open_to_ai(&ana, &[MINE, &work], Some(&work));
    let shelf = connector(&ana.dir.path().join("data"), None);

    let made = shelf
        .create(new("From an AI", "Do {{this}}."), "Helper 3")
        .unwrap();
    assert!(made.line.id.starts_with(&work));
    let (_, path) = made.line.id.split_once('/').unwrap();
    let item = ItemRef {
        library: work.clone(),
        path: library_core::place::item_path(path).unwrap(),
    };
    ana.service.notice_changes();
    let seen = ana.item(&item);
    assert!(seen.meta.ai_generated && !seen.meta.reviewed);
    let versions = ana
        .ask(ListVersions {
            item: item.clone(),
            lang: None,
        })
        .unwrap();
    assert_eq!(
        (versions[0].reason.as_str(), versions[0].author.as_str()),
        ("ai", "Helper 3")
    );

    let change = |id: &str, fingerprint: &str| Correction {
        id: id.into(),
        fingerprint: fingerprint.into(),
        text: Some("Do {{that}}.".into()),
        ..Correction::default()
    };
    assert_eq!(
        shelf
            .correct(change(&made.line.id, "0000000000000000"), "A")
            .unwrap_err(),
        Refusal::ChangedMeanwhile
    );
    assert_eq!(
        shelf
            .correct(change(&made.line.id, &made.fingerprint), "A")
            .unwrap()
            .version,
        2
    );
    let mine = shelf
        .read(&format!("personal/{}", other.path), None)
        .unwrap();
    assert_eq!(
        shelf
            .correct(change(&mine.line.id, &mine.fingerprint), "A")
            .unwrap_err(),
        Refusal::ReadOnly
    );

    // A key that the AI has seen does not end up in a file that is shared later.
    let key = "sk-ant-api03-".to_owned() + &"aB3dE5fG7h".repeat(9) + "AA";
    assert!(matches!(
        shelf
            .create(new("Key", &format!("Use {key}")), "A")
            .unwrap_err(),
        Refusal::Invalid { .. }
    ));
    assert!(
        matches!(shelf.create(new("", "x"), "A").unwrap_err(), Refusal::Invalid { field, .. } if field == "title")
    );
}

#[test]
fn a_key_of_the_person_is_not_handed_to_an_ai() {
    let world = World::new();
    let ana = world.person();
    let key = "sk-ant-api03-".to_owned() + &"aB3dE5fG7h".repeat(9) + "AA";
    let item = ana
        .save(
            MINE,
            ItemKind::Prompt,
            "Call",
            &format!("Call the service with {key} and wait."),
        )
        .card
        .item;
    open_to_ai(&ana, &[MINE], Some(MINE));
    let shelf = connector(&ana.dir.path().join("data"), None);
    let read = shelf
        .read(&format!("personal/{}", item.path), None)
        .unwrap();
    assert!(
        read.text.starts_with("Call the service with ") && read.text.ends_with(" and wait."),
        "{}",
        read.text
    );
    assert!(!format!("{read:?}").contains(&key[..30]));
    // It has to come back whole, and the AI only has it covered.
    let change = Correction {
        id: read.line.id,
        fingerprint: read.fingerprint,
        text: Some(read.text),
        ..Correction::default()
    };
    assert!(
        matches!(shelf.correct(change, "A").unwrap_err(), Refusal::NotSeenWhole { field } if field == "body")
    );
    assert!(
        ana.item(&item).body.contains(&key),
        "it is still in its place"
    );
}
