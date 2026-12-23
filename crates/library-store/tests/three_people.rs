//! Three people do things at random in a shared library: in the program and with other programs, with permission to send
//! and without it, and sometimes with a damaged disk. Whatever the order, nothing that somebody wrote is lost in silence,
//! nobody undoes what they did not see, and at the end all of them have the same.
//!
//! The seeds are fixed. To try more: `RUNS=100 cargo test -p library-store --test three_people`.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use common::*;
use git2::{ObjectType, Repository, TreeWalkMode, TreeWalkResult};
use library_core::{ItemKind, ItemPath, ItemText, Lang, Meta};
use library_store::{
    Choice, Decision, Library, Reason, RemoteUrl, Snapshot, SyncOutcome, SyncRequest,
};
use tempfile::TempDir;

const STEPS: usize = 50;
const TITLES: [&str; 5] = ["Test", "Plan", "Letter to the bank", "Test 2", "A"];

struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % n.max(1) as u64) as usize
    }

    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }

    fn title(&mut self) -> &'static str {
        TITLES[self.below(TITLES.len())]
    }

    fn item(&mut self, now: &Snapshot) -> Option<ItemPath> {
        now.items.keys().nth(self.below(now.items.len())).cloned()
    }
}

/// The files of a version, without the page that the program writes for the site. A version that is lost has none.
type Files = BTreeMap<String, String>;

fn files(dir: &Path, reference: &str) -> Files {
    let repo = Repository::open(dir).unwrap();
    let Ok(version) = repo.refname_to_id(reference) else {
        return Files::new();
    };
    let tree = repo.find_commit(version).unwrap().tree().unwrap();
    let mut all = Files::new();
    tree.walk(TreeWalkMode::PreOrder, |folder, entry| {
        let path = format!("{folder}{}", entry.name().unwrap());
        if entry.kind() == Some(ObjectType::Blob) && path != "README.md" {
            let text = repo.find_blob(entry.id()).unwrap();
            let text = String::from_utf8(text.content().to_vec()).unwrap();
            all.insert(path, text);
        }
        TreeWalkResult::Ok
    })
    .unwrap();
    all
}

/// Everything that is written has a mark of its own, to look for it later.
fn marks(text: &str) -> BTreeSet<String> {
    let words = text.split_whitespace();
    words
        .filter(|w| w.starts_with("mark-"))
        .map(str::to_owned)
        .collect()
}

fn all_marks(files: &Files) -> BTreeSet<String> {
    files.values().flat_map(|text| marks(text)).collect()
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir(to).unwrap();
    for entry in fs::read_dir(from).unwrap().map(Result::unwrap) {
        let to = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &to);
        } else {
            fs::copy(entry.path(), to).unwrap();
        }
    }
}

struct Person {
    computer: Computer,
    library: Library,
    /// The marks that must be somewhere.
    wrote: Vec<String>,
}

impl Person {
    fn new(computer: Computer, library: Library) -> Self {
        Person {
            computer,
            library,
            wrote: Vec::new(),
        }
    }

    fn now(&self) -> Snapshot {
        self.library.read(None).unwrap()
    }

    fn files(&self) -> Files {
        self.now();
        files(self.library.dir(), "refs/heads/main")
    }

    fn sent(&self) -> Files {
        files(self.library.dir(), "refs/remotes/origin/main")
    }

    /// Synchronizes, saying yes to everything that is asked.
    fn sync(&self, url: &RemoteUrl, can_send: bool, decisions: &[Decision]) -> SyncOutcome {
        let mut accept = None;
        loop {
            let done = self.library.sync(&SyncRequest {
                can_send,
                accept,
                decisions,
                ..request(url, &self.computer.who)
            });
            let done = done.unwrap();
            if done.question.is_none() {
                return done;
            }
            accept = done.question;
        }
    }

