//! What arrives, what leaves and what is asked when a library is shared: nothing is lost, sent by mistake or left half
//! done.

mod common;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use common::*;
use git2::{FileMode, ObjectType, Oid, Repository};
use library_core::file;
use library_core::{ItemKind, ItemPath, ItemText, Lang, Meta};
use library_store::*;
use tempfile::TempDir;

struct Team {
    ana: Computer,
    ben: Computer,
    a: Library,
    b: Library,
    site: TempDir,
    url: RemoteUrl,
}

/// Ana shares a library with what `fill` puts in it, and Ben joins it.
fn team(fill: impl FnOnce(&mut Draft)) -> Team {
    let (ana, ben) = (Computer::new("Ana"), Computer::new("Ben"));
    let a = ana.create();
    a.edit(&ana.who, Reason::Created, |d| {
        fill(d);
        Ok(())
    })
    .unwrap();
    let (site, url) = site();
    let blocked = a
        .publish(&url, &ana.who, &[], "hi", access(), &|_| Ok(()))
        .unwrap();
    assert!(blocked.is_empty());
    let (b, _) = Library::join(&ben.dir(), &url, access()).unwrap();
    Team {
        ana,
        ben,
        a,
        b,
        site,
        url,
    }
}

fn team_with(slugs: &[&str]) -> Team {
    team(|d| {
        for slug in slugs {
            d.put(&path(slug), &prompt(slug, "start")).unwrap();
        }
    })
}

fn numbered(n: usize) -> Vec<String> {
    (0..n).map(|n| format!("p{n}")).collect()
}

fn in_lang(title: &str, body: &str, lang: Lang) -> ItemText {
    ItemText {
        lang,
        ..prompt(title, body)
    }
}

fn skill() -> ItemPath {
    ItemPath {
        kind: ItemKind::Skill,
        slug: "s".into(),
    }
}

fn skill_text(body: &str) -> ItemText {
    ItemText {
        lang: Lang::En,
        meta: Meta::new(ItemKind::Skill, "S"),
        body: body.into(),
    }
}

fn langs(l: &Library, item: &ItemPath) -> Vec<Lang> {
    let all = l.read(None).unwrap();
    let texts = all.items.get(item).map(|i| i.texts.as_slice());
    texts
        .unwrap_or_default()
        .iter()
        .map(|t| t.item.lang)
        .collect()
}

fn count(l: &Library) -> usize {
    l.read(None).unwrap().items.len()
}

/// Every text that this computer keeps of an item.
fn kept(l: &Library, slug: &str) -> Vec<String> {
    let versions = l.versions(&path(slug), Lang::En).unwrap();
    versions
        .iter()
        .map(|v| l.version(&path(slug), Lang::En, &v.id).unwrap().body)
        .collect()
}

fn remove(l: &Library, who: &Writer, slugs: &[String]) {
    l.edit(who, Reason::Deleted, |d| {
        slugs.iter().try_for_each(|s| d.remove(&path(s)))
    })
    .unwrap();
}

/// Writes a tree without any check, as the site of an attacker does.
fn raw_tree(repo: &Repository, entries: &[(&str, &str, Oid)]) -> Oid {
    let mut bytes = Vec::new();
    for (mode, name, oid) in entries {
        bytes.extend_from_slice(format!("{mode} {name}\0").as_bytes());
        bytes.extend_from_slice(oid.as_bytes());
    }
    repo.odb().unwrap().write(ObjectType::Tree, &bytes).unwrap()
}

fn commit(repo: &Repository, tree: Oid, parent: Option<Oid>, name: &str) -> Oid {
    let at = git2::Time::new(1_800_000_000, 0);
    let who = git2::Signature::new("Mallory", "m@example.invalid", &at).unwrap();
    let parent = parent.map(|p| repo.find_commit(p).unwrap());
    let tree = repo.find_tree(tree).unwrap();
    let parents: Vec<_> = parent.iter().collect();
    let c = repo.commit(None, &who, &who, "x", &tree, &parents).unwrap();
    repo.reference(name, c, true, "").unwrap();
    c
}

fn main_of(repo: &Repository) -> Oid {
    repo.refname_to_id("refs/heads/main").unwrap()
}

/// 10^levels files in a few hundred bytes.
fn bomb(repo: &Repository, levels: usize) -> Oid {
    let b = repo.blob(b"x").unwrap();
    let names = numbered(10);
    let with = |mode: &str, oid: Oid| {
        let all: Vec<_> = names.iter().map(|n| (mode, n.as_str(), oid)).collect();
        raw_tree(repo, &all)
    };
    (1..levels).fold(with("100644", b), |t, _| with("40000", t))
}

/// The files of a small library, with something else at its top.
fn small_library(repo: &Repository, more: &[(&str, &str, Oid)]) -> Oid {
    let yaml = repo.blob(manifest("Nice").write().as_bytes()).unwrap();
    let text = file::write(&prompt("Hi", "hello"));
    let text = repo.blob(text.as_bytes()).unwrap();
    let prompts = raw_tree(repo, &[("100644", "hi.en.md", text)]);
    let mut all = vec![
        ("100644", "library.yaml", yaml),
        ("40000", "prompts", prompts),
    ];
    all.extend_from_slice(more);
    raw_tree(repo, &all)
}

/// `prompts` with the same text of 1 MB many times.
fn one_text_many_times(repo: &Repository, times: usize) -> Oid {
    let big = file::write(&prompt("Hi", &"a".repeat(1_000_000)));
    let big = repo.blob(big.as_bytes()).unwrap();
    let names: Vec<String> = (0..times).map(|i| format!("p{i:06}.en.md")).collect();
    let all: Vec<_> = names.iter().map(|n| ("100644", n.as_str(), big)).collect();
    raw_tree(repo, &all)
}

fn put_in(repo: &Repository, commit: Oid, name: &str, tree: Oid) -> Oid {
    let base = repo.find_commit(commit).unwrap().tree().unwrap();
    let mut all = repo.treebuilder(Some(&base)).unwrap();
    all.insert(name, tree, FileMode::Tree.into()).unwrap();
    all.write().unwrap()
}

/// The owner starts the shared library again, without some of its files.
fn started_again(t: &Team, without: &[&str]) {
    let site = Repository::open(t.site.path()).unwrap();
    let old = site.find_commit(main_of(&site)).unwrap().tree().unwrap();
    let mut index = git2::Index::new().unwrap();
    index.read_tree(&old).unwrap();
    for p in without {
        index.remove_path(Path::new(p)).unwrap();
    }
    let tree = index.write_tree_to(&site).unwrap();
    commit(&site, tree, None, "refs/heads/main");
}

