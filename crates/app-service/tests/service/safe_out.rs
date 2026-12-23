//! What leaves the computer is what the person decided to send, and nothing else. The keys are invented.

use app_shared::*;
use git2::Repository;
use library_core::ItemKind;
use library_forge::testing::Reply;
use library_store::{Library, Reason, Writer};
use serde_json::{Value, json};

use crate::team::{TEAM, repo_json, share};
use crate::{Person, World, code};

mod halfway;
mod lists;
pub mod origins;
mod page;
mod proposals;
pub mod session;
mod skills;

const KEY: &str = "ghp_aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY3zA5";
const FORK: &str = "POST /api/repos/acme/team/forks";
const PULLS: &str = "POST /api/repos/acme/team/pulls";
const BRANCHES: &str = "DELETE /api/repos/bea/team/git/refs/heads/*";

/// Every file that somebody can read in a branch of a repository.
fn there(world: &World, name: &str, branch: &str) -> Vec<(String, String)> {
    let site = Repository::open(world.site.path().join(name)).unwrap();
    let tree = site.find_reference(branch).unwrap().peel_to_tree().unwrap();
    let mut all = Vec::new();
    tree.walk(git2::TreeWalkMode::PreOrder, |root, e| {
        if e.kind() == Some(git2::ObjectType::Blob) {
            let blob = site.find_blob(e.id()).unwrap();
            let text = String::from_utf8_lossy(blob.content()).into_owned();
            all.push((format!("{root}{}", e.name().unwrap_or_default()), text));
        }
        git2::TreeWalkResult::Ok
    })
    .unwrap();
    all
}

pub fn share_it(
    world: &World,
    ana: &Person,
    library: &str,
    allow: Vec<String>,
) -> ApiResult<LibraryInfo> {
    world.sign_in(ana, "acme", "repo");
    world.bare(TEAM);
    let made = Reply::json(201, repo_json(TEAM, false, Role::Admin));
    world.github.on("POST /api/user/repos", made);
    world.answers(TEAM, false, Role::Admin);
    let share = ShareLibrary {
        allow,
        ..share(library, false)
    };
    ana.ask(ShareLibraryOrder { share })
}

/// What was asked to GitHub that is not only looking.
fn changes(world: &World) -> Vec<String> {
    let mut lines = world.github.lines();
    lines.retain(|l| !l.starts_with("GET "));
    lines
}

/// Bea reads the public library of Ana and has an item of her own to propose.
pub struct Proposing {
    pub world: World,
    ana: Person,
    pub bea: Person,
    /// The library, in the computer of each one.
    ours: String,
    pub hers: String,
    item: ItemRef,
}

pub fn proposing() -> Proposing {
    let world = World::new();
    let (ana, bea) = (world.person(), world.person());
    let ours = world.shared_by(&ana, false);
    world.sign_in(&bea, "bea", "public_repo");
    world.answers(TEAM, false, Role::Read);
    let hers = bea
        .ask(JoinLibrary {
            url: format!("https://github.com/{TEAM}"),
            site_is_known: false,
        })
        .unwrap()
        .id;
    let item = bea
        .save("personal", ItemKind::Prompt, "New idea", "Do this.")
        .card
        .item;
    let clone = world.bare("bea/team");
    clone
        .remote_anonymous(world.site.path().join(TEAM).to_str().unwrap())
        .unwrap()
        .fetch(&["refs/heads/main:refs/heads/main"], None, None)
        .unwrap();
    let main = clone.refname_to_id("refs/heads/main").unwrap().to_string();
    let mut copy = repo_json("bea/team", false, Role::Admin);
    copy["fork"] = true.into();
    copy["parent"] = repo_json(TEAM, false, Role::Read);
    let branch = json!({ "name": "main", "commit": { "sha": main } });
    world
        .github
        .on(FORK, Reply::json(202, copy.clone()))
        .on("GET /api/repos/bea/team", Reply::json(200, copy))
        .on(
            "GET /api/repos/bea/team/branches/main",
            Reply::json(200, branch),
        );
    Proposing {
        world,
        ana,
        bea,
        ours,
        hers,
        item,
    }
}

impl Proposing {
    fn propose(&self, message: &str, allow: Vec<String>) -> ApiResult<Proposal> {
        self.propose_item(&self.item, message, allow)
    }

    pub fn propose_item(
        &self,
        item: &ItemRef,
        message: &str,
        allow: Vec<String>,
    ) -> ApiResult<Proposal> {
        let proposal = ProposeItem {
            item: item.clone(),
            to_library: self.hers.clone(),
            message: message.into(),
            improve_original: false,
            allow,
        };
        self.bea.ask(Propose { proposal })
    }

