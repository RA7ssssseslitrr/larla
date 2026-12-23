//! A shared library that is here and does not open any more: what each person reads, the same in every place, and what
//! stays of theirs.

use app_shared::*;
use library_core::ItemKind;
use library_forge::testing::Reply;
use serde_json::{Value, json};

use crate::safe_out::session::{ASK, until, with_a_code};
use crate::team::{TEAM, repo_json, sync};
use crate::{Person, World};

const LIBRARY: &str = "GET /api/repos/acme/team";
const PROPOSALS: &str = "GET /api/repos/acme/team/pulls*";
const INVITED: &str = "GET /api/user/repository_invitations?per_page=100";

type Told = (ErrorCode, Option<String>);

fn told(e: ApiError) -> Told {
    (e.code, e.field)
}

fn reads(code: ErrorCode, field: &str) -> Told {
    (code, Some(field.to_owned()))
}

fn try_sync(person: &Person, library: &str) -> ApiResult<SyncReport> {
    person.ask(SyncLibrary {
        library: library.into(),
        decisions: Vec::new(),
        allow: Vec::new(),
        accept: None,
    })
}

/// What each place of the program says of a library: updating it, its people, its proposals and one of them.
fn every_place(person: &Person, library: &str) -> [Told; 4] {
    let library = library.to_owned();
    [
        told(try_sync(person, &library).unwrap_err()),
        told(
            person
                .ask(ListPeople {
                    library: library.clone(),
                })
                .unwrap_err(),
        ),
        told(
            person
                .ask(ListProposals {
                    library: library.clone(),
                })
                .unwrap_err(),
        ),
        told(person.ask(GetProposal { library, number: 7 }).unwrap_err()),
    ]
}

fn why(state: SyncState) -> Told {
    match state {
        SyncState::Failed { error } => told(error),
        other => panic!("{other:?}"),
    }
}

impl World {
    fn library_is_not_there(&self) {
        self.github.forget(LIBRARY);
    }

    fn invites(&self, login: &str, private: bool) {
        self.invites_to(TEAM, login, private);
    }

    fn invites_to(&self, name: &str, login: &str, private: bool) {
        let invitation = json!({
            "id": 7, "repository": repo_json(name, private, Role::Write), "invitee": { "login": login, "id": 3 },
            "inviter": { "login": "acme", "id": 1 }, "permissions": "write", "created_at": "2026-12-22T10:20:30Z",
            "expired": false,
        });
        self.github
            .forget(INVITED)
            .on(INVITED, Reply::json(200, json!([invitation])))
            .on(
                "PATCH /api/user/repository_invitations/7",
                Reply::bytes(204, ""),
            );
    }
}

fn accept(person: &Person) -> LibraryInfo {
    let order = AnswerInvitation {
        id: 7,
        accept: true,
    };
    person.ask(order).unwrap().unwrap()
}

#[test]
fn whoever_is_taken_out_reads_the_same_everywhere_and_can_be_invited_again() {
    let world = World::new();
    let (_ana, mut ben, _, his) = world.team();
    ben.save(&his, ItemKind::Prompt, "Of Ben", "Not sent yet.");
    let before = ben.library(&his);
    assert_eq!((before.unsent, before.shut), (1, false));

    world.library_is_not_there();
    let shut = reads(ErrorCode::NoAccess, "shut");
    assert_eq!(every_place(&ben, &his), [(); 4].map(|()| shut.clone()));
    // What failed does not hide that something of his is only here, also after opening the program again.
    for opened_again in [false, true] {
        if opened_again {
            world.again(&mut ben);
        }
        let now = ben.library(&his);
        assert_eq!((now.unsent, now.shut), (1, true), "{opened_again}");
        assert_eq!(why(now.sync), shut, "{opened_again}");
    }

    world.answers(TEAM, true, Role::Write);
    world.invites("ben", true);
    let back = accept(&ben);
    assert_eq!(
        (back.id.as_str(), back.unsent, back.shut),
        (&*his, 0, false)
    );
    assert!(matches!(back.sync, SyncState::UpToDate { at: Some(_) }));
    assert!(ben.titles(&his).contains(&"Of Ben".to_owned()));
}