/// When each text of an item was written, the oldest first.
fn dates(l: &Library, slug: &str) -> Vec<(String, i64)> {
    let versions = l.versions(&path(slug), Lang::En).unwrap();
    let body = |id: &str| l.version(&path(slug), Lang::En, id).unwrap().body;
    versions.iter().rev().map(|v| (body(&v.id), v.at)).collect()
}

/// Everything that the library has asked to remember of others: the names of its references.
fn references(l: &Library) -> Vec<String> {
    let repo = Repository::open(l.dir()).unwrap();
    let all = repo.references().unwrap();
    all.map(|r| r.unwrap().name().unwrap().to_owned()).collect()
}

fn quick(start: Instant) {
    let took = start.elapsed();
    assert!(took < Duration::from_secs(10), "it took {took:?}");
}

#[test]
fn a_library_that_unfolds_without_end_is_opened_in_a_moment() {
    let (site, url) = site();
    let repo = Repository::open(site.path()).unwrap();
    // It was in an old version, outside the folders of the format, and now it is not seen.
    let old = small_library(&repo, &[("40000", "zzz", bomb(&repo, 7))]);
    let old = commit(&repo, old, None, "refs/heads/main");
    commit(
        &repo,
        small_library(&repo, &[]),
        Some(old),
        "refs/heads/main",
    );
    let start = Instant::now();
    let ana = Computer::new("Ana");
    let (l, _) = Library::join(&ana.dir(), &url, access()).unwrap();
    assert_eq!(count(&l), 1);
    assert!(l.deleted().unwrap().is_empty());
    quick(start);
}

#[test]
fn a_small_library_does_not_fill_the_disk() {
    let (site, url) = site();
    let repo = Repository::open(site.path()).unwrap();
    let yaml = repo.blob(manifest("Nice").write().as_bytes()).unwrap();
    let prompts = one_text_many_times(&repo, 300);
    let top = raw_tree(
        &repo,
        &[
            ("100644", "library.yaml", yaml),
            ("40000", "prompts", prompts),
        ],
    );
    commit(&repo, top, None, "refs/heads/main");
    let ana = Computer::new("Ana");
    let r = Library::join(&ana.dir(), &url, access()).map(|_| ());
    assert!(matches!(r, Err(StoreError::TooBig)), "{r:?}");
    assert_eq!(std::fs::read_dir(ana.home.path()).unwrap().count(), 0);

    // Nor does one that was small when it was joined.
    let t = team_with(&["one"]);
    let site = Repository::open(t.site.path()).unwrap();
    let main = main_of(&site);
    let bigger = put_in(&site, main, "prompts", one_text_many_times(&site, 300));
    commit(&site, bigger, Some(main), "refs/heads/main");
    let r = t.b.sync(&request(&t.url, &t.ben.who));
    assert!(matches!(r, Err(StoreError::TooBig)), "{r:?}");
    assert_eq!(body(&t.b, "one").unwrap(), "start");
    assert!(!references(&t.b).iter().any(|r| r.contains("incoming")));
}

#[test]
fn what_nobody_could_receive_is_not_sent() {
    // The files are only among the versions: with something else in the place of its folder, they are not written.
    let add = |dir: &Path, name: &str, times: usize| {
        let repo = Repository::open(dir).unwrap();
        let main = main_of(&repo);
        let before = repo.find_commit(main).unwrap().tree().unwrap();
        let skills = before.get_name("skills").map(|e| e.id());
        let skills = skills.map(|id| repo.find_tree(id).unwrap());
        let mut skills = repo.treebuilder(skills.as_ref()).unwrap();
        let files = one_text_many_times(&repo, times);
        skills.insert(name, files, FileMode::Tree.into()).unwrap();
        let tree = put_in(&repo, main, "skills", skills.write().unwrap());
        commit(&repo, tree, Some(main), "refs/heads/main")
    };
    let ana = Computer::new("Ana");
    let library = ana.create();
    std::fs::write(ana.dir().join("skills"), "").unwrap();
    add(&ana.dir(), "s", 220);
    let (site, url) = site();
    let start = Instant::now();
    let sent = library.publish(&url, &ana.who, &[], "Welcome", access(), &|_| Ok(()));
    assert!(matches!(sent, Err(StoreError::TooBig)), "{sent:?}");
    let site = Repository::open(site.path()).unwrap();
    assert!(site.refname_to_id("refs/heads/main").is_err());
    quick(start);

    // The same when it grows later.
    let t = team_with(&["one"]);
    std::fs::write(t.ana.dir().join("skills"), "").unwrap();
    let there = add(t.site.path(), "s", 205);
    t.ana.sync(&t.a, &t.url);
    let mine = add(&t.ana.dir(), "t", 2);
    t.ana.sync(&t.a, &t.url);
    let site = Repository::open(t.site.path()).unwrap();
    let arrived = main_of(&site);
    assert_ne!(arrived, there);
    // The same files, with the name of Ana: the one that they were written with does not leave.
    let here = Repository::open(t.ana.dir()).unwrap();
    let files_of = |repo: &Repository, id: Oid| repo.find_commit(id).unwrap().tree_id();
    assert_eq!(files_of(&site, arrived), files_of(&here, mine));
    add(&t.ana.dir(), "u", 8);
    let sent = t.a.sync(&request(&t.url, &t.ana.who));
    assert!(matches!(sent, Err(StoreError::TooBig)), "{sent:?}");
    assert_eq!(main_of(&site), arrived);
}

#[test]
fn a_proposal_is_measured_before_it_is_read() {
    let t = team_with(&["one"]);
    let site = Repository::open(t.site.path()).unwrap();
    let main = main_of(&site);
    // A million files where the program does not look: one line says that they are there.
    let evil = put_in(&site, main, "zzz", bomb(&site, 6));
    commit(&site, evil, Some(main), "refs/pull/7/head");
    let start = Instant::now();
    let r = t.a.read_proposal(&t.url, 7, access()).unwrap();
    assert_eq!((r.texts.len(), r.other_files), (0, vec!["zzz".to_owned()]));
    quick(start);
    // One text, many times.
    let evil = put_in(&site, main, "prompts", one_text_many_times(&site, 60));
    commit(&site, evil, Some(main), "refs/pull/8/head");
    let r =
        t.a.read_proposal(&t.url, 8, access())
            .map(|r| r.texts.len());
    assert!(matches!(r, Err(StoreError::TooBig)), "{r:?}");
}

