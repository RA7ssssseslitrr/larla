//! The settings of other programs. Only our entry in them is ours: the rest stays letter by letter, and a copy of what
//! there was is kept in our folder before each change.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use app_shared::*;
use jsonc_parser::cst::{CstInputValue, CstObject, CstRootNode};
use serde_json::{Value, json};
use toml_edit::{DocumentMut, InlineTable, Item, Table, TableLike};

use crate::error::{disk, fail, store};
use crate::state::now;

/// How the connector is called in the settings of the AI program.
pub const CONNECTOR: &str = APP_COMMAND;
/// What starts the connector instead of the windows.
pub const CONNECTOR_ARGUMENT: &str = "mcp";
/// Where the program keeps everything, if it is not the usual place.
pub const DATA_DIR: &str = "LIBRARY_DATA_DIR";
/// No program has settings bigger than this.
const MAX_SETTINGS: u64 = 10 * 1024 * 1024;
/// How many copies are kept of the settings of each program.
const MAX_COPIES: usize = 2;
/// What the programs write in `type` for something that they start in this computer.
const LOCAL: [&str; 2] = ["stdio", "local"];

/// How each program writes its connectors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// An object of this name in a JSON file, with a `type` or without it.
    Json {
        list: &'static str,
        kind: Option<&'static str>,
        /// It wants to know which of its tools can be used: all of them.
        tools: bool,
    },
    /// `[mcp_servers.<name>]` in a TOML file.
    Toml,
}

/// What our entry has to say.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub program: String,
    /// Where the libraries are.
    pub here: PathBuf,
    /// The same as text, if it is not the usual place: the connector is started by another program, which does not know it.
    pub folder: Option<String>,
}

impl Entry {
    fn is_here(&self, folder: &str) -> bool {
        let real = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        real(Path::new(folder)) == real(&self.here)
    }
}

/// What an entry has if it is for something that is not in this computer. Some programs look at this before the command.
const ADDRESSES: [&str; 3] = ["url", "httpUrl", "serverUrl"];

fn is_off(ours: &Value) -> bool {
    ours.get("disabled") == Some(&json!(true)) || ours.get("enabled") == Some(&json!(false))
}

fn folder_of(ours: &Value) -> Option<&str> {
    let folder = ours.get("env")?.get(DATA_DIR)?.as_str()?;
    (!folder.is_empty()).then_some(folder)
}

/// A file that is not as expected is left alone.
fn strange(detail: impl Into<String>) -> ApiError {
    fail(ErrorCode::Unsupported, detail.into()).field("config_file")
}

impl Shape {
    /// The file with our entry as it has to be, or without it.
    pub fn with(self, text: &str, entry: Option<&Entry>) -> ApiResult<String> {
        let after = match self {
            Shape::Json { list, kind, tools } => change_json(text, list, kind, tools, entry)?,
            Shape::Toml => change_toml(text, entry)?,
        };
        // A file can be read in more than one way (the same name twice, for example): nothing is written if it is not
        // going to work.
        let works = match entry {
            Some(entry) => self.has(&after, entry),
            None => self.ours(&after).is_none(),
        };
        if works {
            Ok(after)
        } else {
            Err(strange("the change would not be read"))
        }
    }

    /// Whether our entry is there, turned on, and starts this program with this folder.
    pub fn has(self, text: &str, entry: &Entry) -> bool {
        let Some(ours) = self.ours(text) else {
            return false;
        };
        let mut order: Vec<&Value> = Vec::new();
        for part in ["command", "args"] {
            match ours.get(part) {
                // Some versions of these programs accept the command and its arguments in one list.
                Some(Value::Array(parts)) => order.extend(parts),
                Some(one) => order.push(one),
                None => {}
            }
        }
        !is_off(&ours)
            && order == [entry.program.as_str(), CONNECTOR_ARGUMENT]
            && ADDRESSES.iter().all(|a| ours.get(a).is_none())
            && other_folder(&ours, entry).is_none()
    }

