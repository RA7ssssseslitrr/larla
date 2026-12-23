//! What is decided and what is said about the AI programs, without the page, to be able to test it.

use app_shared::{AiAccess, AiTool, ApiError, ErrorCode, InstalledItem, LibraryInfo, LibraryKind};
use library_core::ItemKind;

/// The switch goes on: with nothing chosen it would do nothing, so what is of the person and what comes with the program
/// is chosen. What others write is chosen by the person.
pub fn turn_on(ai: &mut AiAccess, libraries: &[LibraryInfo]) {
    ai.enabled = true;
    if !libraries.iter().any(|l| ai.libraries.contains(&l.id)) {
        ai.libraries = libraries
            .iter()
            .filter(|l| matches!(l.kind, LibraryKind::Personal | LibraryKind::Community))
            .map(|l| l.id.clone())
            .collect();
    }
}

/// An AI cannot write where it cannot read.
pub fn let_read(ai: &mut AiAccess, library: &str, on: bool) {
    ai.libraries.retain(|l| l != library);
    if on {
        ai.libraries.push(library.to_owned());
    } else if ai.write_to.as_deref() == Some(library) {
        ai.write_to = None;
    }
}

/// Where an AI could write: what it can read, the person can change and lives only on this computer. In one that is
/// shared, what an AI writes would reach other people, and their AIs, without anybody having read it.
pub fn can_write<'a>(ai: &AiAccess, libraries: &'a [LibraryInfo]) -> Vec<&'a LibraryInfo> {
    libraries
        .iter()
        .filter(|l| {
            let own = matches!(l.kind, LibraryKind::Personal | LibraryKind::Local);
            own && l.can_edit && l.remote.is_none() && ai.libraries.contains(&l.id)
        })
        .collect()
}

/// Where AIs write now. What was chosen before its library was shared no longer counts.
pub fn writes_to(ai: &AiAccess, libraries: &[LibraryInfo]) -> Option<String> {
    can_write(ai, libraries)
        .iter()
        .map(|l| &l.id)
        .find(|id| ai.write_to.as_ref() == Some(id))
        .cloned()
}

/// The one that was chosen, when it has been shared since then: AIs stopped writing in it without the person asking for it.
pub fn shared_since<'a>(ai: &AiAccess, libraries: &'a [LibraryInfo]) -> Option<&'a LibraryInfo> {
    let chosen = ai.write_to.as_ref()?;
    libraries
        .iter()
        .find(|l| l.id == *chosen && l.remote.is_some())
}

/// Where the text that connects a program goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paste {
    /// In a file of settings.
    File,
    /// In a terminal, as an order.
    Terminal,
    /// The program does not know that one: it can only say what to look for.
    SomeSettings,
}

pub fn where_to_paste(tool: &AiTool) -> Paste {
    if tool.config_file.is_some() {
        Paste::File
    } else if tool.name.is_empty() {
        Paste::SomeSettings
    } else {
        Paste::Terminal
    }
}

/// Where this kind of item goes in a program; `None`: that program does not take them.
pub fn folder_of(tool: &AiTool, kind: ItemKind) -> Option<&str> {
    match kind {
        ItemKind::Skill => tool.skills_folder.as_deref(),
        ItemKind::Agent => tool.agents_folder.as_deref(),
        _ => None,
    }
}

/// The whole address of what would be written: a folder for a skill, a file for an agent.
pub fn place_of(folder: &str, kind: ItemKind, slug: &str) -> String {
    let mark = if folder.contains('\\') && !folder.contains('/') {
        '\\'
    } else {
        '/'
    };
    let end = if kind == ItemKind::Agent { ".md" } else { "" };
    format!("{}{mark}{slug}{end}", folder.trim_end_matches(mark))
}

/// It was put there with the name that the item had before: putting it again gives it the name of now, and that whole copy
/// goes to the trash.
pub fn has_old_name(there: &InstalledItem, tools: &[AiTool]) -> bool {
    let kind = there.item.path.kind;
    let tool = tools.iter().find(|t| t.id == there.tool);
    tool.and_then(|t| folder_of(t, kind)).is_some_and(|folder| {
        // Something in another folder is not touched.
        there.path.starts_with(folder)
            && there.path != place_of(folder, kind, &there.item.path.slug)
    })
}

/// What the person loses if what is there is changed for the one of the library.
pub fn what_is_lost(there: Option<&InstalledItem>, tools: &[AiTool]) -> &'static str {
    if there.is_some_and(|i| has_old_name(i, tools)) {
        "ai.replace_text_old"
    } else {
        "ai.replace_text"
    }
}

/// The other programs that look in the same folder: what is put there is seen by all of them.
pub fn also_seen_by(tools: &[AiTool], tool: &AiTool, kind: ItemKind) -> Vec<String> {
    let folder = folder_of(tool, kind);
    tools
        .iter()
        .filter(|t| t.id != tool.id && t.found && folder.is_some() && folder_of(t, kind) == folder)
        .map(|t| t.name.clone())
        .collect()
}

