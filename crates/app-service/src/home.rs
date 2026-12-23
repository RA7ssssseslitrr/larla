//! The folder of the program and its small JSON files. They are of the person: one that cannot be read is never written
//! over, and one that cannot be understood is put aside, whole, before what was understood of it takes its place.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use app_shared::{ApiResult, ErrorCode};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::{disk, fail, store};
use crate::lock;

/// When each of the last things that an AI wrote was written, in seconds: every connector looks at the same file.
const AI_WRITES: &str = "ai_writes.json";

/// The folder where the program keeps everything of this person.
#[derive(Clone, Debug)]
pub struct Home {
    dir: PathBuf,
    /// This process keeps the files. The connector for AIs only looks at them.
    keeps: bool,
    /// Files that were there and could not be read: what this process remembers of them is not what they say.
    unread: Arc<Mutex<BTreeSet<String>>>,
}

/// How much of a file was understood.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Understood {
    /// There is no file: it is the first time.
    Missing,
    Whole,
    /// Without these values, named by their place (`privacy/offline`).
    Except(Vec<String>),
    Nothing,
}

impl Home {
    /// Only to look: nothing of the program is moved or written.
    pub fn new(dir: impl Into<PathBuf>) -> Home {
        Home {
            dir: dir.into(),
            keeps: false,
            unread: Arc::default(),
        }
    }