#[test]
fn a_proposal_never_ends_in_the_main_branch() {
    // Both at once, many times: they used to share the name of a reference, and one sent what the other had put there.
    let t = team_with(&["one"]);
    let (copy, copy_url) = site();
    for dir in [t.site.path(), copy.path()] {
        let repo = Repository::open(dir).unwrap();
        let empty = repo.treebuilder(None).unwrap().write().unwrap();
        // Many references: connecting takes a while, as it does through the internet.
        let c = commit(&repo, empty, None, "refs/tags/first");
        for n in 0..800 {
            let name = format!("refs/tags/t{n}");
            repo.reference(&name, c, true, "").unwrap();
        }
    }
    for n in 0..12 {
        t.ana.put(&t.a, "one", "One", &format!("change {n}"));
        let proposed = path(&format!("proposed-{n}"));
        std::thread::scope(|s| {
            s.spawn(|| {
                let to = Destination {
                    url: &|| Ok(copy_url.clone()),
                    branch: &format!("proposal/{n}"),
                };
                t.a.send_proposal(&t.url, to, &t.ana.who, &[], access(), |d| {
                    d.put(&proposed, &prompt("Proposed", "nobody accepted it"))
                })
                .unwrap();
            });
            t.ana.sync(&t.a, &t.url);
        });
        let site = Repository::open(t.site.path()).unwrap();
        let tree = site.find_commit(main_of(&site)).unwrap().tree().unwrap();
        let file = format!("prompts/proposed-{n}.en.md");
        assert!(tree.get_path(Path::new(&file)).is_err(), "try {n}");
        let there = Repository::open(copy.path()).unwrap();
        let sent = there.find_reference(&format!("refs/heads/proposal/{n}"));
        let tree = sent.unwrap().peel_to_tree().unwrap();
        assert!(tree.get_path(Path::new(&file)).is_ok(), "try {n}");
    }
    let mine = ["refs/heads/main", "refs/local/", "refs/remotes/origin/main"];
    for r in references(&t.a) {
        assert!(mine.iter().any(|m| r.starts_with(m)), "{r}");
        assert!(!r.contains("proposal") && !r.contains("sending"), "{r}");
    }
}

#[test]
fn losing_the_permission_does_not_lose_the_work() {
    let t = team_with(&["x"]);
    t.ben.put(&t.b, "new", "New", "a week of work");
    t.ben.put(&t.b, "x", "X", "ben's improvement");
    t.ana.put(&t.a, "of-ana", "Of Ana", "1");
    t.ana.sync(&t.a, &t.url);
    let only_reads = SyncRequest {
        can_send: false,
        ..request(&t.url, &t.ben.who)
    };
    for _ in 0..2 {
        let o = t.b.sync(&only_reads).unwrap();
        assert_eq!((o.sent, o.conflicts.len()), (0, 0));
        assert_eq!(body(&t.b, "new").unwrap(), "a week of work");
        assert_eq!(body(&t.b, "x").unwrap(), "ben's improvement");
        assert_eq!(body(&t.b, "of-ana").unwrap(), "1");
        assert_eq!(t.b.pending().unwrap(), (2, 0), "it says that it waits");
        assert!(t.b.synced_at().is_some());
    }
    // The permission comes back.
    assert_eq!(t.ben.sync(&t.b, &t.url).sent, 2);
    t.ana.sync(&t.a, &t.url);
    assert_eq!(body(&t.a, "new").unwrap(), "a week of work");
}

#[test]
fn the_newest_version_is_the_text_that_the_item_has() {
    for choice in [Choice::Mine, Choice::Theirs, Choice::Both] {
        let t = team_with(&["x", "y"]);
        t.ana.put(&t.a, "x", "X", "of ana");
        t.ana.sync(&t.a, &t.url);
        // Ben writes his after her, more than once, and also something else.
        std::thread::sleep(Duration::from_millis(1100));
        t.ben.put(&t.b, "x", "X", "a draft of ben");
        t.ben.put(&t.b, "x", "X", "of ben");
        t.ben.put(&t.b, "y", "Y", "his too");
        let before = dates(&t.b, "x");
        let asked = t.ben.sync(&t.b, &t.url);
        let decisions = answers(&asked, choice);
        let decided = SyncRequest {
            decisions: &decisions,
            ..request(&t.url, &t.ben.who)
        };
        t.b.sync(&decided).unwrap();
        let now = body(&t.b, "x").unwrap();
        let mine = choice == Choice::Mine;
        assert_eq!(now, if mine { "of ben" } else { "of ana" });

        let versions = t.b.versions(&path("x"), Lang::En).unwrap();
        let current = t.b.read(None).unwrap().items[&path("x")].texts[0]
            .item
            .clone();
        let first = &versions[0];
        assert_eq!(
            first.fingerprint,
            library_core::fingerprint::of(&current),
            "{choice:?}: {:?}",
            kept(&t.b, "x")
        );
        assert!(
            versions
                .iter()
                .rev()
                .map(|v| v.number)
                .eq(1..=versions.len() as u32)
        );
        // Nothing is lost, and each text says when it was really written.
        let after = dates(&t.b, "x");
        assert!(before.iter().all(|v| after.contains(v)), "{after:?}");
        let sent = dates(&t.a, "x");
        assert!(after.contains(sent.last().unwrap()), "{after:?}");
        // It goes on being so when the person writes again, or goes back.
        t.ben.put(&t.b, "x", "X", "after");
        assert_eq!(kept(&t.b, "x")[0], "after");
        let old = &versions[versions.len() - 1].id;
        t.b.restore_version(&t.ben.who, &path("x"), Lang::En, old)
            .unwrap();
        assert_eq!(kept(&t.b, "x")[0], "start");
    }
}

#[test]
fn the_newest_version_of_a_skill_is_in_the_file_that_it_has_now() {
    let t = team(|d| d.put(&skill(), &skill_text("start")).unwrap());
    let in_spanish = |body: &str| ItemText {
        lang: Lang::Es,
        ..skill_text(body)
    };
    // Ana starts it again in another language, and Ben goes on with his.
    t.a.edit(&t.ana.who, Reason::Edited, |d| {
        d.remove(&skill())?;
        d.put(&skill(), &in_spanish("de ana"))
    })
    .unwrap();
    t.ana.sync(&t.a, &t.url);
    std::thread::sleep(Duration::from_millis(1100));
    t.b.edit(&t.ben.who, Reason::Edited, |d| {
        d.put(&skill(), &skill_text("of ben"))
    })
    .unwrap();
    let asked = t.ben.sync(&t.b, &t.url);
    let decisions = answers(&asked, Choice::Theirs);
    let decided = SyncRequest {
        decisions: &decisions,
        ..request(&t.url, &t.ben.who)
    };
    t.b.sync(&decided).unwrap();
    assert_eq!(langs(&t.b, &skill()), [Lang::Es]);
    let versions = t.b.versions(&skill(), Lang::Es).unwrap();
    let first = t.b.version(&skill(), Lang::Es, &versions[0].id).unwrap();
    assert_eq!(first.body, "de ana");
}

