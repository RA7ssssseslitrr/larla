//! The AI programs of this computer, and connecting them to the library. How their settings are changed is in
//! [`crate::other_settings`], and putting skills and agents where they look for them, in [`crate::installing`].

use std::fs;
use std::path::{Path, PathBuf};

use app_shared::*;

use crate::Service;
use crate::error::{disk, fail};
use crate::other_settings::{
    CONNECTOR, CONNECTOR_ARGUMENT, DATA_DIR, Entry, OtherFile, Shape, folder_of_copies, newest_copy,
};

/// A program and where it keeps its things.
pub(crate) struct Tool {
    pub id: &'static str,
    name: &'static str,
    /// Its folder: if it is there, the program has been used on this computer.
    folder: PathBuf,
    settings: Option<(PathBuf, Shape)>,
    pub skills: Option<PathBuf>,
    pub agents: Option<PathBuf>,
}

impl Service {
    fn variable(&self, name: &str) -> Option<PathBuf> {
        self.system
            .variable(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    }

    /// The programs that it knows how to use. Every place comes from their own documentation: see `docs/AI-PROGRAMS.md`.
    fn known_tools(&self) -> Vec<Tool> {
        let Some(home) = self.system.home() else {
            return Vec::new();
        };
        // Where each system keeps the settings of the programs.
        let programs = if cfg!(windows) {
            self.variable("APPDATA")
                .unwrap_or_else(|| home.join("AppData").join("Roaming"))
        } else if cfg!(target_os = "macos") {
            home.join("Library").join("Application Support")
        } else {
            self.variable("XDG_CONFIG_HOME")
                .unwrap_or_else(|| home.join(".config"))
        };
        let desktop = self
            .store_folder(&home)
            .unwrap_or_else(|| programs.join("Claude"));
        let code = self
            .variable("CLAUDE_CONFIG_DIR")
            .unwrap_or_else(|| home.join(".claude"));
        let codex = self
            .variable("CODEX_HOME")
            .unwrap_or_else(|| home.join(".codex"));
        let gemini = self
            .variable("GEMINI_CLI_HOME")
            .unwrap_or_else(|| home.clone())
            .join(".gemini");
        let copilot = self
            .variable("COPILOT_HOME")
            .unwrap_or_else(|| home.join(".copilot"));
        let cursor = home.join(".cursor");
        let vscode = programs.join("Code").join("User");
        // The folder that Codex, Cursor, Gemini CLI, Copilot and many more agreed on.
        let common = home.join(".agents").join("skills");
        let json = |list, kind| Shape::Json {
            list,
            kind,
            tools: false,
        };
        // Copilot has one place for the terminal and for Visual Studio Code, whose own file (`Code/User/mcp.json`) is only
        // read by the way of working that it is leaving behind.
        let of_copilot = |kind| {
            let shape = Shape::Json {
                list: "mcpServers",
                kind: Some(kind),
                tools: true,
            };
            Some((copilot.join("mcp-config.json"), shape))
        };
        vec![
            Tool {
                id: "claude_desktop",
                name: "Claude Desktop",
                settings: Some((
                    desktop.join("claude_desktop_config.json"),
                    json("mcpServers", None),
                )),
                folder: desktop,
                skills: None,
                agents: None,
            },
            Tool {
                id: "claude_code",
                name: "Claude Code",
                // It writes its own settings all the time: it has an order to add connectors, and that is what is shown.
                settings: None,
                skills: Some(code.join("skills")),
                agents: Some(code.join("agents")),
                folder: code,
            },
            Tool {
                id: "codex",
                name: "Codex",
                settings: Some((codex.join("config.toml"), Shape::Toml)),
                folder: codex,
                skills: Some(common.clone()),
                agents: None,
            },
            Tool {
                id: "cursor",
                name: "Cursor",
                settings: Some((cursor.join("mcp.json"), json("mcpServers", None))),
                folder: cursor,
                skills: Some(common.clone()),
                agents: None,
            },
            Tool {
                id: "gemini",
                name: "Gemini CLI",
                settings: Some((gemini.join("settings.json"), json("mcpServers", None))),
                folder: gemini,
                skills: Some(common.clone()),
                agents: None,
            },
            Tool {
                id: "copilot",
                name: "GitHub Copilot CLI",
                settings: of_copilot("local"),
                folder: copilot.clone(),
                skills: Some(common),
                agents: None,
            },
            Tool {
                id: "vscode",
                name: "Visual Studio Code",
                settings: of_copilot("stdio"),
                folder: vscode,
                skills: None,
                agents: None,
            },
        ]
    }

    /// Claude Desktop from the store of Windows sees another folder as if it were the usual one.
    fn store_folder(&self, home: &Path) -> Option<PathBuf> {
        if !cfg!(windows) {
            return None;
        }
        let local = self
            .variable("LOCALAPPDATA")
            .unwrap_or_else(|| home.join("AppData").join("Local"));
        let mut found: Vec<PathBuf> = fs::read_dir(local.join("Packages"))
            .ok()?
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("Claude_"))
            .map(|e| e.path().join("LocalCache").join("Roaming").join("Claude"))
            .filter(|p| p.is_dir())
            .collect();
        found.sort();
        found.pop()
    }

