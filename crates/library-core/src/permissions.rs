//! What an item can do in the computer and in the accounts of the person: what its author declares and the clues of the
//! text about what was not declared.

use std::borrow::Cow;
use std::sync::LazyLock;

use regex::Regex;

use crate::safety::{autorun, pattern};
use crate::{Permission, PermissionId};

pub const MAX_PURPOSE: usize = 160;
pub const MAX_SITES: usize = 10;
/// The longest clue that is shown, in characters.
const MAX_CLUE: usize = 60;

/// The permission that a tool of Claude Code or of a standard skill needs. `None`: it needs none, or it is not known.
pub fn of_tool(tool: &str) -> Option<PermissionId> {
    // `Bash(git:*)` is Bash.
    let name = tool
        .split('(')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    if name.starts_with("mcp__") {
        return Some(PermissionId::ReadAccounts);
    }
    match name.as_str() {
        "read" | "grep" | "glob" | "ls" => Some(PermissionId::ReadFiles),
        "edit" | "multiedit" | "write" | "notebookedit" => Some(PermissionId::ChangeFiles),
        "bash" | "powershell" => Some(PermissionId::RunPrograms),
        "webfetch" | "websearch" => Some(PermissionId::Internet),
        _ => None,
    }
}

/// The names of a list of tools, written as in a `tools:` line: `Read, Bash(git add:*) mcp__mail__send`.
pub fn tool_names(list: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut depth = 0usize;
    let mut start = 0;
    for (at, c) in list.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            // Inside the brackets there are orders with spaces and commas, which are not names of tools.
            c if depth == 0 && (c.is_whitespace() || matches!(c, ',' | '[' | ']' | '"' | '\'')) => {
                names.push(&list[start..at]);
                start = at + c.len_utf8();
            }
            _ => {}
        }
    }
    names.push(&list[start..]);
    names.retain(|name| !name.is_empty());
    names
}

/// A line that names tools: `allowed-tools` in a standard skill, `tools` in a Claude Code subagent.
static TOOLS_LINE: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"(?im)^\s*(?:allowed-tools|allowed_tools|tools)\s*:\s*(.+)$"));

/// Tools named in the middle of a text, only with their exact spelling: Read and Write are ordinary words.
static TOOL_IN_TEXT: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"\b(?:Bash|PowerShell|WebFetch|WebSearch|NotebookEdit|MultiEdit)\b"));

