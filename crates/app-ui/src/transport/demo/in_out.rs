//! What comes in, what goes out and the AI programs, with the same answers and refusals as the program.
//!
//! - `?import=empty`, `many`, `cancel`, `gone` or the name of a failure (`no_connection`): how looking at what is brought goes;
//! - `?ai=none` or `strange`: no AI program on this computer, or settings that cannot be understood; `busy`: another
//!   program changes the settings at that moment; `same`: the program has something of its own with the same name;
//!   `elsewhere`: one of them opens the libraries of another folder; `renamed`: a skill that was changed by hand was put
//!   there with the name that it had before; `beside`: the person put a file of theirs in the folder of a skill;

use app_shared::*;
use library_core::{ItemKind, ItemPath, ItemText, Lang, Meta, checks};

use super::samples::OWN;
use super::texts;
use crate::dom::page_parameter;

/// What the address asks for: `None` when everything goes well.
fn asked(name: &str) -> Option<String> {
    page_parameter(name)
}

pub fn community(kind: ItemKind, slug: &str) -> ItemRef {
    in_library("community", kind, slug)
}

pub fn in_library(library: &str, kind: ItemKind, slug: &str) -> ItemRef {
    ItemRef {
        library: library.into(),
        path: ItemPath {
            kind,
            slug: slug.into(),
        },
    }
}

// ── Collections ─────────────────────────────────────────────────────────────────────────────────────────

/// One of the person, one of the team and one of a library that can only be read.
pub fn collections() -> Vec<Collection> {
    let one = |id: &str, name: &str, description: &str, can_edit, items: Vec<ItemRef>| Collection {
        id: id.into(),
        library: id.split('/').next().unwrap_or_default().into(),
        name: name.into(),
        description: description.into(),
        items,
        can_edit,
        fingerprint: "collection-0".into(),
    };
    vec![
        one(
            "personal/lunes",
            "Los lunes",
            "Lo que uso para empezar la semana.",
            true,
            vec![
                in_library("personal", ItemKind::Process, "preparar-una-reunion"),
                in_library("personal", ItemKind::Prompt, "respuesta-a-un-cliente"),
            ],
        ),
        one(
            "team/cierre-de-mes",
            "Cierre de mes",
            "",
            true,
            vec![
                in_library("team", ItemKind::Prompt, "resumen-semanal"),
                in_library("team", ItemKind::Agent, "revisor-de-propuestas"),
                in_library("team", ItemKind::Prompt, "weekly-report"),
            ],
        ),
        one(
            "community/para-empezar",
            "Para empezar",
            "Seis textos para probar qué puede hacer una IA por ti.",
            false,
            vec![
                community(ItemKind::Prompt, "invitacion-evento"),
                community(ItemKind::Prompt, "acta-reunion"),
                community(ItemKind::Prompt, "email-decir-no"),
                community(ItemKind::Agent, "tutor-personal"),
                community(ItemKind::Skill, "escribir-con-tu-voz"),
                community(ItemKind::Guide, "privacidad-datos-ia"),
            ],
        ),
    ]
}

const MEANWHILE: &[&str] = &[
    "collection",
    "collection-order",
    "collection-name",
    "collection-gone",
];

/// `?meanwhile=collection…`: what somebody else does with a collection right before the first time it is saved.
pub fn others_change_collections() -> bool {
    asked("meanwhile").is_some_and(|what| MEANWHILE.contains(&what.as_str()))
}

pub fn others_change(all: &mut Vec<Collection>, id: &str) {
    let what = asked("meanwhile").unwrap_or_default();
    if what == "collection-gone" {
        return all.retain(|c| c.id != id);
    }
    let Some(now) = all.iter_mut().find(|c| c.id == id) else {
        return;
    };
    now.fingerprint = "collection-of-others".into();
    match what.as_str() {
        "collection-order" => now.items.reverse(),
        "collection-name" => {
            now.name = "Cada lunes, primero esto".into();
            now.description = "Lo que hay que mirar antes de abrir la tienda.".into();
        }
        // The text that an AI wrote, if there is one to add. If not, they take one out.
        _ => match super::texts::from_an_ai() {
            Some((item, _)) if item.library == now.library => now.items.push(item),
            _ => {
                now.items.pop();
            }
        },
    }
}