#[test]
fn a_reader_who_is_invited_to_write_can_do_it_at_once() {
    let world = World::new();
    let (ana, bea) = (world.person(), world.person());
    world.shared_by(&ana, false);
    world.sign_in(&bea, "bea", "repo, read:org");
    world.answers(TEAM, false, Role::Read);
    let hers = bea.ask(JoinLibrary {
        url: format!("https://github.com/{TEAM}"),
        site_is_known: false,
    });
    let hers = hers.unwrap();
    assert!(!hers.can_edit);
    world.answers(TEAM, false, Role::Write);
    world.invites("bea", false);
    let now = accept(&bea);
    assert_eq!((now.id, now.can_edit), (hers.id, true));
}

#[test]
fn an_invitation_to_a_library_that_changed_its_name_does_not_bring_it_twice() {
    let world = World::new();
    let (_ana, ben, _, his) = world.team();
    let now = "acme/team-of-today";
    let there = |name: &str| world.site.path().join(name);
    std::fs::rename(there(TEAM), there(now)).unwrap();
    world.answers(now, true, Role::Write);
    // GitHub takes the old address to the new one.
    let said = Reply::json(200, repo_json(now, true, Role::Write));
    world.github.forget(LIBRARY).on(LIBRARY, said);
    world.invites_to(now, "ben", true);
    let back = accept(&ben);
    assert_eq!(back.id, his);
    assert_eq!(back.remote.unwrap().repo, "team-of-today");
    let shared = |l: &LibraryInfo| l.kind == LibraryKind::Shared;
    let all = ben.ask(ListLibraries {}).unwrap();
    assert_eq!(all.into_iter().filter(shared).count(), 1);
}

#[test]
fn an_invitation_that_was_taken_back_says_so() {
    let world = World::new();
    let ben = world.person();
    world.sign_in(&ben, "ben", "repo, read:org");
    world
        .github
        .forget(INVITED)
        .on(INVITED, Reply::json(200, json!([])));
    for accept in [true, false] {
        let e = ben.ask(AnswerInvitation { id: 7, accept }).unwrap_err();
        assert_eq!(told(e), reads(ErrorCode::NotFound, "invitation"));
    }
}

#[test]
fn who_does_not_manage_it_any_more_is_still_in_it() {
    let world = World::new();
    let (_ana, ben, _, his) = world.team();
    let invite = Invite {
        library: his.clone(),
        login: "bea".into(),
        role: Role::Write,
    };
    let e = ben.ask(invite).unwrap_err();
    assert_eq!(told(e), (ErrorCode::NotAllowed, None));
    assert!(!ben.library(&his).shut);
}

#[test]
fn what_another_account_could_not_open_is_not_said_to_be_deleted() {
    let world = World::new();
    let ana = world.person();
    let ours = world.shared_by(&ana, true);
    ana.ask(SignOut {}).unwrap();
    world.sign_in(&ana, "bea", "repo, read:org");
    world.library_is_not_there();
    let refused = every_place(&ana, &ours);
    assert_eq!(refused[0], reads(ErrorCode::NoAccess, "shut"));
    ana.ask(SignOut {}).unwrap();
    world.sign_in(&ana, "acme", "repo, read:org");
    let now = ana.library(&ours);
    assert!(matches!(now.sync, SyncState::UpToDate { .. }), "{now:?}");
    // It is not known either that it is still there.
    assert!(now.shut);
    assert_eq!(
        every_place(&ana, &ours)[0],
        reads(ErrorCode::NotFound, "library")
    );
    let now = ana.library(&ours);
    assert_eq!(why(now.sync), reads(ErrorCode::NotFound, "library"));
}

