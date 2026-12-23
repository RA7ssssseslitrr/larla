//! Looking at what somebody proposes for a library, without bringing anything of it to the library.

use std::collections::{BTreeMap, BTreeSet};

use git2::{Oid, Repository};
use library_core::file::{self, MAX_FILE};
use library_core::place::{self, Place};
use library_core::{ItemPath, ItemText, Lang, fingerprint};

use crate::compare::{Allowance, compare};
use crate::error::{Result, StoreError};
use crate::git;
use crate::library::Library;
use crate::remote::{Access, RemoteUrl};

/// Anybody can send a proposal to a public library, and a person has to be able to look at it whole.
const MAX_FILES: usize = 2_000;
const MAX_BYTES: usize = 20 * 1024 * 1024;
/// Each line is compared and drawn by itself, and a small file can have a million of them.
const MAX_LINES: usize = 200_000;

/// A text that a proposal changes.
#[derive(Clone, Debug, PartialEq)]
pub struct ProposedText {
    pub path: ItemPath,
    /// `None`: it is new.
    pub before: Option<ItemText>,
    /// `None`: it is deleted.
    pub after: Option<ItemText>,
    /// Somebody else changed it in the library after the proposal was started: the site will join the two changes.
    pub changed_since: bool,
}

/// A file that goes with a skill and that a proposal changes.
#[derive(Clone, Debug, PartialEq)]
pub struct ProposedSupport {
    pub item: ItemPath,
    /// As the skill names it: `references/style.md`.
    pub file: String,
    pub before: Option<SupportFile>,
    pub after: Option<SupportFile>,
    pub changed_since: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupportFile {
    /// Every letter, as it is. `None`: it is not a text, or it is bigger than what a library takes.
    pub text: Option<String>,
    pub size: usize,
}

/// A proposal as it is at this moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Reviewed {
    /// The exact version that was looked at. Accepting it means accepting this and nothing newer.
    pub id: String,
    /// One word for what others changed in those same files since the proposal was started (`changed_since`), empty if
    /// nothing. With another one, what comes out of accepting it is not what was read.
    pub over: String,
    pub texts: Vec<ProposedText>,
    pub support: Vec<ProposedSupport>,
    /// What the skills of `support` say of themselves with this proposal, in each language and without their text.
    pub skills: BTreeMap<ItemPath, Vec<ItemText>>,
    /// Files that are not of an item, or that this program cannot read: a person has to look at them in the page of the
    /// proposal.
    pub other_files: Vec<String>,
}

impl Reviewed {
    /// Nothing of what it brings is left without being read. If not, it is not accepted from here: it could be anything.
    pub fn is_whole(&self) -> bool {
        let is_read = |f: &ProposedSupport| f.after.as_ref().is_none_or(|a| a.text.is_some());
        self.other_files.is_empty() && self.support.iter().all(is_read)
    }
}

/// The files of the format that a proposal changes, with what they had and what they would have, and the rest.
#[derive(Default)]
struct Changes {
    files: BTreeMap<String, (Option<Oid>, Option<Oid>)>,
    others: BTreeSet<String>,
}

/// What a proposal changes since it was started, not what others changed meanwhile. If the two histories met in several
/// versions, the site joins them from all of those, so what is different from any of them is said.
fn changes(repo: &Repository, today: Oid, head: Oid) -> Result<Changes> {
    let tree = |version: Oid| Ok::<_, StoreError>(repo.find_commit(version)?.tree_id());
    let after = tree(head)?;
    let mut before: Vec<Option<Oid>> = Vec::new();
    if let Ok(met) = repo.merge_bases(today, head) {
        for version in met.iter() {
            before.push(Some(tree(*version)?));
        }
    }
    if before.is_empty() {
        before.push(None);
    }
    let mut allowance = Allowance::for_one_change();
    let mut all = Changes::default();
    for before in before {
        let found = compare(repo, before, Some(after), &mut allowance)?;
        let found = found.ok_or(StoreError::TooBig)?;
        for (path, before, after) in found.files {
            all.files.entry(path).or_insert((before, after));
        }
        all.others.extend(found.others);
    }
    Ok(all)
}

/// The new files that some disk would put in the place of one that the library has today, or of another new one.
fn same_names(today: &git::Files, changes: &Changes) -> BTreeSet<String> {
    let goes = |path: &str| matches!(changes.files.get(path), Some((_, None)));
    let stay = today.keys().filter(|path| !goes(path));
    let come = changes.files.iter().filter_map(|(path, (_, after))| {
        (after.is_some() && !today.contains_key(path)).then_some(path)
    });
    place::same_names(stay.chain(come).map(String::as_str), |path| {
        today.contains_key(path)
    })
}

/// Reads the files of a proposal and counts what they take, to stop in time.
struct Reader<'a> {
    repo: &'a Repository,
    lines: usize,
}

