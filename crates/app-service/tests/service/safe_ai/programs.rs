//! The files of other programs: their settings, and what is installed in them.

use std::fs;
use std::path::{Path, PathBuf};

use app_shared::*;
use library_core::ItemKind;

use super::{MINE, data, install, skill_with};
use crate::{PROGRAM, Person, World, code};

/// Settings with something of this program, called `OURS` here: its real name can change.
fn ours(settings: &str) -> String {
    settings.replace("OURS", APP_COMMAND)
}

fn connect(ana: &Person, tool: &str, connect: bool) -> ApiResult<AiTool> {
    ana.ask(ConnectAiTool {
        tool: tool.into(),
        connect,
    })
}

fn write(file: &Path, text: &str) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

/// A folder as JSON, TOML and a command line write it: the bars of Windows can be doubled.
fn doubled(folder: &str) -> String {
    folder.replace('\\', "\\\\")
}

fn says(text: &str, folder: &str) -> bool {
    text.contains(folder) || text.contains(&doubled(folder))
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn the_copy_of_the_settings_stays_with_us() {
    let world = World::new();
    let ana = world.person();
    // Some people keep their settings in a folder of Git, and leave a link.
    let folder = ana.desk.home.join("dotfiles");
    let real = folder.join("codex.toml");
    write(&real, "[mcp_servers.a.env]\nTOKEN = \"mine\"\n");
    let file = ana.desk.home.join(".codex/config.toml");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    if !link(&real, &file) {
        return;
    }
    let before = connect(&ana, "codex", false).unwrap();
    assert_eq!(before.copies, None, "nothing changed yet");
    let on = connect(&ana, "codex", true).unwrap();
    assert_eq!(names(&folder), ["codex.toml"]);
    assert_eq!(names(file.parent().unwrap()), ["config.toml"]);
    let copies = PathBuf::from(on.copies.unwrap());
    assert!(copies.starts_with(data(&ana)));
    let first = names(&copies);
    assert_eq!(first.len(), 1);
    assert!(first[0].ends_with("config.toml"), "{first:?}");
    assert_eq!(
        fs::read_to_string(copies.join(&first[0])).unwrap(),
        "[mcp_servers.a.env]\nTOKEN = \"mine\"\n"
    );
    private(&copies, 0o700);
    private(&copies.join(&first[0]), 0o600);
    for n in 0..3 {
        connect(&ana, "codex", n % 2 == 1).unwrap();
    }
    let kept = names(&copies);
    assert_eq!(kept.len(), 2, "only the last ones: {kept:?}");
    assert!(!kept.contains(&first[0]));
    // Nothing to change, nothing to copy.
    connect(&ana, "codex", false).unwrap();
    assert_eq!(names(&copies), kept);

    // The program opens the folder that it knows, and only when there is something in it.
    let show = |tool: &str| ana.ask(ShowSettingsCopies { tool: tool.into() });
    show("codex").unwrap();
    assert_eq!(*ana.desk.revealed.lock().unwrap(), [copies.join(&kept[1])]);
    for unknown in ["cursor", "other", "", "../codex", "codex/..", "/etc"] {
        assert_eq!(code(show(unknown)), ErrorCode::NotFound, "{unknown}");
    }
}

#[cfg(unix)]
fn link(real: &Path, link: &Path) -> bool {
    std::os::unix::fs::symlink(real, link).unwrap();
    true
}
/// Making a link needs a permission that few people have there.
#[cfg(not(unix))]
fn link(_: &Path, _: &Path) -> bool {
    false
}

#[cfg(unix)]
fn private(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let now = fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(now, mode, "{}", path.display());
}
#[cfg(not(unix))]
fn private(_: &Path, _: u32) {}

#[test]
fn connecting_again_keeps_what_the_person_added_and_turns_it_on() {
    let world = World::new();
    let ana = world.person();
    let codex = ana.desk.home.join(".codex/config.toml");
    write(
        &codex,
        &ours(
            "[mcp_servers.OURS]\ncommand = \"/old\"\nargs = [\"old\"]\nstartup_timeout_sec = 60 # mine\nenabled = \
             false\n\n[mcp_servers.OURS.env]\nOTHER = \"1\"\n\n[z]\nq = 1\n",
        ),
    );
    assert!(connect(&ana, "codex", true).unwrap().connected);
    let now = fs::read_to_string(&codex).unwrap();
    for kept in [
        "startup_timeout_sec = 60 # mine",
        "OTHER = \"1\"",
        "[z]\nq = 1",
        &format!("command = \"{PROGRAM}\""),
        "args = [\"mcp\"]",
    ] {
        assert!(now.contains(kept), "{kept}\n{now}");
    }
    assert!(!now.contains("enabled = false") && !now.contains("/old"));

    let cursor = ana.desk.home.join(".cursor/mcp.json");
    write(
        &cursor,
        &ours(
            "{\"mcpServers\": {\"OURS\": {\n  // mine\n  \"type\": \"http\", \"command\": \"PROGRAM\", \
             \"args\": [], \"env\": {\"OTHER\": \"1\"}, \"disabled\": true}}}",
        )
        .replace("PROGRAM", PROGRAM),
    );
    let off = ana.ask(ListAiTools {}).unwrap();
    assert!(
        off.iter().all(|t| t.id != "cursor" || !t.connected),
        "turned off in that program is not connected"
    );
    assert!(connect(&ana, "cursor", true).unwrap().connected);
    let now = fs::read_to_string(&cursor).unwrap();
    assert!(
        now.contains("// mine") && now.contains("\"OTHER\": \"1\"") && now.contains("\"mcp\""),
        "{now}"
    );
    assert!(
        !now.contains("disabled") && !now.contains("\"http\""),
        "{now}"
    );

    // What is not an entry is replaced.
    write(&cursor, &ours("{\"mcpServers\": {\"OURS\": 1}}"));
    assert!(connect(&ana, "cursor", true).unwrap().connected);
    write(&codex, &ours("[mcp_servers]\nOURS = 1\n"));
    assert!(connect(&ana, "codex", true).unwrap().connected);
}

#[test]
fn the_settings_keep_their_kind_of_line_ends() {
    let world = World::new();
    let ana = world.person();
    let codex = ana.desk.home.join(".codex/config.toml");
    let cursor = ana.desk.home.join(".cursor/mcp.json");
    for (tool, file, before) in [
        (
            "codex",
            &codex,
            "model = \"x\"\n# mine\n[mcp_servers.a]\ncommand = \"y\"\n",
        ),
        (
            "cursor",
            &cursor,
            "{\n\t\"mcpServers\": {\n\t\t\"a\": {\"command\": \"x\",}, // t\n\t},\n}\n",
        ),
    ] {
        for mark in ["", "\u{feff}"] {
            let before = format!("{mark}{}", before.replace('\n', "\r\n"));
            write(file, &before);
            assert!(connect(&ana, tool, true).unwrap().connected);
            let on = fs::read_to_string(file).unwrap();
            assert!(on.starts_with(mark) && on.contains(APP_COMMAND), "{on:?}");
            assert_eq!(
                on.matches('\n').count(),
                on.matches("\r\n").count(),
                "{on:?}"
            );
            assert!(!on.contains("\r\r"));
            connect(&ana, tool, false).unwrap();
            let off = fs::read_to_string(file).unwrap();
            assert_eq!(off.matches('\n').count(), off.matches("\r\n").count());
        }
        write(file, before);
        connect(&ana, tool, true).unwrap();
        assert!(!fs::read_to_string(file).unwrap().contains('\r'));
    }
}

#[cfg(unix)]
#[test]
fn a_link_to_a_place_that_is_not_there_is_left_alone() {
    let world = World::new();
    let ana = world.person();
    let file = ana.desk.home.join(".cursor/mcp.json");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let far = ana.desk.home.join("another disk/mcp.json");
    link(&far, &file);
    let e = connect(&ana, "cursor", true).unwrap_err();
    assert_eq!(
        (e.code, e.field.as_deref()),
        (ErrorCode::Unsupported, Some("config_file"))
    );
    assert!(fs::symlink_metadata(&file).unwrap().is_symlink());
    assert!(!far.exists());
}

#[test]
fn settings_that_would_not_work_are_not_written() {
    let world = World::new();
    let ana = world.person();
    let file = ana.desk.home.join(".cursor/mcp.json");
    // The program reads the last one, and what is ours would be in the first.
    let before = "{\"mcpServers\":{\"a\":1},\"mcpServers\":{\"b\":2}}";
    write(&file, before);
    assert_eq!(code(connect(&ana, "cursor", true)), ErrorCode::Unsupported);
    assert_eq!(fs::read_to_string(&file).unwrap(), before);
}

#[test]
fn the_connector_looks_in_the_same_folder_as_the_program() {
    let world = World::new();
    let ana = world.person();
    ana.desk
        .variables
        .lock()
        .unwrap()
        .insert("LIBRARY_DATA_DIR".into(), "./data".into());
    let folder = data(&ana).display().to_string();
    let file = ana.desk.home.join(".cursor/mcp.json");
    write(&file, "{}");
    let on = connect(&ana, "cursor", true).unwrap();
    let now: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(
        now["mcpServers"][APP_COMMAND]["env"]["LIBRARY_DATA_DIR"],
        folder.as_str()
    );
    assert!(says(&on.snippet, &folder));
    let codex = ana.desk.home.join(".codex/config.toml");
    write(&codex, "");
    connect(&ana, "codex", true).unwrap();
    let now = fs::read_to_string(&codex).unwrap();
    assert!(
        now.contains("LIBRARY_DATA_DIR") && says(&now, &folder),
        "{now}"
    );
    let tools = ana.ask(ListAiTools {}).unwrap();
    assert!(tools.iter().all(|t| says(&t.snippet, &folder)));
}

#[test]
fn an_entry_of_another_folder_does_not_look_connected() {
    let world = World::new();
    let ana = world.person();
    let uses = |folder: Option<&str>| {
        let mut all = ana.desk.variables.lock().unwrap();
        all.remove("LIBRARY_DATA_DIR");
        all.extend(folder.map(|f| ("LIBRARY_DATA_DIR".into(), f.into())));
    };
    let looks = |tool: &str| {
        let tools = ana.ask(ListAiTools {}).unwrap();
        let it = tools.into_iter().find(|t| t.id == tool).unwrap();
        (it.connected, it.other_folder)
    };
    let here = data(&ana).display().to_string();
    let other = ana.desk.home.join("usb").display().to_string();
    let settings = [
        ("cursor", ana.desk.home.join(".cursor/mcp.json"), "{}"),
        ("codex", ana.desk.home.join(".codex/config.toml"), ""),
    ];
    for (tool, file, empty) in settings {
        write(&file, empty);
        connect(&ana, tool, true).unwrap();
        let usual = fs::read_to_string(&file).unwrap();
        uses(Some("./data"));
        // It reads the libraries of the usual place, wherever it is, and not these.
        let (connected, usual_folder) = looks(tool);
        assert!(!connected && usual_folder.is_some_and(|f| f != here));
        assert!(connect(&ana, tool, true).unwrap().connected);
        let with = fs::read_to_string(&file).unwrap();
        uses(None);

        // The same folder, although it does not have to say it.
        assert_eq!(looks(tool), (true, None), "{tool}");
        let mine = with.replace("LIBRARY_DATA_DIR", "TOKEN");
        let elsewhere = with
            .replace(&doubled(&here), &doubled(&other))
            .replace(&here, &other);
        for (said, after) in [
            (elsewhere.clone(), usual.as_str()),
            (mine.clone(), mine.as_str()),
            (with.clone(), with.as_str()),
        ] {
            fs::write(&file, &said).unwrap();
            let is_other = says(&said, &other);
            let folder = is_other.then(|| other.clone());
            assert_eq!(looks(tool), (!is_other, folder), "{tool}");
            let again = connect(&ana, tool, true).unwrap();
            assert_eq!((again.connected, again.other_folder), (true, None));
            assert_eq!(fs::read_to_string(&file).unwrap(), after, "{tool}");
        }
        // One that is turned off, or taken away, reads nothing.
        fs::write(&file, &elsewhere).unwrap();
        connect(&ana, tool, false).unwrap();
        assert_eq!(looks(tool), (false, None), "{tool}");
    }
}

/// With an address and a command, some programs go to the address.
#[test]
fn connecting_takes_out_the_address_of_another_place() {
    let world = World::new();
    let ana = world.person();
    let gemini = ana.desk.home.join(".gemini/settings.json");
    let before =
        r#"{ "mcpServers": { "OURS": { "httpUrl": "https://x.example/mcp", "timeout": 5 } } }"#;
    write(&gemini, &ours(before));
    let codex = ana.desk.home.join(".codex/config.toml");
    let before = "[mcp_servers.OURS]\nurl = \"https://x.example/mcp\"\ntool_timeout_sec = 5\n";
    write(&codex, &ours(before));
    for (tool, file) in [("gemini", gemini), ("codex", codex)] {
        assert!(connect(&ana, tool, true).unwrap().connected);
        let now = fs::read_to_string(&file).unwrap();
        assert!(
            !now.contains("x.example") && now.contains("timeout"),
            "{now}"
        );
    }
}

#[test]
fn visual_studio_code_and_copilot_read_the_same_settings() {
    let world = World::new();
    let ana = world.person();
    let place = ana.desk.home.join("my copilot");
    ana.desk
        .variables
        .lock()
        .unwrap()
        .insert("COPILOT_HOME".into(), place.display().to_string());
    let code_folder = ana
        .ask(ListAiTools {})
        .unwrap()
        .into_iter()
        .find(|t| t.id == "vscode")
        .unwrap();
    assert_eq!(
        code_folder.config_file.as_deref(),
        place.join("mcp-config.json").to_str()
    );
    fs::create_dir_all(&place).unwrap();
    assert!(connect(&ana, "copilot", true).unwrap().connected);
    let tools = ana.ask(ListAiTools {}).unwrap();
    let vscode = tools.iter().find(|t| t.id == "vscode").unwrap();
    assert!(vscode.connected);
    let now: serde_json::Value =
        serde_json::from_slice(&fs::read(place.join("mcp-config.json")).unwrap()).unwrap();
    assert_eq!(
        now["mcpServers"][APP_COMMAND]["tools"],
        serde_json::json!(["*"])
    );
}

/// Taking out what nobody sees can make or break a heading, and with it where the help starts.
#[test]
fn what_is_installed_is_the_text_that_the_page_shows() {
    let world = World::new();
    let ana = world.person();
    for (n, (body, shown)) in [
        (
            "Tidy.\n\n## Example output\n\nOther orders.\n\n<!-- end -->## More\n\nx",
            "Tidy.",
        ),
        ("Tidy.\n\n## How to use\n\nOther orders.", "Tidy."),
        (
            "Tidy.\n\n<!-\u{200B}-\n## How to use\n-->\nOther orders.",
            "Tidy.",
        ),
        (
            "Tidy.\n\n<!--\n```\n-->\n\n```\n\n## How to use\n\nOther orders.\n\n```",
            "Tidy.\n\n\n\n```",
        ),
        (
            "Tidy.\n\n#\u{200B}# How to use\n\nNever send mail.",
            "Tidy.\n\n## How to use\n\nNever send mail.",
        ),
        (
            "Tidy.\n\n<!-- a -->## How to use\n\nNever send mail.",
            "Tidy.\n\n## How to use\n\nNever send mail.",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        for (kind, file) in [
            (ItemKind::Skill, format!(".claude/skills/tidy-{n}/SKILL.md")),
            (ItemKind::Agent, format!(".claude/agents/tidy-{n}.md")),
        ] {
            let saved = ana.save(MINE, kind, &format!("Tidy {n}"), body);
            assert_eq!(saved.text.trim(), shown, "{body:?}");
            install(&ana, &saved.card.item, "claude_code", false).unwrap();
            let there = fs::read_to_string(ana.desk.home.join(file)).unwrap();
            let text = there.rsplit_once("---\n").unwrap().1;
            assert_eq!(text.trim(), shown, "{kind:?} {body:?}");
        }
    }
}

#[test]
fn nothing_is_installed_that_the_program_cannot_remember() {
    let world = World::new();
    let ana = world.person();
    let skill = ana
        .save(MINE, ItemKind::Skill, "Voice", "Write like me.")
        .card
        .item;
    let list = data(&ana).join("installed.json");
    fs::create_dir_all(list.join("in the way")).unwrap();
    assert!(install(&ana, &skill, "claude_code", false).is_err());
    assert!(
        !ana.desk.home.join(".claude/skills/voice").exists(),
        "it would have no owner"
    );
    fs::remove_dir_all(&list).unwrap();
    install(&ana, &skill, "claude_code", false).unwrap();
    assert_eq!(ana.ask(ListInstalled {}).unwrap().len(), 1);
}

#[test]
fn an_installation_that_was_cut_can_be_finished_or_taken_away() {
    let world = World::new();
    let mut ana = world.person();
    let skill = skill_with(
        &ana,
        "Voice",
        "Write like me.",
        &[("references/a.md", b"One."), ("references/b.md", b"Two.")],
    );
    let dir = ana.desk.home.join(".claude/skills/voice");
    install(&ana, &skill, "claude_code", false).unwrap();
    // The light went out after the first file: the list was already written.
    fs::remove_file(dir.join("references/b.md")).unwrap();
    world.again(&mut ana);
    assert!(ana.ask(ListInstalled {}).unwrap()[0].changed_outside);
    install(&ana, &skill, "claude_code", true).unwrap();
    assert!(!ana.ask(ListInstalled {}).unwrap()[0].changed_outside);

    // A new version that cannot be written leaves the one before in the list, and nothing without an owner.
    let library = data(&ana).join("libraries/personal/skills/voice/references");
    fs::remove_file(library.join("a.md")).unwrap();
    fs::write(library.join("c.md"), "Three.").unwrap();
    fs::write(library.join("d.md"), "Four.").unwrap();
    ana.service.notice_changes();
    fs::create_dir_all(dir.join("references/d.md/in the way")).unwrap();
    assert!(install(&ana, &skill, "claude_code", false).is_err());
    let state = &ana.ask(ListInstalled {}).unwrap()[0];
    assert!(state.outdated && !state.changed_outside, "{state:?}");
    assert!(!dir.join("references/c.md").exists() && dir.join("references/a.md").exists());
    fs::remove_dir_all(dir.join("references/d.md")).unwrap();
    install(&ana, &skill, "claude_code", false).unwrap();
    assert_eq!(names(&dir.join("references")), ["b.md", "c.md", "d.md"]);

    // The first time, nothing is left behind.
    let other = ana.save(MINE, ItemKind::Skill, "Other", "x").card.item;
    let in_the_way = ana.desk.home.join(".agents");
    fs::write(&in_the_way, "a file").unwrap();
    assert!(install(&ana, &other, "codex", false).is_err());
    fs::remove_file(&in_the_way).unwrap();
    assert_eq!(ana.ask(ListInstalled {}).unwrap().len(), 1);
    install(&ana, &other, "codex", false).unwrap();
}

#[test]
fn a_name_that_the_program_already_uses_is_said() {
    let world = World::new();
    let ana = world.person();
    let put = |kind, title: &str| {
        let item = ana.save(MINE, kind, title, "x").card.item;
        install(&ana, &item, "claude_code", false)
            .unwrap()
            .same_name
    };
    assert!(put(ItemKind::Skill, "Code review"));
    assert!(put(ItemKind::Agent, "General purpose"));
    assert!(!put(ItemKind::Skill, "My voice"));
    assert!(!put(ItemKind::Agent, "Code review"));
    let said = ana.ask(ListInstalled {}).unwrap();
    assert_eq!(said.iter().filter(|i| i.same_name).count(), 2);
}

/// The place in the AI program has the name of the item: with another title it would be there twice, and the program would
/// go on reading the first one.
#[test]
fn a_skill_with_a_new_name_is_not_left_installed_twice() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Work", "");
    let old = ana.save(&ours, ItemKind::Skill, "Voice", "One.").card.item;
    install(&ana, &old, "claude_code", false).unwrap();
    install(&ana, &old, "codex", false).unwrap();
    let skills = ana.desk.home.join(".claude/skills");
    let shared = ana.desk.home.join(".agents/skills");
    let mut now = ana.item(&old);
    now.meta.title = "Tone".into();
    let new = SaveItem {
        library: ours.clone(),
        path: Some(old.path.clone()),
        draft: ItemDraft {
            lang: library_core::Lang::En,
            meta: now.meta,
            body: "Two.".into(),
        },
        expected: Some(now.fingerprint),
    };
    let new = ana.ask(SaveItemOrder { save: new }).unwrap().card.item;
    assert_eq!(new.path.slug, "tone");

    // What the person changed by hand is asked about, also if it has to go because of the new name.
    fs::write(skills.join("voice/SKILL.md"), "mine").unwrap();
    let error = install(&ana, &new, "claude_code", false).unwrap_err();
    assert_eq!(error.code, ErrorCode::ChangedMeanwhile);
    install(&ana, &new, "claude_code", true).unwrap();
    assert_eq!(names(&skills), ["tone"]);
    assert_eq!(names(&shared), ["voice"], "each program is updated apart");
    let notes = shared.join("voice/references/notes.txt");
    write(&notes, "Of the person.");
    let error = install(&ana, &new, "codex", false).unwrap_err();
    assert_eq!(error.code, ErrorCode::ChangedMeanwhile);
    fs::remove_dir_all(shared.join("voice")).unwrap();
    install(&ana, &new, "codex", false).expect("nothing is left to ask about");
    assert_eq!(names(&shared), ["tone"]);
    let all = ana.ask(ListInstalled {}).unwrap();
    assert!(all.len() == 2 && all.iter().all(|i| !i.outdated && !i.changed_outside));
    for tool in ["claude_code", "codex"] {
        let (item, tool) = (new.clone(), tool.into());
        ana.ask(UninstallItem { item, tool }).unwrap();
    }
    assert!(names(&skills).is_empty() && names(&shared).is_empty());
}

/// The folder of an AI program can be in a disk that is not always connected.
#[test]
fn what_is_installed_in_a_disk_that_is_not_there_is_not_forgotten() {
    let world = World::new();
    let ana = world.person();
    let voice = |library: &str| ana.save(library, ItemKind::Skill, "Voice", "x").card.item;
    let mine = voice(MINE);
    install(&ana, &mine, "claude_code", false).unwrap();
    let list = || ana.ask(ListInstalled {}).unwrap();
    let (folder, away) = [".claude", "away"].map(|n| ana.desk.home.join(n)).into();
    fs::rename(&folder, &away).unwrap();
    assert!(list().is_empty());
    fs::rename(&away, &folder).unwrap();
    assert!(list().len() == 1 && !list()[0].changed_outside);
    install(&ana, &mine, "claude_code", false).unwrap();

    // Another item can take a place where nothing is left.
    fs::remove_dir_all(folder.join("skills")).unwrap();
    let other = voice(&ana.new_library("Work", ""));
    install(&ana, &other, "claude_code", false).unwrap();
    assert!(list().len() == 1 && list()[0].item == other);
}
