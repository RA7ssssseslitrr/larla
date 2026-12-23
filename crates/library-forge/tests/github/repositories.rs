use library_forge::testing::{FakeGitHub, Reply};
use library_forge::{ForgeError, NewRepository, Role, Visibility};
use serde_json::{Value, json};

use crate::{COMMUNITY, TEAMS, repo, repo_json, with};

const LIB: &str = "GET /api/repos/acme/lib";

fn new(visibility: Visibility, organization: Option<&str>) -> NewRepository {
    NewRepository {
        name: "lib".into(),
        description: "One\nline".into(),
        visibility,
        organization: organization.map(str::to_owned),
    }
}

#[test]
fn what_a_repository_is_like() {
    let fake = FakeGitHub::start();
    fake.on(
        LIB,
        Reply::json(
            200,
            with(
                repo_json("Acme/lib"),
                json!({ "owner": { "login": "Acme", "type": "Organization" } }),
            ),
        ),
    );
    let lib = fake.signed_in(TEAMS).repository(&repo("acme/lib")).unwrap();
    assert_eq!(lib.name.to_string(), "Acme/lib");
    assert_eq!(
        (lib.visibility, lib.role, lib.of_organization),
        (Visibility::Public, Some(Role::Admin), true)
    );
    assert_eq!(
        (
            lib.default_branch.as_str(),
            lib.size_kb,
            lib.license.as_deref()
        ),
        ("main", 108, Some("MIT"))
    );
    assert!(!lib.archived && !lib.is_copy);
}

#[test]
fn a_repository_is_told_apart_by_its_number_and_by_who_sees_it() {
    let fake = FakeGitHub::start();
    let look = |changes: Value| {
        let answer = with(repo_json("acme/lib"), changes);
        fake.forget(LIB).on(LIB, Reply::json(200, answer));
        let lib = fake.signed_in(TEAMS).repository(&repo("acme/lib")).unwrap();
        (lib.id, lib.internal, lib.visibility)
    };
    let company = json!({ "id": 7, "private": true, "visibility": "internal" });
    assert_eq!(look(company), (Some(7), true, Visibility::Private));
    let private = json!({ "id": 8, "private": true, "visibility": "private" });
    assert_eq!(look(private), (Some(8), false, Visibility::Private));
    // An answer without it is still an answer.
    assert_eq!(look(json!({ "id": null })).0, None);
}

#[test]
fn with_any_doubt_a_repository_is_private() {
    let fake = FakeGitHub::start();
    for (changes, expected) in [
        (
            json!({ "private": false, "visibility": "public" }),
            Visibility::Public,
        ),
        (
            json!({ "private": false, "visibility": null }),
            Visibility::Public,
        ),
        (
            json!({ "private": true, "visibility": "private" }),
            Visibility::Private,
        ),
        (
            json!({ "private": true, "visibility": "public" }),
            Visibility::Private,
        ),
        (
            json!({ "private": false, "visibility": "internal" }),
            Visibility::Private,
        ),
        (
            json!({ "private": null, "visibility": "public" }),
            Visibility::Private,
        ),
    ] {
        fake.forget(LIB).on(
            LIB,
            Reply::json(200, with(repo_json("acme/lib"), changes.clone())),
        );
        assert_eq!(
            fake.client()
                .repository(&repo("acme/lib"))
                .unwrap()
                .visibility,
            expected,
            "{changes}"
        );
    }
}

#[test]
fn the_role_of_this_person() {
    let fake = FakeGitHub::start();
    let p = |admin, maintain, push, triage, pull| json!({ "admin": admin, "maintain": maintain, "push": push, "triage": triage, "pull": pull });
    for (permissions, expected) in [
        (p(true, true, true, true, true), Some(Role::Admin)),
        (p(false, true, true, true, true), Some(Role::Write)),
        (p(false, false, true, true, true), Some(Role::Write)),
        (p(false, false, false, true, true), Some(Role::Read)),
        (p(false, false, false, false, true), Some(Role::Read)),
        (Value::Null, None),
    ] {
        fake.forget(LIB).on(
            LIB,
            Reply::json(
                200,
                with(repo_json("acme/lib"), json!({ "permissions": permissions })),
            ),
        );
        assert_eq!(
            fake.client().repository(&repo("acme/lib")).unwrap().role,
            expected
        );
    }
}

#[test]
fn a_repository_that_changed_its_name_is_followed_inside_github() {
    let fake = FakeGitHub::start();
    fake.on(
        "GET /api/repos/old/lib",
        Reply::no(301, "Moved Permanently").header("location", &fake.url("/api/repositories/7")),
    )
    .on(
        "GET /api/repositories/7",
        Reply::json(200, repo_json("acme/lib")),
    );
    assert_eq!(
        fake.signed_in(TEAMS)
            .repository(&repo("old/lib"))
            .unwrap()
            .name,
        repo("acme/lib")
    );
}