impl Reader<'_> {
    fn read(&mut self, id: Oid) -> Result<SupportFile> {
        let size = self.repo.odb()?.read_header(id)?.0;
        if size > MAX_FILE {
            return Ok(SupportFile { size, text: None });
        }
        let blob = self.repo.find_blob(id)?;
        let bytes = blob.content();
        self.lines += bytes.iter().filter(|b| **b == b'\n').count();
        if self.lines > MAX_LINES {
            return Err(StoreError::TooBig);
        }
        let text = std::str::from_utf8(bytes).ok();
        let text = text.filter(|t| !t.contains('\0')).map(str::to_owned);
        Ok(SupportFile { size, text })
    }

    fn item(&mut self, id: Oid, path: &ItemPath, lang: Option<Lang>) -> Result<Option<ItemText>> {
        let text = self.read(id)?.text;
        let item = text.and_then(|t| file::read(&t, lang).ok());
        // The folder says what it is. One that says something else would be checked as what it is not.
        Ok(item.filter(|t| t.meta.kind == path.kind))
    }

    /// What a skill says of itself in each language.
    fn about(&mut self, files: &git::Files, skill: &ItemPath) -> Result<Vec<ItemText>> {
        let mut texts = Vec::new();
        for lang in [None]
            .into_iter()
            .chain(Lang::ALL.iter().copied().map(Some))
        {
            let path = skill.clone();
            let place = Place::Text { path, lang };
            let Some(known) = files.get(&place.file()) else {
                continue;
            };
            let lines = self.lines;
            if let Some(mut text) = self.item(known.oid, skill, lang)? {
                text.body.clear();
                texts.push(text);
            }
            // If its text changes, it was counted there.
            self.lines = lines;
        }
        Ok(texts)
    }
}

impl Library {
    /// Looks at a proposal of GitHub without bringing anything to the library.
    pub fn read_proposal(&self, from: &RemoteUrl, number: u64, access: Access) -> Result<Reviewed> {
        self.read_proposal_at(from, &format!("refs/pull/{number}/head"), access)
    }

    #[doc(hidden)]
    pub fn read_proposal_at(
        &self,
        from: &RemoteUrl,
        reference: &str,
        access: Access,
    ) -> Result<Reviewed> {
        let apart = self.apart()?;
        let bring = |what: &str| {
            apart
                .bring(from, what, access)?
                .commit
                .ok_or(StoreError::NotFound)
        };
        let (today, head) = (bring("HEAD")?, bring(reference)?);
        review(&apart.repo, today, head)
    }
}

fn review(repo: &Repository, today: Oid, head: Oid) -> Result<Reviewed> {
    let changes = changes(repo, today, head)?;
    fits(repo, &changes)?;
    let there = git::files_of(repo, Some(today))?;
    let after = git::files_of(repo, Some(head))?;
    let same_names = same_names(&there, &changes);

    let mut reader = Reader { repo, lines: 0 };
    let mut reviewed = Reviewed {
        id: head.to_string(),
        over: String::new(),
        texts: Vec::new(),
        support: Vec::new(),
        skills: BTreeMap::new(),
        other_files: Vec::new(),
    };
    let mut other_files = changes.others;
    let mut joined = String::new();
    for (path, (old, new)) in changes.files {
        // A link in the place of a file: saying only that the file goes away would hide what comes.
        if other_files.contains(&path) {
            continue;
        }
        let now = there.get(&path).map(|known| known.oid);
        let changed_since = now != old && now != new;
        if changed_since {
            joined.push_str(&format!("{path} {now:?}\n"));
        }
        match place::understand(&path).filter(|_| !same_names.contains(&path)) {
            Some(Place::Text { path: item, lang }) => {
                let mut read = |id: Option<Oid>| match id {
                    Some(id) => reader.item(id, &item, lang),
                    None => Ok(None),
                };
                let (before, after) = (read(old)?, read(new)?);
                // A file that cannot be read as an item is not hidden: the person has to know that it is there.
                if (new.is_some() && after.is_none()) || (before.is_none() && after.is_none()) {
                    other_files.insert(path);
                    continue;
                }
                reviewed.texts.push(ProposedText {
                    path: item,
                    before,
                    after,
                    changed_since,
                });
            }
            Some(Place::Support { path: item, file }) => {
                if !reviewed.skills.contains_key(&item) {
                    let about = reader.about(&after, &item)?;
                    reviewed.skills.insert(item.clone(), about);
                }
                let mut read = |id: Option<Oid>| id.map(|id| reader.read(id)).transpose();
                let (before, after) = (read(old)?, read(new)?);
                // Without a skill that has it, nobody would see it here again.
                let has_no_skill = reviewed.skills[&item].is_empty();
                if after
                    .as_ref()
                    .is_some_and(|a| a.size > MAX_FILE || has_no_skill)
                {
                    other_files.insert(path);
                    continue;
                }
                reviewed.support.push(ProposedSupport {
                    item,
                    file,
                    before,
                    after,
                    changed_since,
                });
            }
            _ => {
                other_files.insert(path);
            }
        }
    }
    reviewed.other_files = other_files.into_iter().collect();
    if !joined.is_empty() {
        reviewed.over = fingerprint::of_text(&joined);
    }
    Ok(reviewed)
}

/// Measured before any text is read: one that is repeated takes no space at the site, and here it does.
fn fits(repo: &Repository, changes: &Changes) -> Result<()> {
    if changes.files.len() + changes.others.len() > MAX_FILES {
        return Err(StoreError::TooBig);
    }
    let odb = repo.odb()?;
    let mut bytes = 0;
    for id in changes.files.values().flat_map(|(b, a)| [b, a]).flatten() {
        let size = odb.read_header(*id)?.0;
        // The bigger ones are not read.
        bytes += if size > MAX_FILE { 0 } else { size };
    }
    if bytes > MAX_BYTES {
        return Err(StoreError::TooBig);
    }
    Ok(())
}