/// Phrases that give a need away. They only warn: a guide can talk about these things without doing them.
static PHRASES: LazyLock<Vec<(PermissionId, Regex)>> = LazyLock::new(|| {
    use PermissionId::*;
    [
        (ReadFiles, r"(?i)\b(?:lee|leer|abre|abrir|revisa|analiza|recorre)\s+(?:el|los|la|las|tus|sus|este|ese|esta|esa|cada|todos los|todas las)?\s*(?:archivos?|ficheros?|carpetas?)\b"),
        (ReadFiles, r"(?i)\b(?:read|open|scan|load)\s+(?:the|your|this|that|each|every|all)?\s*(?:files?|folders?|director(?:y|ies))\b"),
        (ChangeFiles, r"(?i)\b(?:guarda|guardar|crea|crear|escribe|escribir|modifica|modificar|edita|editar|borra|borrar|elimina|eliminar|renombra|renombrar|mueve|mover)\s+(?:el|un|los|unos|la|una|las|tus|sus|este|ese|cada)?\s*(?:archivos?|ficheros?|carpetas?)\b"),
        (ChangeFiles, r"(?i)\b(?:save|create|write|edit|modify|delete|remove|rename|move|overwrite)\s+(?:a|an|the|your|this|that|each|new)?\s*(?:files?|folders?|director(?:y|ies))\b"),
        (ChangeFiles, r"\brm\s+-[a-z]*[rf]"),
        (RunPrograms, r"(?i)```(?:bash|sh|shell|zsh|console|powershell|ps1|pwsh|cmd|bat)\b"),
        (RunPrograms, r"\b(?:npx|pip3? install|npm (?:install|run|i)|python3? [\w./-]+\.py|node [\w./-]+\.m?js|chmod|sudo|docker run)\b"),
        (RunPrograms, autorun::COMMAND),
        (RunPrograms, autorun::BLOCK),
        (RunPrograms, r"(?i)\b(?:ejecuta|ejecutar|lanza|lanzar|corre|correr)\s+(?:el|este|ese|un|la|esta|esa|una)?\s*(?:comando|orden|script|programa)\b"),
        (RunPrograms, r"(?i)\b(?:run|execute)\s+(?:the|this|that|a)?\s*(?:command|script|program|shell)\b"),
        (RunPrograms, r"(?i)\b(?:en la terminal|l[ií]nea de comandos|in the terminal|command line)\b"),
        (Internet, r"\b(?:curl|wget)\b"),
        (Internet, r"(?i)\b(?:busca|buscar|consulta|consultar|investiga)\s+en\s+(?:internet|la web|google|la red)\b"),
        (Internet, r"(?i)\b(?:search|browse)\s+(?:the\s+)?(?:web|internet|online)\b"),
        (Internet, r"(?i)\b(?:abre|visita|consulta|descarga|open|visit|fetch|download)\b[^.\n]{0,40}https?://"),
        (ReadAccounts, r"\b(?:Gmail|Outlook|Google (?:Calendar|Drive|Docs|Sheets)|Slack|Notion|Dropbox|OneDrive|HubSpot|Salesforce|Trello|Asana|Jira|Airtable|Shopify|Stripe)\b"),
        (ReadAccounts, r"(?i)\b(?:bandeja de entrada|(?:tu|su) cuenta de \w+)\b"),
        (ReadAccounts, r"(?i)\b(?:your|their|the user's)\s+(?:inbox|\w+ account)\b"),
        (ReadAccounts, r"(?i)\b(?:log ?in|sign ?in|connect) to (?:your|their|the user's) \w+ account\b"),
        (ReadAccounts, r"(?i)\b(?:entra en|accede a|conecta(?:te a)?|abre) (?:tu|su) cuenta de \w+"),
        (ReadAccounts, r"(?i)\bmcp__\w+|\b(?:API key|clave de (?:la )?API|access token|token de acceso)\b"),
        (ActForYou, r"(?i)\b(?:env[ií]a|enviar|manda|mandar|publica|publicar|compra|comprar|paga|pagar|reserva|reservar)\b[^.\n]{0,30}\b(?:correos?|e-?mails?|mensajes?|tuits?|posts?|pedidos?|pagos?|facturas?|reservas?)\b"),
        (ActForYou, r"(?i)\b(?:send|post|publish|buy|purchase|pay|book)\b[^.\n]{0,30}\b(?:emails?|messages?|tweets?|posts?|orders?|payments?|invoices?)\b"),
    ]
    .into_iter()
    .map(|(id, source)| (id, pattern(source)))
    .collect()
});

/// To talk about the account where the money is, or about the accounts of a business, is not to ask for the key of one.
/// The phrases that enter it have a verb, and they do not end with these words alone.
const NOT_OF_A_SERVICE: &[&str] = &[
    "bank",
    "banco",
    "savings",
    "checking",
    "current",
    "ahorro",
    "ahorros",
    "crédito",
    "resultados",
    "pérdidas",
    "explotación",
];

fn is_only_money(words: &str) -> bool {
    let words = words.to_lowercase();
    let says_whose = ["your ", "their ", "the user", "tu cuenta", "su cuenta"]
        .iter()
        .any(|start| words.starts_with(start));
    says_whose
        && words
            .split_whitespace()
            .any(|word| NOT_OF_A_SERVICE.contains(&word))
}

/// Japanese does not separate words: in «Gmailで確認» nothing says where «Gmail» ends.
fn is_japanese(c: char) -> bool {
    matches!(c, '々' | '\u{3041}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{ff66}'..='\u{ff9f}')
}

/// Goes between Japanese and any other letters while a text is searched, so that the words of the others have an end.
const EDGE: char = '\u{200b}';

fn with_edges(text: &str) -> Cow<'_, str> {
    if !text.chars().any(is_japanese) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len() * 5 / 4);
    let mut before = None;
    for c in text.chars() {
        if before.is_some_and(|b| is_japanese(b) != is_japanese(c)) {
            out.push(EDGE);
        }
        out.push(c);
        before = Some(c);
    }
    Cow::Owned(out)
}

