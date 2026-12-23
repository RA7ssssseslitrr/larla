//! The community library: a copy comes inside the program, so that there is something to use from the first minute and
//! without internet. Once it is synchronized with the public one, that one decides.

use std::collections::BTreeSet;
use std::fs;

use app_shared::*;
use library_core::manifest::Manifest;
use library_core::place::{self, Place};
use library_core::{ItemPath, ItemText, checks};
use library_store::{Draft, Library, Reason, Snapshot, Writer};
use serde::{Deserialize, Serialize};

use crate::contents::{Contents, Files};
use crate::error::{fail, store};
use crate::items::place_of;
use crate::libraries::{COMMUNITY, random_id};
use crate::pack::{self, Limits};
use crate::state::{self, Remote};
use crate::{Service, lock, support};

static COPY: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/community.zip"));
/// Changes when the content of the copy changes.
const CONTENT: &str = env!("COMMUNITY_CONTENT");
const LIMITS: Limits = Limits {
    files: 20_000,
    each: 2 * 1024 * 1024,
    total: 200 * 1024 * 1024,
};

/// Which copy is unpacked.
#[derive(Default, Serialize, Deserialize)]
struct Unpacked {
    content: String,
}

fn copy() -> ApiResult<(Contents, Manifest)> {
    let mut files = Files::new();
    for packed in pack::read(COPY, LIMITS, |_| true)? {
        let bytes = packed
            .content
            .map_err(|reason| fail(ErrorCode::Internal, reason))?;
        files.insert(packed.name, bytes);
    }
    let copy = Contents::read(files);
    let manifest = copy.manifest.clone();
    let manifest = manifest.ok_or_else(|| fail(ErrorCode::Internal, "the copy has no name"))?;
    Ok((copy, manifest))
}

fn put(copy: &Contents, d: &mut Draft) -> library_store::Result<()> {
    copy.files
        .iter()
        .try_for_each(|(path, bytes)| d.put_raw(path, bytes))
}

/// Nobody writes here by hand, so it is left exactly as the copy. The old texts stay as versions.
fn update(library: &Library) -> ApiResult<()> {
    let (copy, manifest) = copy()?;
    let there = library.read(None).map_err(store)?;
    library
        .edit(&Writer::local(&manifest.name), Reason::Synced, |d| {
            for path in there.items.keys() {
                d.remove(path)?;
            }
            for slug in there.collections.keys() {
                d.remove_collection(slug)?;
            }
            put(&copy, d)
        })
        .map_err(store)
}

/// Takes out what cannot be handed out yet. The public library also keeps what waits for a test or for a person, and what
/// was changed and waits again: it stays in the folder, and is here again when it is ready.
pub(crate) fn only_ready(library: &Library, found: &mut Snapshot) {
    found.items.retain(|path, item| {
        let Some(files) = support::all_of(library, path, &item.support) else {
            return false;
        };
        let texts: Vec<ItemText> = item.texts.iter().map(|t| t.item.clone()).collect();
        let ready = checks::ready_langs(&texts, &files);
        item.texts.retain(|t| ready.contains(&t.item.lang));
        !item.texts.is_empty()
    });
    // Without any of its texts it would be an empty list.
    found.collections.retain(|_, c| {
        let mut named = c.items.iter().filter_map(|i| place_of(i));
        named.any(|path| found.items.contains_key(&path))
    });
}

/// Whether a file of the folder of the community is of something that is `shown`, or of none of its texts.
pub(crate) fn is_ready(file: &str, shown: &Snapshot) -> bool {
    match place::understand(file) {
        Some(Place::Text { path, .. }) => shown
            .items
            .get(&path)
            .is_some_and(|item| item.texts.iter().any(|t| t.file == file)),
        Some(Place::Support { path, .. }) => shown.items.contains_key(&path),
        Some(Place::Collection(slug)) => shown.collections.contains_key(&slug),
        _ => true,
    }
}

