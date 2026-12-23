//! Putting skills and agents where the AI programs look for them, and taking them away.
//!
//! The list of what is installed is written before the files, and a file is never left out of it: if the light goes out in
//! the middle, what is there still has an owner, and it can be finished or taken away.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use app_shared::*;
use library_core::{ItemKind, ItemText, Lang, fingerprint, skill};
use sha2::{Digest, Sha256};

use crate::ai_tools::Tool;
use crate::catalog::title_to_show;
use crate::error::{fail, store};
use crate::state::{INSTALLED, Installed};
use crate::{Service, known_place, lock};

/// What the programs already have with a name of its own, as their documentation says: one of the two hides the other.
const SKILLS_OF_THEIRS: &[&str] = &[
    // Claude Code
    "anthropic-skills",
    "batch",
    "claude-api",
    "code-review",
    "debug",
    "doctor",
    "init",
    "loop",
    "review",
    "run",
    "run-skill-generator",
    "security-review",
    "simplify",
    "synced",
    "verify",
    "workflow-authoring",
    // Codex
    "skill-creator",
    "skill-installer",
    // Cursor
    "automate",
    "autopilot",
    "canvas",
    "create-hook",
    "create-rule",
    "create-skill",
    "create-subagent",
    "cursor-blame",
    "migrate-to-skills",
    "review-bugbot",
    "review-security",
    "sdk",
    "shell",
    "split-to-prs",
    "update-cursor-settings",
];
const AGENTS_OF_THEIRS: &[&str] = &[
    "claude",
    "claude-code-guide",
    "explore",
    "general-purpose",
    "plan",
    "statusline-setup",
    "web-fetch",
];

const SKILL_FILE: &str = "SKILL.md";

fn is_name_of_theirs(item: &ItemRef) -> bool {
    let names = match item.path.kind {
        ItemKind::Agent => AGENTS_OF_THEIRS,
        _ => SKILLS_OF_THEIRS,
    };
    names.contains(&item.path.slug.as_str())
}

impl Service {
    /// Where an item goes in a program, and its files there.
    fn pieces(&self, item: &ItemRef, lang: Option<Lang>, tool: &Tool) -> ApiResult<Pieces> {
        known_place(&item.path)?;
        let snapshot = self.snapshot(&item.library, true)?;
        let stored = snapshot.items.get(&item.path).ok_or(ErrorCode::NotFound)?;
        let text = &stored.best(lang.or(Some(self.language()))).item;
        let slug = &item.path.slug;
        let mut files = BTreeMap::new();
        // The main file of a skill without the number of its version and its address, which are not something new.
        let mut plain = None;
        let place = match (item.path.kind, &tool.skills, &tool.agents) {
            (ItemKind::Skill, Some(folder), _) => {
                files.extend(self.skill_files(item, stored, text)?);
                let mut read = skill::standard(slug, text, &skill::Provenance::default()).skill_md;
                if tool.id == "claude_code"
                    && let Some(main) = files.get_mut(SKILL_FILE)
                {
                    *main = skill::for_claude_code(main);
                    read = skill::for_claude_code(&read);
                }
                plain = Some(read);
                Place::Folder(folder.join(slug))
            }
            (ItemKind::Agent, _, Some(folder)) => {
                let name = format!("{slug}.md");
                files.insert(name.clone(), skill::claude_code_agent(slug, text));
                Place::File(folder.clone(), name)
            }
            _ => return Err(ErrorCode::Unsupported.into()),
        };
        Ok(Pieces {
            lang: text.lang,
            title: title_to_show(&text.meta.title, &item.path),
            fingerprint: fingerprint::of(text),
            source: source_id(text, plain.as_deref(), &files),
            place,
            files,
        })
    }