#[test]
fn a_library_that_only_receives_is_left_as_the_shared_one() {
    // The one of the community: a copy that comes inside the program and was never joined.
    let public = Computer::new("Public");
    let p = public.create();
    public.put(&p, "same", "Same", "same");
    public.put(&p, "changed", "Changed", "the newer text");
    let (_site, url) = site();
    p.publish(&url, &public.who, &[], "hi", access(), &|_| Ok(()))
        .unwrap();
    let ana = Computer::new("Ana");
    let a = ana.create();
    ana.put(&a, "same", "Same", "same");
    ana.put(&a, "changed", "Changed", "the text inside the program");
    ana.put(&a, "retired", "Retired", "taken out of the community");
    assert_eq!(a.pending().unwrap(), (0, 0), "nothing of hers waits");
    let only_reads = SyncRequest {
        can_send: false,
        came_with_the_program: true,
        ..request(&url, &ana.who)
    };
    let o = a.sync(&only_reads).unwrap();
    assert_eq!((o.conflicts.len(), o.sent, o.received), (0, 0, 2));
    assert_eq!(body(&a, "changed").unwrap(), "the newer text");
    assert_eq!(body(&a, "retired"), None);
    assert!(a.synced_at().is_some());
    public.put(&p, "changed", "Changed", "newer still");
    public.sync(&p, &url);
    assert_eq!(a.sync(&only_reads).unwrap().received, 1);
    assert_eq!(body(&a, "changed").unwrap(), "newer still");
}

#[test]
fn a_damaged_note_of_what_waits_is_not_an_empty_one() {
    let t = team_with(&["x", "y", "z"]);
    t.ana.put(&t.a, "x", "X", "ana's");
    t.ana.sync(&t.a, &t.url);
    t.ben.put(&t.b, "x", "X", "ben's");
    assert_eq!(t.ben.sync(&t.b, &t.url).conflicts.len(), 1);
    t.ben.put(&t.b, "y", "Y", "ben's too");
    let notes = t.b.dir().join(".git/library-local.json");
    std::fs::write(&notes, "{\"undecided\": {\"pro").unwrap();
    assert_eq!(t.b.pending().unwrap(), (0, 2), "it is known that some wait");
    for _ in 0..2 {
        let o = t.ben.sync(&t.b, &t.url);
        assert_eq!((o.sent, o.conflicts.len()), (0, 2), "nobody decided");
        assert_eq!(body(&t.b, "x").unwrap(), "ben's");
    }
    t.ana.sync(&t.a, &t.url);
    assert_eq!(body(&t.a, "x").unwrap(), "ana's");
    // What could not be read is still there, for who can repair it.
    let aside = std::fs::read_dir(t.b.dir().join(".git")).unwrap();
    let aside: Vec<_> = aside
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_string_lossy().contains("library-local.json.damaged"))
        .collect();
    assert_eq!(aside.len(), 1);
    assert!(
        std::fs::read_to_string(&aside[0])
            .unwrap()
            .ends_with("\"pro")
    );
}

/// A site that sends names of branches for ever, or that accepts the connection and says nothing useful.
fn endless_site(branches: u64) -> RemoteUrl {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for s in listener.incoming().flatten() {
            std::thread::spawn(move || -> std::io::Result<()> {
                let mut s = s;
                let mut r = BufReader::new(s.try_clone()?);
                let (mut first, mut line) = (String::new(), String::new());
                r.read_line(&mut first)?;
                while r.read_line(&mut line)? > 2 {
                    line.clear();
                }
                let say = |kind: &str| {
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/x-git-upload-pack-{kind}\r\nConnection: close\r\nTransfer-Encoding: chunked\r\n\r\n"
                    )
                };
                let packet = |t: String| format!("{:x}\r\n{:04x}{t}\r\n", t.len() + 4, t.len() + 4);
                if first.starts_with("GET") {
                    s.write_all(say("advertisement").as_bytes())?;
                    s.write_all(b"22\r\n001e# service=git-upload-pack\n0000\r\n")?;
                    let id = "a".repeat(40);
                    s.write_all(
                        packet(format!("{id} HEAD\0side-band-64k ofs-delta\n")).as_bytes(),
                    )?;
                    for n in 0..branches {
                        s.write_all(packet(format!("{id} refs/heads/{n}\n")).as_bytes())?;
                    }
                    return s.write_all(b"4\r\n0000\r\n0\r\n\r\n");
                }
                // Now it says that it is preparing it, for ever.
                s.write_all(say("result").as_bytes())?;
                s.write_all(packet("NAK\n".into()).as_bytes())?;
                // Windows hands over what arrives when it has a good piece, and only then can we stop.
                let words = "Counting... ".repeat(if cfg!(windows) { 1000 } else { 1 });
                loop {
                    s.write_all(packet(format!("\u{2}{words}\r")).as_bytes())?;
                    s.flush()?;
                    std::thread::sleep(Duration::from_millis(20));
                }
            });
        }
    });
    RemoteUrl::folder_for_tests(Path::new(&format!("http://{at}/x.git")))
}

#[test]
fn working_offline_stops_a_site_that_never_ends() {
    static CUT: AtomicBool = AtomicBool::new(false);
    let url = endless_site(3);
    let ana = Computer::new("Ana");
    let dir = ana.dir();
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let access = Access {
            token: None,
            cancel: &CUT,
        };
        let _ = send.send(Library::join(&dir, &url, access).map(|_| ()));
    });
    let early = receive.recv_timeout(Duration::from_secs(1));
    assert!(early.is_err(), "{early:?}");
    CUT.store(true, Ordering::Relaxed);
    let r = receive
        .recv_timeout(Duration::from_secs(10))
        .expect("it did not stop");
    assert!(matches!(r, Err(StoreError::Cancelled)), "{r:?}");
}

#[test]
fn working_offline_stops_before_sending() {
    let t = team_with(&["x"]);
    t.ana.put(&t.a, "x", "X", "changed");
    let there = main_of(&Repository::open(t.site.path()).unwrap());
    let cut = AtomicBool::new(true);
    let r = t.a.sync(&SyncRequest {
        access: Access {
            token: None,
            cancel: &cut,
        },
        ..request(&t.url, &t.ana.who)
    });
    assert!(matches!(r, Err(StoreError::Cancelled)), "{r:?}");
    let now = main_of(&Repository::open(t.site.path()).unwrap());
    assert_eq!(now, there);
}