    /// The other folder whose libraries our entry gives, if it is there and turned on.
    pub fn other_folder(self, text: &str, entry: &Entry) -> Option<String> {
        let ours = self.ours(text).filter(|ours| !is_off(ours))?;
        other_folder(&ours, entry)
    }

    fn ours(self, text: &str) -> Option<Value> {
        let (settings, list) = match self {
            Shape::Json { list, .. } => {
                let root = CstRootNode::parse(text, &Default::default()).ok()?;
                (root.to_serde_value()?, list)
            }
            Shape::Toml => {
                let settings: DocumentMut = text.parse().ok()?;
                (toml_value(settings.as_item())?, TOML_LIST)
            }
        };
        settings.get(list)?.get(CONNECTOR).cloned()
    }
}

/// An entry that does not say its folder gives the libraries of the usual one.
fn other_folder(ours: &Value, entry: &Entry) -> Option<String> {
    let folder = match (folder_of(ours), &entry.folder) {
        (Some(folder), _) => folder.to_owned(),
        (None, None) => return None,
        (None, Some(_)) => crate::usual_home()
            .map(|f| f.display().to_string())
            .unwrap_or_default(),
    };
    (!entry.is_here(&folder)).then_some(folder)
}

/// Only what our entry can have; the rest is `null`.
fn toml_value(item: &Item) -> Option<Value> {
    if let Some(table) = item.as_table_like() {
        let fields = table
            .iter()
            .map(|(name, item)| (name.to_owned(), toml_value(item).unwrap_or_default()));
        return Some(Value::Object(fields.collect()));
    }
    let of_value = |v: &toml_edit::Value| match v {
        toml_edit::Value::String(s) => json!(s.value()),
        toml_edit::Value::Boolean(b) => json!(b.value()),
        _ => Value::Null,
    };
    match item.as_value()? {
        toml_edit::Value::Array(all) => Some(all.iter().map(of_value).collect()),
        one => Some(of_value(one)),
    }
}

fn json_text(text: &str) -> CstInputValue {
    CstInputValue::String(text.to_owned())
}

fn now_in(object: &CstObject, name: &str) -> Option<Value> {
    object.get(name)?.value()?.to_serde_value()
}

/// Leaves a field as it is if it already says that.
fn put_json(object: &CstObject, name: &str, wanted: CstInputValue, same: &Value) {
    match object.get(name) {
        Some(_) if now_in(object, name).as_ref() == Some(same) => {}
        Some(field) => field.set_value(wanted),
        None => drop(object.append(name, wanted)),
    }
}

