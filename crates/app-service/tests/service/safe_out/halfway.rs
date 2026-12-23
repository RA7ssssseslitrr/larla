//! Something was being sent and it was cut: it can have arrived. It is said, and it is ended or taken back later.

use std::fs;

use super::*;
use crate::safe_ai::{open_to_ai, shelf_of};
use library_mcp::Shelf;

const REPO: &str = "GET /api/repos/acme/team";
const NEW: &str = "POST /api/user/repos";
/// The proposals of a branch. It is made up in each one.
const OF_BRANCH: &str = "GET /api/repos/acme/team/pulls?state=all*";

fn left_behind<T: std::fmt::Debug>(answer: ApiResult<T>, start: &str) {
    let no = answer.unwrap_err();
    let said = (no.code, no.field.as_deref());
    assert_eq!(said, (ErrorCode::RemoteFailed, Some("left_behind")));
    assert!(no.detail.as_ref().unwrap().starts_with(start), "{no:?}");
}

/// Something where the program writes down what the site has. Until then it does not get in the way.
fn in_the_way(ana: &Person, library: &str) -> std::path::PathBuf {
    let folder = ana.dir.path().join("data/libraries").join(library);
    let place = folder.join(".git/refs/remotes/origin/main");
    fs::create_dir_all(place.join("other")).unwrap();
    fs::write(place.join("other/file"), "").unwrap();
    place
}

/// A library that arrives at the site, and the program cannot write that it did.
struct Cut {
    world: World,
    ana: Person,
    ours: String,
    in_the_way: std::path::PathBuf,
}

fn cut() -> Cut {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    ana.save(&ours, ItemKind::Prompt, "One", "Hello.");
    let in_the_way = in_the_way(&ana, &ours);
    left_behind(
        share_it(&world, &ana, &ours, vec![]),
        "https://github.com/acme/team",
    );
    let names: Vec<String> = there(&world, TEAM, "refs/heads/main")
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert!(names.contains(&"prompts/one.en.md".to_owned()), "{names:?}");
    Cut {
        world,
        ana,
        ours,
        in_the_way,
    }
}

impl Cut {
    fn made(&self) -> usize {
        let lines = self.world.github.lines();
        lines.iter().filter(|l| *l == NEW).count()
    }
}

#[test]
fn a_library_that_may_be_at_the_site_says_so_until_its_sharing_ends() {
    let mut c = cut();
    let info = c.ana.library(&c.ours);
    let SyncState::Failed { error } = info.sync else {
        panic!("{info:?}")
    };
    assert_eq!(error.field.as_deref(), Some("left_behind"));
    // It is not a place only of this computer: what an AI wrote there would leave with the rest.
    let refused = open_to_ai(&c.ana, &[&c.ours], Some(&c.ours)).unwrap_err();
    assert_eq!(refused.code, ErrorCode::Invalid);
    open_to_ai(&c.ana, &[&c.ours], None).unwrap();
    assert!(shelf_of(&c.ana).access().unwrap().write_to.is_none());

    // Also after closing the program, and with other texts.
    c.world.again(&mut c.ana);
    c.ana.save(&c.ours, ItemKind::Prompt, "Two", "Bye.");
    fs::remove_dir_all(&c.in_the_way).unwrap();
    c.ana.service.sync_all();
    let info = c.ana.library(&c.ours);
    assert_eq!(info.kind, LibraryKind::Shared);
    assert!(matches!(info.sync, SyncState::UpToDate { .. }), "{info:?}");
    assert_eq!(there(&c.world, TEAM, "refs/heads/main").len(), 4);
    assert_eq!(c.made(), 1);
}

#[test]
fn a_library_that_is_being_shared_is_not_said_to_have_failed() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    ana.save(&ours, ItemKind::Prompt, "One", "Hello.");
    in_the_way(&ana, &ours);
    world.sign_in(&ana, "acme", "repo");
    world.bare(TEAM);
    let slow = || Reply::json(200, repo_json(TEAM, false, Role::Admin));
    let slow = || slow().slow(std::time::Duration::from_millis(1_200));
    world.github.on(NEW, slow()).on(REPO, slow());
    let state = || ana.library(&ours).sync;
    let answer = std::thread::scope(|s| {
        let share = share(&ours, false);
        let sharing = s.spawn(|| ana.ask(ShareLibraryOrder { share }));
        // While GitHub makes its place, and when it is already asked whether it arrived.
        for line in [NEW, REPO] {
            session::until(|| world.github.lines().iter().any(|l| l == line));
            assert_eq!(state(), SyncState::Syncing, "{line}");
        }
        sharing.join().unwrap()
    });
    left_behind(answer, "https://github.com/acme/team");
    assert!(matches!(state(), SyncState::Failed { .. }));
}

#[test]
fn what_was_cut_is_remembered_without_the_list_of_libraries() {
    let mut c = cut();
    fs::remove_file(c.ana.dir.path().join("data/libraries.json")).unwrap();
    c.world.again(&mut c.ana);
    let state = c.ana.library(&c.ours).sync;
    assert!(matches!(state, SyncState::Failed { .. }), "{state:?}");
    fs::remove_dir_all(&c.in_the_way).unwrap();
    c.ana.service.sync_all();
    assert_eq!(c.ana.library(&c.ours).kind, LibraryKind::Shared);
}

