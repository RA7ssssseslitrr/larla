//! What is asked before sending something, and how it is taken back.

use library_forge::testing::{FakeGitHub, Reply};
use library_forge::{ForgeError, Role};
use serde_json::{Value, json};

use crate::{COMMUNITY, TEAMS, repo, repo_json, sha, with};

fn pull(number: u64, branch: &str) -> Value {
    json!({
        "number": number, "title": "A", "body": null, "state": "open", "draft": false,
        "user": { "login": "bea", "id": 2 }, "created_at": "2026-12-22T10:20:30Z", "closed_at": null, "merged_at": null,
        "head": { "ref": branch, "sha": sha('a'), "repo": { "full_name": "bea/lib" } },
        "base": { "ref": "main", "sha": sha('b'), "repo": { "full_name": "acme/lib" } }, "mergeable": null,
    })
}

#[test]
fn a_repository_says_if_it_takes_proposals() {
    let fake = FakeGitHub::start();
    let reader =
        json!({ "admin": false, "maintain": false, "push": false, "triage": false, "pull": true });
    for (changes, takes) in [
        (json!({}), true),
        (json!({ "has_pull_requests": false }), false),
        (json!({ "pull_request_creation_policy": "all" }), true),
        (
            json!({ "pull_request_creation_policy": "collaborators_only" }),
            true,
        ),
        (
            json!({ "pull_request_creation_policy": "collaborators_only", "permissions": reader }),
            false,
        ),
    ] {
        let line = "GET /api/repos/acme/lib";
        fake.forget(line).on(
            line,
            Reply::json(200, with(repo_json("acme/lib"), changes.clone())),
        );
        let lib = fake.signed_in(TEAMS).repository(&repo("acme/lib")).unwrap();
        assert_eq!(lib.takes_proposals, takes, "{changes}");
    }
}

#[test]
fn a_branch_is_taken_back() {
    let fake = FakeGitHub::start();
    let github = fake.signed_in(COMMUNITY);
    let line = "DELETE /api/repos/bea/lib/git/refs/heads/proposal/3f9a";
    let delete = || github.delete_branch(&repo("bea/lib"), "proposal/3f9a");
    fake.on(line, Reply::json(204, json!({})));
    assert_eq!(delete(), Ok(()));
    fake.forget(line)
        .on(line, Reply::no(422, "Reference does not exist"));
    assert_eq!(delete(), Ok(()), "it was not there");
    // Anything else is not a yes: GitHub also answers «not found» to who may not touch it.
    for (status, expected) in [(404, ForgeError::NotFound), (403, ForgeError::NoAccess)] {
        fake.forget(line).on(line, Reply::no(status, "No"));
        assert_eq!(delete(), Err(expected));
    }
    let asked = fake.seen().len();
    assert_eq!(
        github.delete_branch(&repo("bea/lib"), "../../x"),
        Err(ForgeError::Invalid("branch"))
    );
    assert_eq!(fake.seen().len(), asked);
}

#[test]
fn a_proposal_is_found_by_its_branch() {
    let fake = FakeGitHub::start();
    let ask = |branch: &str| {
        let found = fake
            .client()
            .proposal_from(&repo("acme/lib"), &repo("bea/lib"), branch);
        found.unwrap().map(|p| p.number)
    };
    fake.on(
        "GET /api/repos/acme/lib/pulls?state=all&per_page=10&head=bea:proposal%2F3f9a",
        Reply::json(200, json!([pull(13, "another"), pull(12, "proposal/3f9a")])),
    )
    .on(
        "GET /api/repos/acme/lib/pulls?state=all&per_page=10&head=bea:proposal%2F77",
        Reply::json(200, json!([])),
    );
    assert_eq!(ask("proposal/3f9a"), Some(12));
    assert_eq!(ask("proposal/77"), None);
}

#[test]
fn one_strange_answer_does_not_hide_the_others() {
    let fake = FakeGitHub::start();
    let invitation = |id: u64, changes: Value| {
        let good = json!({
            "id": id, "invitee": { "login": "bea" }, "inviter": { "login": "acme" }, "permissions": "write",
            "created_at": "2026-12-22T10:20:30Z",
            "repository": { "full_name": "acme/lib", "description": null, "private": true },
        });
        with(good, changes)
    };
    let list = json!([
        invitation(1, json!({ "created_at": "yesterday" })),
        invitation(2, json!({ "repository": { "full_name": "../.." } })),
        invitation(3, json!({ "permissions": "a role of the company" })),
    ]);
    fake.on(
        "GET /api/user/repository_invitations?per_page=100",
        Reply::json(200, list.clone()),
    )
    .on(
        "GET /api/repos/acme/lib/invitations?per_page=100",
        Reply::json(200, list),
    );
    let github = fake.signed_in(TEAMS);
    let mine = github.my_invitations().unwrap();
    assert_eq!(
        mine.iter().map(|i| (i.id, i.role)).collect::<Vec<_>>(),
        [(3, Role::Read)]
    );
    let sent = github.invitations(&repo("acme/lib")).unwrap();
    assert_eq!(sent.iter().map(|i| i.id).collect::<Vec<_>>(), [2, 3]);

    let mut strange = pull(12, "a");
    strange["state"] = json!("asleep");
    let pulls = "GET /api/repos/acme/lib/pulls";
    fake.on(
        &format!("{pulls}?state=open&sort=created&direction=desc&per_page=50"),
        Reply::json(200, json!([strange, pull(13, "b")])),
    )
    .on(
        &format!("{pulls}?state=closed&sort=updated&direction=desc&per_page=30"),
        Reply::json(200, json!([])),
    );
    let found = github.proposals(&repo("acme/lib")).unwrap();
    assert_eq!(found.iter().map(|p| p.number).collect::<Vec<_>>(), [13]);
}
