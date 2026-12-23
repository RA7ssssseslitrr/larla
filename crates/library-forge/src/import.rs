//! Reading a public repository to bring something from it, in two steps: first what there is ([`GitHub::look`]) and then
//! the texts that were chosen ([`GitHub::bring`]).
//!
//! What is brought is always the text of one exact commit, the one that was seen in the first step. Only texts, only
//! public repositories and never a compressed file, which could hide anything.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use library_core::ItemKind;
use serde::Deserialize;

use crate::address::{GitHubAddress, Inside};
use crate::client::GitHub;
use crate::detect::{
    self, Candidate, Entry, EntryKind, Format, LicenseFiles, LicenseFound, LicenseSource,
};
use crate::error::{ForgeError, Result, bad_answer};
use crate::names::{self, RepoName};
use crate::repositories::{Visibility, repo_path};

/// GitHub cuts the list of files at about 7 MB, plus the addresses that come with each one.
const MAX_TREE: u64 = 32 * 1024 * 1024;
const MAX_LICENSE: u64 = 64 * 1024;
/// A branch can have `/` in its name, but nobody writes more than this.
const MAX_BRANCH_PIECES: usize = 4;
/// Files that are read at the same time.
const WORKERS: usize = 4;

/// The list of files of a commit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tree {
    pub entries: Vec<Entry>,
    /// The repository is so big that GitHub did not list everything.
    pub incomplete: bool,
}

/// What a public repository has to bring.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub repo: RepoName,
    /// The branch or tag that was read.
    pub branch: String,
    pub commit: String,
    /// The folder or the file that was asked for; `""` is everything.
    pub inside: String,
    pub archived: bool,
    /// The one of the whole repository. A folder or a file can have its own.
    pub license: LicenseFound,
    pub candidates: Vec<Candidate>,
    /// How many more candidates there were.
    pub more: usize,
    pub incomplete: bool,
    entries: Vec<Entry>,
}

/// How much is brought at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub files: usize,
    /// Bytes of each file.
    pub each: u64,
    /// Bytes of all of them.
    pub total: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            files: 400,
            each: detect::MAX_FILE,
            total: 10 * 1024 * 1024,
        }
    }
}

/// The text of something that was chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Brought {
    pub path: String,
    pub format: Format,
    pub kind: ItemKind,
    pub text: String,
    /// The original, in the exact commit it was read from.
    pub url: String,
    pub license: LicenseFound,
    /// Only in skills: the texts that go with it, with their path inside the folder of the skill.
    pub support: Vec<(String, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkipReason {
    CodeFile,
    TooBig,
    NotText,
    Unreadable,
}

impl SkipReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            SkipReason::CodeFile => "code_file",
            SkipReason::TooBig => "too_big",
            SkipReason::NotText => "not_text",
            SkipReason::Unreadable => "unreadable",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bag {
    pub items: Vec<Brought>,
    /// What stayed out and why.
    pub skipped: Vec<(String, SkipReason)>,
}

/// Real text: UTF-8 without null characters. Pictures and programs are not.
pub(crate) fn text_from(bytes: Vec<u8>) -> Result<String> {
    let text = String::from_utf8(bytes).map_err(|_| ForgeError::NotText)?;
    if text.contains('\0') {
        return Err(ForgeError::NotText);
    }
    Ok(match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_owned(),
        None => text,
    })
}

