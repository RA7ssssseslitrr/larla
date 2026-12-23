use library_forge::testing::{FakeGitHub, Reply};
use library_forge::{ForgeError, NewProposal, ProposalState};
use serde_json::{Value, json};

use crate::{COMMUNITY, as_user, repo, repo_json, sha, with};

const PULLS: &str = "/api/repos/acme/lib/pulls";

fn pull(number: u64) -> Value {
    json!({
        "number": number, "title": "A better summary", "body": "It is shorter", "state": "open", "draft": false,
        "user": { "login": "bea", "id": 2 }, "created_at": "2026-12-22T10:20:30Z", "closed_at": null, "merged_at": null,
        "html_url": "https://evil.example/phishing",
        "head": { "ref": "propose/acta", "sha": sha('a'), "repo": { "full_name": "bea/lib" } },
        "base": { "ref": "main", "sha": sha('b'), "repo": { "full_name": "acme/lib" } },
        "mergeable": true, "changed_files": 1,
    })
}

fn a_copy(name: &str) -> Value {
    with(
        repo_json(name),
        json!({ "fork": true, "parent": repo_json("acme/lib") }),
    )
}

fn branch() -> Reply {
    Reply::json(
        200,
        json!({ "name": "main", "commit": { "sha": sha('b') } }),
    )
}

#[test]
fn the_copy_is_used_once_its_content_has_arrived() {
    let fake = FakeGitHub::start();
    as_user(&fake, "bea", COMMUNITY);
    // The copy has another name because there was already a `lib` in the account.
    fake.on(
        "POST /api/repos/acme/lib/forks",
        Reply::json(202, a_copy("bea/lib-1")),
    )
    .on("GET /api/repos/bea/lib-1", Reply::no(404, "Not Found"))
    .on(
        "GET /api/repos/bea/lib-1",
        Reply::json(200, a_copy("bea/lib-1")),
    )
    .on(
        "GET /api/repos/bea/lib-1/branches/main",
        Reply::no(409, "Git Repository is empty."),
    )
    .on("GET /api/repos/bea/lib-1/branches/main", branch());
    assert_eq!(
        fake.signed_in(COMMUNITY).fork(&repo("acme/lib")).unwrap(),
        repo("bea/lib-1")
    );
    assert_eq!(fake.clock.slept(), [1, 1]);
    assert_eq!(
        fake.seen()[1].json(),
        json!({ "default_branch_only": true })
    );
}

#[test]
fn a_copy_that_never_arrives_does_not_wait_for_ever() {
    let fake = FakeGitHub::start();
    as_user(&fake, "bea", COMMUNITY);
    fake.on(
        "POST /api/repos/acme/lib/forks",
        Reply::json(202, a_copy("bea/lib")),
    )
    .on(
        "GET /api/repos/bea/lib",
        Reply::json(200, a_copy("bea/lib")),
    );
    assert_eq!(
        fake.signed_in(COMMUNITY).fork(&repo("acme/lib")),
        Err(ForgeError::NotReady)
    );
    let waited: u64 = fake.clock.slept().iter().sum();
    assert!((30..=90).contains(&waited), "{waited}");
}

#[test]
fn a_change_is_never_sent_to_something_that_is_not_the_copy() {
    let fake = FakeGitHub::start();
    as_user(&fake, "bea", COMMUNITY);
    let forks = "POST /api/repos/acme/lib/forks";
    fake.on(forks, Reply::json(202, a_copy("mallory/lib")));
    assert!(matches!(
        fake.signed_in(COMMUNITY).fork(&repo("acme/lib")),
        Err(ForgeError::BadAnswer(_))
    ));
    fake.forget(forks)
        .on(forks, Reply::json(202, repo_json("bea/lib")))
        .on(
            "GET /api/repos/bea/lib",
            Reply::json(200, repo_json("bea/lib")),
        );
    assert!(matches!(
        fake.signed_in(COMMUNITY).fork(&repo("acme/lib")),
        Err(ForgeError::BadAnswer(_))
    ));
    fake.forget(forks).on(
        forks,
        Reply::no(403, "The repository exists, but forking is disabled."),
    );
    assert_eq!(
        fake.signed_in(COMMUNITY).fork(&repo("acme/lib")),
        Err(ForgeError::NoAccess)
    );
}

#[test]
fn a_library_of_this_person_needs_no_copy() {
    let fake = FakeGitHub::start();
    as_user(&fake, "bea", COMMUNITY);
    assert_eq!(
        fake.signed_in(COMMUNITY).fork(&repo("Bea/lib")).unwrap(),
        repo("Bea/lib")
    );
    assert!(fake.seen().iter().all(|s| s.method == "GET"));
    assert_eq!(
        fake.client().fork(&repo("acme/lib")),
        Err(ForgeError::NotSignedIn)
    );
}

fn new() -> NewProposal {
    NewProposal {
        title: " A better\nsummary ".into(),
        message: "It is shorter".into(),
        from: repo("bea/lib-1"),
        branch: "propose/acta".into(),
        into: "main".into(),
    }
}

