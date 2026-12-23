//! The whole program without windows, as the interface uses it: every order goes in through [`app_shared::dispatch`],
//! with the same data that would travel from the window.

mod ai;
mod bringing;
mod community;
mod contract;
mod door;
mod files;
mod libraries;
mod library;
mod notices;
mod safe_ai;
mod safe_backup;
mod safe_out;
mod safe_repair;
mod safe_start;
mod safe_sync;
mod same_names;
mod strangers;
mod team;

use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use app_service::{FileKind, Keychain, MemoryKeychain, Service, Sites, System};
use app_shared::*;
use library_core::{ItemKind, ItemPath, Lang, Meta};
use library_forge::testing::FakeGitHub;
use tempfile::TempDir;

/// A computer where the person has already decided what to answer to each dialog.
#[derive(Default)]
pub struct Desk {
    pub home: PathBuf,
    pub files: Mutex<VecDeque<Vec<PathBuf>>>,
    pub saves: Mutex<VecDeque<PathBuf>>,
    pub opened: Mutex<Vec<String>>,
    pub copied: Mutex<Vec<String>>,
    pub changed: Mutex<Vec<Changed>>,
    /// What was shown in its folder.
    pub revealed: Mutex<Vec<PathBuf>>,
    pub language: Mutex<Option<String>>,
    /// What the environment says.
    pub variables: Mutex<BTreeMap<String, String>>,
}

impl System for Desk {
    fn open_link(&self, url: &str) -> ApiResult<()> {
        self.opened.lock().unwrap().push(url.into());
        Ok(())
    }
    fn copy(&self, text: &str) -> ApiResult<()> {
        self.copied.lock().unwrap().push(text.into());
        Ok(())
    }
    fn show_main(&self, _: Option<&ItemRef>) -> ApiResult<()> {
        Ok(())
    }
    fn close_quick(&self) -> ApiResult<()> {
        Ok(())
    }
    fn reveal(&self, path: &Path) -> ApiResult<()> {
        assert!(path.exists(), "{}", path.display());
        self.revealed.lock().unwrap().push(path.into());
        Ok(())
    }
    fn pick_files(&self, _: FileKind, _: bool) -> ApiResult<Vec<PathBuf>> {
        Ok(self.files.lock().unwrap().pop_front().unwrap_or_default())
    }
    fn pick_folder(&self) -> ApiResult<Option<PathBuf>> {
        Ok(self
            .files
            .lock()
            .unwrap()
            .pop_front()
            .and_then(|f| f.into_iter().next()))
    }
    fn save_as(&self, suggested: &str, kind: FileKind) -> ApiResult<Option<PathBuf>> {
        assert!(suggested.ends_with(kind.extensions()[0]), "{suggested}");
        Ok(self.saves.lock().unwrap().pop_front())
    }
    fn trash(&self, path: &Path) -> ApiResult<()> {
        let trash = self.home.join("trash");
        fs::create_dir_all(&trash).unwrap();
        let n = fs::read_dir(&trash).unwrap().count();
        fs::rename(path, trash.join(n.to_string())).unwrap();
        Ok(())
    }
    fn language(&self) -> Option<String> {
        self.language.lock().unwrap().clone()
    }
    fn changed(&self, what: Changed) {
        self.changed.lock().unwrap().push(what);
    }
    fn apply(&self, _: &Settings) -> ApiResult<()> {
        Ok(())
    }
    fn home(&self) -> Option<PathBuf> {
        Some(self.home.clone())
    }
    fn variable(&self, name: &str) -> Option<String> {
        self.variables.lock().unwrap().get(name).cloned()
    }
    fn program(&self) -> Option<PathBuf> {
        Some(PROGRAM.into())
    }
}

/// Where this program is, for the settings of the others.
pub const PROGRAM: &str = "/opt/my programs/it";

pub struct Person {
    pub dir: TempDir,
    pub desk: Arc<Desk>,
    pub keychain: Arc<MemoryKeychain>,
    pub service: Service,
}

/// The place that all the persons of a test share: a pretend GitHub, and a folder where the libraries of its
/// repositories are.
pub struct World {
    pub github: FakeGitHub,
    pub site: TempDir,
    /// The address of the community library. With none, only the copy of the program is there.
    pub community: Option<String>,
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

impl World {
    pub fn new() -> World {
        World {
            github: FakeGitHub::start(),
            site: TempDir::new().unwrap(),
            community: None,
        }
    }