impl GitHub {
    /// What there is to bring at an address, without bringing anything yet.
    pub fn look(&self, address: &GitHubAddress) -> Result<Found> {
        let info = self.repository(&address.repo)?;
        if info.visibility != Visibility::Public {
            return Err(ForgeError::NotPublic);
        }
        let (pieces, is_file): (&[String], bool) = match &address.inside {
            Inside::Everything => (&[], false),
            Inside::Folder(pieces) => (pieces, false),
            Inside::File(pieces) => (pieces, true),
        };
        let (branch, commit, inside) = if pieces.is_empty() {
            let commit = self
                .commit_of(&info.name, &info.default_branch)?
                .ok_or(ForgeError::NotFound)?;
            (info.default_branch, commit, String::new())
        } else {
            self.split_branch(&info.name, pieces, is_file)?
        };
        let tree = self.tree(&info.name, &commit)?;
        let candidates = if is_file {
            let there = tree
                .entries
                .iter()
                .any(|e| e.kind == EntryKind::File && e.path == inside);
            if !there {
                return Err(if tree.incomplete {
                    ForgeError::TooBig
                } else {
                    ForgeError::NotFound
                });
            }
            detect::Candidates {
                found: detect::one_file(&tree.entries, &inside)
                    .into_iter()
                    .collect(),
                more: 0,
            }
        } else {
            if !inside.is_empty()
                && !tree
                    .entries
                    .iter()
                    .any(|e| e.kind == EntryKind::Folder && e.path == inside)
            {
                return Err(if tree.incomplete {
                    ForgeError::TooBig
                } else {
                    ForgeError::NotFound
                });
            }
            detect::in_folder(&tree.entries, &inside)
        };
        let mut found = Found {
            repo: info.name,
            branch,
            commit,
            inside,
            archived: info.archived,
            license: LicenseFound::of_repository(info.license.as_deref()),
            candidates: candidates.found,
            more: candidates.more,
            incomplete: tree.incomplete,
            entries: tree.entries,
        };
        if found.license.source == LicenseSource::Repository && found.license.name.is_none() {
            self.read_the_unknown_license(&mut found);
        }
        Ok(found)
    }

    /// GitHub says that there is a license and that it does not know which one: its file says how it starts. It is never
    /// taken for a known one, because then GitHub would know it: something was changed in its text.
    fn read_the_unknown_license(&self, found: &mut Found) {
        let Some(path) = LicenseFiles::new(&found.entries).at_the_root() else {
            return;
        };
        let text = self.read_public(found, path, MAX_LICENSE).ok();
        let said = text.as_deref().and_then(detect::first_line);
        found.license = LicenseFound::new(said.or(Some(path)), LicenseSource::Repository);
    }

    /// Reads the texts of what was chosen, each with its license. What cannot be read stays out and is said; only a
    /// problem with the connection stops everything.
    pub fn bring(&self, found: &Found, chosen: &[&Candidate], limits: Limits) -> Result<Bag> {
        let sizes: HashMap<&str, Option<u64>> = found
            .entries
            .iter()
            .filter(|e| e.kind == EntryKind::File)
            .map(|e| (e.path.as_str(), e.size))
            .collect();
        let licenses = LicenseFiles::new(&found.entries);
        let mut bag = Bag::default();

        // First the texts themselves, and what goes with them only if there is room.
        let mains = chosen.iter().map(|c| c.path.as_str());
        let support = chosen
            .iter()
            .flat_map(|c| c.support.iter().map(String::as_str));
        let mut planned: HashSet<&str> = HashSet::new();
        let mut plan: Vec<(&str, u64)> = Vec::new();
        let mut total = 0u64;
        for path in mains.chain(support) {
            if planned.contains(path) {
                continue;
            }
            // Only what was in the list that the person saw.
            let Some(size) = sizes.get(path) else {
                bag.skipped.push((path.to_owned(), SkipReason::Unreadable));
                continue;
            };
            let size = size.unwrap_or(limits.each);
            if size > limits.each
                || total.saturating_add(size) > limits.total
                || plan.len() >= limits.files
            {
                bag.skipped.push((path.to_owned(), SkipReason::TooBig));
                continue;
            }
            total += size;
            planned.insert(path);
            plan.push((path, limits.each));
        }
        let mut asked: HashSet<&str> = HashSet::new();
        let license_files: Vec<(&str, u64)> = chosen
            .iter()
            .filter(|c| planned.contains(c.path.as_str()))
            .filter_map(|c| licenses.nearest(&c.path))
            // In a skill it can also be one of its texts, and then it is read only once.
            .filter(|path| asked.insert(path) && !planned.contains(path))
            .map(|path| (path, MAX_LICENSE))
            .collect();

        let mut texts: HashMap<&str, String> = HashMap::new();
        for ((path, _), read) in plan.iter().zip(self.read_all(found, &plan)?) {
            match read {
                Ok(text) => {
                    texts.insert(path, text);
                }
                Err(reason) => bag.skipped.push(((*path).to_owned(), reason)),
            }
        }
        let read_apart = self.read_all(found, &license_files)?;
        let apart: HashMap<&str, String> = license_files
            .iter()
            .zip(read_apart)
            .filter_map(|((path, _), read)| Some((*path, read.ok()?)))
            .collect();
        let own: HashMap<&str, LicenseFound> = asked
            .iter()
            .map(|path| {
                let text = apart.get(path).or_else(|| texts.get(path));
                let text = text.map(String::as_str);
                (*path, LicenseFound::of_file(path, text))
            })
            .collect();

        for candidate in chosen {
            bag.skipped.extend(
                candidate
                    .left_out
                    .iter()
                    .map(|path| (path.clone(), SkipReason::CodeFile)),
            );
            let Some(text) = texts.get(candidate.path.as_str()) else {
                continue;
            };
            let license = match (
                licenses.nearest(&candidate.path).and_then(|p| own.get(p)),
                detect::license_in_header(text),
            ) {
                (Some(folder), _) => folder.clone(),
                (None, Some(header)) => LicenseFound::new(Some(header), LicenseSource::Header),
                (None, None) => found.license.clone(),
            };
            let folder = candidate
                .path
                .rsplit_once('/')
                .map(|(folder, _)| format!("{folder}/"))
                .unwrap_or_default();
            bag.items.push(Brought {
                path: candidate.path.clone(),
                format: candidate.format,
                kind: candidate.kind,
                text: text.clone(),
                url: found.repo.file_url(&found.commit, &candidate.path),
                license,
                support: candidate
                    .support
                    .iter()
                    .filter_map(|path| {
                        Some((
                            path.strip_prefix(folder.as_str())?.to_owned(),
                            texts.get(path.as_str())?.clone(),
                        ))
                    })
                    .collect(),
            });
        }
        Ok(bag)
    }