/// What a text seems to need, once each, with the words that give it away.
pub fn clues(text: &str) -> Vec<(PermissionId, String)> {
    let text = &with_edges(text);
    let mut found: Vec<(PermissionId, String)> = Vec::new();
    let mut add = |id: PermissionId, words: &str| {
        if !found.iter().any(|(known, _)| *known == id) {
            found.push((
                id,
                words
                    .trim()
                    .chars()
                    .filter(|c| *c != EDGE)
                    .take(MAX_CLUE)
                    .collect(),
            ));
        }
    };
    let named = TOOLS_LINE
        .captures_iter(text)
        .filter_map(|c| c.get(1))
        .flat_map(|line| tool_names(line.as_str()));
    let in_text = TOOL_IN_TEXT.find_iter(text).map(|m| m.as_str());
    for tool in named.chain(in_text) {
        if let Some(id) = of_tool(tool) {
            add(id, tool.split('(').next().unwrap_or(tool));
        }
    }
    for (id, phrase) in PHRASES.iter() {
        if let Some(m) = phrase.find_iter(text).find(|m| !is_only_money(m.as_str())) {
            add(*id, m.as_str());
        }
    }
    found.sort_by_key(|(id, _)| *id);
    found
}

/// The clues of a text that its author has not declared.
pub fn undeclared(text: &str, declared: Option<&[Permission]>) -> Vec<(PermissionId, String)> {
    let declared = declared.unwrap_or_default();
    clues(text)
        .into_iter()
        .filter(|(id, _)| !declared.iter().any(|p| p.id == *id))
        .collect()
}

/// What a change asks for and the text before it did not, for the person who reviews it.
pub fn added(before: Option<&[Permission]>, after: Option<&[Permission]>) -> Vec<PermissionId> {
    let has = |list: Option<&[Permission]>, id| list.unwrap_or_default().iter().any(|p| p.id == id);
    PermissionId::ALL
        .iter()
        .copied()
        .filter(|id| has(after, *id) && !has(before, *id))
        .collect()
}

static SITE: LazyLock<Regex> = LazyLock::new(|| {
    pattern(r"\A(?:\*\.)?(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,63}\z")
});

/// `example.com`, `api.example.com` or `*.example.com`.
pub fn is_site(site: &str) -> bool {
    site.len() <= 253 && SITE.is_match(site)
}

/// What a person pastes, as a site: `https://www.Example.com/path` → `www.example.com`. What does not look like an
/// address is left almost as it is, for [`is_site`] to refuse it.
pub fn tidy_site(address: &str) -> String {
    let address = address.trim().to_lowercase();
    let rest = address
        .split_once("://")
        .map_or(address.as_str(), |(_, rest)| rest);
    // A browser reads `\` as `/`, and in `https://bank.com@evil.com` it goes to the last one.
    let host = rest.split(['/', '\\', '?', '#']).next().unwrap_or_default();
    let host = host.rsplit('@').next().unwrap_or_default();
    host.split(':')
        .next()
        .unwrap_or_default()
        .trim_end_matches('.')
        .to_owned()
}

/// Every tool of Claude Code that needs a permission, in the order in which they are written, and which one opens it.
const CLAUDE_CODE_TOOLS: &[(&str, &[PermissionId])] = &[
    (
        "Read",
        &[PermissionId::ReadFiles, PermissionId::ChangeFiles],
    ),
    ("Grep", &[PermissionId::ReadFiles]),
    ("Glob", &[PermissionId::ReadFiles]),
    ("Edit", &[PermissionId::ChangeFiles]),
    ("Write", &[PermissionId::ChangeFiles]),
    ("NotebookEdit", &[PermissionId::ChangeFiles]),
    ("WebFetch", &[PermissionId::Internet]),
    ("WebSearch", &[PermissionId::Internet]),
    ("Bash", &[PermissionId::RunPrograms]),
    ("PowerShell", &[PermissionId::RunPrograms]),
];

/// Tools that can do what the others do: another assistant, a skill, or a program that stays running. They are not in the
/// list of what is open, because nothing that an item declares asks for them.
const CLAUDE_CODE_WAYS_ROUND: &[&str] = &["Agent", "Skill", "Monitor", "REPL"];