#[test]
fn a_translation_that_nobody_touched_is_part_of_what_is_decided() {
    let p = path("x");
    let t = team(|d| {
        d.put(&p, &in_lang("X", "one", Lang::En)).unwrap();
        d.put(&p, &in_lang("X", "uno", Lang::Es)).unwrap();
    });
    // Ben deletes it and Ana improves only the one in English.
    let better = in_lang("X", "one better", Lang::En);
    t.a.edit(&t.ana.who, Reason::Edited, |d| d.put(&p, &better))
        .unwrap();
    t.ana.sync(&t.a, &t.url);
    remove(&t.b, &t.ben.who, &["x".into()]);
    assert_eq!(t.ben.sync(&t.b, &t.url).conflicts.len(), 1);
    t.ana.sync(&t.a, &t.url);
    assert_eq!(langs(&t.a, &p), [Lang::En, Lang::Es], "nobody decided yet");
}

#[test]
fn a_skill_is_never_left_without_its_text() {
    let p = skill();
    let t = team(|d| {
        d.put(&p, &skill_text("how")).unwrap();
        d.put_support(&p, "notes.md", "n1").unwrap();
    });
    t.a.edit(&t.ana.who, Reason::Deleted, |d| d.remove(&p))
        .unwrap();
    t.ana.sync(&t.a, &t.url);
    t.b.edit(&t.ben.who, Reason::Edited, |d| {
        d.put_support(&p, "notes.md", "n2, two hours of work")
    })
    .unwrap();
    for _ in 0..2 {
        let o = t.ben.sync(&t.b, &t.url);
        assert_eq!(o.conflicts.len(), 1);
        assert_eq!(o.conflicts[0].mine.as_ref().map(Vec::len), Some(1));
        assert_eq!(langs(&t.b, &p), [Lang::En], "while it waits it is whole");
    }
}

/// Ana and Ben change the same item, and Ana sends hers first. Returns what Ben is asked.
fn both_change(t: &Team, slug: &str) -> SyncOutcome {
    t.ana.put(&t.a, slug, "X", "ana's");
    t.ana.sync(&t.a, &t.url);
    t.ben.put(&t.b, slug, "X", "ben's");
    let asked = t.ben.sync(&t.b, &t.url);
    assert_eq!(asked.conflicts.len(), 1);
    asked
}

fn decide(t: &Team, decisions: &[Decision]) -> Result<SyncOutcome> {
    t.b.sync(&SyncRequest {
        decisions,
        ..request(&t.url, &t.ben.who)
    })
}

fn accept(l: &Library, who: &Writer, url: &RemoteUrl, question: Option<Question>) -> SyncOutcome {
    let accept = question;
    l.sync(&SyncRequest {
        accept,
        ..request(url, who)
    })
    .unwrap()
}

#[test]
fn an_item_is_decided_whole() {
    let p = path("x");
    let fill = |d: &mut Draft| {
        d.put(&p, &in_lang("X", "one", Lang::En)).unwrap();
        d.put(&p, &in_lang("X", "uno", Lang::Es)).unwrap();
    };
    for (choice, stays) in [
        (Choice::Mine, true),
        (Choice::Theirs, false),
        (Choice::Both, true),
    ] {
        // Ana deletes it and Ben improves only one of its two languages.
        let t = team(fill);
        remove(&t.a, &t.ana.who, &["x".into()]);
        t.ana.sync(&t.a, &t.url);
        let better = in_lang("X", "one better", Lang::En);
        t.b.edit(&t.ben.who, Reason::Edited, |d| d.put(&p, &better))
            .unwrap();
        let asked = t.ben.sync(&t.b, &t.url);
        assert_eq!(asked.conflicts[0].seen, "deleted");
        assert_eq!(
            asked.conflicts[0].files,
            ["prompts/x.en.md", "prompts/x.es.md"]
        );
        assert_eq!(asked.conflicts[0].mine.as_ref().map(Vec::len), Some(2));
        assert_eq!(langs(&t.b, &p), [Lang::En, Lang::Es]);
        decide(&t, &answers(&asked, choice)).unwrap();
        t.ana.sync(&t.a, &t.url);
        let whole: &[Lang] = if stays { &[Lang::En, Lang::Es] } else { &[] };
        assert_eq!(langs(&t.b, &p), whole, "{choice:?}");
        assert_eq!(langs(&t.a, &p), whole, "{choice:?}");
    }
    // Each one takes away a different language: nobody wanted to be left with none.
    let t = team(fill);
    for (who, l, lang) in [(&t.ana, &t.a, "en"), (&t.ben, &t.b, "es")] {
        std::fs::remove_file(l.dir().join(format!("prompts/x.{lang}.md"))).unwrap();
        who.sync(l, &t.url);
    }
    assert_eq!(t.ben.sync(&t.b, &t.url).conflicts.len(), 1);
    assert_eq!(langs(&t.b, &p), [Lang::En]);
    // Different files of the same item are still joined without asking.
    let t = team(fill);
    for (who, l, lang) in [(&t.ana, &t.a, Lang::En), (&t.ben, &t.b, Lang::Es)] {
        l.edit(&who.who, Reason::Edited, |d| {
            d.put(&p, &in_lang("X", "new", lang))
        })
        .unwrap();
        assert!(who.sync(l, &t.url).conflicts.is_empty());
    }
    t.ana.sync(&t.a, &t.url);
    let all = t.a.read(None).unwrap();
    assert!(all.items[&p].texts.iter().all(|t| t.item.body == "new"));
}

#[test]
fn the_support_files_go_with_what_was_chosen() {
    let p = skill();
    for (choice, body, notes) in [
        (Choice::Mine, "ben", "of ben"),
        (Choice::Theirs, "ana", "first"),
    ] {
        let t = team(|d| {
            d.put(&p, &skill_text("start")).unwrap();
            d.put_support(&p, "notes.md", "first").unwrap();
        });
        t.a.edit(&t.ana.who, Reason::Edited, |d| {
            d.put(&p, &skill_text("ana"))
        })
        .unwrap();
        t.ana.sync(&t.a, &t.url);
        t.b.edit(&t.ben.who, Reason::Edited, |d| {
            d.put(&p, &skill_text("ben"))?;
            d.put_support(&p, "notes.md", "of ben")
        })
        .unwrap();
        let asked = t.ben.sync(&t.b, &t.url);
        assert_eq!(
            asked.conflicts[0].files,
            ["skills/s/SKILL.md", "skills/s/notes.md"]
        );
        assert_eq!(t.a.support_file(&p, "notes.md").unwrap(), "first");
        decide(&t, &answers(&asked, choice)).unwrap();
        t.ana.sync(&t.a, &t.url);
        for l in [&t.a, &t.b] {
            let all = l.read(None).unwrap();
            assert_eq!(all.items[&p].texts[0].item.body, body);
            assert_eq!(l.support_file(&p, "notes.md").unwrap(), notes);
        }
    }
}