/// How something that was put in a program is with respect to the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    Fine,
    Newer,
    /// Changed by hand there: putting the one of the library again would lose it.
    Changed,
    NewerAndChanged,
    /// It is no longer in the library: it can only be taken away.
    Gone,
}

pub fn condition(item: &InstalledItem) -> Condition {
    match (item.outdated, item.changed_outside) {
        _ if item.gone => Condition::Gone,
        (false, false) => Condition::Fine,
        (true, false) => Condition::Newer,
        (false, true) => Condition::Changed,
        (true, true) => Condition::NewerAndChanged,
    }
}

/// Failures of installing that have a sentence of their own: the general one does not say what to do here.
pub fn install_words(error: &ApiError) -> Option<&'static str> {
    match (error.code, error.field.as_deref()) {
        (ErrorCode::NotAllowed, Some("trust")) => Some("ai.error_trust"),
        (ErrorCode::NotAllowed, Some("by_ai" | "ai")) => Some("ai.error_by_ai"),
        (ErrorCode::AlreadyExists, _) => Some("ai.error_name_taken"),
        (ErrorCode::ChangedMeanwhile, _) => Some("ai.error_changed"),
        (ErrorCode::Unsupported, _) => Some("ai.error_not_taken"),
        (ErrorCode::NotFound, _) => Some("ai.error_gone"),
        _ => None,
    }
}

/// Installing waits for the person: they have to look at the text, or say that they trust who writes it. Both are done in
/// the page of the item.
pub fn needs_a_look(error: &ApiError) -> bool {
    let field = error.field.as_deref();
    error.code == ErrorCode::NotAllowed && matches!(field, Some("trust" | "by_ai" | "ai"))
}