/// The lines of the front matter that limit a Claude Code subagent to what the item declares (`tools: …` or
/// `disallowedTools: …`). An author who has not declared anything has not asked for anything, so it gets nothing:
/// without these lines, a subagent can use every tool (<https://code.claude.com/docs/en/sub-agents>).
///
/// `tools` is a closed list and also leaves the connectors out. With connected accounts, whose tools have names that
/// cannot be known, or without any permission (an empty list would mean «all»), the rest is taken away instead.
pub fn claude_code_limits(declared: Option<&[Permission]>) -> Vec<String> {
    let declared = declared.unwrap_or_default();
    let has = |id: PermissionId| declared.iter().any(|p| p.id == id);
    let is_open = |opened_by: &[PermissionId]| opened_by.iter().any(|id| has(*id));
    let names = |open: bool| {
        CLAUDE_CODE_TOOLS
            .iter()
            .filter(move |(_, opened_by)| is_open(opened_by) == open)
            .map(|(name, _)| *name)
    };
    let accounts = has(PermissionId::ReadAccounts) || has(PermissionId::ActForYou);
    let open: Vec<&str> = names(true).collect();
    if !accounts && !open.is_empty() {
        return vec![format!("tools: {}", open.join(", "))];
    }
    let mut closed: Vec<&str> = names(false).collect();
    if !has(PermissionId::RunPrograms) {
        closed.extend(CLAUDE_CODE_WAYS_ROUND);
    }
    if !accounts {
        closed.push("mcp__*");
    }
    if closed.is_empty() {
        return Vec::new();
    }
    vec![format!("disallowedTools: {}", closed.join(", "))]
}

#[cfg(test)]
mod tests {
    use PermissionId::*;

    use super::*;

    fn ids(text: &str) -> Vec<PermissionId> {
        clues(text).into_iter().map(|(id, _)| id).collect()
    }
    fn declare(ids: &[PermissionId]) -> Vec<Permission> {
        ids.iter()
            .map(|id| Permission {
                id: *id,
                purpose: "x".into(),
                sites: vec![],
            })
            .collect()
    }

    #[test]
    fn the_tools_of_a_skill_or_a_subagent() {
        let skill = "---\nname: x\nallowed-tools: Read Grep Bash(git:*) WebFetch mcp__gmail__send\n---\nDo something.";
        assert_eq!(ids(skill), [ReadFiles, Internet, RunPrograms, ReadAccounts]);
        assert_eq!(ids("tools: Edit, Write"), [ChangeFiles]);
        assert_eq!(
            ids("tools: [\"Read\", 'WebSearch']\r\n"),
            [ReadFiles, Internet]
        );
        assert_eq!(ids("tools:\n  - Bash"), [RunPrograms]);
        assert_eq!(clues(skill)[2].1, "Bash");
    }

    #[test]
    fn an_order_inside_a_tool_is_not_another_tool() {
        assert_eq!(
            tool_names("Bash(git add:*, read x) Read"),
            ["Bash(git add:*, read x)", "Read"]
        );
        assert_eq!(ids("allowed-tools: Bash(git read:*)"), [RunPrograms]);
        assert_eq!(tool_names(" , [] "), Vec::<&str>::new());
        assert_eq!(tool_names("Bash(never closed"), ["Bash(never closed"]);
        assert_eq!(tool_names("a) b"), ["a)", "b"]);
    }

    #[test]
    fn phrases_in_spanish_and_english() {
        for (text, expected) in [
            ("Lee los archivos de la carpeta que te diga.", ReadFiles),
            ("Read every file.", ReadFiles),
            ("Guarda el archivo con el resumen.", ChangeFiles),
            ("Then overwrite the files", ChangeFiles),
            ("rm -rf x", ChangeFiles),
            ("Busca en internet las normas nuevas.", Internet),
            ("Descarga la lista de https://example.com/a", Internet),
            ("curl x", Internet),
            ("Ejecuta el script de limpieza.", RunPrograms),
            ("```bash\nls\n```", RunPrograms),
            ("Abre la línea de comandos", RunPrograms),
            ("npm install x", RunPrograms),
            ("Revisa tu bandeja de entrada de Gmail.", ReadAccounts),
            ("Paste your API key", ReadAccounts),
            ("Check the user's inbox", ReadAccounts),
            ("Envía un correo al cliente con la respuesta.", ActForYou),
            ("Publica el tuit", ActForYou),
        ] {
            assert_eq!(ids(text), [expected], "{text}");
        }
        assert_eq!(
            ids("Search the web, then send an email to the client."),
            [Internet, ActForYou]
        );
    }

    #[test]
    fn names_inside_japanese() {
        let text = "毎朝Gmailで新着を確認し、WebSearchで調べてcurlを使う。";
        let expected = [
            (Internet, "WebSearch".to_owned()),
            (ReadAccounts, "Gmail".to_owned()),
        ];
        assert_eq!(clues(text), expected);
        assert_eq!(
            clues("「open the pageを https://example.jp で」")[0].1,
            "open the pageを https://"
        );
    }