    /// The marks that the program can show: in what there is, in its versions, and in what was deleted.
    fn reaches(&self) -> BTreeSet<String> {
        let home = TempDir::new().unwrap();
        let dir = home.path().join("library");
        copy(self.library.dir(), &dir);
        let library = Library::open(&dir).unwrap();
        let mut found = BTreeSet::new();
        let mut look = || {
            for (path, item) in library.read(None).unwrap().items {
                for lang in [Lang::En, Lang::Es] {
                    for version in library.versions(&path, lang).unwrap() {
                        let text = library.version(&path, lang, &version.id).unwrap();
                        found.extend(marks(&text.body));
                    }
                }
                for file in &item.support {
                    found.extend(marks(&library.support_file(&path, file).unwrap()));
                }
            }
        };
        look();
        for gone in library.deleted().unwrap() {
            let back = library.restore_deleted(&self.computer.who, &gone.path);
            back.unwrap();
        }
        look();
        found
    }
}

struct World {
    dice: Dice,
    people: Vec<Person>,
    site: TempDir,
    url: RemoteUrl,
    other_programs: bool,
    bad_disk: bool,
    wrong: Vec<String>,
    /// What everybody did, to understand what went wrong.
    log: Vec<String>,
}

impl World {
    fn new(seed: u64, other_programs: bool, bad_disk: bool) -> World {
        let ana = Computer::new("Ana");
        let library = ana.create();
        ana.put(&library, "start", "Start", "one\ntwo\nthree\nfour\nfive");
        let (site, url) = site();
        let published = library.publish(&url, &ana.who, &[], "# T\n", access(), &|_| Ok(()));
        published.unwrap();
        let mut people = vec![Person::new(ana, library)];
        for name in ["Ben", "Cid"] {
            let computer = Computer::new(name);
            let (library, _) = Library::join(&computer.dir(), &url, access()).unwrap();
            people.push(Person::new(computer, library));
        }
        World {
            dice: Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1),
            people,
            site,
            url,
            other_programs,
            bad_disk,
            wrong: Vec::new(),
            log: Vec::new(),
        }
    }

    fn at_site(&self) -> Files {
        files(self.site.path(), "refs/heads/main")
    }

    fn wrong(&mut self, who: usize, what: String) {
        self.wrong.push(format!("{who}: {what}"));
    }

    fn step(&mut self, n: usize) {
        let who = self.dice.below(self.people.len());
        let mark = format!("mark-{who}-{n}");
        let did = match self.dice.below(100) {
            0..=14 => self.create(who, &mark),
            15..=39 => self.edit(who, &mark),
            40..=44 => self.support(who, &mark),
            45..=53 => self.delete(who),
            54..=58 => self.bring_back(who),
            59..=62 => self.go_back(who),
            63..=68 if self.other_programs => self.outside(who, &mark),
            69..=71 if self.bad_disk => self.damage(who),
            _ => self.sync(who),
        };
        if let Some(did) = did {
            self.log.push(format!("{n} {who} {did}"));
        }
    }

    fn create(&mut self, who: usize, mark: &str) -> Option<String> {
        let title = self.dice.title();
        let is_skill = self.dice.chance(30);
        let kind = if is_skill {
            ItemKind::Skill
        } else {
            ItemKind::Prompt
        };
        let text = ItemText {
            lang: Lang::En,
            meta: Meta::new(kind, title),
            body: format!("a\nb\n{mark}\nc\nd\n"),
        };
        let person = &mut self.people[who];
        let path = person
            .library
            .edit(&person.computer.who, Reason::Created, |d| {
                let path = d.free_place(kind, title);
                d.put(&path, &text)?;
                if is_skill {
                    d.put_support(&path, "notes.md", "one\ntwo")?;
                }
                Ok(path)
            });
        person.wrote.push(mark.to_owned());
        Some(format!("creates {}", path.unwrap()))
    }

    fn edit(&mut self, who: usize, mark: &str) -> Option<String> {
        let person = &mut self.people[who];
        let now = person.now();
        let item = self.dice.item(&now)?;
        let texts = &now.items[&item];
        let lang = if self.dice.chance(25) {
            Lang::Es
        } else {
            texts.texts[0].item.lang
        };
        let mut text = texts.best(Some(lang)).item.clone();
        text.lang = lang;
        if self.dice.chance(40) {
            text.meta.title = self.dice.title().into();
        }
        let mut lines: Vec<&str> = text.body.lines().collect();
        lines.insert(self.dice.below(lines.len() + 1), mark);
        text.body = lines.join("\n");
        let to = person
            .library
            .edit(&person.computer.who, Reason::Edited, |d| {
                let to = d.follow_title(&item, &text)?;
                d.put(&to, &text)?;
                Ok(to)
            });
        person.wrote.push(mark.to_owned());
        Some(format!("edits {item} {lang}, now {}", to.unwrap()))
    }

    /// The program does not offer the old texts of a support file, so its marks are not looked for.
    fn support(&mut self, who: usize, mark: &str) -> Option<String> {
        let person = &self.people[who];
        let item = self.dice.item(&person.now())?;
        if item.kind != ItemKind::Skill {
            return None;
        }
        let done = person
            .library
            .edit(&person.computer.who, Reason::Edited, |d| {
                d.put_support(&item, "notes.md", mark)
            });
        done.unwrap();
        Some(format!("edits the notes of {item}"))
    }

    fn delete(&mut self, who: usize) -> Option<String> {
        let person = &self.people[who];
        let item = self.dice.item(&person.now())?;
        let done = person
            .library
            .edit(&person.computer.who, Reason::Deleted, |d| d.remove(&item));
        done.unwrap();
        Some(format!("deletes {item}"))
    }

    fn bring_back(&mut self, who: usize) -> Option<String> {
        let person = &self.people[who];
        let gone = person.library.deleted().unwrap();
        let item = &gone.get(self.dice.below(gone.len()))?.path;
        let done = person.library.restore_deleted(&person.computer.who, item);
        done.unwrap();
        Some(format!("brings back {item}"))
    }

    fn go_back(&mut self, who: usize) -> Option<String> {
        let person = &self.people[who];
        let now = person.now();
        let item = self.dice.item(&now)?;
        let lang = now.items[&item].texts[0].item.lang;
        let versions = person.library.versions(&item, lang).unwrap();
        let version = &versions[self.dice.below(versions.len())];
        let who = &person.computer.who;
        let done = person
            .library
            .restore_version(who, &item, lang, &version.id);
        done.unwrap();
        Some(format!("goes back to version {} of {item}", version.number))
    }

    fn outside(&mut self, who: usize, mark: &str) -> Option<String> {
        let person = &mut self.people[who];
        let now = person.now();
        let item = self.dice.item(&now)?;
        if item.kind == ItemKind::Skill {
            return None;
        }
        let file = person.library.dir().join(&now.items[&item].texts[0].file);
        if self.dice.chance(30) {
            fs::remove_file(file).unwrap();
            return Some(format!("deletes {item} outside"));
        }
        let text = fs::read_to_string(&file).unwrap() + mark + "\n";
        fs::write(file, text).unwrap();
        person.wrote.push(mark.to_owned());
        Some(format!("edits {item} outside"))
    }

    /// The last version cannot be read. What was deleted in it can come back, but no text changes.
    fn damage(&mut self, who: usize) -> Option<String> {
        let person = &mut self.people[who];
        let before = person.files();
        let last = person.library.head().unwrap();
        let dir = person.library.dir().to_owned();
        // In a pack there are many more: that is another damage.
        let piece = dir.join(".git/objects").join(&last[..2]).join(&last[2..]);
        if !piece.exists() {
            return None;
        }
        empty_piece(&dir, &last);
        person.library = Library::repair(&dir).unwrap();
        let after = person.files();
        for (path, text) in before {
            if after.get(&path) != Some(&text) {
                self.wrong(who, format!("the repair changed {path}"));
            }
        }
        Some("has a damaged disk".into())
    }

    fn sync(&mut self, who: usize) -> Option<String> {
        let person = &self.people[who];
        let (mine, known, there) = (person.files(), person.sent(), self.at_site());
        let can_send = !self.dice.chance(15);
        let out = person.sync(&self.url, can_send, &[]);
        let (here, site) = (all_marks(&person.files()), self.at_site());

        let mut wrong = Vec::new();
        for mark in all_marks(&mine).difference(&all_marks(&known)) {
            if !here.contains(mark) {
                wrong.push(format!("{mark} was not sent, and went away"));
            }
        }
        for mark in all_marks(&there).difference(&all_marks(&known)) {
            if !all_marks(&site).contains(mark) {
                wrong.push(format!("{mark} is of others, and was undone"));
            }
        }
        if !can_send && there != site {
            wrong.push("sent something without permission".into());
        }
        let mut did = format!("synchronizes ({can_send}), asks {}", out.conflicts.len());
        if !out.conflicts.is_empty() && self.dice.chance(60) {
            let choice = [Choice::Mine, Choice::Theirs, Choice::Both][self.dice.below(3)];
            let mut decisions = answers(&out, choice);
            if self.dice.chance(30) {
                decisions.truncate(1);
            }
            let out = person.sync(&self.url, true, &decisions);
            for asked in &out.conflicts {
                if decisions.iter().any(|d| d.path == asked.path) {
                    wrong.push(format!("{} was decided and is asked again", asked.path));
                }
            }
            did += &format!(", decides {choice:?} for {}", decisions.len());
        }
        for what in wrong {
            self.wrong(who, what);
        }
        Some(did)
    }

    fn nothing_is_lost(&mut self) {
        for who in 0..self.people.len() {
            let person = &self.people[who];
            let reaches = person.reaches();
            let lost = person.wrote.iter().filter(|m| !reaches.contains(*m));
            for mark in lost.cloned().collect::<Vec<_>>() {
                self.wrong(who, format!("{mark} cannot be reached"));
            }
        }
    }

    fn everybody_has_the_same(&mut self) {
        // Each one can need what another one sends in the same round.
        for _ in 0..4 {
            for person in &self.people {
                let out = person.sync(&self.url, true, &[]);
                let theirs = answers(&out, Choice::Theirs);
                person.sync(&self.url, true, &theirs);
            }
        }
        let there = self.at_site();
        for who in 0..self.people.len() {
            let person = &self.people[who];
            let dir = person.library.dir();
            let in_folder =
                |(path, text): (&String, &String)| on_disk(dir, path).is_some_and(|t| t == *text);
            let same = person.files() == there
                && there.iter().all(in_folder)
                && person.now().problems.is_empty()
                && person.library.pending().unwrap() == (0, 0);
            if !same {
                self.wrong(who, "is not as the others at the end".into());
            }
        }
    }
}

fn try_some(seeds: u64, other_programs: bool, bad_disk: bool) {
    let runs = std::env::var("RUNS").ok().and_then(|n| n.parse().ok());
    for seed in seeds..seeds + runs.unwrap_or(2) {
        let mut world = World::new(seed, other_programs, bad_disk);
        for n in 0..STEPS {
            world.step(n);
        }
        world.nothing_is_lost();
        if world.wrong.is_empty() {
            world.everybody_has_the_same();
        }
        let (wrong, log) = (world.wrong.join("\n"), world.log.join("\n"));
        assert!(wrong.is_empty(), "seed {seed}\n{wrong}\n\n{log}");
    }
}

#[test]
fn in_the_program() {
    try_some(1_000, false, false);
}

#[test]
fn also_with_other_programs() {
    try_some(2_000, true, false);
}

#[test]
fn also_with_a_bad_disk() {
    try_some(3_000, true, true);
}