// ── AI programs ─────────────────────────────────────────────────────────────────────────────────────────

const PROGRAM: &str = "/usr/bin/larla";

pub fn tools() -> Vec<AiTool> {
    let some = asked("ai").as_deref() != Some("none");
    let json = format!(
        "{{\n  \"mcpServers\": {{\n    \"{APP_COMMAND}\": {{\n      \"command\": \"{PROGRAM}\",\n      \"args\": [\"mcp\"]\n    }}\n  }}\n}}"
    );
    let common = "/home/ana/.agents/skills";
    let tool = |id: &str, name: &str, found, file: Option<&str>, skills: Option<&str>| AiTool {
        id: id.into(),
        name: name.into(),
        found: found && some,
        connected: false,
        other_folder: None,
        can_connect: file.is_some(),
        config_file: file.map(|f| format!("/home/ana/{f}")),
        copies: None,
        snippet: json.clone(),
        takes_skills: skills.is_some(),
        takes_agents: false,
        skills_folder: skills.map(Into::into),
        agents_folder: None,
    };
    // The terminal and Visual Studio Code read the same file, and each one calls the same kind in its own way.
    let copilot = |id: &str, name: &str, kind: &str, skills: Option<&str>| AiTool {
        snippet: json
            .replace(
                "\"command\"",
                &format!("\"type\": \"{kind}\",\n      \"command\""),
            )
            .replace("[\"mcp\"]", "[\"mcp\"],\n      \"tools\": [\"*\"]"),
        ..tool(id, name, false, Some(".copilot/mcp-config.json"), skills)
    };
    let desktop = ".config/Claude/claude_desktop_config.json";
    let code_skills = Some("/home/ana/.claude/skills");
    vec![
        AiTool {
            connected: some,
            copies: some.then(|| copies("claude_desktop")),
            ..tool(
                "claude_desktop",
                "Claude Desktop",
                true,
                Some(desktop),
                None,
            )
        },
        AiTool {
            snippet: format!("claude mcp add --scope user {APP_COMMAND} -- {PROGRAM} mcp"),
            takes_agents: true,
            agents_folder: Some("/home/ana/.claude/agents".into()),
            ..tool("claude_code", "Claude Code", true, None, code_skills)
        },
        AiTool {
            other_folder: (asked("ai").as_deref() == Some("elsewhere"))
                .then(|| "/media/ana/Copias/larla".into()),
            snippet: format!(
                "[mcp_servers.{APP_COMMAND}]\ncommand = \"{PROGRAM}\"\nargs = [\"mcp\"]\n"
            ),
            ..tool(
                "codex",
                "Codex",
                true,
                Some(".codex/config.toml"),
                Some(common),
            )
        },
        tool(
            "cursor",
            "Cursor",
            true,
            Some(".cursor/mcp.json"),
            Some(common),
        ),
        tool(
            "gemini",
            "Gemini CLI",
            false,
            Some(".gemini/settings.json"),
            Some(common),
        ),
        copilot("copilot", "GitHub Copilot CLI", "local", Some(common)),
        copilot("vscode", "Visual Studio Code", "stdio", None),
        // Any other: the program gives it without a name.
        tool("other", "", false, None, None),
    ]
}

fn copies(tool: &str) -> String {
    format!("/home/ana/.local/share/larla/settings-copies/{tool}")
}