#[test]
fn opening_a_proposal() {
    let fake = FakeGitHub::start();
    fake.on(&format!("POST {PULLS}"), Reply::json(201, pull(12)));
    let made = fake
        .signed_in(COMMUNITY)
        .propose(&repo("acme/lib"), &new())
        .unwrap();
    assert_eq!(
        (made.number, made.state, made.head_sha),
        (12, ProposalState::InReview, sha('a'))
    );
    assert_eq!(
        made.url, "https://github.com/acme/lib/pull/12",
        "the address is built here, not taken from the answer"
    );
    assert_eq!(made.head_repo, Some(repo("bea/lib")));
    assert_eq!(
        fake.seen()[0].json(),
        json!({ "title": "A better summary", "body": "It is shorter", "head": "bea:propose/acta", "base": "main", "maintainer_can_modify": false })
    );
}

#[test]
fn when_a_proposal_cannot_be_opened() {
    let fake = FakeGitHub::start();
    let line = format!("POST {PULLS}");
    let github = fake.signed_in(COMMUNITY);
    for (message, expected) in [
        (
            "A pull request already exists for bea:propose/acta.",
            ForgeError::AlreadyExists,
        ),
        (
            "No commits between main and bea:propose/acta",
            ForgeError::NothingToPropose,
        ),
    ] {
        fake.forget(&line).on(&line, Reply::json(422, json!({ "message": "Validation Failed", "errors": [{ "resource": "PullRequest", "code": "custom", "message": message }] })));
        assert_eq!(github.propose(&repo("acme/lib"), &new()), Err(expected));
    }
    let asked = fake.seen().len();
    for bad in ["", "a b", "x..y", "refs heads"] {
        assert_eq!(
            github.propose(
                &repo("acme/lib"),
                &NewProposal {
                    branch: bad.into(),
                    ..new()
                }
            ),
            Err(ForgeError::Invalid("branch"))
        );
    }
    assert_eq!(
        github.propose(
            &repo("acme/lib"),
            &NewProposal {
                title: " \n ".into(),
                ..new()
            }
        ),
        Err(ForgeError::Invalid("title"))
    );
    assert_eq!(
        github.propose(
            &repo("acme/lib"),
            &NewProposal {
                message: "x".repeat(70_000),
                ..new()
            }
        ),
        Err(ForgeError::TooBig)
    );
    assert_eq!(fake.seen().len(), asked);
}

#[test]
fn the_proposals_that_wait_and_the_last_ones_decided() {
    let fake = FakeGitHub::start();
    let closed = |number, merged: Value| {
        with(
            pull(number),
            json!({ "state": "closed", "closed_at": "2026-12-22T11:00:00Z", "merged_at": merged }),
        )
    };
    let mut orphan = pull(12);
    orphan["head"]["repo"] = Value::Null;
    orphan["user"] = Value::Null;
    orphan["body"] = Value::Null;
    fake.on(
        &format!("GET {PULLS}?state=open&sort=created&direction=desc&per_page=50"),
        Reply::json(200, json!([pull(13)])).header(
            "link",
            &format!("<{}>; rel=\"next\"", fake.url("/api/next")),
        ),
    )
    .on("GET /api/next", Reply::json(200, json!([orphan])))
    .on(
        &format!("GET {PULLS}?state=closed&sort=updated&direction=desc&per_page=30"),
        Reply::json(
            200,
            json!([
                closed(11, json!("2026-12-22T11:00:00Z")),
                closed(10, Value::Null)
            ]),
        ),
    );
    let list = fake.client().proposals(&repo("acme/lib")).unwrap();
    let short: Vec<_> = list
        .iter()
        .map(|p| (p.number, p.state, p.author.as_str()))
        .collect();
    assert_eq!(
        short,
        [
            (13, ProposalState::InReview, "bea"),
            (12, ProposalState::InReview, "ghost"),
            (11, ProposalState::Accepted, "bea"),
            (10, ProposalState::Declined, "bea")
        ]
    );
    assert_eq!(
        (list[1].head_repo.clone(), list[1].message.as_str()),
        (None, "")
    );
    assert_eq!(list[2].closed_at, Some(1_797_937_200));
}