#[test]
fn a_decision_is_only_about_what_was_seen() {
    let t = team_with(&["x"]);
    let asked = both_change(&t, "x");
    let mine = answers(&asked, Choice::Mine);
    t.ana.put(&t.a, "x", "X", "ana's second chapter");
    t.ana.sync(&t.a, &t.url);
    let again = decide(&t, &mine).unwrap();
    assert_eq!((again.sent, again.conflicts.len()), (0, 1));
    assert_ne!(again.conflicts[0].seen, asked.conflicts[0].seen);
    t.ana.sync(&t.a, &t.url);
    assert_eq!(body(&t.a, "x").unwrap(), "ana's second chapter");
    // Now they are looking at it.
    decide(&t, &answers(&again, Choice::Mine)).unwrap();
    t.ana.sync(&t.a, &t.url);
    assert_eq!(body(&t.a, "x").unwrap(), "ben's");
    // A decision that comes from nowhere decides nothing.
    t.ana.put(&t.a, "x", "X", "ana once more");
    t.ana.sync(&t.a, &t.url);
    t.ben.put(&t.b, "x", "X", "ben once more");
    let mut blind = answers(&t.ben.sync(&t.b, &t.url), Choice::Mine);
    blind[0].seen.clear();
    assert_eq!(decide(&t, &blind).unwrap().conflicts.len(), 1);
}

/// Stops a synchronization at a step: a reference that cannot be moved, as when the disk is full.
fn blocked_at(l: &Library, reference: &str, f: impl FnOnce()) {
    // A folder, because the lock that a closed program leaves can be cleaned.
    let lock = l.dir().join(format!(".git/{reference}.lock"));
    std::fs::create_dir_all(&lock).unwrap();
    f();
    std::fs::remove_dir(&lock).unwrap();
}

#[test]
fn an_interruption_never_turns_a_decision_round() {
    let steps = [
        "refs/heads/main",
        "refs/local/shown",
        "refs/remotes/origin/main",
    ];
    for step in steps {
        for choice in [Choice::Theirs, Choice::Mine, Choice::Both] {
            let t = team_with(&["x", "y"]);
            let asked = both_change(&t, "x");
            t.ana.put(&t.a, "y", "Y", "another thing of ana");
            t.ana.sync(&t.a, &t.url);
            blocked_at(&t.b, step, || {
                // What is in the folder is only a note: the next look takes it again.
                let stops = step != "refs/local/shown";
                let done = decide(&t, &answers(&asked, choice));
                assert_eq!(done.is_err(), stops, "{step}");
            });
            // The automatic one, that knows nothing of what was chosen.
            let next = t.ben.sync(&t.b, &t.url);
            t.ana.sync(&t.a, &t.url);
            let (hers, his) = (body(&t.a, "x").unwrap(), body(&t.b, "x").unwrap());
            let at = format!("{step} {choice:?}: ana has {hers}, ben has {his}");
            match next.conflicts.len() {
                0 if choice == Choice::Mine => {
                    assert_eq!((&*hers, &*his), ("ben's", "ben's"), "{at}")
                }
                0 => assert_eq!((&*hers, &*his), ("ana's", "ana's"), "{at}"),
                _ => assert_eq!((&*hers, &*his), ("ana's", "ben's"), "{at}"),
            }
            assert!(kept(&t.b, "x").contains(&"ben's".to_owned()), "{at}");
            assert_eq!(body(&t.b, "y").unwrap(), "another thing of ana");
            // And it can still be decided.
            if !next.conflicts.is_empty() {
                decide(&t, &answers(&next, choice)).unwrap();
                t.ana.sync(&t.a, &t.url);
                let stays = if choice == Choice::Mine {
                    "ben's"
                } else {
                    "ana's"
                };
                assert_eq!(body(&t.a, "x").unwrap(), stays, "{at}");
            }
        }
    }
}

#[test]
fn what_was_sent_before_closing_is_not_a_change_of_others() {
    let t = team_with(&["x"]);
    let before = {
        let repo = Repository::open(t.a.dir()).unwrap();
        repo.refname_to_id("refs/remotes/origin/main").unwrap()
    };
    t.ana.put(&t.a, "x", "X", "sent");
    t.ana.sync(&t.a, &t.url);
    // It was sent and the program was closed before writing it down.
    let repo = Repository::open(t.a.dir()).unwrap();
    let origin = "refs/remotes/origin/main";
    repo.reference(origin, before, true, "").unwrap();
    t.ana.put(&t.a, "x", "X", "and then I went on");
    let next = t.ana.sync(&t.a, &t.url);
    assert_eq!((next.sent, next.conflicts.len()), (1, 0));
    assert_eq!(next.question, None);
}

#[test]
fn a_library_that_was_started_again_asks_first() {
    let t = team_with(&["one", "two"]);
    t.ben.put(&t.b, "bens", "Ben's", "ben's work");
    t.ben.sync(&t.b, &t.url);
    t.ben.put(&t.b, "unsent", "Unsent", "still here");
    started_again(&t, &["prompts/two.en.md", "prompts/bens.en.md"]);
    let head = t.b.head().unwrap();
    let asked = t.ben.sync(&t.b, &t.url);
    let started = |gone, another_library| {
        Some(Question::StartedAgain {
            gone,
            another_library,
            which: String::new(),
        })
    };
    assert_eq!(plain(&asked.question), started(2, true));
    assert_eq!((asked.received, asked.sent), (0, 0));
    assert_eq!((t.b.head().unwrap(), count(&t.b)), (head, 4));
    // The answer to another question is not an answer to this one.
    let other = accept(&t.b, &t.ben.who, &t.url, started(2, true));
    assert_eq!(other.question, asked.question);
    assert_eq!(count(&t.b), 4);
    // The site can know that it is the same one.
    let same = SyncRequest {
        another_library: Some(false),
        ..request(&t.url, &t.ben.who)
    };
    let same = t.b.sync(&same).unwrap().question;
    assert_eq!(plain(&same), started(2, false));

    let done = accept(&t.b, &t.ben.who, &t.url, asked.question);
    assert_eq!((done.question, done.received, done.sent), (None, 2, 1));
    assert_eq!(body(&t.b, "unsent").unwrap(), "still here");
    // What went away can be brought back.
    let mut deleted: Vec<String> =
        t.b.deleted()
            .unwrap()
            .into_iter()
            .map(|d| d.title)
            .collect();
    deleted.sort();
    assert_eq!(deleted, ["Ben's", "two"]);
    t.b.restore_deleted(&t.ben.who, &path("bens")).unwrap();
    assert_eq!(body(&t.b, "bens").unwrap(), "ben's work");
    assert_eq!(t.b.deleted().unwrap().len(), 1);
    assert_eq!(t.ben.sync(&t.b, &t.url).question, None, "it asks once");
}