/// How many texts are another way for whoever looks at the library.
pub(crate) fn changes_seen(before: &Snapshot, now: &Snapshot) -> u32 {
    let of = |library: &Snapshot, path: &ItemPath| {
        let item = library.items.get(path)?;
        let texts: Vec<String> = item.texts.iter().map(|t| t.content_id()).collect();
        Some((texts, item.support.clone()))
    };
    let all: BTreeSet<&ItemPath> = before.items.keys().chain(now.items.keys()).collect();
    let changed = all.into_iter().filter(|p| of(before, p) != of(now, p));
    changed.count() as u32
}

impl Service {
    /// Leaves the community library as the program brings it, if it is not there, it does not open, or a new version
    /// brings another one.
    pub(crate) fn prepare_community(&self) -> ApiResult<()> {
        let unpacked: Unpacked = self.home.load(state::COMMUNITY);
        let good = Library::open(&self.home.library(COMMUNITY)).is_ok_and(|library| {
            unpacked.content == CONTENT || library.synced_at().is_some() || update(&library).is_ok()
        });
        if !good {
            self.unpack()?;
        }
        if unpacked.content != CONTENT {
            self.home.save(
                state::COMMUNITY,
                &Unpacked {
                    content: CONTENT.into(),
                },
            )?;
        }
        Ok(())
    }

    /// Makes it beside and puts it in its place when it is whole: cut in the middle, it is made again the next time. The
    /// one that was there is put aside.
    fn unpack(&self) -> ApiResult<()> {
        let (copy, manifest) = copy()?;
        let who = Writer::local(&manifest.name);
        let dir = self.home.library(COMMUNITY);
        let beside = self.home.library(&format!(".making-{}", random_id()?));
        let made = Library::create(&beside, &manifest, &who)
            .and_then(|library| library.edit(&who, Reason::Created, |d| put(&copy, d)))
            .and_then(|()| {
                if fs::symlink_metadata(&dir).is_ok() {
                    self.home.put_folder_aside(COMMUNITY)?;
                }
                Ok(fs::rename(&beside, &dir)?)
            });
        if made.is_err() {
            let _ = fs::remove_dir_all(&beside);
        }
        made.map_err(store)
    }

    /// Where it is updated from. It is written in the program: nobody can change it by changing a file of settings.
    pub(crate) fn community_remote(&self) -> Option<Remote> {
        let url = self.sites.community.as_deref()?;
        let (owner, repo) = url
            .strip_prefix("https://github.com/")?
            .trim_end_matches('/')
            .split_once('/')?;
        let known = lock(&self.records)
            .iter()
            .find(|r| r.id == COMMUNITY)
            .and_then(|r| r.remote.clone());
        Some(Remote {
            url: url.into(),
            host: "github.com".into(),
            owner: owner.into(),
            repo: repo.into(),
            visibility: Some(Visibility::Public),
            role: known.as_ref().and_then(|r| r.role),
            id: known.as_ref().and_then(|r| r.id),
            whole_organization: false,
            shut: known.as_ref().is_some_and(|r| r.shut),
            shut_to: known.and_then(|r| r.shut_to),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use library_core::checks::SupportFiles;
    use library_core::file;

    use super::*;

    #[test]
    fn the_copy_inside_the_program_is_a_good_library() {
        let (copy, manifest) = copy().unwrap();
        assert_eq!(manifest.id, "community");
        assert_eq!(copy.problems, []);
        let mut items: BTreeMap<ItemPath, (Vec<ItemText>, SupportFiles)> = BTreeMap::new();
        for (path, bytes) in &copy.files {
            let text = std::str::from_utf8(bytes).unwrap();
            match place::understand(path) {
                Some(Place::Text { path, lang }) => {
                    let texts = &mut items.entry(path).or_default().0;
                    texts.push(file::read(text, lang).unwrap());
                }
                Some(Place::Support { path, file }) => {
                    let files = &mut items.entry(path).or_default().1;
                    files.insert(file, text.to_owned());
                }
                _ => {}
            }
        }
        assert!(items.len() > 50, "{}", items.len());
        for (texts, files) in items.values() {
            let ready = checks::ready_langs(texts, files).len();
            assert_eq!(ready, texts.len(), "{}", texts[0].meta.title);
        }
    }
}