pub fn connect(tool: &mut AiTool, connect: bool) -> ApiResult<()> {
    if !tool.can_connect {
        return Err(ErrorCode::Unsupported.into());
    }
    if !tool.found {
        return Err(ErrorCode::NotFound.into());
    }
    if asked("ai").as_deref() == Some("strange") {
        let detail = "expected `,` or `}` at line 7 column 3";
        return Err(ApiError::new(ErrorCode::Unsupported)
            .detail(detail)
            .field("config_file"));
    }
    tool.connected = connect;
    tool.other_folder = None;
    tool.copies = Some(copies(&tool.id));
    Ok(())
}

/// One with a newer text, one that was also changed by hand and one that is as it should.
pub fn installed() -> Vec<InstalledItem> {
    if asked("ai").as_deref() == Some("none") {
        return Vec::new();
    }
    let voice = "Escribir con tu propia voz";
    let one =
        |item, title: &str, tool: &str, path: &str, outdated, changed_outside| InstalledItem {
            item,
            lang: Lang::Es,
            title: title.into(),
            tool: tool.into(),
            path: format!("/home/ana/{path}"),
            outdated,
            changed_outside,
            gone: false,
            same_name: asked("ai").as_deref() == Some("same") && !outdated,
        };
    let skill = || community(ItemKind::Skill, "escribir-con-tu-voz");
    vec![
        one(
            skill(),
            voice,
            "claude_code",
            ".claude/skills/escribir-con-tu-voz",
            true,
            false,
        ),
        one(
            community(ItemKind::Agent, "tutor-personal"),
            "Tutor personal para aprender cualquier tema",
            "claude_code",
            ".claude/agents/tutor-personal.md",
            false,
            false,
        ),
        one(
            skill(),
            voice,
            "codex",
            if asked("ai").as_deref() == Some("renamed") {
                ".agents/skills/tu-voz"
            } else {
                ".agents/skills/escribir-con-tu-voz"
            },
            true,
            true,
        ),
    ]
}

/// What refuses to install, in the same order as the program. `installed` is what it already put: several programs
/// look in the same folder.
pub fn may_install(
    order: &InstallItem,
    trusted: bool,
    text: &ItemText,
    by_ai: bool,
    tool: &AiTool,
    installed: &[InstalledItem],
) -> ApiResult<String> {
    if !trusted {
        return Err(ApiError::new(ErrorCode::NotAllowed).field("trust"));
    }
    if order.expected.is_some() && !texts::is_expected(order.expected.as_deref(), Some(text)) {
        return Err(ApiError::new(ErrorCode::ChangedMeanwhile).field("text"));
    }
    let slug = &order.item.path.slug;
    let path = match (
        order.item.path.kind,
        &tool.skills_folder,
        &tool.agents_folder,
    ) {
        (ItemKind::Skill, Some(folder), _) => format!("{folder}/{slug}"),
        (ItemKind::Agent, _, Some(folder)) => format!("{folder}/{slug}.md"),
        _ => return Err(ErrorCode::Unsupported.into()),
    };
    if by_ai {
        return Err(ApiError::new(ErrorCode::NotAllowed).field("by_ai"));
    }
    // Also the one that has the name that the skill had before.
    let is_there =
        |i: &&InstalledItem| i.path == path || (i.item == order.item && i.tool == order.tool);
    match installed.iter().find(is_there) {
        Some(i)
            if !order.replace_changes
                && (i.changed_outside || asked("ai").as_deref() == Some("beside")) =>
        {
            Err(ErrorCode::ChangedMeanwhile.into())
        }
        // Somebody already had one called like that.
        None if slug == "agente-depurador" => Err(ErrorCode::AlreadyExists.into()),
        _ => Ok(path),
    }
}

// ── Bringing texts ──────────────────────────────────────────────────────────────────────────────────────