    /// The commit that a branch or a tag points to now. `None` if there is no such branch or tag.
    pub fn commit_of(&self, repo: &RepoName, name: &str) -> Result<Option<String>> {
        #[derive(Deserialize)]
        struct Reference {
            object: Object,
        }
        #[derive(Deserialize)]
        struct Object {
            sha: String,
            #[serde(rename = "type")]
            kind: String,
        }
        if let Some(commit) = self.commit_of_branch(repo, name)? {
            return Ok(Some(commit));
        }
        let git = format!("{}/git", repo_path(repo));
        let Some(tag) =
            self.if_there::<Reference>(&format!("{git}/ref/tags/{}", names::encode_path(name)))?
        else {
            return Ok(None);
        };
        let object = match tag.object.kind.as_str() {
            "commit" => tag.object,
            // A tag with a message is a thing of its own that points to the commit.
            "tag" if names::is_commit(&tag.object.sha) => {
                match self.if_there::<Reference>(&format!("{git}/tags/{}", tag.object.sha))? {
                    Some(pointed) if pointed.object.kind == "commit" => pointed.object,
                    _ => return Ok(None),
                }
            }
            _ => return Ok(None),
        };
        whole_commit(object.sha).map(Some)
    }

    pub(crate) fn commit_of_branch(&self, repo: &RepoName, name: &str) -> Result<Option<String>> {
        #[derive(Deserialize)]
        struct Branch {
            commit: Commit,
        }
        #[derive(Deserialize)]
        struct Commit {
            sha: String,
        }
        if !names::is_branch(name) {
            return Ok(None);
        }
        let branch = self.if_there::<Branch>(&format!(
            "{}/branches/{}",
            repo_path(repo),
            names::encode_path(name)
        ))?;
        branch.map(|b| whole_commit(b.commit.sha)).transpose()
    }

    /// Every file and folder of a commit. The paths that could get out of the repository are left out.
    pub fn tree(&self, repo: &RepoName, commit: &str) -> Result<Tree> {
        #[derive(Deserialize)]
        struct TreeAnswer {
            tree: Vec<TreeEntry>,
            #[serde(default)]
            truncated: bool,
        }
        #[derive(Deserialize)]
        struct TreeEntry {
            path: String,
            mode: String,
            #[serde(rename = "type")]
            kind: String,
            size: Option<u64>,
        }
        if !names::is_commit(commit) {
            return Err(ForgeError::Invalid("commit"));
        }
        let answer: TreeAnswer = self.get_up_to(
            &format!("{}/git/trees/{commit}?recursive=1", repo_path(repo)),
            MAX_TREE,
        )?;
        let entries = answer
            .tree
            .into_iter()
            .filter(|e| names::is_path(&e.path))
            .map(|e| Entry {
                kind: match (e.kind.as_str(), e.mode.as_str()) {
                    ("blob", "100644" | "100755") => EntryKind::File,
                    ("tree", _) => EntryKind::Folder,
                    _ => EntryKind::Other,
                },
                path: e.path,
                size: e.size,
            })
            .collect();
        Ok(Tree {
            entries,
            incomplete: answer.truncated,
        })
    }