    /// For the program itself, which writes the files. Makes the folder, where no other person of the computer can look.
    pub fn keep(dir: &Path) -> io::Result<Home> {
        make_private(dir)?;
        Ok(Home {
            keeps: true,
            ..Home::new(dir)
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
    pub fn libraries(&self) -> PathBuf {
        self.dir.join("libraries")
    }
    pub fn library(&self, id: &str) -> PathBuf {
        self.libraries().join(id)
    }
    pub fn background(&self) -> PathBuf {
        self.dir.join("background.jpg")
    }
    /// Whether this process may write here.
    pub fn keeps(&self) -> bool {
        self.keeps
    }

    /// Reads one of the files. Fails if it is there and it cannot be read now: whoever calls must not write over it.
    pub fn read<T: DeserializeOwned + Default>(&self, name: &str) -> ApiResult<(T, Understood)> {
        let path = self.dir.join(name);
        let read = patiently(&path).map_err(disk).and_then(|bytes| {
            let Some(bytes) = bytes else {
                return Ok((T::default(), Understood::Missing));
            };
            let (value, understood) = understand(&bytes);
            if self.keeps && matches!(understood, Understood::Except(_) | Understood::Nothing) {
                put_aside(&path, &bytes)?;
            }
            Ok((value, understood))
        });
        if read.is_ok() {
            lock(&self.unread).remove(name);
        } else {
            lock(&self.unread).insert(name.to_owned());
        }
        read
    }

    /// The same, for what can be the usual one if it is not there.
    pub fn load<T: DeserializeOwned + Default>(&self, name: &str) -> T {
        self.read(name).map(|(value, _)| value).unwrap_or_default()
    }

    /// What a file says now, without touching the disk.
    pub fn look<T: DeserializeOwned + Default>(&self, name: &str) -> T {
        let bytes = patiently(&self.dir.join(name)).ok().flatten();
        bytes.map(|b| understand(&b).0).unwrap_or_default()
    }

    /// Changes one of the files, starting from what it says now and not from what this process remembers: another one can
    /// have changed another part of it. `mine` is what this process remembers, for when there is no file or it is damaged.
    pub fn change<T, R>(
        &self,
        name: &str,
        mine: &T,
        change: impl FnOnce(&mut T) -> ApiResult<R>,
    ) -> ApiResult<(T, R)>
    where
        T: Clone + Default + Serialize + DeserializeOwned,
    {
        self.may_write()?;
        let _alone = self.lock().map_err(disk)?;
        let mut value = match self.read(name)? {
            (value, Understood::Whole) => value,
            _ => mine.clone(),
        };
        let result = change(&mut value)?;
        self.save(name, &value)?;
        Ok((value, result))
    }

    /// Writes a file whole. To change a part of it, see [`Home::change`].
    pub fn save<T: Serialize>(&self, name: &str, value: &T) -> ApiResult<()> {
        self.may_write()?;
        let bytes = serde_json::to_vec_pretty(value).map_err(|e| fail(ErrorCode::Internal, e))?;
        let path = self.dir.join(name);
        if lock(&self.unread).contains(name) {
            // The new value was not made from what the file says, so that is kept.
            if let Some(before) = patiently(&path).map_err(disk)? {
                put_aside(&path, &before)?;
            }
            lock(&self.unread).remove(name);
        }
        library_store::write_file(&path, &bytes).map_err(store)
    }

    /// Changes when the AIs wrote. It is the only file of the program that the connector writes, and several can be running.
    pub fn count_ai_writes<R>(&self, change: impl FnOnce(&mut Vec<i64>) -> R) -> ApiResult<R> {
        let _alone = self.lock().map_err(disk)?;
        let mut writes: Vec<i64> = self.look(AI_WRITES);
        let result = change(&mut writes);
        let bytes = serde_json::to_vec(&writes).map_err(|e| fail(ErrorCode::Internal, e))?;
        library_store::write_file(&self.dir.join(AI_WRITES), &bytes).map_err(store)?;
        Ok(result)
    }

    pub fn erase(&self, name: &str) -> ApiResult<()> {
        self.may_write()?;
        match fs::remove_file(self.dir.join(name)) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(disk(e)),
            _ => Ok(()),
        }
    }

    /// Deletes the copies that were put aside of a file, for what the person asked to forget.
    pub fn erase_aside(&self, name: &str) -> ApiResult<()> {
        self.may_write()?;
        let start = format!("{name}.damaged");
        for entry in fs::read_dir(&self.dir).map_err(disk)?.flatten() {
            if entry.file_name().to_string_lossy().starts_with(&start) {
                fs::remove_file(entry.path()).map_err(disk)?;
            }
        }
        Ok(())
    }

    fn may_write(&self) -> ApiResult<()> {
        if self.keeps {
            Ok(())
        } else {
            Err(fail(ErrorCode::NotAllowed, "this process only looks"))
        }
    }

    /// While it is alive, no other process changes the files.
    fn lock(&self) -> io::Result<File> {
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.dir.join(".lock"))?;
        match file.lock() {
            // Some disks of the network do not know how to: it is better to write than not to.
            Err(e) if e.kind() == ErrorKind::Unsupported => {}
            other => other?,
        }
        Ok(file)
    }

    /// Moves a library out of the way, without deleting it.
    pub fn put_folder_aside(&self, id: &str) -> io::Result<()> {
        let from = self.library(id);
        for n in 1..=MOST_ASIDE {
            let to = aside(&from, n);
            if fs::symlink_metadata(&to).is_err() {
                return fs::rename(&from, to);
            }
        }
        Err(ErrorKind::AlreadyExists.into())
    }

    /// Deletes what a crash left half written or half downloaded, once it is so old that nobody can be working on it.
    pub fn sweep(&self) {
        const OLD: Duration = Duration::from_secs(24 * 3600);
        for dir in [self.dir.clone(), self.libraries()] {
            for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
                let name = entry.file_name();
                let ours = [".joining-", ".making-", ".writing-"]
                    .iter()
                    .any(|start| name.to_string_lossy().starts_with(start));
                let Some(meta) = entry.metadata().ok().filter(|_| ours) else {
                    continue;
                };
                let old = meta.modified().is_ok_and(|m| {
                    SystemTime::now()
                        .duration_since(m)
                        .is_ok_and(|age| age > OLD)
                });
                if old {
                    // If it cannot be, there is another start tomorrow.
                    let _ = if meta.is_dir() {
                        fs::remove_dir_all(entry.path())
                    } else {
                        fs::remove_file(entry.path())
                    };
                }
            }
        }
    }
}

/// More copies than this of the same file mean that something else is wrong.
const MOST_ASIDE: u32 = 1_000;

/// `settings.json.damaged`, `settings.json.damaged-2`…
fn aside(path: &Path, n: u32) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".damaged");
    if n > 1 {
        name.push(format!("-{n}"));
    }
    path.with_file_name(name)
}