fn change_json(
    text: &str,
    list: &str,
    kind: Option<&str>,
    tools: bool,
    entry: Option<&Entry>,
) -> ApiResult<String> {
    let text = if text.trim().is_empty() { "{}\n" } else { text };
    let root = CstRootNode::parse(text, &Default::default()).map_err(|e| strange(e.to_string()))?;
    let settings = root
        .object_value()
        .ok_or_else(|| strange("it is not a list of settings"))?;
    let Some(entry) = entry else {
        if let Some(ours) = settings.object_value(list).and_then(|s| s.get(CONNECTOR)) {
            ours.remove();
        }
        return Ok(root.to_string());
    };
    let servers = match settings.get(list) {
        None => settings.object_value_or_set(list),
        Some(p) => p
            .object_value()
            .ok_or_else(|| strange(format!("`{list}` is not what it should be")))?,
    };
    let ours = servers.object_value_or_set(CONNECTOR);
    let is_local = |v: &Value| v.as_str().is_some_and(|t| LOCAL.contains(&t));
    match (kind, now_in(&ours, "type")) {
        (_, Some(there)) if is_local(&there) => {}
        (Some(kind), _) => put_json(&ours, "type", json_text(kind), &json!(kind)),
        (None, _) => ours.get("type").into_iter().for_each(|p| p.remove()),
    }
    put_json(
        &ours,
        "command",
        json_text(&entry.program),
        &json!(entry.program),
    );
    let args = CstInputValue::Array(vec![json_text(CONNECTOR_ARGUMENT)]);
    put_json(&ours, "args", args, &json!([CONNECTOR_ARGUMENT]));
    for address in ADDRESSES.iter().filter_map(|a| ours.get(a)) {
        address.remove();
    }
    if let Some(folder) = &entry.folder {
        let env = ours.object_value_or_set("env");
        put_json(&env, DATA_DIR, json_text(folder), &json!(folder));
    } else if let Some(env) = ours.object_value("env")
        && let Some(named) = env.get(DATA_DIR)
        && !now_in(&env, DATA_DIR).is_some_and(|f| f.as_str().is_some_and(|f| entry.is_here(f)))
    {
        named.remove();
        if env.properties().is_empty()
            && let Some(env) = ours.get("env")
        {
            env.remove();
        }
    }
    if tools && ours.get("tools").is_none() {
        ours.append("tools", CstInputValue::Array(vec![json_text("*")]));
    }
    // To connect is to turn on.
    if now_in(&ours, "disabled") == Some(json!(true))
        && let Some(off) = ours.get("disabled")
    {
        off.remove();
    }
    if now_in(&ours, "enabled") == Some(json!(false)) {
        put_json(&ours, "enabled", CstInputValue::Bool(true), &json!(true));
    }
    Ok(root.to_string())
}

const TOML_LIST: &str = "mcp_servers";

/// Changes the value and leaves the comment that it has beside.
fn put_toml(table: &mut dyn TableLike, name: &str, wanted: impl Into<toml_edit::Value>) {
    let mut wanted = wanted.into();
    match table.get_mut(name).and_then(Item::as_value_mut) {
        Some(there) => {
            *wanted.decor_mut() = there.decor().clone();
            *there = wanted;
        }
        None => drop(table.insert(name, Item::Value(wanted))),
    }
}

fn change_toml(text: &str, entry: Option<&Entry>) -> ApiResult<String> {
    let mut settings: DocumentMut = text
        .parse()
        .map_err(|e: toml_edit::TomlError| strange(e.to_string()))?;
    let Some(entry) = entry else {
        if let Some(servers) = settings
            .get_mut(TOML_LIST)
            .and_then(Item::as_table_like_mut)
        {
            servers.remove(CONNECTOR);
        }
        return Ok(settings.to_string());
    };
    let wrong = |name: &str| strange(format!("`{name}` is not what it should be"));
    let servers = settings.entry(TOML_LIST).or_insert_with(|| {
        let mut list = Table::new();
        list.set_implicit(true);
        Item::Table(list)
    });
    let servers = servers
        .as_table_like_mut()
        .ok_or_else(|| wrong(TOML_LIST))?;
    if servers
        .get(CONNECTOR)
        .and_then(Item::as_table_like)
        .is_none()
    {
        servers.insert(CONNECTOR, Item::Table(Table::new()));
    }
    let ours = servers
        .get_mut(CONNECTOR)
        .and_then(Item::as_table_like_mut)
        .ok_or_else(|| wrong(CONNECTOR))?;
    put_toml(ours, "command", entry.program.as_str());
    put_toml(
        ours,
        "args",
        toml_edit::Array::from_iter([CONNECTOR_ARGUMENT]),
    );
    for address in ADDRESSES {
        ours.remove(address);
    }
    if let Some(folder) = &entry.folder {
        if ours.get("env").and_then(Item::as_table_like).is_none() {
            ours.insert("env", Item::Value(InlineTable::new().into()));
        }
        if let Some(env) = ours.get_mut("env").and_then(Item::as_table_like_mut) {
            put_toml(env, DATA_DIR, folder.as_str());
        }
    } else if let Some(env) = ours.get_mut("env").and_then(Item::as_table_like_mut)
        && let Some(named) = env.get(DATA_DIR)
        && !named.as_str().is_some_and(|f| entry.is_here(f))
    {
        env.remove(DATA_DIR);
        if env.is_empty() {
            ours.remove("env");
        }
    }
    // To connect is to turn on.
    if ours.get("enabled").and_then(Item::as_bool) == Some(false) {
        put_toml(ours, "enabled", true);
    }
    if ours.get("disabled").and_then(Item::as_bool) == Some(true) {
        ours.remove("disabled");
    }
    Ok(settings.to_string())
}