#[test]
fn creating_a_repository_always_says_who_can_see_it() {
    let fake = FakeGitHub::start();
    let private = json!({ "private": true, "visibility": "private" });
    fake.on(
        "POST /api/user/repos",
        Reply::json(201, with(repo_json("ana/lib"), private.clone())),
    )
    .on(
        "POST /api/orgs/Acme/repos",
        Reply::json(201, repo_json("Acme/lib")),
    );
    let github = fake.signed_in(TEAMS);
    let made = github
        .create_repository(&new(Visibility::Private, None))
        .unwrap();
    assert_eq!(
        (made.name.to_string().as_str(), made.visibility),
        ("ana/lib", Visibility::Private)
    );
    github
        .create_repository(&new(Visibility::Public, Some("Acme")))
        .unwrap();
    let seen = fake.seen();
    assert_eq!(
        seen[0].json(),
        json!({ "name": "lib", "description": "One line", "private": true, "auto_init": false })
    );
    assert_eq!(seen[1].json()["private"], json!(false));

    // It was asked to be private and it is not: nothing must be sent there.
    fake.forget("POST /api/user/repos").on(
        "POST /api/user/repos",
        Reply::json(201, repo_json("ana/lib")),
    );
    assert!(matches!(
        github.create_repository(&new(Visibility::Private, None)),
        Err(ForgeError::BadAnswer(_))
    ));
}

#[test]
fn a_description_is_changed_only_if_it_is_still_the_one_of_the_library() {
    let fake = FakeGitHub::start();
    let (look, change) = ("GET /api/repos/ana/lib", "PATCH /api/repos/ana/lib");
    let says = |description: &str, admin: bool| {
        let mut repo = repo_json("ana/lib");
        repo["description"] = description.into();
        repo["permissions"] = json!({ "admin": admin, "push": true, "pull": true });
        fake.forget(look).on(look, Reply::json(200, repo));
    };
    fake.on(change, Reply::json(200, repo_json("ana/lib")));
    let github = fake.signed_in(TEAMS);
    let lib = repo("ana/lib");
    let follow = || github.change_description(&lib, "Old\nlines ", "New");

    says("Old lines", true);
    assert_eq!(follow(), Ok(true));
    assert_eq!(
        fake.seen().last().unwrap().json(),
        json!({ "description": "New" })
    );
    says("Old lines", false);
    assert_eq!(follow(), Err(ForgeError::NoAccess));
    says("Written there", true);
    assert_eq!(follow(), Ok(false));
    let changes = fake.lines().iter().filter(|l| *l == change).count();
    assert_eq!(changes, 1);
}

#[test]
fn when_a_repository_cannot_be_created() {
    let fake = FakeGitHub::start();
    let line = "POST /api/user/repos";
    let refusal = |message: &str| {
        Reply::json(
            422,
            json!({ "message": "Repository creation failed.", "errors": [{ "resource": "Repository", "code": "custom", "field": "name", "message": message }] }),
        )
    };
    fake.on(line, refusal("name already exists on this account"));
    let github = fake.signed_in(TEAMS);
    assert_eq!(
        github.create_repository(&new(Visibility::Private, None)),
        Err(ForgeError::AlreadyExists)
    );
    fake.forget(line)
        .on(line, refusal("visibility can't be private"));
    let Err(ForgeError::Refused(reason)) =
        github.create_repository(&new(Visibility::Private, None))
    else {
        panic!("not refused")
    };
    assert_eq!(
        reason.as_str(),
        "Repository creation failed.. visibility can't be private"
    );

    fake.on("POST /api/orgs/acme/repos", Reply::no(403, "Although you appear to have the correct authorization credentials, the `acme` organization has enabled OAuth App access restrictions"));
    assert_eq!(
        github.create_repository(&new(Visibility::Private, Some("acme"))),
        Err(ForgeError::NotApproved)
    );
    fake.on(
        "POST /api/orgs/sso/repos",
        Reply::no(403, "Resource protected by organization SAML enforcement.")
            .header("x-github-sso", "required; url=https://github.com/orgs/sso"),
    );
    assert_eq!(
        github.create_repository(&new(Visibility::Private, Some("sso"))),
        Err(ForgeError::NotApproved)
    );
    fake.on(
        "POST /api/orgs/closed/repos",
        Reply::no(
            403,
            "You need admin access to the organization before adding a repository to it.",
        ),
    );
    assert_eq!(
        github.create_repository(&new(Visibility::Private, Some("closed"))),
        Err(ForgeError::NoAccess)
    );

    // What can be known before asking is not asked.
    let asked = fake.seen().len();
    assert_eq!(
        fake.client()
            .create_repository(&new(Visibility::Public, None)),
        Err(ForgeError::NotSignedIn)
    );
    assert_eq!(
        fake.signed_in(COMMUNITY)
            .create_repository(&new(Visibility::Private, None)),
        Err(ForgeError::LacksPermission)
    );
    let bad = NewRepository {
        name: "../x".into(),
        ..new(Visibility::Private, None)
    };
    assert_eq!(
        github.create_repository(&bad),
        Err(ForgeError::Invalid("repository"))
    );
    assert_eq!(
        github.create_repository(&new(Visibility::Private, Some("a/b"))),
        Err(ForgeError::Invalid("organization"))
    );
    assert_eq!(fake.seen().len(), asked);
}

#[test]
fn what_is_not_there_or_makes_no_sense() {
    let fake = FakeGitHub::start();
    assert_eq!(
        fake.client().repository(&repo("acme/lib")),
        Err(ForgeError::NotFound)
    );
    for changes in [
        json!({ "full_name": "../evil" }),
        json!({ "full_name": 7 }),
        json!({ "default_branch": null }),
        json!({ "default_branch": "a..b" }),
        json!({ "size": -1 }),
        json!({ "permissions": "admin" }),
    ] {
        fake.forget(LIB).on(
            LIB,
            Reply::json(200, with(repo_json("acme/lib"), changes.clone())),
        );
        assert!(
            matches!(
                fake.client().repository(&repo("acme/lib")),
                Err(ForgeError::BadAnswer(_))
            ),
            "{changes}"
        );
    }
}