#[test]
fn the_owner_of_a_library_that_was_deleted_is_not_sent_to_ask_for_an_invitation() {
    let world = World::new();
    let ana = world.person();
    let ours = world.shared_by(&ana, true);
    world.library_is_not_there();
    let deleted = reads(ErrorCode::NotFound, "library");
    assert_eq!(every_place(&ana, &ours), [(); 4].map(|()| deleted.clone()));
    assert!(ana.library(&ours).shut);
    // The way out that the sentence gives.
    let alone = ana.ask(StopSharing {
        library: ours.clone(),
    });
    let alone = alone.unwrap();
    assert_eq!((alone.sync, alone.shut), (SyncState::LocalOnly, false));
}

#[test]
fn a_proposal_that_is_not_there_does_not_close_the_door() {
    let world = World::new();
    let ana = world.person();
    let ours = world.shared_by(&ana, true);
    let missing = ana.ask(GetProposal {
        library: ours.clone(),
        number: 7,
    });
    assert_eq!(told(missing.unwrap_err()), (ErrorCode::NotFound, None));
    assert!(!ana.library(&ours).shut);
}

#[test]
fn a_failure_of_a_moment_does_not_hide_what_can_no_longer_be_sent() {
    let world = World::new();
    let (_ana, ben, _, his) = world.team();
    ben.save(&his, ItemKind::Prompt, "Of Ben", "Not sent yet.");
    world.answers(TEAM, true, Role::Read);
    sync(&ben, &his, vec![]);
    world.github.forget(LIBRARY).on(LIBRARY, Reply::hang_up());
    let (code, _) = told(try_sync(&ben, &his).unwrap_err());
    assert_eq!(code, ErrorCode::NoConnection);
    let now = ben.library(&his);
    assert_eq!((now.can_edit, now.unsent, now.shut), (false, 1, false));

    // Nor does another try, while it lasts.
    let slow = Reply::hang_up().slow(std::time::Duration::from_millis(1_200));
    world.github.forget(LIBRARY).on(LIBRARY, slow);
    let asked = world.github.lines().len();
    std::thread::scope(|s| {
        let trying = s.spawn(|| try_sync(&ben, &his));
        until(|| world.github.lines().len() > asked);
        let now = ben.library(&his);
        assert_eq!((now.sync, now.unsent), (SyncState::Syncing, 1));
        trying.join().unwrap().unwrap_err();
    });
}

#[test]
fn a_session_that_ended_is_told_and_is_not_used_again() {
    let world = World::new();
    let (_ana, ben, _, his) = world.team();
    let expired = |person: &Person| person.ask(GetAccount {}).unwrap().unwrap().expired;
    assert!(!expired(&ben));
    let refused = Reply::no(401, "Bad credentials");
    world.github.forget(LIBRARY).on(LIBRARY, refused);
    ben.desk.changed.lock().unwrap().clear();
    let again = (ErrorCode::SignInAgain, None);
    assert_eq!(told(try_sync(&ben, &his).unwrap_err()), again);
    assert!(expired(&ben));
    assert!(ben.desk.changed.lock().unwrap().contains(&Changed::Account));

    // Now GitHub answers as to a visitor: it does not show it. It is still the session that is missing.
    world.library_is_not_there();
    let asked = world.github.seen().len();
    assert_eq!(every_place(&ben, &his), [(); 4].map(|()| again.clone()));
    let with_it = |seen: &library_forge::testing::Seen| seen.header("authorization").is_some();
    assert!(!world.github.seen()[asked..].iter().any(with_it));
    assert!(!ben.library(&his).shut);

    world.sign_in(&ben, "ben", "repo, read:org");
    assert!(!expired(&ben));
    let now = ben.library(&his).sync;
    assert!(
        matches!(now, SyncState::UpToDate { .. }),
        "the failure was of the other session: {now:?}"
    );
}