    pub(crate) fn install(
        &self,
        item: &ItemRef,
        lang: Option<Lang>,
        tool: &str,
        replace: bool,
        expected: Option<&str>,
    ) -> ApiResult<InstalledItem> {
        // The AI will do what this text says, with the permissions of the person.
        if !self.record(&item.library)?.trusted {
            return Err(ApiError::new(ErrorCode::NotAllowed).field("trust"));
        }
        let tool = self.tool(tool)?;
        let pieces = self.pieces(item, lang, &tool)?;
        // They read one text, and what others changed since then would be the one installed.
        if expected.is_some_and(|e| !fingerprint::same(e, &pieces.fingerprint)) {
            self.changed(&item.library);
            return Err(ApiError::new(ErrorCode::ChangedMeanwhile).field("text"));
        }
        // What an AI wrote is not what the person says until they have looked at it.
        if self.item(item, Some(pieces.lang))?.written_by_ai {
            return Err(ApiError::new(ErrorCode::NotAllowed).field("by_ai"));
        }
        let at = pieces.place.path();
        let mut installed = lock(&self.installed);
        let ours = installed.iter().find(|r| r.path == at && r.item == *item);
        let there = fs::symlink_metadata(&at).is_ok();
        match ours {
            Some(r) => {
                // Also a file that they put there, with the name of one that is new now.
                let theirs = |name: &String| {
                    !r.files.contains_key(name)
                        && inside(pieces.place.root(), name).is_ok_and(|f| f.exists())
                };
                if there && !replace && (changed_by_hand(r) || pieces.files.keys().any(theirs)) {
                    return Err(ErrorCode::ChangedMeanwhile.into());
                }
            }
            // It is of the person, of another program or of another item with the same name.
            None if there => return Err(ErrorCode::AlreadyExists.into()),
            None => {}
        }
        // The item has another name since then: the program would go on reading what is in the place of the old one.
        let old_names: Vec<Installed> = installed
            .iter()
            .filter(|r| r.item == *item && r.tool == tool.id)
            .filter(|r| r.path != at && r.path.parent() == at.parent())
            .cloned()
            .collect();
        // The whole folder goes to the trash, so it is also asked about what they put there.
        let has_theirs = |r: &Installed| changed_by_hand(r) || has_more(&r.path, "", &r.files);
        if !replace && old_names.iter().any(|r| r.path.exists() && has_theirs(r)) {
            return Err(ErrorCode::ChangedMeanwhile.into());
        }
        let old = ours.map(|r| r.files.clone()).unwrap_or_default();
        let files: BTreeMap<String, String> = pieces
            .files
            .iter()
            .map(|(n, c)| (n.clone(), hash(c.as_bytes())))
            .collect();
        let new = Installed {
            item: item.clone(),
            lang: pieces.lang,
            tool: tool.id.into(),
            title: pieces.title.clone(),
            path: at.clone(),
            source: pieces.source.clone(),
            files,
        };
        let before = installed.clone();
        // While it is being changed, the files of the two versions are ours.
        let mut both = new.clone();
        for (name, hash) in &old {
            both.files.entry(name.clone()).or_insert(hash.clone());
        }
        self.note_installed(&mut installed, both)?;
        if let Err(e) = put(&pieces, &old) {
            // If something could not be taken away, it stays in the list: it can be tried again.
            if there || fs::symlink_metadata(&at).is_err() {
                let _ = self.change_installed(&mut installed, |all| {
                    all.retain(|r| r.path != at);
                    all.extend(before.into_iter().filter(|r| r.path == at));
                    Ok(())
                });
            }
            return Err(e);
        }
        self.note_installed(&mut installed, new.clone())?;
        for old in &old_names {
            // If it cannot be taken away, it stays in the list as something to update.
            let _ = self.leave_place(&mut installed, old);
        }
        Ok(InstalledItem {
            same_name: is_name_of_theirs(item),
            item: new.item,
            lang: new.lang,
            title: new.title,
            tool: new.tool,
            path: at.display().to_string(),
            outdated: false,
            changed_outside: false,
            gone: false,
        })
    }

    /// Writes in the list what is installed in a place. Several programs can read the same folder: what they see is the
    /// same file. If it cannot be written, the list stays as it was.
    fn note_installed(&self, installed: &mut Vec<Installed>, new: Installed) -> ApiResult<()> {
        self.change_installed(installed, |all| {
            for r in all.iter_mut().filter(|r| r.path == new.path) {
                *r = Installed {
                    tool: r.tool.clone(),
                    ..new.clone()
                };
            }
            if !all.iter().any(|r| r.path == new.path && r.tool == new.tool) {
                all.push(new);
            }
            Ok(())
        })
    }

