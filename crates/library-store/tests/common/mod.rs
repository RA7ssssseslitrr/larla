#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use library_core::manifest::{FORMAT, Manifest};
use library_core::{ItemKind, ItemPath, ItemText, Lang, Meta};
use library_store::{
    Access, Choice, Decision, Library, Question, Reason, RemoteUrl, SyncOutcome, SyncRequest,
    Writer,
};
use tempfile::TempDir;

pub static GO_ON: AtomicBool = AtomicBool::new(false);

pub fn access() -> Access<'static> {
    Access {
        token: None,
        cancel: &GO_ON,
    }
}

pub fn manifest(name: &str) -> Manifest {
    Manifest {
        format: FORMAT,
        id: "test".into(),
        name: name.into(),
        description: String::new(),
        color: "#2f6f5e".into(),
    }
}

pub fn prompt(title: &str, body: &str) -> ItemText {
    ItemText {
        lang: Lang::En,
        meta: Meta::new(ItemKind::Prompt, title),
        body: body.into(),
    }
}

pub fn path(slug: &str) -> ItemPath {
    ItemPath {
        kind: ItemKind::Prompt,
        slug: slug.into(),
    }
}

pub struct Computer {
    pub home: TempDir,
    pub who: Writer,
}

impl Computer {
    pub fn new(name: &str) -> Self {
        Computer {
            home: TempDir::new().unwrap(),
            who: Writer::local(name),
        }
    }
    pub fn dir(&self) -> PathBuf {
        self.home.path().join("library")
    }
    pub fn create(&self) -> Library {
        Library::create(&self.dir(), &manifest("Team"), &self.who).unwrap()
    }
    pub fn put(&self, library: &Library, slug: &str, title: &str, body: &str) {
        library
            .edit(&self.who, Reason::Edited, |d| {
                d.put(&path(slug), &prompt(title, body))
            })
            .unwrap();
    }
    pub fn sync(&self, library: &Library, url: &RemoteUrl) -> SyncOutcome {
        library.sync(&request(url, &self.who)).unwrap()
    }
}

pub fn request<'a>(url: &'a RemoteUrl, who: &'a Writer) -> SyncRequest<'a> {
    SyncRequest {
        url,
        access: access(),
        who,
        can_send: true,
        came_with_the_program: false,
        another_library: None,
        accept: None,
        decisions: &[],
        allow: &[],
        page: None,
    }
}

/// Ana shares some prompts, all with the text «start», and Ben joins.
pub struct Pair {
    pub ana: Computer,
    pub ben: Computer,
    pub a: Library,
    pub b: Library,
    pub site: TempDir,
    pub url: RemoteUrl,
}

pub fn pair(slugs: &[&str]) -> Pair {
    let (site, url) = site();
    let (ana, ben) = (Computer::new("Ana"), Computer::new("Ben"));
    let a = ana.create();
    for slug in slugs {
        ana.put(&a, slug, slug, "start");
    }
    let blocked = a
        .publish(&url, &ana.who, &[], "# T\n", access(), &|_| Ok(()))
        .unwrap();
    assert!(blocked.is_empty());
    let (b, _) = Library::join(&ben.dir(), &url, access()).unwrap();
    Pair {
        ana,
        ben,
        a,
        b,
        site,
        url,
    }
}

/// The text of every version of a prompt, the newest first.
pub fn every_version(library: &Library, slug: &str) -> Vec<String> {
    let versions = library.versions(&path(slug), Lang::En).unwrap();
    let text = |id: &str| library.version(&path(slug), Lang::En, id).unwrap().body;
    versions.iter().map(|v| text(&v.id)).collect()
}

/// Leaves a piece of Git empty, as a power cut or a bad disk does.
pub fn empty_piece(dir: &Path, id: &str) {
    let piece = dir.join(".git/objects").join(&id[..2]).join(&id[2..]);
    std::fs::remove_file(&piece).unwrap();
    std::fs::write(&piece, "").unwrap();
}

/// A question without the part that only means something to the program.
pub fn plain(question: &Option<Question>) -> Option<Question> {
    let mut question = question.clone();
    match &mut question {
        Some(Question::StartedAgain { which, .. } | Question::ManyGone { which, .. }) => {
            assert_eq!(std::mem::take(which).len(), 32);
        }
        None => {}
    }
    question
}

/// Answers with a choice every question that the last synchronization left.
pub fn answers(asked: &SyncOutcome, choice: Choice) -> Vec<Decision> {
    let conflicts = asked.conflicts.iter();
    conflicts
        .map(|c| Decision {
            path: c.path.clone(),
            choice,
            seen: c.seen.clone(),
        })
        .collect()
}

/// A place at «the site», still empty.
pub fn site() -> (TempDir, RemoteUrl) {
    let dir = TempDir::new().unwrap();
    git2::Repository::init_opts(
        dir.path(),
        git2::RepositoryInitOptions::new()
            .bare(true)
            .external_template(false)
            .initial_head("main")
            .unwrap(),
    )
    .unwrap();
    let url = RemoteUrl::folder_for_tests(dir.path());
    (dir, url)
}

pub fn body(library: &Library, slug: &str) -> Option<String> {
    let s = library.read(None).unwrap();
    s.items
        .get(&path(slug))
        .map(|i| i.texts[0].item.body.clone())
}

pub fn on_disk(library: &Path, file: &str) -> Option<String> {
    std::fs::read_to_string(library.join(file)).ok()
}