#[test]
fn what_is_public_goes_on_arriving_without_the_session() {
    let world = World::new();
    let (ana, bea) = (world.person(), world.person());
    let ours = world.shared_by(&ana, false);
    world.sign_in(&bea, "bea", "public_repo");
    world.answers(TEAM, false, Role::Read);
    let hers = bea.ask(JoinLibrary {
        url: format!("https://github.com/{TEAM}"),
        site_is_known: false,
    });
    let hers = hers.unwrap().id;
    world.answers(TEAM, false, Role::Admin);
    ana.save(&ours, ItemKind::Prompt, "Of today", "New.");
    sync(&ana, &ours, vec![]);

    let mut to_a_visitor = repo_json(TEAM, false, Role::Read);
    to_a_visitor["permissions"] = Value::Null;
    world
        .github
        .forget(LIBRARY)
        .on(LIBRARY, Reply::no(401, "Bad credentials"))
        .on(LIBRARY, Reply::json(200, to_a_visitor));
    sync(&bea, &hers, vec![]);
    assert!(bea.titles(&hers).contains(&"Of today".to_owned()));
    // Its proposals too.
    world
        .github
        .forget(PROPOSALS)
        .on(PROPOSALS, Reply::json(200, json!([])));
    assert_eq!(bea.ask(ListProposals { library: hers }).unwrap(), []);
    assert!(bea.ask(GetAccount {}).unwrap().unwrap().expired);
}

#[test]
fn a_session_that_is_only_for_proposing_is_told_what_it_lacks() {
    let world = World::new();
    let (_ana, ben, _, his) = world.team();
    world.sign_in(&ben, "ben", "public_repo");
    world.library_is_not_there();
    let lacks = reads(ErrorCode::NoAccess, "permission");
    assert_eq!(told(try_sync(&ben, &his).unwrap_err()), lacks);
    assert!(!ben.library(&his).shut, "nobody knows that yet");
}

#[test]
fn who_can_only_read_now_is_not_sent_to_ask_for_an_invitation() {
    let world = World::new();
    let (_ana, ben, _, his) = world.team();
    world.answers(TEAM, true, Role::Read);
    let people = ben.ask(ListPeople {
        library: his.clone(),
    });
    assert_eq!(
        told(people.unwrap_err()),
        (ErrorCode::ReadOnlyLibrary, None)
    );
    assert!(!ben.library(&his).can_edit);
}

#[test]
fn a_session_that_cannot_be_renewed_now_closes_no_door() {
    let world = World::new();
    let ana = world.person();
    let ours = world.shared_by(&ana, true);
    // For GitHub it is still the past, so for the program the session has already to be renewed.
    world.github.clock.advance(-200_000_000);
    with_a_code(&world, &ana);
    let to_renew = json!({
        "access_token": "ghu_made_up", "token_type": "bearer", "scope": "repo, read:org", "expires_in": 1,
        "refresh_token": "ghr_made_up", "refresh_token_expires_in": 10_000,
    });
    let github = &world.github;
    github.forget(ASK).on(ASK, Reply::json(200, to_renew));
    ana.ask(SignInPoll {}).unwrap();
    github.forget(ASK).on(ASK, Reply::hang_up());
    // To a visitor, GitHub does not show it.
    world.library_is_not_there();
    for (code, _) in every_place(&ana, &ours) {
        assert_eq!(code, ErrorCode::NoConnection);
    }
    assert!(!ana.library(&ours).shut);
    assert!(!ana.ask(GetAccount {}).unwrap().unwrap().expired);
}