    pub(crate) fn tool(&self, id: &str) -> ApiResult<Tool> {
        self.known_tools()
            .into_iter()
            .find(|t| t.id == id)
            .ok_or_else(|| ErrorCode::NotFound.into())
    }

    /// What the AI has to start, whole: the person sees exactly what will run.
    fn entry(&self) -> ApiResult<Entry> {
        let not_text = |what| fail(ErrorCode::Unsupported, format!("{what} is not text"));
        let program = self.system.program().ok_or_else(|| {
            fail(
                ErrorCode::Unsupported,
                "the program does not know where it is",
            )
        })?;
        let program = program
            .to_str()
            .map(|p| without_mark(p, program.exists()).to_owned())
            .ok_or_else(|| not_text("the path of the program"))?;
        // The AI program does not know that the libraries are in another place, such as a USB stick.
        let moved = self
            .system
            .variable(DATA_DIR)
            .is_some_and(|v| !v.is_empty());
        let here = std::path::absolute(self.home.dir()).map_err(disk)?;
        let folder = if moved {
            let text = here.to_str().map(str::to_owned);
            Some(text.ok_or_else(|| not_text("the folder of the libraries"))?)
        } else {
            None
        };
        Ok(Entry {
            program,
            here,
            folder,
        })
    }

    fn copies_of(&self, tool: &str) -> PathBuf {
        self.home.dir().join("settings-copies").join(tool)
    }

    pub(crate) fn ai_tools(&self) -> ApiResult<Vec<AiTool>> {
        let entry = self.entry()?;
        let mut tools: Vec<AiTool> = self
            .known_tools()
            .iter()
            .map(|t| describe(t, &entry, &self.copies_of(t.id)))
            .collect();
        let usual = Shape::Json {
            list: "mcpServers",
            kind: None,
            tools: false,
        };
        // Any other program that speaks the same language: nearly all of them take this text.
        tools.push(AiTool {
            id: "other".into(),
            name: String::new(),
            found: false,
            connected: false,
            other_folder: None,
            can_connect: false,
            config_file: None,
            copies: None,
            snippet: usual.with("", Some(&entry))?,
            takes_skills: false,
            takes_agents: false,
            skills_folder: None,
            agents_folder: None,
        });
        Ok(tools)
    }

    /// Shows the settings of a program as they were before, in their folder: the last copy is the one that is looked for.
    pub(crate) fn show_copies(&self, id: &str) -> ApiResult<()> {
        let copies = self.copies_of(self.tool(id)?.id);
        let last = newest_copy(&copies).ok_or(ErrorCode::NotFound)?;
        self.system.reveal(&last)
    }

    pub(crate) fn connect_tool(&self, id: &str, connect: bool) -> ApiResult<AiTool> {
        let tool = self.tool(id)?;
        let Some((file, shape)) = &tool.settings else {
            return Err(ErrorCode::Unsupported.into());
        };
        if !tool.folder.is_dir() {
            return Err(fail(
                ErrorCode::NotFound,
                "that program is not on this computer",
            ));
        }
        let entry = self.entry()?;
        let copies = self.copies_of(tool.id);
        let now = OtherFile::read(file)?;
        if let Some(after) = now.changed(*shape, connect.then_some(&entry))? {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            now.replace(&after, &copies, &name)?;
        }
        Ok(describe(&tool, &entry, &copies))
    }
}