/// The same for connecting.
pub fn connect_words(error: &ApiError) -> Option<&'static str> {
    match (error.code, error.field.as_deref()) {
        (ErrorCode::Unsupported, Some("config_file")) => Some("ai.error_settings"),
        (ErrorCode::ChangedMeanwhile, _) => Some("ai.error_settings_changed"),
        (ErrorCode::NotFound, _) => Some("ai.error_no_program"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use app_shared::{ItemRef, RemoteInfo, SyncState};
    use library_core::{ItemPath, Lang};

    use super::*;

    fn library(id: &str, kind: LibraryKind, can_edit: bool) -> LibraryInfo {
        LibraryInfo {
            id: id.into(),
            name: id.into(),
            description: String::new(),
            kind,
            color: "#000000".into(),
            items: 1,
            can_edit,
            remote: None,
            sync: SyncState::LocalOnly,
            trusted: true,
            unsent: 0,
            shut: false,
            apart: 0,
        }
    }

    fn all() -> Vec<LibraryInfo> {
        vec![
            library("personal", LibraryKind::Personal, true),
            library("community", LibraryKind::Community, false),
            library("recipes", LibraryKind::Local, true),
            library("team", LibraryKind::Shared, true),
        ]
    }

    #[test]
    fn turning_it_on_chooses_something_and_respects_what_was_chosen() {
        let mut ai = AiAccess::default();
        turn_on(&mut ai, &all());
        assert!(ai.enabled);
        assert_eq!(ai.libraries, ["personal", "community"]);
        assert_eq!(ai.write_to, None);

        let mut ai = AiAccess {
            libraries: vec!["team".into()],
            ..AiAccess::default()
        };
        turn_on(&mut ai, &all());
        assert_eq!(ai.libraries, ["team"]);

        // The one that was chosen is no longer on this computer.
        let mut ai = AiAccess {
            libraries: vec!["gone".into()],
            ..AiAccess::default()
        };
        turn_on(&mut ai, &all());
        assert_eq!(ai.libraries, ["personal", "community"]);
    }

    #[test]
    fn an_ai_does_not_write_where_it_does_not_read() {
        let mut ai = AiAccess {
            enabled: true,
            libraries: vec!["personal".into(), "community".into()],
            write_to: Some("personal".into()),
        };
        let names = |ai: &AiAccess| {
            can_write(ai, &all())
                .iter()
                .map(|l| l.id.clone())
                .collect::<Vec<_>>()
        };
        // The one of the community cannot be changed by the person either.
        assert_eq!(names(&ai), ["personal"]);
        let_read(&mut ai, "community", false);
        assert_eq!(ai.write_to.as_deref(), Some("personal"));
        let_read(&mut ai, "personal", false);
        assert_eq!(ai.write_to, None);
        assert!(ai.libraries.is_empty());
        let_read(&mut ai, "team", true);
        let_read(&mut ai, "team", true);
        assert_eq!(ai.libraries, ["team"]);
    }

    #[test]
    fn an_ai_only_writes_in_what_lives_in_this_computer() {
        let mut all = all();
        let ai = AiAccess {
            enabled: true,
            libraries: all.iter().map(|l| l.id.clone()).collect(),
            write_to: Some("recipes".into()),
        };
        let places: Vec<_> = can_write(&ai, &all).iter().map(|l| &l.id).collect();
        assert_eq!(places, ["personal", "recipes"]);
        assert_eq!(writes_to(&ai, &all).as_deref(), Some("recipes"));
        assert_eq!(shared_since(&ai, &all), None);

        // It is shared after being chosen.
        all[2].remote = Some(RemoteInfo {
            url: "https://example.com/ana/recetas".into(),
            host: "example.com".into(),
            owner: "ana".into(),
            repo: "recetas".into(),
            visibility: None,
            role: None,
            whole_organization: false,
        });
        assert_eq!(writes_to(&ai, &all), None);
        assert_eq!(
            shared_since(&ai, &all).map(|l| l.id.as_str()),
            Some("recipes")
        );
    }

    #[test]
    fn what_has_to_be_looked_at_first_is_told_from_the_other_failures() {
        let refused = |code, field: &str| ApiError::new(code).field(field);
        for field in ["trust", "by_ai"] {
            let error = refused(ErrorCode::NotAllowed, field);
            assert!(
                needs_a_look(&error) && install_words(&error).is_some(),
                "{field}"
            );
        }
        assert!(!needs_a_look(&refused(ErrorCode::NotAllowed, "library")));
        assert!(!needs_a_look(&ErrorCode::ChangedMeanwhile.into()));
        let busy = refused(ErrorCode::ChangedMeanwhile, "config_file");
        assert_eq!(connect_words(&busy), Some("ai.error_settings_changed"));
    }

    #[test]
    fn it_is_told_who_else_sees_the_same_folder() {
        let tool = |id: &str, found, skills: Option<&str>| AiTool {
            id: id.into(),
            name: id.to_uppercase(),
            found,
            connected: false,
            other_folder: None,
            can_connect: false,
            config_file: None,
            copies: None,
            snippet: String::new(),
            takes_skills: skills.is_some(),
            takes_agents: false,
            skills_folder: skills.map(Into::into),
            agents_folder: None,
        };
        let tools = [
            tool("a", true, Some("/common")),
            tool("b", true, Some("/common")),
            tool("c", false, Some("/common")),
            tool("d", true, Some("/own")),
            tool("e", true, None),
        ];
        let seen = |n: usize, kind| also_seen_by(&tools, &tools[n], kind);
        assert_eq!(seen(0, ItemKind::Skill), ["B"]);
        assert!(seen(3, ItemKind::Skill).is_empty());
        // Neither of them takes agents: that is not the same folder.
        assert!(seen(0, ItemKind::Agent).is_empty());
    }

    #[test]
    fn a_copy_with_the_old_name_is_lost_whole() {
        let tool = |folder: &str| AiTool {
            id: "a".into(),
            name: "A".into(),
            found: true,
            connected: false,
            other_folder: None,
            can_connect: false,
            config_file: None,
            copies: None,
            snippet: String::new(),
            takes_skills: true,
            takes_agents: false,
            skills_folder: Some(folder.into()),
            agents_folder: None,
        };
        let there = |path: &str| InstalledItem {
            item: ItemRef {
                library: "personal".into(),
                path: ItemPath {
                    kind: ItemKind::Skill,
                    slug: "voz".into(),
                },
            },
            lang: Lang::Es,
            title: "Voz".into(),
            tool: "a".into(),
            path: path.into(),
            outdated: true,
            changed_outside: true,
            gone: false,
            same_name: false,
        };
        assert_eq!(condition(&there("/x")), Condition::NewerAndChanged);
        let gone = InstalledItem {
            gone: true,
            ..there("/x")
        };
        assert_eq!(condition(&gone), Condition::Gone);
        for (folder, path, old) in [
            ("/ana/skills", "/ana/skills/voz", false),
            ("/ana/skills", "/ana/skills/mi-voz", true),
            ("/ana/skills", "/other/mi-voz", false),
            (r"C:\Ana\skills", r"C:\Ana\skills\voz", false),
            (r"C:\Ana\skills", r"C:\Ana\skills\mi-voz", true),
        ] {
            assert_eq!(has_old_name(&there(path), &[tool(folder)]), old, "{path}");
        }
        assert!(!has_old_name(&there("/ana/skills/mi-voz"), &[]));
        assert_eq!(what_is_lost(None, &[]), "ai.replace_text");
    }

    #[test]
    fn the_place_is_written_as_in_each_system() {
        for (folder, kind, place) in [
            (
                "/home/ana/.claude/skills",
                ItemKind::Skill,
                "/home/ana/.claude/skills/voz",
            ),
            (
                "/home/ana/.claude/agents/",
                ItemKind::Agent,
                "/home/ana/.claude/agents/voz.md",
            ),
            (
                r"C:\Users\Ana\.claude\agents",
                ItemKind::Agent,
                r"C:\Users\Ana\.claude\agents\voz.md",
            ),
        ] {
            assert_eq!(place_of(folder, kind, "voz"), place);
        }
    }
}