#[test]
fn only_the_exact_text_that_was_reviewed_gets_in() {
    let fake = FakeGitHub::start();
    let line = format!("PUT {PULLS}/12/merge");
    let github = fake.signed_in(COMMUNITY);
    fake.on(&line, Reply::json(200, json!({ "sha": sha('d'), "merged": true, "message": "Pull Request successfully merged" })));
    assert_eq!(
        github.accept(&repo("acme/lib"), 12, &sha('a')).unwrap(),
        sha('d')
    );
    assert_eq!(
        fake.seen()[0].json(),
        json!({ "sha": sha('a'), "merge_method": "squash" })
    );

    fake.forget(&line).on(
        &line,
        Reply::no(
            409,
            "Head branch was modified. Review and try the merge again.",
        ),
    );
    assert_eq!(
        github.accept(&repo("acme/lib"), 12, &sha('a')),
        Err(ForgeError::ChangedMeanwhile)
    );
    fake.forget(&line)
        .on(&line, Reply::no(405, "Pull Request is not mergeable"));
    let Err(ForgeError::CannotAccept(reason)) = github.accept(&repo("acme/lib"), 12, &sha('a'))
    else {
        panic!("accepted")
    };
    assert_eq!(reason.as_str(), "Pull Request is not mergeable");
    fake.forget(&line)
        .on(&line, Reply::no(403, "Must have write access"));
    assert_eq!(
        github.accept(&repo("acme/lib"), 12, &sha('a')),
        Err(ForgeError::NoAccess)
    );
    for strange in [
        json!({ "sha": sha('d'), "merged": false }),
        json!({ "sha": "x", "merged": true }),
        json!({}),
    ] {
        fake.forget(&line).on(&line, Reply::json(200, strange));
        assert!(matches!(
            github.accept(&repo("acme/lib"), 12, &sha('a')),
            Err(ForgeError::BadAnswer(_))
        ));
    }
    // Without the commit that was reviewed, it is not even asked.
    let asked = fake.seen().len();
    for bad in ["", "main", "aaaa"] {
        assert_eq!(
            github.accept(&repo("acme/lib"), 12, bad),
            Err(ForgeError::Invalid("commit"))
        );
    }
    assert_eq!(
        fake.client().accept(&repo("acme/lib"), 12, &sha('a')),
        Err(ForgeError::NotSignedIn)
    );
    assert_eq!(fake.seen().len(), asked);
}

#[test]
fn declining_with_a_message_or_without_it() {
    let fake = FakeGitHub::start();
    let closed = with(
        pull(12),
        json!({ "state": "closed", "closed_at": "2026-12-22T11:00:00Z" }),
    );
    fake.on(&format!("GET {PULLS}/12"), Reply::json(200, pull(12)))
        .on(
            &format!("PATCH {PULLS}/12"),
            Reply::json(200, closed.clone()),
        )
        .on(
            "POST /api/repos/acme/lib/issues/12/comments",
            Reply::json(201, json!({ "id": 1 })),
        );
    let github = fake.signed_in(COMMUNITY);
    assert_eq!(
        github
            .decline(
                &repo("acme/lib"),
                12,
                Some(" Thanks, but it repeats another one ")
            )
            .unwrap()
            .state,
        ProposalState::Declined
    );
    let seen = fake.seen();
    assert_eq!(
        seen[1].json(),
        json!({ "body": "Thanks, but it repeats another one" })
    );
    assert_eq!(seen[2].json(), json!({ "state": "closed" }));

    github.decline(&repo("acme/lib"), 12, Some("  ")).unwrap();
    github.decline(&repo("acme/lib"), 12, None).unwrap();
    assert_eq!(
        fake.seen()
            .iter()
            .filter(|s| s.target.ends_with("/comments"))
            .count(),
        1
    );

    // Somebody decided first: its author does not get a second message.
    fake.forget(&format!("GET {PULLS}/12"))
        .on(&format!("GET {PULLS}/12"), Reply::json(200, closed));
    assert_eq!(
        github.decline(&repo("acme/lib"), 12, Some("No")),
        Err(ForgeError::ChangedMeanwhile)
    );
    assert_eq!(
        fake.seen()
            .iter()
            .filter(|s| s.target.ends_with("/comments"))
            .count(),
        1
    );
}

#[test]
fn a_proposal_that_makes_no_sense() {
    let fake = FakeGitHub::start();
    let line = format!("GET {PULLS}/12");
    let mut short_commit = pull(12);
    short_commit["head"]["sha"] = json!("abc");
    for bad in [
        short_commit,
        with(pull(12), json!({ "state": "strange" })),
        with(pull(12), json!({ "created_at": "today" })),
        with(pull(12), json!({ "number": -4 })),
    ] {
        fake.forget(&line).on(&line, Reply::json(200, bad));
        assert!(matches!(
            fake.client().proposal(&repo("acme/lib"), 12),
            Err(ForgeError::BadAnswer(_))
        ));
    }
}

#[test]
fn it_says_whether_it_can_be_joined() {
    let fake = FakeGitHub::start();
    let line = format!("GET {PULLS}/12");
    let fits = |said: Value| {
        let one = with(pull(12), json!({ "mergeable": said }));
        fake.forget(&line).on(&line, Reply::json(200, one));
        let there = fake.client().proposal(&repo("acme/lib"), 12);
        there.unwrap().fits
    };
    assert_eq!(fits(json!(true)), Some(true));
    assert_eq!(fits(json!(false)), Some(false));
    // GitHub works it out after the first question.
    assert_eq!(fits(Value::Null), None);
}