const MARK: &str = "\u{feff}";

/// The settings of another program, as they are now on the disk.
pub struct OtherFile {
    /// Some people keep these files in another place and leave a link here: the link stays.
    real: PathBuf,
    /// `None`: there is no file yet.
    before: Option<Vec<u8>>,
}

impl OtherFile {
    pub fn read(file: &Path) -> ApiResult<OtherFile> {
        let is_link = fs::symlink_metadata(file).is_ok_and(|m| m.is_symlink());
        let real = match fs::canonicalize(file) {
            Ok(real) => real,
            Err(e) if is_link => {
                return Err(strange(format!("it is a link to a place that fails: {e}")));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => file.to_path_buf(),
            Err(e) => return Err(disk(e)),
        };
        let before = bytes_of(&real)?;
        Ok(OtherFile { real, before })
    }

    fn text(&self) -> ApiResult<&str> {
        std::str::from_utf8(self.before.as_deref().unwrap_or_default())
            .map_err(|e| strange(e.to_string()))
    }

    pub fn has(&self, shape: Shape, entry: &Entry) -> bool {
        self.text()
            .is_ok_and(|t| shape.has(t.strip_prefix(MARK).unwrap_or(t), entry))
    }

    pub fn other_folder(&self, shape: Shape, entry: &Entry) -> Option<String> {
        let text = self.text().ok()?;
        shape.other_folder(text.strip_prefix(MARK).unwrap_or(text), entry)
    }

    /// What the file has to say, or `None` if there is nothing to change. It keeps its kind of line ends.
    pub fn changed(&self, shape: Shape, entry: Option<&Entry>) -> ApiResult<Option<Vec<u8>>> {
        if self.before.is_none() && entry.is_none() {
            return Ok(None);
        }
        let whole = self.text()?;
        let (mark, text) = match whole.strip_prefix(MARK) {
            Some(rest) => (MARK, rest),
            None => ("", whole),
        };
        let ends = text.matches("\r\n").count();
        let windows = ends > 0 && ends == text.matches('\n').count();
        let after = if windows {
            shape
                .with(&text.replace("\r\n", "\n"), entry)?
                .replace("\r\n", "\n")
                .replace('\n', "\r\n")
        } else {
            shape.with(text, entry)?
        };
        let after = format!("{mark}{after}").into_bytes();
        Ok((self.before.as_ref() != Some(&after)).then_some(after))
    }

    /// Changes the file, if nobody did it since it was read. Its copy goes to `copies`.
    pub fn replace(&self, after: &[u8], copies: &Path, name: &str) -> ApiResult<()> {
        if let Some(before) = &self.before {
            keep_copy(copies, name, before)?;
        }
        // These programs write their settings whenever they want, and what they wrote now would be lost.
        if bytes_of(&self.real)? != self.before {
            return Err(ApiError::new(ErrorCode::ChangedMeanwhile).field("config_file"));
        }
        library_store::write_file(&self.real, after).map_err(store)
    }
}

fn bytes_of(file: &Path) -> ApiResult<Option<Vec<u8>>> {
    match fs::metadata(file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(disk(e)),
        Ok(m) if m.len() > MAX_SETTINGS => return Err(ErrorCode::TooBig.into()),
        Ok(_) => {}
    }
    fs::read(file).map(Some).map_err(disk)
}

/// Keeps what there was. These files can have the keys of the person, so nobody else can read the copy from the moment it
/// exists; and it is not beside the original, which can be in a folder that is sent somewhere (some people keep their
/// settings with Git).
fn keep_copy(dir: &Path, name: &str, bytes: &[u8]) -> ApiResult<()> {
    let mut folder = fs::DirBuilder::new();
    folder.recursive(true);
    let mut options = fs::File::options();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
        folder.mode(0o700);
        options.mode(0o600);
        folder.create(dir).map_err(disk)?;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).map_err(disk)?;
    }
    #[cfg(not(unix))]
    folder.create(dir).map_err(disk)?;

    let mut there = copies(dir);
    let next = after(there.last().map(String::as_str), now());
    let file = dir.join(format!("{next}-{name}"));
    let mut copy = options.open(&file).map_err(disk)?;
    copy.write_all(bytes)
        .and_then(|()| copy.sync_all())
        .map_err(disk)?;
    let old = (there.len() + 1).saturating_sub(MAX_COPIES);
    for name in there.drain(..old) {
        let _ = fs::remove_file(dir.join(name));
    }
    Ok(())
}

