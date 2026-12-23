//! The first sharing of a library arrived, and the answer of the site was lost.

mod common;

use std::cell::RefCell;

use common::*;
use git2::{Oid, Repository};
use library_store::*;

/// Shares a library whose version arrives (or not) while the answer does not. Returns the version that was noted down.
fn cut(
    library: &Library,
    ana: &Computer,
    url: &RemoteUrl,
    there: &Repository,
    arrives: bool,
) -> String {
    let noted = RefCell::new(String::new());
    let note = |version: &str| {
        noted.replace(version.to_owned());
        if arrives {
            let here = Repository::open(ana.dir()).unwrap();
            let mut site = here
                .remote_anonymous(there.path().to_str().unwrap())
                .unwrap();
            let id = Oid::from_str(version).unwrap();
            here.reference("refs/test/sent", id, true, "").unwrap();
            site.push(&["refs/test/sent:refs/heads/main"], None)
                .unwrap();
            here.find_reference("refs/test/sent")
                .unwrap()
                .delete()
                .unwrap();
        }
        Err(StoreError::TooSlow)
    };
    let answer = library.publish(url, &ana.who, &[], "Welcome", access(), &note);
    assert!(matches!(answer, Err(StoreError::TooSlow)), "{answer:?}");
    noted.into_inner()
}

#[test]
fn a_first_sharing_that_arrived_can_be_ended_later() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    ana.put(&library, "one", "One", "Private words of before.");
    ana.put(&library, "one", "One", "Hello.");
    ana.put(&library, "two", "Two", "Bye.");
    let (site, url) = site();
    let there = Repository::open(site.path()).unwrap();
    let noted = cut(&library, &ana, &url, &there, true);
    assert!(library.synced_at().is_none());

    // Meanwhile she keeps writing.
    ana.put(&library, "one", "One", "Hello again.");
    ana.put(&library, "three", "Three", "New.");
    library
        .edit(&ana.who, Reason::Deleted, |d| d.remove(&path("two")))
        .unwrap();

    let finish = |version: &str| library.finish_publishing(&url, &ana.who, version, access());
    assert!(finish(&noted).unwrap());
    assert!(finish(&noted).unwrap(), "it can be asked twice");
    assert_eq!(library.pending().unwrap(), (3, 0));
    let sent = ana.sync(&library, &url);
    assert_eq!((sent.sent, sent.received, sent.question), (3, 0, None));

    let main = there.refname_to_id("refs/heads/main").unwrap();
    let mut versions = there.revwalk().unwrap();
    versions.push(main).unwrap();
    assert_eq!(versions.count(), 2, "nothing of before goes with it");
    let ben = Computer::new("Ben");
    let (his, _) = Library::join(&ben.dir(), &url, access()).unwrap();
    let titles: Vec<String> = his
        .read(None)
        .unwrap()
        .items
        .keys()
        .map(|p| p.slug.clone())
        .collect();
    assert_eq!(titles, ["one", "three"]);
    // And here the versions of before are still there.
    let versions = library.versions(&path("one"), library_core::Lang::En);
    let versions = versions.unwrap();
    // What was sent is one more of them when it was written in the same second as the next one.
    assert!(versions.len() >= 3, "{versions:?}");
}

#[test]
fn it_is_ended_also_when_somebody_already_wrote_there() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    ana.put(&library, "one", "One", "Hello.");
    let (site, url) = site();
    let there = Repository::open(site.path()).unwrap();
    let noted = cut(&library, &ana, &url, &there, true);
    let ben = Computer::new("Ben");
    let (his, _) = Library::join(&ben.dir(), &url, access()).unwrap();
    ben.put(&his, "two", "Two", "Of Ben.");
    assert_eq!(ben.sync(&his, &url).sent, 1);

    ana.put(&library, "three", "Three", "New.");
    let finish = || library.finish_publishing(&url, &ana.who, &noted, access());
    assert!(finish().unwrap());
    let done = ana.sync(&library, &url);
    assert_eq!((done.sent, done.received, done.question), (1, 1, None));
}

#[test]
fn what_did_not_arrive_or_is_of_others_is_not_taken_for_it() {
    let ana = Computer::new("Ana");
    let library = ana.create();
    ana.put(&library, "one", "One", "Hello.");
    let (site, url) = site();
    let there = Repository::open(site.path()).unwrap();
    let noted = cut(&library, &ana, &url, &there, false);
    let finish = |version: &str| library.finish_publishing(&url, &ana.who, version, access());
    assert!(!finish(&noted).unwrap(), "there is nothing");
    assert!(finish("x").is_err());

    let ben = Computer::new("Ben");
    let his = ben.create();
    let sent = his
        .publish(&url, &ben.who, &[], "hi", access(), &|_| Ok(()))
        .unwrap();
    assert!(sent.is_empty());
    assert!(!finish(&noted).unwrap());
    assert!(library.synced_at().is_none());
    // Now it is shared in another place as if nothing had happened.
    let (_other, url) = common::site();
    let sent = library
        .publish(&url, &ana.who, &[], "hi", access(), &|_| Ok(()))
        .unwrap();
    assert!(sent.is_empty() && library.synced_at().is_some());
}