#[test]
fn sharing_again_ends_what_was_cut() {
    let c = cut();
    fs::remove_dir_all(&c.in_the_way).unwrap();
    let share = share(&c.ours, false);
    let info = c.ana.ask(ShareLibraryOrder { share }).unwrap();
    assert_eq!(info.kind, LibraryKind::Shared);
    assert_eq!(c.made(), 1, "it is not made twice");
}

#[test]
fn a_library_that_was_erased_at_the_site_is_only_here_again() {
    let c = cut();
    fs::remove_dir_all(&c.in_the_way).unwrap();
    // While nobody can tell, it stays as it was.
    c.world.github.forget(REPO).on(REPO, Reply::no(500, "Oops"));
    c.ana.service.sync_all();
    let state = c.ana.library(&c.ours).sync;
    assert!(matches!(state, SyncState::Failed { .. }), "{state:?}");
    c.world
        .github
        .forget(REPO)
        .on(REPO, Reply::no(404, "Not Found"));
    c.ana.service.sync_all();
    let info = c.ana.library(&c.ours);
    assert_eq!(
        (info.kind, info.sync),
        (LibraryKind::Local, SyncState::LocalOnly)
    );
}

#[test]
fn a_proposal_that_was_cut_is_taken_back_whatever_failed() {
    let p = proposing();
    // Something that the site cannot do, when the texts are already on their way.
    let heads = p.world.site.path().join("bea/team/refs/heads");
    fs::write(heads.join("proposal"), "").unwrap();
    p.world.github.on(BRANCHES, Reply::no(500, "Server Error"));
    left_behind(
        p.propose("", vec![]),
        "https://github.com/bea/team/tree/proposal/",
    );
    let asked = || {
        let lines = p.world.github.lines();
        let mut deleted: Vec<_> = lines
            .into_iter()
            .filter(|l| l.starts_with("DELETE"))
            .collect();
        let last = deleted.pop();
        (deleted.len() + 1, last)
    };
    let (times, first) = asked();
    assert_eq!(times, 1);

    p.world.github.on(OF_BRANCH, Reply::json(200, json!([])));
    p.world
        .github
        .forget(BRANCHES)
        .on(BRANCHES, Reply::json(204, json!({})));
    p.bea.service.sync_all();
    assert_eq!(asked(), (2, first.clone()), "the same one, later");
    p.bea.service.sync_all();
    assert_eq!(asked(), (2, first));
}

#[test]
fn the_branch_of_a_proposal_that_was_opened_is_not_taken_away() {
    let p = proposing();
    p.pulls(Reply::hang_up());
    p.world.github.on(OF_BRANCH, Reply::no(500, "Server Error"));
    left_behind(
        p.propose("", vec![]),
        "https://github.com/bea/team/tree/proposal/",
    );
    let [branch] = p.branches().try_into().unwrap();
    let opened = pull("open", branch.trim_start_matches("refs/heads/"));
    p.world
        .github
        .forget(OF_BRANCH)
        .on(OF_BRANCH, Reply::json(200, json!([opened])));
    for _ in 0..2 {
        p.bea.service.sync_all();
    }
    let lines = p.world.github.lines();
    assert!(!lines.iter().any(|l| l.starts_with("DELETE")), "{lines:?}");
}

/// A place that does not let anything in. Its name is in what it answers, and there the program looks for the reason.
const CLOSED: &str = "denied";

#[test]
fn a_sharing_that_the_site_refused_left_nothing_there() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    ana.save(&ours, ItemKind::Prompt, "One", "Hello.");
    world.sign_in(&ana, "acme", "repo");
    let name = format!("acme/{CLOSED}");
    let site = world.bare(&name);
    fs::write(site.path().join("refs/heads/main.lock"), "").unwrap();
    let made = Reply::json(201, repo_json(&name, false, Role::Admin));
    let asked = format!("GET /api/repos/{name}");
    world
        .github
        .on(NEW, made)
        .on(&asked, Reply::no(500, "Oops"));
    let share = ShareLibrary {
        repo_name: CLOSED.into(),
        ..share(&ours, false)
    };
    // It does not have to be asked, and here nobody would answer.
    let no = ana.ask(ShareLibraryOrder { share }).unwrap_err();
    assert_eq!((no.code, no.field), (ErrorCode::NoAccess, None));
    assert_eq!(ana.library(&ours).sync, SyncState::LocalOnly);
}

#[test]
fn a_proposal_that_the_site_refused_left_nothing_there() {
    let p = proposing();
    let name = format!("bea/{CLOSED}");
    let site = p.world.bare(&name);
    fs::write(site.path().join("refs/heads/proposal"), "").unwrap();
    let mut copy = repo_json(&name, false, Role::Admin);
    copy["fork"] = true.into();
    copy["parent"] = repo_json(TEAM, false, Role::Read);
    let main = json!({ "name": "main", "commit": { "sha": "a".repeat(40) } });
    p.world
        .github
        .forget(FORK)
        .on(FORK, Reply::json(202, copy.clone()))
        .on(&format!("GET /api/repos/{name}"), Reply::json(200, copy))
        .on(
            &format!("GET /api/repos/{name}/branches/main"),
            Reply::json(200, main),
        );
    let no = p.propose("", vec![]).unwrap_err();
    assert_eq!((no.code, no.field), (ErrorCode::NoAccess, None));
    p.bea.service.sync_all();
    let lines = p.world.github.lines();
    assert!(!lines.iter().any(|l| l.starts_with("DELETE")), "{lines:?}");
}