/// Keeps a copy of a damaged file. It never takes the place of another one, and the same is not kept twice.
fn put_aside(path: &Path, bytes: &[u8]) -> ApiResult<()> {
    for n in 1..=MOST_ASIDE {
        let to = aside(path, n);
        match fs::read(&to) {
            Ok(before) if before == bytes => return Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => {
                return library_store::write_file(&to, bytes).map_err(store);
            }
            _ => {}
        }
    }
    Err(ErrorCode::DiskFailed.into())
}

/// Reads a file. `None`: there is none. An antivirus or a program of copies can have it for a moment, so any other
/// failure is tried again.
fn patiently(path: &Path) -> io::Result<Option<Vec<u8>>> {
    for wait in [20, 60, 180] {
        match fs::read(path) {
            Ok(bytes) => return Ok(Some(bytes)),
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(_) => std::thread::sleep(Duration::from_millis(wait)),
        }
    }
    match fs::read(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        other => other.map(Some),
    }
}

/// What a file says. A value that this version does not know is left out, and the rest is kept.
pub fn understand<T: DeserializeOwned + Default>(bytes: &[u8]) -> (T, Understood) {
    // Some editors of Windows put this mark at the start.
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let Ok(value) = serde_json::from_slice::<Value>(bytes) else {
        return (T::default(), Understood::Nothing);
    };
    if let Ok(value) = T::deserialize(&value) {
        return (value, Understood::Whole);
    }
    let mut lost = Vec::new();
    match sift(value, "", &|v| T::deserialize(v).is_ok(), &mut lost)
        .and_then(|v| T::deserialize(v).ok())
    {
        Some(value) => {
            lost.sort();
            (value, Understood::Except(lost))
        }
        None => (T::default(), Understood::Nothing),
    }
}

/// The part of a value that is understood. `fits` says whether a value can be in this place.
fn sift(
    value: Value,
    place: &str,
    fits: &dyn Fn(&Value) -> bool,
    lost: &mut Vec<String>,
) -> Option<Value> {
    if fits(&value) {
        return Some(value);
    }
    let inside = |name: &str| match place {
        "" => name.to_owned(),
        _ => format!("{place}/{name}"),
    };
    let before = lost.len();
    let rest = match value {
        Value::Object(fields) => Value::Object(
            fields
                .into_iter()
                .filter_map(|(name, v)| {
                    let alone = |v: &Value| {
                        let one = [(name.clone(), v.clone())].into_iter().collect();
                        fits(&Value::Object(one))
                    };
                    let v = sift(v, &inside(&name), &alone, lost)?;
                    Some((name, v))
                })
                .collect(),
        ),
        Value::Array(list) => Value::Array(
            list.into_iter()
                .enumerate()
                .filter_map(|(n, v)| {
                    let alone = |v: &Value| fits(&Value::Array(vec![v.clone()]));
                    sift(v, &inside(&n.to_string()), &alone, lost)
                })
                .collect(),
        ),
        other => other,
    };
    if fits(&rest) {
        Some(rest)
    } else {
        lost.truncate(before);
        lost.push(place.to_owned());
        None
    }
}

/// `now`, with what changed between `before` and `after`.
pub fn joined(before: &Value, after: &Value, now: Value) -> Value {
    if before == after {
        return now;
    }
    match (before, after, now) {
        (Value::Object(before), Value::Object(after), Value::Object(mut now)) => {
            for (name, new) in after
                .iter()
                .filter(|(name, new)| before.get(*name) != Some(*new))
            {
                let old = before.get(name).unwrap_or(&Value::Null);
                let there = now.remove(name).unwrap_or(Value::Null);
                now.insert(name.clone(), joined(old, new, there));
            }
            Value::Object(now)
        }
        (_, after, _) => after.clone(),
    }
}

#[cfg(unix)]
fn make_private(dir: &Path) -> io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    let ours = dir.join("libraries").exists();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    // One that was open is closed, if it is really the one of the program. A disk without permissions is fine too.
    if ours {
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

/// In Windows the folder of the program is inside the one of the person, which the others cannot open.
#[cfg(not(unix))]
fn make_private(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)
}

#[cfg(test)]
mod tests {
    use app_shared::{AiAccess, Settings};
    use serde_json::json;

    use super::*;

