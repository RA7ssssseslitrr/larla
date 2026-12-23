use library_forge::testing::{FakeGitHub, Reply};
use library_forge::{Added, ForgeError, Role, Visibility};
use serde_json::{Value, json};

use crate::{COMMUNITY, TEAMS, repo, repo_json, with};

fn organization(name: &str) -> Value {
    let owner = name.split('/').next().unwrap();
    with(
        repo_json(name),
        json!({ "owner": { "login": owner, "type": "Organization" } }),
    )
}

fn invitation(id: u64, login: &str, permission: &str) -> Value {
    json!({
        "id": id, "node_id": "x", "invitee": { "login": login, "id": 2 }, "inviter": { "login": "ana", "id": 1 }, "permissions": permission,
        "created_at": "2026-12-22T10:20:30Z", "expired": false, "url": "https://api.github.com/x",
        "repository": { "full_name": "acme/lib", "private": true, "description": "Prompts" },
    })
}

#[test]
fn the_people_of_a_library_with_what_they_can_really_do() {
    let fake = FakeGitHub::start();
    let person = |login: &str, permissions: Value, role: &str| json!({ "login": login, "id": 1, "type": "User", "permissions": permissions, "role_name": role });
    let read = json!({ "admin": false, "push": false, "pull": true });
    let write =
        json!({ "admin": false, "maintain": false, "push": true, "triage": true, "pull": true });
    let all =
        json!({ "admin": true, "maintain": true, "push": true, "triage": true, "pull": true });
    let first = "/api/repos/ana/lib/collaborators?per_page=100";
    let second = "/api/repositories/7/collaborators?per_page=100&page=2";
    fake.on(
        &format!("GET {first}"),
        Reply::json(
            200,
            json!([
                person("zoe", read.clone(), "read"),
                person("bea", write, "maintain"),
                person("carl", read.clone(), "prompt-editors")
            ]),
        )
        .header("link", &format!("<{}>; rel=\"next\"", fake.url(second))),
    )
    .on(
        &format!("GET {second}"),
        Reply::json(
            200,
            json!([person("Ana", all, "admin"), person("dan", read, "write")]),
        ),
    );
    let people = fake.signed_in(TEAMS).people(&repo("ana/lib")).unwrap();
    let list: Vec<_> = people
        .members
        .iter()
        .map(|p| (p.login.as_str(), p.role, p.is_owner))
        .collect();
    assert_eq!(
        list,
        [
            ("Ana", Role::Admin, true),
            ("bea", Role::Write, false),
            ("dan", Role::Write, false),
            ("carl", Role::Read, false),
            ("zoe", Role::Read, false)
        ]
    );
    assert!(!people.more);
}

#[test]
fn inviting_to_the_library_of_an_organization() {
    let fake = FakeGitHub::start();
    fake.on(
        "GET /api/repos/acme/lib",
        Reply::json(200, organization("acme/lib")),
    )
    .on(
        "PUT /api/repos/acme/lib/collaborators/bea",
        Reply::json(201, invitation(7, "bea", "read")),
    )
    .on(
        "PUT /api/repos/acme/lib/collaborators/carl",
        Reply::bytes(204, ""),
    );
    let github = fake.signed_in(TEAMS);
    let Added::Invited(sent) = github
        .add_person(&repo("acme/lib"), "bea", Role::Read)
        .unwrap()
    else {
        panic!("not invited")
    };
    assert_eq!(
        (sent.id, sent.login.as_str(), sent.role, sent.sent_at),
        (7, "bea", Role::Read, 1_797_934_830)
    );
    assert_eq!(
        github
            .add_person(&repo("acme/lib"), "carl", Role::Admin)
            .unwrap(),
        Added::Member
    );
    let sent: Vec<Value> = fake
        .seen()
        .iter()
        .filter(|s| s.method == "PUT")
        .map(|s| s.json())
        .collect();
    assert_eq!(
        sent,
        [
            json!({ "permission": "pull" }),
            json!({ "permission": "admin" })
        ]
    );
}

#[test]
fn a_personal_account_never_pretends_that_somebody_only_reads() {
    let fake = FakeGitHub::start();
    fake.on(
        "GET /api/repos/ana/lib",
        Reply::json(200, repo_json("ana/lib")),
    )
    .on(
        "PUT /api/repos/ana/lib/collaborators/bea",
        Reply::json(201, invitation(7, "bea", "write")),
    );
    let github = fake.signed_in(TEAMS);
    assert_eq!(
        github.add_person(&repo("ana/lib"), "bea", Role::Read),
        Err(ForgeError::RoleNeedsOrganization)
    );
    assert_eq!(
        github.add_person(&repo("ana/lib"), "bea", Role::Admin),
        Err(ForgeError::RoleNeedsOrganization)
    );
    assert_eq!(
        github.change_role(&repo("ana/lib"), "bea", Role::Read),
        Err(ForgeError::RoleNeedsOrganization)
    );
    assert!(
        fake.seen().iter().all(|s| s.method == "GET"),
        "nothing was changed"
    );
    assert!(matches!(
        github.add_person(&repo("ana/lib"), "bea", Role::Write),
        Ok(Added::Invited(_))
    ));
}