#[test]
fn what_got_another_name_later_was_not_left_behind() {
    let t = team_with(&["one", "two"]);
    t.ben.put(&t.b, "unsent", "Unsent", "still here");
    started_again(&t, &["prompts/two.en.md"]);
    let receives = |accept| {
        let only = SyncRequest {
            can_send: false,
            accept,
            ..request(&t.url, &t.ben.who)
        };
        t.b.sync(&only).unwrap().question
    };
    assert_eq!(receives(receives(None)), None);
    let text = prompt("Later", "still here");
    let renamed = t.b.edit(&t.ben.who, Reason::Edited, |d| {
        let now = d.follow_title(&path("unsent"), &text)?;
        d.put(&now, &text)?;
        Ok(now)
    });
    assert_eq!(renamed.unwrap(), path("later"));
    let gone: Vec<_> = t.b.deleted().unwrap();
    assert_eq!(gone.len(), 1, "{gone:?}");
    assert_eq!(gone[0].path, path("two"));
}

#[test]
fn a_library_that_goes_back_asks_too() {
    let t = team_with(&["one"]);
    let site = Repository::open(t.site.path()).unwrap();
    let old = main_of(&site);
    t.ana.put(&t.a, "two", "Two", "2");
    t.ana.sync(&t.a, &t.url);
    t.ben.sync(&t.b, &t.url);
    site.reference("refs/heads/main", old, true, "").unwrap();
    let asked = t.ben.sync(&t.b, &t.url).question;
    let back = Question::StartedAgain {
        gone: 1,
        another_library: false,
        which: String::new(),
    };
    assert_eq!(plain(&asked), Some(back));
    assert_eq!(count(&t.b), 2);
    // The site says that it is another one, although it has the same versions.
    let another = SyncRequest {
        another_library: Some(true),
        ..request(&t.url, &t.ana.who)
    };
    let asked = t.a.sync(&another).unwrap().question;
    assert!(matches!(
        asked,
        Some(Question::StartedAgain {
            another_library: true,
            ..
        })
    ));
}

#[test]
fn half_a_library_does_not_disappear_without_asking() {
    let slugs = numbered(10);
    let slugs: Vec<&str> = slugs.iter().map(String::as_str).collect();
    let gone = numbered(6);
    // They are missing here: a folder that was moved, a disk that is not there.
    let t = team_with(&slugs);
    for slug in &gone {
        std::fs::remove_file(t.b.dir().join(format!("prompts/{slug}.en.md"))).unwrap();
    }
    let asked = t.ben.sync(&t.b, &t.url);
    let many = |here| {
        Some(Question::ManyGone {
            items: 6,
            of: 10,
            here,
            which: String::new(),
        })
    };
    assert_eq!((plain(&asked.question), asked.sent), (many(true), 0));
    t.ana.sync(&t.a, &t.url);
    assert_eq!(count(&t.a), 10);
    let done = accept(&t.b, &t.ben.who, &t.url, asked.question);
    assert_eq!(done.sent, 6);
    // And now they arrive at the computer of Ana.
    let asked = t.ana.sync(&t.a, &t.url);
    assert_eq!((plain(&asked.question), count(&t.a)), (many(false), 10));
    let done = accept(&t.a, &t.ana.who, &t.url, asked.question);
    assert_eq!((done.question, count(&t.a)), (None, 4));
    assert_eq!(t.a.deleted().unwrap().len(), 6);
}

#[test]
fn a_yes_is_only_for_the_items_that_were_asked_about() {
    let t = team_with(&["a", "b", "c", "d", "e", "f", "g", "h", "i"]);
    let remove_and_send = |slugs: &[&str]| {
        let slugs: Vec<String> = slugs.iter().map(|s| s.to_string()).collect();
        remove(&t.a, &t.ana.who, &slugs);
        let asked = t.ana.sync(&t.a, &t.url).question;
        accept(&t.a, &t.ana.who, &t.url, asked);
    };
    remove_and_send(&["a", "b", "c", "d", "e"]);
    let first = t.ben.sync(&t.b, &t.url).question;
    // Something else that changes meanwhile does not make another question of it.
    t.ana.put(&t.a, "i", "I", "newer");
    t.ana.sync(&t.a, &t.url);
    assert_eq!(t.ben.sync(&t.b, &t.url).question, first);
    // Before Ben answers, those come back and as many others go.
    for slug in ["a", "b", "c", "d"] {
        t.a.restore_deleted(&t.ana.who, &path(slug)).unwrap();
    }
    remove_and_send(&["f", "g", "h", "i"]);
    let second = accept(&t.b, &t.ben.who, &t.url, first.clone()).question;
    assert_eq!(plain(&second), plain(&first));
    assert_ne!(second, first);
    assert_eq!(count(&t.b), 9);
    assert_eq!(accept(&t.b, &t.ben.who, &t.url, second).question, None);
    assert_eq!(count(&t.b), 4);
}

#[test]
fn a_yes_goes_on_being_a_yes_when_the_library_grows_meanwhile() {
    let t = team_with(&["a", "b", "c", "d", "e", "f", "g"]);
    remove(
        &t.b,
        &t.ben.who,
        &["a", "b", "c", "d", "e"].map(String::from),
    );
    let asked = t.ben.sync(&t.b, &t.url).question;
    // In a big team there is always something new, and it is still about the same five.
    t.ana.put(&t.a, "new", "New", "of Ana");
    t.ana.sync(&t.a, &t.url);
    let done = accept(&t.b, &t.ben.who, &t.url, asked);
    assert_eq!((done.question, done.sent), (None, 5));
    assert_eq!(count(&t.b), 3);
}

#[test]
fn two_questions_at_once_are_answered_one_by_one() {
    let slugs = numbered(12);
    let slugs: Vec<&str> = slugs.iter().map(String::as_str).collect();
    let t = team_with(&slugs);
    t.ana.put(&t.a, "last", "Last", "x");
    remove(&t.a, &t.ana.who, &numbered(12)[..7]);
    let asked = t.ana.sync(&t.a, &t.url).question;
    accept(&t.a, &t.ana.who, &t.url, asked);
    // Ben has deleted others, more than half of what is left.
    remove(&t.b, &t.ben.who, &numbered(12)[7..]);
    let first = t.ben.sync(&t.b, &t.url).question;
    let second = accept(&t.b, &t.ben.who, &t.url, first.clone()).question;
    assert!(first.is_some() && second.is_some() && first != second);
    let done = accept(&t.b, &t.ben.who, &t.url, second);
    assert_eq!(done.question, None);
    assert_eq!(count(&t.b), 1);
}