#[test]
fn a_permission_that_was_taken_away_is_given_back_by_entering_again() {
    let world = World::new();
    let ana = world.person();
    let ours = world.shared_by(&ana, true);
    let line = "GET /api/repos/acme/team/collaborators*";
    let lacks = Reply::no(403, "Forbidden")
        .header("x-oauth-scopes", "read:org")
        .header("x-accepted-oauth-scopes", "repo");
    world.github.forget(line).on(line, lacks);
    let people = ListPeople {
        library: ours.clone(),
    };
    let e = ana.ask(people).unwrap_err();
    assert_eq!(told(e), (ErrorCode::SignInAgain, None));
    // The page of the account offers it only then.
    assert!(ana.ask(GetAccount {}).unwrap().unwrap().expired);

    // To the library itself, GitHub answers that it is not there: it was not deleted.
    world.sign_in(&ana, "ana", "repo, read:org");
    let hidden = Reply::no(404, "Not Found")
        .header("x-oauth-scopes", "read:org")
        .header("x-accepted-oauth-scopes", "repo");
    world.github.forget(LIBRARY).on(LIBRARY, hidden);
    for (code, _) in every_place(&ana, &ours) {
        assert_eq!(code, ErrorCode::SignInAgain);
    }
    assert!(!ana.library(&ours).shut);
}

/// Another program broke a text: the good one stays, nothing is sent, and what the person wrote is only in the folder.
#[test]
fn what_is_only_in_the_folder_is_known_before_removing_the_library() {
    let world = World::new();
    let (_ana, ben, _, his) = world.team();
    let item = ben
        .save(&his, ItemKind::Prompt, "Of Ben", "Sent.")
        .card
        .item;
    try_sync(&ben, &his).unwrap();
    assert_eq!((ben.library(&his).unsent, ben.library(&his).apart), (0, 0));

    let folder = ben.dir.path().join("data/libraries").join(&his);
    let broken = "---\ntype: prompt\ntitle: Of Ben: again\n---\n\nthree hours of work\n";
    std::fs::write(folder.join("prompts/of-ben.en.md"), broken).unwrap();
    ben.service.notice_changes();
    let only_there = || {
        let now = ben.library(&his);
        let up_to_date = matches!(now.sync, SyncState::UpToDate { .. });
        (up_to_date, now.unsent, now.apart)
    };
    assert_eq!(only_there(), (true, 0, 1));
    assert_eq!(try_sync(&ben, &his).unwrap().sent, 0);
    assert_eq!(only_there(), (true, 0, 1));
    // Saved in the program, that one is put beside.
    ben.rewrite(&item, "Sent too.");
    assert_eq!(try_sync(&ben, &his).unwrap().sent, 1);
    ben.service.notice_changes();
    assert!(folder.join("prompts/of-ben.en (2).md").exists());
    assert_eq!(only_there(), (true, 0, 1));

    let file = ben.will_save("his.zip");
    let order = ExportLibrary {
        library: his.clone(),
    };
    assert_eq!(ben.ask(order).unwrap().unwrap().left_out, 0);
    let mut zip = zip::ZipArchive::new(std::fs::File::open(file).unwrap()).unwrap();
    let kept = zip.by_name("prompts/of-ben.en (2).md").unwrap();
    assert_eq!(std::io::read_to_string(kept).unwrap(), broken);
}

/// It has no texts, and it is not empty.
#[test]
fn a_library_with_only_a_broken_text_is_not_empty() {
    let world = World::new();
    let ana = world.person();
    let id = ana.new_library("Work", "");
    let folder = ana.dir.path().join("data/libraries").join(&id);
    std::fs::create_dir_all(folder.join("prompts")).unwrap();
    std::fs::write(folder.join("prompts/one.en.md"), "no header").unwrap();
    std::fs::write(folder.join("notes.txt"), "to do").unwrap();
    ana.service.notice_changes();
    let now = ana.library(&id);
    assert_eq!((now.items, now.apart), (0, 2));
    let file = ana.will_save("work.zip");
    let order = ExportLibrary { library: id };
    assert_eq!(ana.ask(order).unwrap().unwrap().left_out, 0);
    let mut zip = zip::ZipArchive::new(std::fs::File::open(file).unwrap()).unwrap();
    for name in ["prompts/one.en.md", "notes.txt"] {
        assert!(zip.by_name(name).is_ok(), "{name}");
    }
}