    fn pulls(&self, reply: Reply) {
        self.world.github.forget(PULLS).on(PULLS, reply);
    }

    /// The branches of her copy, which anybody can see.
    pub fn branches(&self) -> Vec<String> {
        let site = Repository::open(self.world.site.path().join("bea/team")).unwrap();
        let mut names: Vec<String> = site
            .references()
            .unwrap()
            .map(|r| r.unwrap().name().unwrap().to_owned())
            .collect();
        names.retain(|n| n != "refs/heads/main");
        names
    }
}

fn pull(state: &str, branch: &str) -> Value {
    json!({
        "number": 12, "title": "Add: New idea", "body": "", "state": state, "draft": false,
        "user": { "login": "bea", "id": 2 }, "created_at": "2026-12-22T10:20:30Z", "closed_at": null, "merged_at": null,
        "head": { "ref": branch, "sha": "a".repeat(40), "repo": { "full_name": "bea/team" } },
        "base": { "ref": "main", "sha": "b".repeat(40), "repo": { "full_name": TEAM } }, "mergeable": true,
    })
}

#[test]
fn honest_titles_do_not_stop_the_sharing() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "");
    for title in [
        "XAI: explicabilidad de modelos de inteligencia artificial",
        "SBP: interpretación de la presión sistólica en urgencias",
        "XOXO Valentine's Day email",
        "SK learn pipelines for the classification of customer complaints",
    ] {
        ana.save(&ours, ItemKind::Prompt, title, title);
    }
    let library = ours.clone();
    let check = ana.ask(CheckSharing { library }).unwrap();
    assert_eq!(check, SharingCheck::default());
    share_it(&world, &ana, &ours, vec![]).unwrap();
}