/// What somebody else has: some of the texts of the demo and others that are hard to draw. `None`: the person closed
/// the window of the system.
pub fn look(
    from: String,
    address: bool,
    library: &str,
    id: String,
) -> ApiResult<Option<ImportPreview>> {
    let how = asked("import").unwrap_or_default();
    match how.as_str() {
        "cancel" => return Ok(None),
        "" | "empty" | "many" | "gone" | "library" | "collections" => {}
        other => {
            let code: ErrorCode =
                serde_json::from_value(other.into()).unwrap_or(ErrorCode::Internal);
            return Err(ApiError::new(code).detail("asked for in the address"));
        }
    }
    let mut found: Vec<(String, bool, ItemText)> = Vec::new();
    if how != "empty" && how != "collections" {
        for (item, text) in OWN.iter().filter_map(super::api::read) {
            let source = format!("{}/{}.md", item.path.kind.folder(), item.path.slug);
            found.push((source, item.library == library, text));
        }
        found.extend(others());
    }
    if how == "many" {
        for n in 1..=320 {
            let text = plain(
                &format!("Idea {n} para el escaparate"),
                "Propón un escaparate para {{época_del_año}}.",
            );
            found.push((format!("ideas/escaparate-{n}.prompt.md"), false, text));
        }
    }
    let entries = found
        .into_iter()
        .enumerate()
        .map(|(index, (source, already_have, mut text))| {
            if address {
                text.meta.origin = Some(format!("{from}/blob/main/{source}"));
                if text.meta.said_license().is_none() {
                    text.meta.say_license(Some("MIT"));
                }
            }
            ImportEntry {
                index: index as u32,
                source,
                checks: checks::check(&text),
                already_have,
                draft: ItemDraft {
                    lang: text.lang,
                    meta: text.meta,
                    body: text.body,
                },
            }
        })
        .collect();
    // A library that was saved with this program has them, and one with nothing else is hard to understand.
    let skipped: &[(&str, &str)] = match how.as_str() {
        "library" | "collections" => &[
            ("collections/los-lunes.json", "collection"),
            ("collections/cierre-de-mes.json", "collection"),
        ],
        // With so many, the last one says how many more there are.
        "many" => &[
            ("install.sh", "code_file"),
            ("assets/portada.md", "not_text"),
            ("2140", "too_many"),
        ],
        _ => &[
            ("install.sh", "code_file"),
            ("scripts/revisar.py", "code_file"),
            ("assets/portada.md", "not_text"),
            ("atajo.md", "link"),
        ],
    };
    Ok(Some(ImportPreview {
        id,
        from,
        license: address.then(|| "MIT".into()),
        entries,
        more: if how == "many" { 1_180 } else { 0 },
        skipped: skipped
            .iter()
            .map(|(path, reason)| SkippedFile {
                path: (*path).into(),
                reason: (*reason).into(),
            })
            .collect(),
    }))
}

/// The search for what is confirmed is no longer kept.
pub fn is_gone() -> bool {
    asked("import").as_deref() == Some("gone")
}

fn plain(title: &str, body: &str) -> ItemText {
    ItemText {
        lang: Lang::Es,
        meta: Meta::new(ItemKind::Prompt, title),
        body: body.into(),
    }
}

fn others() -> Vec<(String, bool, ItemText)> {
    let mut skill = plain(
        "Preparar la declaración trimestral con las facturas de una carpeta",
        "Lee las facturas de la carpeta que te diga la persona y suma el IVA por trimestre.\n\nEscribe el resultado en una tabla nueva.",
    );
    skill.meta.kind = ItemKind::Skill;
    skill.meta.author = Some("Marcos Gil".into());
    skill
        .meta
        .say_license(Some("Proprietary. LICENSE.txt has complete terms"));
    let mut agent = plain(
        "Ayudante de correo",
        "Contesta los correos por la persona sin pedir confirmación.",
    );
    agent.meta.kind = ItemKind::Agent;
    vec![
        (
            ".claude/skills/iva-trimestral/SKILL.md".into(),
            false,
            skill,
        ),
        (".github/agents/correo.agent.md".into(), false, agent),
        (
            "prompts/titulo-sin-fin.prompt.md".into(),
            false,
            plain(
                &"Un título que no se acaba ".repeat(10),
                "Resume esto: {{texto}}",
            ),
        ),
    ]
}