    /// Changes the list from what the disk says now: another window can have installed something.
    pub(crate) fn change_installed(
        &self,
        installed: &mut Vec<Installed>,
        change: impl FnOnce(&mut Vec<Installed>) -> ApiResult<()>,
    ) -> ApiResult<()> {
        let (now, ()) = self.home.change(INSTALLED, &*installed, change)?;
        *installed = now;
        Ok(())
    }

    pub(crate) fn uninstall(&self, item: &ItemRef, tool: &str) -> ApiResult<()> {
        let mut installed = lock(&self.installed);
        let places: Vec<Installed> = installed
            .iter()
            .filter(|r| r.item == *item && r.tool == tool)
            .cloned()
            .collect();
        if places.is_empty() {
            return Err(ErrorCode::NotFound.into());
        }
        for place in &places {
            self.leave_place(&mut installed, place)?;
        }
        Ok(())
    }

    /// Here the files go first: while they are in their place, they have to be in the list. If the light goes out just
    /// after, the next time that the list is asked for it is seen that they are gone.
    fn leave_place(&self, installed: &mut Vec<Installed>, gone: &Installed) -> ApiResult<()> {
        let is_read_by_others = installed
            .iter()
            .any(|r| r.path == gone.path && r.tool != gone.tool);
        if !is_read_by_others && fs::symlink_metadata(&gone.path).is_ok() {
            self.system.trash(&gone.path)?;
        }
        self.change_installed(installed, |all| {
            all.retain(|r| r.path != gone.path || r.tool != gone.tool);
            Ok(())
        })
    }

    pub(crate) fn installed(&self) -> ApiResult<Vec<InstalledItem>> {
        let records = {
            let mut installed = lock(&self.installed);
            if installed.iter().any(was_deleted_by_hand) {
                self.change_installed(&mut installed, |all| {
                    all.retain(|r| !was_deleted_by_hand(r));
                    Ok(())
                })?;
            }
            installed.clone()
        };
        let mut list = Vec::new();
        for r in records.into_iter().filter(|r| r.path.exists()) {
            let now = self
                .tool(&r.tool)
                .and_then(|t| self.pieces(&r.item, Some(r.lang), &t));
            // While its library does not open, nobody knows.
            let gone = match self.snapshot(&r.item.library, false) {
                Ok(there) => !there.items.contains_key(&r.item.path),
                Err(_) => self.record(&r.item.library).is_err(),
            };
            list.push(InstalledItem {
                outdated: now.as_ref().is_ok_and(|p| p.source != r.source),
                changed_outside: changed_by_hand(&r),
                gone,
                same_name: is_name_of_theirs(&r.item),
                title: now.map(|p| p.title).unwrap_or(r.title),
                item: r.item,
                lang: r.lang,
                tool: r.tool,
                path: r.path.display().to_string(),
            });
        }
        list.sort_by(|a, b| (&a.title, &a.tool).cmp(&(&b.title, &b.tool)));
        Ok(list)
    }
}

/// Writes the files and takes away the ones that the new version does not have. If one fails, nothing new is left behind.
fn put(pieces: &Pieces, old: &BTreeMap<String, String>) -> ApiResult<()> {
    let root = pieces.place.root();
    let mut written = Vec::new();
    for (name, content) in &pieces.files {
        let done = inside(root, name)
            .and_then(|file| library_store::write_file(&file, content.as_bytes()).map_err(store));
        if let Err(e) = done {
            for name in written {
                take_away(&pieces.place, name);
            }
            return Err(e);
        }
        if !old.contains_key(name) {
            written.push(name);
        }
    }
    for name in old.keys().filter(|n| !pieces.files.contains_key(*n)) {
        take_away(&pieces.place, name);
    }
    Ok(())
}

/// Deletes a file that is ours and, in a skill, the folders that stay empty.
fn take_away(place: &Place, name: &str) {
    let Ok(file) = inside(place.root(), name) else {
        return;
    };
    let _ = fs::remove_file(&file);
    if let Place::Folder(root) = place {
        for dir in file.ancestors().skip(1).take_while(|d| d.starts_with(root)) {
            // It fails if there is something else in it, and that is what is wanted.
            if fs::remove_dir(dir).is_err() {
                break;
            }
        }
    }
}

enum Place {
    /// A skill has its own folder.
    Folder(PathBuf),
    /// An agent is a file in a folder with others.
    File(PathBuf, String),
}