#[test]
fn a_key_stops_the_sharing_wherever_it_is() {
    let world = World::new();
    let ana = world.person();
    world.sign_in(&ana, "acme", "repo, read:org");
    let id = ana.new_library("Team", &format!("Our key:\n{KEY}"));
    let other = "sk-ant-api03-aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY3zA5";
    let draft = ana.save(&id, ItemKind::Prompt, "Call the service", "Text.");
    let mut meta = draft.meta.clone();
    meta.description = format!("The key of the service is:\n{other}");
    let save = SaveItem {
        library: id.clone(),
        path: Some(draft.card.item.path.clone()),
        draft: ItemDraft {
            lang: draft.card.lang,
            meta,
            body: draft.body,
        },
        expected: Some(draft.fingerprint),
    };
    ana.ask(SaveItemOrder { save }).unwrap();
    let voice = ana.save(&id, ItemKind::Skill, "Voice", "Text.").card.item;
    // Support files come from an import or from another program.
    let folder = ana.dir.path().join("data/libraries").join(&id);
    let third = "hf_aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY3z";
    Library::open(&folder)
        .unwrap()
        .edit(&Writer::local("Ana"), Reason::Imported, |d| {
            d.put_support(&voice.path, &format!("{third}.txt"), "Nothing here.")
        })
        .unwrap();

    let check = |id: &str| {
        ana.ask(CheckSharing { library: id.into() })
            .unwrap()
            .blocked
    };
    let blocked = check(&id);
    let places: Vec<_> = blocked
        .iter()
        .map(|b| {
            (
                b.item.as_ref().map(|i| i.path.slug.as_str()),
                b.finding.field.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        places,
        [
            (None, None),
            (Some("call-the-service"), None),
            (Some("voice"), Some("file_name"))
        ]
    );
    let said = serde_json::to_string(&blocked).unwrap();
    for key in [KEY, other, third] {
        assert!(!said.contains(key), "{said}");
    }
    let before = world.github.lines().len();
    let mut order = share(&id, false);
    for b in &blocked {
        let answer = ana.ask(ShareLibraryOrder {
            share: order.clone(),
        });
        assert_eq!(code(answer), ErrorCode::SecretFound);
        assert_eq!(world.github.lines().len(), before, "nothing was even asked");
        order.allow.push(b.allow_id.clone());
    }
    // The name of the repository is also seen by everybody.
    order.repo_name = "npm_aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY3zA5".into();
    let refused = ana.ask(ShareLibraryOrder { share: order }).unwrap_err();
    assert_eq!(
        (refused.code, refused.field.as_deref()),
        (ErrorCode::SecretFound, Some("repo_name"))
    );
    assert_eq!(world.github.lines().len(), before);
}

#[test]
fn personal_data_is_told_once_and_does_not_stop_anything() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", "Ask ana.garcia@gmail.com");
    for (title, body) in [
        ("One", "Call 612 345 678."),
        ("Two", "Call 612 345 678, DNI 12345678Z."),
        ("Three", "Nothing here."),
    ] {
        ana.save(&ours, ItemKind::Prompt, title, body);
    }
    let draft = CollectionDraft {
        id: None,
        library: ours.clone(),
        name: "Neighbours".into(),
        description: "Of juan.perez@gmail.com".into(),
        items: vec![],
        expected: None,
    };
    ana.ask(SaveCollection { draft }).unwrap();
    let library = ours.clone();
    let check = ana.ask(CheckSharing { library }).unwrap();
    assert!(check.blocked.is_empty());
    let mut found: Vec<(Option<&str>, &str)> = Vec::new();
    for b in &check.to_look_at {
        assert_eq!(b.finding.code, "personal_data");
        assert!(!b.finding.blocks_sharing && b.allow_id.is_empty());
        let item = b.item.as_ref().map(|i| i.path.slug.as_str());
        found.push((item, b.finding.values[0].as_str()));
    }
    found.sort_unstable();
    assert_eq!(
        found,
        [
            (None, "email"),
            (None, "email"),
            (Some("one"), "phone"),
            (Some("two"), "dni")
        ]
    );
    // What is said to the person does not have the data itself.
    assert!(!format!("{check:?}").contains("612 345 678"));
    share_it(&world, &ana, &ours, vec![]).unwrap();
}

#[test]
fn a_key_in_the_message_of_a_proposal_does_not_leave() {
    let p = proposing();
    p.pulls(Reply::json(201, pull("open", "x")));
    let before = p.world.github.lines().len();
    let refused = p
        .propose(&format!("I tried it with {KEY}"), vec![])
        .unwrap_err();
    assert_eq!(
        (refused.code, refused.field.as_deref()),
        (ErrorCode::SecretFound, Some("message"))
    );
    assert!(!format!("{refused:?}").contains(KEY));
    assert_eq!(
        p.world.github.lines().len(),
        before,
        "nothing was even asked"
    );

    // «It is an example.»
    let id = library_core::safety::secrets::find(KEY)[0].id.clone();
    p.propose(&format!("I tried it with {KEY}"), vec![id])
        .unwrap();
}

#[test]
fn a_key_in_the_answer_to_a_proposal_does_not_leave() {
    let p = proposing();
    p.world.is_user("acme", "repo");
    let line = "GET /api/repos/acme/team/pulls/12";
    p.world
        .github
        .on(line, Reply::json(200, pull("open", "x")))
        .on(
            "POST /api/repos/acme/team/issues/12/comments",
            Reply::json(201, json!({})),
        )
        .on(
            "PATCH /api/repos/acme/team/pulls/12",
            Reply::json(200, pull("closed", "x")),
        );
    let before = p.world.github.lines().len();
    for accept in [false, true] {
        let decision = DecideProposal {
            library: p.ours.clone(),
            number: 12,
            accept,
            message: format!("Use this one: {KEY}"),
            reviewed_id: "a".repeat(40),
        };
        let refused = p.ana.ask(DecideProposalOrder { decision }).unwrap_err();
        assert_eq!(
            (refused.code, refused.field.as_deref()),
            (ErrorCode::SecretFound, Some("message"))
        );
    }
    assert_eq!(
        p.world.github.lines().len(),
        before,
        "nothing was even asked"
    );
}

#[test]
fn a_proposal_is_looked_at_before_a_copy_is_made() {
    let p = proposing();
    let text = format!("Enter with:\\n{KEY}");
    p.bea.rewrite(&p.item, &text);
    let before = changes(&p.world);
    assert_eq!(code(p.propose("", vec![])), ErrorCode::SecretFound);
    assert_eq!(changes(&p.world), before, "no copy was made");
    assert_eq!(p.branches(), [""; 0]);
}

#[test]
fn a_library_that_takes_no_proposals_says_so_before_anything_is_sent() {
    for (what, value) in [
        ("archived", json!(true)),
        ("has_pull_requests", json!(false)),
        ("pull_request_creation_policy", json!("collaborators_only")),
    ] {
        let p = proposing();
        let mut repo = repo_json(TEAM, false, Role::Read);
        repo[what] = value;
        let line = format!("GET /api/repos/{TEAM}");
        p.world
            .github
            .forget(&line)
            .on(&line, Reply::json(200, repo));
        let before = changes(&p.world);
        let refused = p.propose("", vec![]).unwrap_err();
        assert_eq!(
            (refused.code, refused.field.as_deref()),
            (ErrorCode::NotAllowed, Some("no_proposals")),
            "{what}"
        );
        assert_eq!(changes(&p.world), before, "{what}");
    }
}

#[test]
fn an_organization_that_allows_no_copies_is_not_a_lack_of_invitation() {
    let p = proposing();
    p.world.sign_in(&p.bea, "bea", "repo, read:org");
    let line = format!("GET /api/repos/{TEAM}");
    let refused = |private: bool| {
        let mut repo = repo_json(TEAM, private, Role::Read);
        repo["owner"]["type"] = json!("Organization");
        p.world
            .github
            .forget(&line)
            .on(&line, Reply::json(200, repo))
            .forget(FORK)
            .on(FORK, Reply::no(403, "Forbidden"));
        let refused = p.propose("", vec![]).unwrap_err();
        (refused.code, refused.field)
    };
    let field = Some("no_copies".to_owned());
    assert_eq!(refused(true), (ErrorCode::NotAllowed, field));
    // Of a public one, that is not known.
    assert_eq!(refused(false), (ErrorCode::NoAccess, None));
    assert_eq!(p.branches(), [""; 0]);
}

#[test]
fn a_proposal_that_github_refuses_leaves_nothing_behind() {
    let p = proposing();
    p.pulls(Reply::no(422, "Validation Failed"));
    p.world.github.on(BRANCHES, Reply::json(204, json!({})));
    let refused = p.propose("", vec![]).unwrap_err();
    assert_eq!(
        (refused.code, refused.field),
        (ErrorCode::RemoteFailed, None)
    );
    let [sent] = p.branches().try_into().unwrap();
    let asked = p.world.github.lines().pop().unwrap();
    assert_eq!(asked, format!("DELETE /api/repos/bea/team/git/{sent}"));
}

#[test]
fn what_could_not_be_taken_back_is_said_with_its_address() {
    let p = proposing();
    p.pulls(Reply::no(422, "Validation Failed"));
    p.world.github.on(BRANCHES, Reply::no(500, "Server Error"));
    let refused = p.propose("", vec![]).unwrap_err();
    let [sent] = p.branches().try_into().unwrap();
    let sent = sent.trim_start_matches("refs/heads/");
    assert_eq!(
        (refused.code, refused.field.as_deref(), refused.detail),
        (
            ErrorCode::RemoteFailed,
            Some("left_behind"),
            Some(format!("https://github.com/bea/team/tree/{sent}"))
        )
    );
}

#[test]
fn a_proposal_whose_answer_was_lost_is_looked_for_before_taking_it_back() {
    let p = proposing();
    p.pulls(Reply::hang_up());
    // It is asked by the name of the branch, which is made up in each proposal.
    p.world.github.on(
        "GET /api/repos/acme/team/pulls?state=all*",
        Reply::json(200, json!([pull("open", "another")])),
    );
    p.world.github.on(BRANCHES, Reply::json(204, json!({})));
    assert_eq!(code(p.propose("", vec![])), ErrorCode::NoConnection);
    let lines = p.world.github.lines();
    let [.., looked, taken] = lines.as_slice() else {
        panic!("{lines:?}")
    };
    assert!(looked.contains("&head=bea:proposal%2F"), "{looked}");
    assert!(taken.starts_with("DELETE "), "{taken}");
}

#[test]
fn the_name_of_the_branch_says_nothing_of_the_item() {
    let p = proposing();
    let now = p.bea.item(&p.item);
    let mut meta = now.meta.clone();
    meta.title = "A better idea".into();
    let save = SaveItem {
        library: "personal".into(),
        path: Some(p.item.path.clone()),
        draft: ItemDraft {
            lang: now.card.lang,
            meta,
            body: now.body,
        },
        expected: Some(now.fingerprint),
    };
    p.bea.ask(SaveItemOrder { save }).unwrap();
    p.pulls(Reply::json(201, pull("open", "x")));
    p.propose("", vec![]).unwrap();
    let [branch] = p.branches().try_into().unwrap();
    assert!(!branch.contains("idea"), "{branch}");
    assert!(
        there(&p.world, "bea/team", &branch)
            .iter()
            .any(|(path, _)| path == "prompts/a-better-idea.en.md")
    );
}