#[test]
fn what_they_have_and_cannot_be_used_is_not_a_deletion() {
    let t = team_with(&["x", "y"]);
    let site = Repository::open(t.site.path()).unwrap();
    let main = main_of(&site);
    let base = site.find_commit(main).unwrap().tree().unwrap();
    let mut prompts = site
        .find_tree(base.get_name("prompts").unwrap().id())
        .and_then(|p| site.treebuilder(Some(&p)))
        .unwrap();
    let link = site.blob(b"../secret").unwrap();
    let mode = FileMode::Link.into();
    prompts.insert("x.en.md", link, mode).unwrap();
    let tree = put_in(&site, main, "prompts", prompts.write().unwrap());
    commit(&site, tree, Some(main), "refs/heads/main");
    t.ben.put(&t.b, "y", "Y", "goes on");
    let o = t.ben.sync(&t.b, &t.url);
    assert_eq!(o.ignored.len(), 1);
    assert_eq!((o.sent, body(&t.b, "x").unwrap()), (1, "start".to_owned()));
    let now = site.find_commit(main_of(&site)).unwrap().tree().unwrap();
    let there = now.get_path(Path::new("prompts/x.en.md")).unwrap();
    assert_eq!(there.id(), link, "nor is it written over");
}

#[test]
fn stopping_keeps_what_waited_as_a_version() {
    let t = team_with(&["x"]);
    both_change(&t, "x");
    t.b.stop_sharing().unwrap();
    assert_eq!(body(&t.b, "x").unwrap(), "ben's");
    let kept = kept(&t.b, "x");
    assert!(kept.contains(&"ana's".to_owned()), "{kept:?}");
    assert_eq!(t.b.pending().unwrap(), (0, 0));
}

#[test]
fn the_site_is_not_told_about_private_versions() {
    // What is said when asking for something: the versions that we already have.
    let t = team_with(&["x"]);
    t.ana.put(&t.a, "x", "X", "a draft that nobody has seen");
    let draft = t.a.head().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/x.git", listener.local_addr().unwrap());
    let (send, said) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for mut s in listener.incoming().flatten() {
            let mut r = BufReader::new(s.try_clone().unwrap());
            let (mut all, mut line, mut len) = (String::new(), String::new(), 0usize);
            while r.read_line(&mut line).unwrap_or(0) > 2 {
                if let Some(n) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    len = n.trim().parse().unwrap();
                }
                all.push_str(&line);
                line.clear();
            }
            let mut rest = vec![0; len];
            std::io::Read::read_exact(&mut r, &mut rest).unwrap();
            all.push_str(&String::from_utf8_lossy(&rest));
            let id = "b".repeat(40);
            let first = format!("{id} HEAD\0ofs-delta\n");
            let main = format!("{id} refs/heads/main\n");
            let packet = |t: &str| format!("{:04x}{t}", t.len() + 4);
            let text = format!(
                "001e# service=git-upload-pack\n0000{}{}0000",
                packet(&first),
                packet(&main)
            );
            let _ = write!(
                s,
                "HTTP/1.1 200 OK\r\nContent-Type: application/x-git-upload-pack-advertisement\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
                text.len()
            );
            let _ = send.send(all);
        }
    });
    let nowhere = RemoteUrl::folder_for_tests(Path::new(&url));
    assert!(t.a.sync(&request(&nowhere, &t.ana.who)).is_err());
    let all: String = said.try_iter().collect();
    let origin = {
        let repo = Repository::open(t.a.dir()).unwrap();
        repo.refname_to_id("refs/remotes/origin/main").unwrap()
    };
    assert!(all.contains(&format!("have {origin}")), "{all}");
    assert!(!all.contains(&draft), "{all}");
    assert_eq!(all.matches("have ").count(), 1, "{all}");
}

/// The system decides whether a certificate is good, although we look at that moment whether we have to stop.
#[test]
fn a_certificate_that_nobody_signed_is_refused() {
    use std::process::{Command, Stdio};
    let dir = TempDir::new().unwrap();
    let run = |a: &[&str]| {
        let mut openssl = Command::new("openssl");
        openssl.current_dir(dir.path()).args(a);
        openssl.stdout(Stdio::null()).stderr(Stdio::null()).spawn()
    };
    let make = [
        "req",
        "-x509",
        "-newkey",
        "rsa:2048",
        "-nodes",
        "-keyout",
        "k.pem",
        "-out",
        "c.pem",
        "-days",
        "2",
        "-subj",
        "/CN=127.0.0.1",
        "-addext",
        "subjectAltName=IP:127.0.0.1",
    ];
    let Ok(mut made) = run(&make) else {
        return; // Without this program there is no way to make one here.
    };
    made.wait().unwrap();
    let free = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = free.local_addr().unwrap().port().to_string();
    drop(free);
    let mut server = run(&[
        "s_server", "-accept", &port, "-cert", "c.pem", "-key", "k.pem", "-www",
    ])
    .unwrap();
    for _ in 0..100 {
        if std::net::TcpStream::connect(format!("127.0.0.1:{port}")).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let ana = Computer::new("Ana");
    let url = RemoteUrl::https(&format!("https://127.0.0.1:{port}/a/x.git")).unwrap();
    let r = Library::join(&ana.dir(), &url, access()).map(|_| ());
    server.kill().unwrap();
    server.wait().unwrap();
    assert!(
        matches!(&r, Err(StoreError::RemoteFailed(why)) if why.contains("certificate")),
        "{r:?}"
    );
}

#[test]
fn the_name_that_somebody_had_before_does_not_leave() {
    let t = team_with(&["one"]);
    let before = Writer::local("Juan Perez Garcia");
    let text = |body: &str| prompt("One", body);
    t.a.edit(&before, Reason::Edited, |d| {
        d.put(&path("one"), &text("New."))
    })
    .unwrap();
    assert_eq!(t.ana.sync(&t.a, &t.url).sent, 1);
    let site = Repository::open(t.site.path()).unwrap();
    let last = site.find_reference("refs/heads/main").unwrap();
    let last = last.peel_to_commit().unwrap();
    assert_eq!(last.author().name(), Ok("Ana"));
    assert_eq!(last.committer().name(), Ok("Ana"));
}