fn describe(tool: &Tool, entry: &Entry, copies: &Path) -> AiTool {
    let folder = |f: &Option<PathBuf>| f.as_ref().map(|f| f.display().to_string());
    let snippet = match &tool.settings {
        Some((_, shape)) => shape.with("", Some(entry)).unwrap_or_default(),
        None => command_line(entry, cfg!(windows)),
    };
    let now = tool
        .settings
        .as_ref()
        .and_then(|(file, shape)| Some((OtherFile::read(file).ok()?, *shape)));
    AiTool {
        id: tool.id.into(),
        name: tool.name.into(),
        found: tool.folder.is_dir(),
        connected: now.as_ref().is_some_and(|(f, shape)| f.has(*shape, entry)),
        other_folder: now.and_then(|(f, shape)| f.other_folder(shape, entry)),
        can_connect: tool.settings.is_some(),
        config_file: tool.settings.as_ref().map(|(f, _)| f.display().to_string()),
        copies: folder_of_copies(copies),
        snippet,
        takes_skills: tool.skills.is_some(),
        takes_agents: tool.agents.is_some(),
        skills_folder: folder(&tool.skills),
        agents_folder: folder(&tool.agents),
    }
}

/// The command that adds the connector to Claude Code. What it takes from the environment goes first: the program would
/// read the name as one more of them.
fn command_line(entry: &Entry, windows: bool) -> String {
    let env = entry.folder.as_ref().map(|folder| {
        let said = quoted(&format!("{DATA_DIR}={folder}"), windows);
        format!("--env {said} ")
    });
    format!(
        "claude mcp add {}--scope user {CONNECTOR} -- {} {CONNECTOR_ARGUMENT}",
        env.unwrap_or_default(),
        quoted(&entry.program, windows)
    )
}

/// For a terminal: a path can have spaces, and marks that mean something there.
fn quoted(text: &str, windows: bool) -> String {
    // PowerShell also takes the curly ones that people and other programs write as if they were quotes.
    const SINGLE: [char; 5] = ['\'', '‘', '’', '‚', '‛'];
    const IN_DOUBLE: [char; 6] = ['$', '`', '"', '“', '”', '„'];
    let plain = text
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "/._-+:=".contains(c));
    if plain {
        return text.into();
    }
    if !windows {
        return format!("'{}'", text.replace('\'', r"'\''"));
    }
    // These work in the two terminals that Windows has.
    if !text.contains(IN_DOUBLE) && !text.contains('%') {
        return format!("\"{text}\"");
    }
    let mut safe = String::with_capacity(text.len() + 8);
    for c in text.chars() {
        safe.push(c);
        if SINGLE.contains(&c) {
            safe.push(c);
        }
    }
    format!("'{safe}'")
}

/// Linux adds this to the path of a program whose file was changed while it was open, which is what an update does. The
/// new one is in the same place.
fn without_mark(path: &str, exists: bool) -> &str {
    match path.strip_suffix(" (deleted)") {
        Some(real) if !exists => real,
        _ => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_that_was_updated_is_still_in_its_place() {
        assert_eq!(without_mark("/opt/it (deleted)", false), "/opt/it");
        assert_eq!(without_mark("/opt/it (deleted)", true), "/opt/it (deleted)");
        assert_eq!(without_mark("/opt/it", false), "/opt/it");
    }

    #[test]
    fn a_path_is_one_word_in_every_terminal() {
        for (path, linux, windows) in [
            ("/opt/it", "/opt/it", "/opt/it"),
            ("/opt/my app/it", "'/opt/my app/it'", "\"/opt/my app/it\""),
            ("/o'neil/it", r"'/o'\''neil/it'", "\"/o'neil/it\""),
            (
                r"C:\Program Files\it.exe",
                r"'C:\Program Files\it.exe'",
                r#""C:\Program Files\it.exe""#,
            ),
            (
                r"C:\$env:TEMP\O'Neil’s\it.exe",
                r"'C:\$env:TEMP\O'\''Neil’s\it.exe'",
                r"'C:\$env:TEMP\O''Neil’’s\it.exe'",
            ),
            (
                r"C:\a`b\100%\it.exe",
                r"'C:\a`b\100%\it.exe'",
                r"'C:\a`b\100%\it.exe'",
            ),
        ] {
            assert_eq!(quoted(path, false), linux);
            assert_eq!(quoted(path, true), windows);
        }
    }

    #[test]
    fn the_command_says_where_the_libraries_are() {
        let mut entry = Entry {
            program: "/opt/it".into(),
            here: "/usb stick/data".into(),
            folder: None,
        };
        assert_eq!(
            command_line(&entry, false),
            format!("claude mcp add --scope user {CONNECTOR} -- /opt/it mcp")
        );
        entry.folder = Some("/usb stick/data".into());
        assert_eq!(
            command_line(&entry, false),
            format!(
                "claude mcp add --env 'LIBRARY_DATA_DIR=/usb stick/data' --scope user {CONNECTOR} -- /opt/it mcp"
            )
        );
    }
}