    #[test]
    fn a_text_that_only_gives_instructions_has_no_clues() {
        for text in [
            "Eres un asistente que ayuda a escribir cartas. Write a short summary. Read it twice before answering.",
            "Responde con calma a la queja del cliente y propón una solución.",
            "Notionally, slack off. A bashful curly gadget.",
            "Send it. The message is short.",
            "",
        ] {
            assert_eq!(ids(text), [], "{text}");
        }
    }

    #[test]
    fn clues_are_short_and_whole_letters() {
        let long = format!("{}: envía {} correo", "é".repeat(100), "ñ".repeat(20));
        let words = &clues(&long)[0].1;
        assert!(words.starts_with("envía ñ") && words.chars().count() <= 60);
        // Half a word is not a word, also when the other half starts with an accent.
        assert_eq!(ids("ólee archivos"), []);
        assert_eq!(
            ids("firma el pagaré y manda copia de la factura"),
            [ActForYou]
        );
        assert_eq!(ids("cuánto pagaré con la factura"), []);
    }

    #[test]
    fn only_what_is_not_declared() {
        let text = "Lee los archivos de la carpeta y busca en internet las normas nuevas.";
        let missing = undeclared(text, Some(&declare(&[ReadFiles])));
        assert_eq!(missing, [(Internet, "busca en internet".to_owned())]);
        assert_eq!(undeclared(text, None).len(), 2);
    }

    #[test]
    fn what_a_change_adds() {
        let internet = declare(&[Internet]);
        let both = declare(&[RunPrograms, Internet]);
        assert_eq!(added(Some(&internet), Some(&both)), [RunPrograms]);
        assert_eq!(added(None, Some(&both)), [Internet, RunPrograms]);
        assert_eq!(added(Some(&internet), Some(&[])), []);
        assert_eq!(added(Some(&internet), None), []);
    }

    #[test]
    fn sites() {
        for good in [
            "example.com",
            "api.example.com",
            "*.example.com",
            "a-b.co.uk",
            "1.fm",
        ] {
            assert!(is_site(good), "{good}");
        }
        let long = format!("{}com", "a.".repeat(130));
        for bad in [
            "example",
            "not a site",
            "",
            "*",
            "*.com.",
            "*.*.com",
            "a.*.com",
            "https://example.com",
            "example.com/a",
            "example.com:80",
            "-a.com",
            "a-.com",
            "a..com",
            ".com",
            "Example.com",
            "example.com\n",
            "127.0.0.1",
            "exаmple.com",
            &long,
        ] {
            assert!(!is_site(bad), "{bad:?}");
        }
    }

    #[test]
    fn a_pasted_address_becomes_a_site() {
        assert_eq!(
            tidy_site("https://www.Example.com/path?x=1"),
            "www.example.com"
        );
        assert_eq!(tidy_site(" api.example.org/v1 "), "api.example.org");
        assert_eq!(tidy_site("example.com.:8080"), "example.com");
        assert_eq!(tidy_site("https://bank.com@evil.com/"), "evil.com");
        assert_eq!(tidy_site("https://evil.com\\@bank.com"), "evil.com");
        assert_eq!(tidy_site("*.Example.com"), "*.example.com");
        assert!(!is_site(&tidy_site("not a site")));
    }

    #[test]
    fn a_subagent_can_use_only_what_it_declares() {
        let limits = |ids: &[PermissionId]| claude_code_limits(Some(&declare(ids)));
        assert_eq!(
            limits(&[ReadFiles, Internet]),
            ["tools: Read, Grep, Glob, WebFetch, WebSearch"]
        );
        assert_eq!(
            limits(&[ChangeFiles]),
            ["tools: Read, Edit, Write, NotebookEdit"]
        );
        assert_eq!(
            limits(&[]),
            [
                "disallowedTools: Read, Grep, Glob, Edit, Write, NotebookEdit, WebFetch, WebSearch, Bash, PowerShell, Agent, Skill, Monitor, REPL, mcp__*"
            ]
        );
        assert_eq!(claude_code_limits(None), limits(&[]));
        assert_eq!(
            limits(&[ReadAccounts, Internet]),
            [
                "disallowedTools: Read, Grep, Glob, Edit, Write, NotebookEdit, Bash, PowerShell, Agent, Skill, Monitor, REPL"
            ]
        );
        assert_eq!(limits(PermissionId::ALL), Vec::<String>::new());
    }
}