    fn read(v: Value) -> (Settings, Understood) {
        understand(v.to_string().as_bytes())
    }

    #[test]
    fn one_unknown_value_does_not_lose_the_rest() {
        let (s, how) = read(json!({
            "onboarded": true,
            "language": "fr",
            "look": { "text_size": "big", "density": "roomy", "custom_themes": [{ "id": "x" }] },
            "layout": { "hidden_kinds": ["prompt", "of_the_future"] },
            "ai": { "enabled": 7, "libraries": ["personal"] },
            "new": { "in": "another version" },
        }));
        assert!(s.onboarded && s.language.is_none());
        assert_eq!(s.look.density, app_shared::Density::Roomy);
        assert_eq!(s.look.text_size, 100);
        assert_eq!(s.layout.hidden_kinds, [library_core::ItemKind::Prompt]);
        let ai = AiAccess {
            libraries: vec!["personal".into()],
            ..AiAccess::default()
        };
        assert_eq!(s.ai, ai);
        let lost = [
            "ai/enabled",
            "language",
            "layout/hidden_kinds/1",
            "look/custom_themes/0",
            "look/text_size",
        ];
        assert_eq!(how, Understood::Except(lost.map(str::to_owned).to_vec()));
        assert_eq!(read(json!({ "new": 1 })).1, Understood::Whole);
        for nothing in ["", "{", "[1", "nothing"] {
            assert_eq!(
                understand::<Settings>(nothing.as_bytes()).1,
                Understood::Nothing
            );
        }
        assert_eq!(
            understand::<Settings>(b"\xef\xbb\xbf{}").1,
            Understood::Whole
        );
    }

    #[test]
    fn only_what_this_process_changed_is_changed() {
        let before = json!({ "a": 1, "b": { "c": 1, "d": 1 }, "e": [1] });
        let after = json!({ "a": 1, "b": { "c": 2, "d": 1 }, "e": [1] });
        let now = json!({ "a": 3, "b": { "c": 1, "d": 4 }, "e": [5], "f": 6 });
        assert_eq!(
            joined(&before, &after, now),
            json!({ "a": 3, "b": { "c": 2, "d": 4 }, "e": [5], "f": 6 })
        );
    }

    #[test]
    fn copies_of_damaged_files_never_take_the_place_of_others() {
        let dir = tempfile::tempdir().unwrap();
        let home = Home::keep(&dir.path().join("data")).unwrap();
        let file = home.dir().join("x.json");
        for damage in ["{ one", "{ two", "{ one", "{ two"] {
            fs::write(&file, damage).unwrap();
            assert_eq!(home.load::<Vec<String>>("x.json"), Vec::<String>::new());
        }
        let kept = |name: &str| fs::read_to_string(home.dir().join(name)).ok();
        assert_eq!(kept("x.json.damaged").as_deref(), Some("{ one"));
        assert_eq!(kept("x.json.damaged-2").as_deref(), Some("{ two"));
        assert_eq!(kept("x.json.damaged-3"), None);
        assert_eq!(kept("x.json").as_deref(), Some("{ two"), "still there");
    }

    #[test]
    fn what_could_not_be_read_is_kept_before_writing_over_it() {
        let dir = tempfile::tempdir().unwrap();
        let home = Home::keep(dir.path()).unwrap();
        let file = home.dir().join("x.json");
        // A folder in its place: it is there and it cannot be read.
        fs::create_dir(&file).unwrap();
        assert_eq!(home.load::<Vec<u8>>("x.json"), Vec::<u8>::new());
        assert!(home.save("x.json", &[1u8]).is_err());
        fs::remove_dir(&file).unwrap();
        fs::write(&file, "[7]").unwrap();
        home.save("x.json", &[1u8]).unwrap();
        let aside = fs::read_to_string(home.dir().join("x.json.damaged"));
        assert_eq!(aside.unwrap(), "[7]");
        assert_eq!(home.load::<Vec<u8>>("x.json"), [1]);
        let looking = Home::new(dir.path());
        assert!(looking.save("x.json", &[2u8]).is_err() && looking.erase("x.json").is_err());
        assert_eq!(looking.look::<Vec<u8>>("x.json"), [1]);
    }
}