    fn open(&self, dir: &Path, desk: &Arc<Desk>, keychain: &Arc<MemoryKeychain>) -> Service {
        let mut sites = Sites::for_tests(self.github.client(), self.site.path());
        sites.community.clone_from(&self.community);
        let keychain: Arc<dyn Keychain> = keychain.clone();
        Service::open(&dir.join("data"), desk.clone(), keychain, sites).unwrap()
    }

    pub fn person(&self) -> Person {
        self.person_with(MemoryKeychain::default())
    }

    pub fn person_with(&self, keychain: MemoryKeychain) -> Person {
        let dir = TempDir::new().unwrap();
        let desk = Arc::new(Desk {
            home: dir.path().join("home"),
            ..Desk::default()
        });
        fs::create_dir_all(&desk.home).unwrap();
        let keychain = Arc::new(keychain);
        let service = self.open(dir.path(), &desk, &keychain);
        Person {
            dir,
            desk,
            keychain,
            service,
        }
    }

    /// Closes the program and opens it again.
    pub fn again(&self, person: &mut Person) {
        person.service.stop();
        person.service = self.open(person.dir.path(), &person.desk, &person.keychain);
    }
}

impl Person {
    /// Gives an order as the interface does: with its name and JSON.
    pub fn ask<O: Order>(&self, order: O) -> ApiResult<O::Answer> {
        let data = serde_json::to_value(&order).unwrap();
        let answer = dispatch(&self.service, O::NAME, data);
        answer
            .inspect_err(contract::has_its_sentence)
            .map(|v| serde_json::from_value(v).unwrap())
    }

    pub fn new_library(&self, name: &str, description: &str) -> String {
        let draft = LibraryDraft {
            name: name.into(),
            description: description.into(),
            color: String::new(),
        };
        self.ask(CreateLibrary { draft }).unwrap().id
    }

    pub fn save(&self, library: &str, kind: ItemKind, title: &str, body: &str) -> ItemDetail {
        self.try_save(library, kind, title, body).unwrap()
    }

    pub fn try_save(
        &self,
        library: &str,
        kind: ItemKind,
        title: &str,
        body: &str,
    ) -> ApiResult<ItemDetail> {
        let draft = ItemDraft {
            lang: Lang::En,
            meta: Meta::new(kind, title),
            body: body.into(),
        };
        self.ask(SaveItemOrder {
            save: SaveItem {
                library: library.into(),
                path: None,
                draft,
                expected: None,
            },
        })
    }

    /// Changes the text of an item, as the editor does.
    pub fn rewrite(&self, item: &ItemRef, body: &str) -> ItemDetail {
        let now = self.item(item);
        let draft = ItemDraft {
            lang: now.card.lang,
            meta: now.meta,
            body: body.into(),
        };
        let save = SaveItem {
            library: item.library.clone(),
            path: Some(item.path.clone()),
            draft,
            expected: Some(now.fingerprint),
        };
        self.ask(SaveItemOrder { save }).unwrap()
    }

    pub fn item(&self, item: &ItemRef) -> ItemDetail {
        self.ask(GetItem {
            item: item.clone(),
            lang: None,
        })
        .unwrap()
    }

    pub fn library(&self, id: &str) -> LibraryInfo {
        self.ask(ListLibraries {})
            .unwrap()
            .into_iter()
            .find(|l| l.id == id)
            .unwrap()
    }

    pub fn list(&self, query: ItemsQuery) -> ItemsPage {
        self.ask(ListItems { query }).unwrap()
    }

    pub fn titles(&self, library: &str) -> Vec<String> {
        let query = ItemsQuery {
            libraries: vec![library.into()],
            limit: 200,
            ..ItemsQuery::default()
        };
        self.list(query)
            .items
            .into_iter()
            .map(|c| c.title)
            .collect()
    }

    /// Prepares the answer to the next dialog that asks for files.
    pub fn will_pick(&self, files: &[&Path]) {
        self.desk
            .files
            .lock()
            .unwrap()
            .push_back(files.iter().map(|p| p.to_path_buf()).collect());
    }

    pub fn will_save(&self, name: &str) -> PathBuf {
        let path = self.dir.path().join(name);
        self.desk.saves.lock().unwrap().push_back(path.clone());
        path
    }
}

pub fn at(library: &str, kind: ItemKind, slug: &str) -> ItemRef {
    ItemRef {
        library: library.into(),
        path: ItemPath {
            kind,
            slug: slug.into(),
        },
    }
}

pub fn code<T: std::fmt::Debug>(answer: ApiResult<T>) -> ErrorCode {
    answer.unwrap_err().code
}