/// The names of the copies, from the oldest to the newest.
fn copies(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| order_of(name).is_some())
        .collect();
    names.sort_by_key(|name| order_of(name));
    names
}

/// When a copy was made, and its number among the ones of that second.
fn order_of(name: &str) -> Option<(i64, u32)> {
    let mut parts = name.splitn(3, '-');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

/// The start of the name that comes after `last`, also if the clock was put back.
fn after(last: Option<&str>, now: i64) -> String {
    match last.and_then(order_of) {
        Some((at, n)) if at >= now => format!("{at}-{}", n.saturating_add(1)),
        _ => format!("{now}-1"),
    }
}

/// The last copy, if there is any.
pub fn newest_copy(dir: &Path) -> Option<PathBuf> {
    copies(dir).pop().map(|name| dir.join(name))
}

/// The folder of the copies, if there is any.
pub fn folder_of_copies(dir: &Path) -> Option<String> {
    (!copies(dir).is_empty()).then(|| dir.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const JSON: Shape = Shape::Json {
        list: "mcpServers",
        kind: None,
        tools: false,
    };

    fn entry(program: &str) -> Entry {
        Entry {
            program: program.into(),
            here: "/data".into(),
            folder: None,
        }
    }

    #[test]
    fn the_rest_of_the_settings_stays_as_it_was() {
        let before = "{\n  // my things\n  \"theme\": \"dark\",\n  \"mcpServers\": {\n    \"mine\": { \"command\": \"x\", \"env\": { \"KEY\": \"1\" } }\n  },\n  \"zoom\": 2\n}\n";
        let it = entry("/opt/my app/it");
        let on = JSON.with(before, Some(&it)).unwrap();
        assert!(
            on.contains("// my things")
                && on.contains(r#""mine": { "command": "x", "env": { "KEY": "1" } }"#)
        );
        assert!(JSON.has(&on, &it) && !JSON.has(&on, &entry("/other")));
        assert!(
            on.find("theme") < on.find("mcpServers") && on.find("mcpServers") < on.find("zoom")
        );
        // Twice is the same as once, and taking it away leaves the others.
        assert_eq!(JSON.with(&on, Some(&it)).unwrap(), on);
        let off = JSON.with(&on, None).unwrap();
        assert!(!JSON.has(&off, &it));
        assert!(
            off.contains(r#""mine""#)
                && off.contains("// my things")
                && off.contains("\"zoom\": 2")
        );
    }

    #[test]
    fn settings_that_do_not_exist_or_are_broken() {
        let shape = Shape::Json {
            list: "servers",
            kind: Some("stdio"),
            tools: true,
        };
        let new = shape
            .with("", Some(&entry(r"C:\Program Files\it.exe")))
            .unwrap();
        let read: Value = serde_json::from_str(&new).unwrap();
        assert_eq!(
            read["servers"][CONNECTOR],
            json!({
                "type": "stdio", "command": r"C:\Program Files\it.exe", "args": [CONNECTOR_ARGUMENT], "tools": ["*"],
            })
        );
        for bad in ["{ \"mcpServers\": ", "[]", "{\"mcpServers\": []}"] {
            assert_eq!(
                JSON.with(bad, Some(&entry("x"))).unwrap_err().code,
                ErrorCode::Unsupported,
                "{bad}"
            );
        }
    }

    #[test]
    fn the_settings_of_codex() {
        let before = "# mine\nmodel = \"x\"\n\n[mcp_servers.other]\ncommand = \"y\" # keep\n";
        let it = entry("/opt/it");
        let on = Shape::Toml.with(before, Some(&it)).unwrap();
        assert!(on.starts_with(before) && Shape::Toml.has(&on, &it));
        assert_eq!(Shape::Toml.with(&on, Some(&it)).unwrap(), on);
        assert_eq!(Shape::Toml.with(&on, None).unwrap().trim(), before.trim());
        assert_eq!(
            Shape::Toml.with("", Some(&it)).unwrap(),
            format!("[mcp_servers.{CONNECTOR}]\ncommand = \"/opt/it\"\nargs = [\"mcp\"]\n")
        );
        assert_eq!(
            Shape::Toml.with("model = ", Some(&it)).unwrap_err().code,
            ErrorCode::Unsupported
        );
        // The other ways of writing a table.
        for before in [
            "mcp_servers = { a = { command = \"y\" } } # keep\nmodel = \"x\"\n",
            "mcp_servers.a.command = \"y\" # keep\nmodel = \"x\"\n",
            "[mcp_servers]\n# about a\na = { command = \"y\" }\n\n[z]\nq = 1\n",
            &format!(
                "[mcp_servers]\n{CONNECTOR} = {{ command = \"/old\", env = {{ X = \"1\" }} }} # keep\n"
            ),
        ] {
            let on = Shape::Toml.with(before, Some(&it)).unwrap();
            let keeps = |part: &str| !before.contains(part) || on.contains(part);
            assert!(
                keeps("# keep") && keeps("# about a") && keeps("X = \"1\"") && keeps("q = 1"),
                "{on}"
            );
        }
    }

    #[test]
    fn what_another_program_writes_meanwhile_is_not_lost() {
        let dir = tempfile::tempdir().unwrap();
        let (file, kept) = (dir.path().join("mcp.json"), dir.path().join("copies"));
        fs::write(&file, "{}").unwrap();
        let read = OtherFile::read(&file).unwrap();
        let after = read.changed(JSON, Some(&entry("x"))).unwrap().unwrap();
        fs::write(&file, "{\"new\": 1}").unwrap();
        let e = read.replace(&after, &kept, "mcp.json").unwrap_err();
        assert_eq!(e.code, ErrorCode::ChangedMeanwhile);
        assert_eq!(fs::read_to_string(&file).unwrap(), "{\"new\": 1}");
        fs::remove_file(&file).unwrap();
        assert!(read.replace(&after, &kept, "mcp.json").is_err());
        assert!(!file.exists());
    }

    #[test]
    fn the_copies_are_in_order_also_if_the_clock_goes_back() {
        assert_eq!(after(None, 100), "100-1");
        assert_eq!(after(Some("99-7-a.json"), 100), "100-1");
        assert_eq!(after(Some("100-1-a.json"), 100), "100-2");
        assert_eq!(after(Some("200-9-a.json"), 100), "200-10");
        assert!(order_of("200-10-a-b.json") > order_of("200-9-a-b.json"));
        assert_eq!(order_of("notes.txt"), None);
    }
}