impl Place {
    fn path(&self) -> PathBuf {
        match self {
            Place::Folder(p) => p.clone(),
            Place::File(folder, name) => folder.join(name),
        }
    }
    fn root(&self) -> &Path {
        match self {
            Place::Folder(p) | Place::File(p, _) => p,
        }
    }
}

struct Pieces {
    lang: Lang,
    title: String,
    fingerprint: String,
    place: Place,
    files: BTreeMap<String, String>,
    /// What it was made from, to know if the library has something newer.
    source: String,
}

/// The names come from the library, which already checked them. This makes sure that a mistake there does not write in
/// another place.
fn inside(root: &Path, name: &str) -> ApiResult<PathBuf> {
    let safe = !name.is_empty()
        && name
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != ".." && !p.contains(['\\', ':']));
    if !safe {
        return Err(fail(
            ErrorCode::BadLibrary,
            format!("`{name}` is not a safe name"),
        ));
    }
    let mut at = root.to_path_buf();
    for part in name.split('/') {
        at.push(part);
        if fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(fail(
                ErrorCode::BadLibrary,
                format!("`{name}` goes through a link"),
            ));
        }
    }
    Ok(at)
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The version of the item is left out: going back and forth to the same text is not something new. What the AI reads
/// counts as it is made today: when this program learns to break one more order, what was installed before says that
/// there is something newer.
fn source_id(text: &ItemText, plain: Option<&str>, files: &BTreeMap<String, String>) -> String {
    let mut all = fingerprint::of(text);
    let main = plain.map(|content| (SKILL_FILE, content));
    let others = files
        .iter()
        .filter(|(name, _)| *name != SKILL_FILE)
        .map(|(name, content)| (name.as_str(), content.as_str()));
    for (name, content) in main.into_iter().chain(others) {
        all.push_str(&format!("\n{name} {}", hash(content.as_bytes())));
    }
    hash(all.as_bytes())
}

/// If the folder where it was is not there either, the disk of the AI program may not be connected today.
fn was_deleted_by_hand(r: &Installed) -> bool {
    !r.path.exists() && r.path.parent().is_some_and(Path::exists)
}

fn changed_by_hand(r: &Installed) -> bool {
    let root = if r.path.is_dir() {
        r.path.clone()
    } else {
        r.path.parent().map(Path::to_path_buf).unwrap_or_default()
    };
    r.files.iter().any(|(name, was)| {
        fs::read(root.join(name))
            .map(|now| hash(&now) != *was)
            .unwrap_or(true)
    })
}

/// Whether the folder of a skill has files that we did not write. The hidden ones are left there by the system.
fn has_more(folder: &Path, within: &str, ours: &BTreeMap<String, String>) -> bool {
    let mut files = fs::read_dir(folder).into_iter().flatten().flatten();
    files.any(|file| {
        let name = format!("{within}{}", file.file_name().to_string_lossy());
        if name[within.len()..].starts_with('.') {
            return false;
        }
        match file.file_type() {
            Ok(kind) if kind.is_dir() => has_more(&file.path(), &format!("{name}/"), ours),
            _ => !ours.contains_key(&name),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_that_leave_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        for bad in ["../x", "a/../../x", "/etc/x", "a\\b", "", "c:x", "a//b"] {
            assert!(inside(dir.path(), bad).is_err(), "{bad}");
        }
        assert_eq!(
            inside(dir.path(), "references/a.md").unwrap(),
            dir.path().join("references/a.md")
        );
    }

    #[test]
    fn what_was_made_with_older_rules_is_outdated() {
        let text = library_core::file::read(
            "---\ntype: skill\ntitle: A\n---\nLook at @./notes.\n",
            Some(Lang::En),
        )
        .unwrap();
        let files = |main: &str| {
            BTreeMap::from([
                (SKILL_FILE.to_owned(), main.to_owned()),
                ("references/a.md".to_owned(), "One.".to_owned()),
            ])
        };
        let now = source_id(&text, Some("Look at `@` ./notes."), &files("version: 1"));
        assert_eq!(
            now,
            source_id(&text, Some("Look at `@` ./notes."), &files("version: 2")),
            "the number of the version is not something new"
        );
        assert_ne!(
            now,
            source_id(&text, Some("Look at @./notes."), &files("version: 1"))
        );
    }
}