    /// Separates the branch from the path: the shortest name that is a branch or a tag wins, as in the page of GitHub.
    fn split_branch(
        &self,
        repo: &RepoName,
        pieces: &[String],
        is_file: bool,
    ) -> Result<(String, String, String)> {
        // Only branches and tags. A commit of any copy can be seen with the address of the original, so an address with a
        // commit could pass the text of one person off as the text of another.
        if pieces
            .first()
            .is_some_and(|p| names::is_commit(&p.to_ascii_lowercase()))
        {
            return Err(ForgeError::BadAddress);
        }
        let longest = pieces
            .len()
            .saturating_sub(usize::from(is_file))
            .min(MAX_BRANCH_PIECES);
        for count in 1..=longest {
            let name = pieces[..count].join("/");
            if let Some(commit) = self.commit_of(repo, &name)? {
                return Ok((name, commit, pieces[count..].join("/")));
            }
        }
        Err(ForgeError::NotFound)
    }

    /// Like `get`, but «not found» is an answer. An empty repository answers with a conflict.
    fn if_there<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<Option<T>> {
        match self.get::<T>(path) {
            Ok(data) => Ok(Some(data)),
            Err(ForgeError::NotFound | ForgeError::ChangedMeanwhile | ForgeError::Refused(_)) => {
                Ok(None)
            }
            Err(other) => Err(other),
        }
    }

    /// Reads several files, a few at a time. The outside error is the one that makes it useless to go on.
    fn read_all(
        &self,
        found: &Found,
        plan: &[(&str, u64)],
    ) -> Result<Vec<Result<String, SkipReason>>> {
        let next = AtomicUsize::new(0);
        let stop = AtomicBool::new(false);
        let done: Mutex<Vec<(usize, Result<String>)>> = Mutex::new(Vec::with_capacity(plan.len()));
        std::thread::scope(|scope| {
            for _ in 0..WORKERS.min(plan.len()) {
                scope.spawn(|| {
                    while !stop.load(Ordering::Relaxed) {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some((path, max)) = plan.get(index) else {
                            return;
                        };
                        let read = self.read_public(found, path, *max);
                        if read.as_ref().is_err_and(is_general) {
                            stop.store(true, Ordering::Relaxed);
                        }
                        done.lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .push((index, read));
                    }
                });
            }
        });
        let mut done = done.into_inner().unwrap_or_else(|e| e.into_inner());
        done.sort_by_key(|(index, _)| *index);
        done.into_iter()
            .map(|(_, read)| match read {
                Ok(text) => Ok(Ok(text)),
                Err(e) if is_general(&e) => Err(e),
                Err(ForgeError::TooBig) => Ok(Err(SkipReason::TooBig)),
                Err(ForgeError::NotText) => Ok(Err(SkipReason::NotText)),
                Err(_) => Ok(Err(SkipReason::Unreadable)),
            })
            .collect()
    }

    fn read_public(&self, found: &Found, path: &str, max: u64) -> Result<String> {
        let repo = &found.repo;
        let place = format!(
            "/{}/{}/{}/{}",
            names::encode(repo.owner()),
            names::encode(repo.name()),
            found.commit,
            names::encode_path(path)
        );
        text_from(self.public_file(&place, max)?)
    }
}

/// Errors that the next file would have too.
fn is_general(e: &ForgeError) -> bool {
    matches!(
        e,
        ForgeError::Offline | ForgeError::NoConnection(_) | ForgeError::RateLimited { .. }
    )
}

fn whole_commit(sha: String) -> Result<String> {
    if names::is_commit(&sha) {
        Ok(sha)
    } else {
        Err(bad_answer("the commit is not valid"))
    }
}