#[test]
fn changing_a_role_never_invites() {
    let fake = FakeGitHub::start();
    let place = "/api/repos/acme/lib/collaborators";
    fake.on(
        "GET /api/repos/acme/lib",
        Reply::json(200, organization("acme/lib")),
    )
    .on(&format!("GET {place}/bea"), Reply::bytes(204, ""))
    .on(&format!("PUT {place}/bea"), Reply::bytes(204, ""))
    .on(&format!("DELETE {place}/bea"), Reply::bytes(204, ""));
    let github = fake.signed_in(TEAMS);
    github
        .change_role(&repo("acme/lib"), "bea", Role::Write)
        .unwrap();
    assert_eq!(
        github.change_role(&repo("acme/lib"), "stranger", Role::Write),
        Err(ForgeError::NotFound)
    );
    github.remove_person(&repo("acme/lib"), "bea").unwrap();
    let changes: Vec<String> = fake
        .lines()
        .into_iter()
        .filter(|l| !l.starts_with("GET"))
        .collect();
    assert_eq!(
        changes,
        [format!("PUT {place}/bea"), format!("DELETE {place}/bea")]
    );
}

#[test]
fn a_name_that_is_not_one_is_never_sent() {
    let fake = FakeGitHub::start();
    let github = fake.signed_in(TEAMS);
    for bad in [
        "",
        "../../user",
        "bea?x=1",
        "bea/permission",
        "ana@mail.example",
        "é",
    ] {
        assert_eq!(
            github.add_person(&repo("acme/lib"), bad, Role::Write),
            Err(ForgeError::Invalid("login")),
            "{bad}"
        );
        assert_eq!(
            github.remove_person(&repo("acme/lib"), bad),
            Err(ForgeError::Invalid("login")),
            "{bad}"
        );
        assert_eq!(
            github.change_role(&repo("acme/lib"), bad, Role::Write),
            Err(ForgeError::Invalid("login")),
            "{bad}"
        );
    }
    assert!(fake.seen().is_empty());
}

#[test]
fn invitations_that_were_sent() {
    let fake = FakeGitHub::start();
    let mut by_mail = invitation(9, "x", "write");
    by_mail["invitee"] = Value::Null;
    fake.on(
        "GET /api/repos/acme/lib/invitations?per_page=100",
        Reply::json(200, json!([invitation(7, "bea", "maintain"), by_mail])),
    )
    .on(
        "DELETE /api/repos/acme/lib/invitations/7",
        Reply::bytes(204, ""),
    );
    let github = fake.signed_in(TEAMS);
    let sent = github.invitations(&repo("acme/lib")).unwrap();
    assert_eq!(
        sent.iter()
            .map(|i| (i.id, i.login.as_str(), i.role))
            .collect::<Vec<_>>(),
        [(7, "bea", Role::Write), (9, "", Role::Write)]
    );
    github.cancel_invitation(&repo("acme/lib"), 7).unwrap();
    assert_eq!(
        github.cancel_invitation(&repo("acme/lib"), 8),
        Err(ForgeError::NotFound)
    );
}

#[test]
fn invitations_for_me() {
    let fake = FakeGitHub::start();
    let mut strange = invitation(8, "me", "read");
    strange["repository"]["full_name"] = json!("../../evil");
    fake.on(
        "GET /api/user/repository_invitations?per_page=100",
        Reply::json(200, json!([invitation(7, "me", "read"), strange])),
    )
    .on(
        "PATCH /api/user/repository_invitations/7",
        Reply::bytes(204, ""),
    )
    .on(
        "DELETE /api/user/repository_invitations/7",
        Reply::bytes(204, ""),
    );
    let github = fake.signed_in(TEAMS);
    let mine = github.my_invitations().unwrap();
    assert_eq!(mine.len(), 1);
    assert_eq!(
        (
            mine[0].id,
            mine[0].from.as_str(),
            mine[0].repo.to_string().as_str()
        ),
        (7, "ana", "acme/lib")
    );
    assert_eq!(
        (
            mine[0].role,
            mine[0].visibility,
            mine[0].description.as_str()
        ),
        (Role::Read, Visibility::Private, "Prompts")
    );
    github.accept_invitation(7).unwrap();
    github.decline_invitation(7).unwrap();
    assert_eq!(github.accept_invitation(99), Err(ForgeError::NotFound));
    assert_eq!(
        fake.signed_in(COMMUNITY).my_invitations(),
        Err(ForgeError::LacksPermission)
    );
}
