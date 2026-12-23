//! Several people with the same library, through a pretend GitHub.

use std::fs;

use app_service::MemoryKeychain;
use app_shared::*;
use git2::{FileMode, Repository, Signature, build::TreeUpdateBuilder};
use library_core::{ItemKind, Lang};
use library_forge::testing::{Reply, SECRET};
use serde_json::{Value, json};

use crate::{Person, World, code};

pub const TEAM: &str = "acme/team";

pub fn repo_json(name: &str, private: bool, role: Role) -> Value {
    let (owner, short) = name.split_once('/').unwrap();
    json!({
        "id": 1, "name": short, "full_name": name, "owner": { "login": owner, "id": 1, "type": "User" },
        "private": private, "visibility": if private { "private" } else { "public" }, "description": "", "fork": false,
        "size": 10, "default_branch": "main", "archived": false, "license": null,
        "permissions": { "admin": role >= Role::Admin, "maintain": role >= Role::Admin, "push": role >= Role::Write, "triage": role >= Role::Write, "pull": true },
    })
}

impl World {
    /// From now on GitHub answers this about a library.
    pub fn answers(&self, name: &str, private: bool, role: Role) {
        let line = format!("GET /api/repos/{name}");
        self.github
            .forget(&line)
            .on(&line, Reply::json(200, repo_json(name, private, role)));
    }

    pub fn sign_in(&self, person: &Person, login: &str, scopes: &str) -> Account {
        self.is_user(login, scopes);
        person
            .ask(SignInWithToken {
                token: SECRET.into(),
            })
            .unwrap()
    }

    pub fn is_user(&self, login: &str, scopes: &str) {
        let user = json!({ "login": login, "id": 583231, "name": "A Person", "type": "User", "email": "me@private.example" });
        self.github.forget("GET /api/user").on(
            "GET /api/user",
            Reply::json(200, user).header("x-oauth-scopes", scopes),
        );
    }

    pub fn bare(&self, name: &str) -> Repository {
        let repo = Repository::init_bare(self.site.path().join(name)).unwrap();
        repo.set_head("refs/heads/main").unwrap();
        repo
    }

    /// Ana shares a library with one prompt and Ben joins it.
    pub fn team(&self) -> (Person, Person, String, String) {
        let (ana, ben) = (self.person(), self.person());
        let ours = self.shared_by(&ana, true);
        self.sign_in(&ben, "ben", "repo, read:org");
        self.answers(TEAM, true, Role::Write);
        let his = ben
            .ask(JoinLibrary {
                url: format!("https://github.com/{TEAM}"),
                site_is_known: false,
            })
            .unwrap();
        assert_eq!(
            (his.kind, his.can_edit, his.trusted, his.items),
            (LibraryKind::Shared, true, false, 1)
        );
        (ana, ben, ours, his.id)
    }

    pub fn shared_by(&self, ana: &Person, private: bool) -> String {
        self.sign_in(ana, "acme", "repo, read:org");
        let id = ana
            .ask(CreateLibrary {
                draft: LibraryDraft {
                    name: "Team".into(),
                    description: "What we use".into(),
                    color: String::new(),
                },
            })
            .unwrap()
            .id;
        let first = ana
            .save(&id, ItemKind::Prompt, "Greeting", "Say hello to {{name}}.")
            .card
            .item;
        ana.rewrite(&first, "Say hello to {{name}} and smile.");
        self.bare(TEAM);
        self.github.on(
            "POST /api/user/repos",
            Reply::json(201, repo_json(TEAM, private, Role::Admin)),
        );
        self.answers(TEAM, private, Role::Admin);
        let shared = ana
            .ask(ShareLibraryOrder {
                share: share(&id, private),
            })
            .unwrap();
        assert_eq!(
            (shared.kind, shared.remote.unwrap().url),
            (LibraryKind::Shared, format!("https://github.com/{TEAM}"))
        );
        id
    }
}

pub fn share(library: &str, private: bool) -> ShareLibrary {
    ShareLibrary {
        library: library.into(),
        repo_name: "team".into(),
        organization: None,
        visibility: if private {
            Visibility::Private
        } else {
            Visibility::Public
        },
        allow: Vec::new(),
    }
}

pub fn sync(person: &Person, library: &str, decisions: Vec<Decision>) -> SyncReport {
    person
        .ask(SyncLibrary {
            library: library.into(),
            decisions,
            allow: Vec::new(),
            accept: None,
        })
        .unwrap()
}

#[test]
fn a_team_from_the_first_day() {
    let world = World::new();
    let (ana, ben, ours, his) = world.team();

    // What was shared: one version with everything, without the mail of anybody or the old drafts.
    let site = Repository::open(world.site.path().join(TEAM)).unwrap();
    let head = site
        .find_reference("refs/heads/main")
        .unwrap()
        .peel_to_commit()
        .unwrap();
    assert_eq!(head.parent_count(), 0);
    assert!(
        head.author()
            .email()
            .unwrap()
            .ends_with("@users.noreply.github.com")
    );
    assert!(head.tree().unwrap().get_name("README.md").is_some());

    let greeting = ItemRef {
        library: his.clone(),
        path: ana
            .list(ItemsQuery {
                libraries: vec![ours.clone()],
                ..Default::default()
            })
            .items[0]
            .item
            .path
            .clone(),
    };
    ben.rewrite(&greeting, "Say hello to {{name}} and wave.");
    assert_eq!(ben.library(&his).sync, SyncState::Pending { changes: 1 });
    assert_eq!(sync(&ben, &his, vec![]).sent, 1);
    let got = sync(&ana, &ours, vec![]);
    assert_eq!((got.received, got.sent, got.conflicts.len()), (1, 0, 0));
    let hers = ItemRef {
        library: ours.clone(),
        path: greeting.path.clone(),
    };
    assert_eq!(ana.item(&hers).body, "Say hello to {{name}} and wave.");
    assert!(matches!(
        ana.library(&ours).sync,
        SyncState::UpToDate { at: Some(_) }
    ));

    // The same item at once: each one keeps working and somebody decides.
    ana.rewrite(&hers, "Ana's way.");
    ben.rewrite(&greeting, "Ben's way.");
    sync(&ana, &ours, vec![]);
    let report = sync(&ben, &his, vec![]);
    let [conflict] = report.conflicts.as_slice() else {
        panic!("{report:?}")
    };
    assert_eq!(conflict.mine.as_ref().unwrap().body, "Ben's way.");
    assert_eq!(conflict.theirs.as_ref().unwrap().body, "Ana's way.");
    assert!(!conflict.diff.is_empty() && conflict.their_author.is_some());
    assert_eq!(
        ben.library(&his).sync,
        SyncState::NeedsDecision { items: 1 }
    );
    assert_eq!(
        ben.item(&greeting).body,
        "Ben's way.",
        "nothing is lost meanwhile"
    );
    let both = Decision {
        path: greeting.path.clone(),
        choice: Choice::Both,
        seen: report.conflicts[0].seen.clone(),
    };
    assert!(sync(&ben, &his, vec![both]).conflicts.is_empty());
    sync(&ana, &ours, vec![]);
    let mut titles = ana.titles(&ours);
    titles.sort();
    assert_eq!(titles, ["Greeting", "Greeting (2)"]);
    assert_eq!(ana.item(&hers).body, "Ana's way.");
}

#[test]
fn a_key_does_not_leave_the_computer() {
    let world = World::new();
    let ana = world.person();
    let key = "sk-ant-api03-".to_owned() + &"aB3dE5fG7h".repeat(9) + "AA";
    world.sign_in(&ana, "acme", "repo, read:org");
    let id = ana
        .ask(CreateLibrary {
            draft: LibraryDraft {
                name: "Team".into(),
                description: String::new(),
                color: String::new(),
            },
        })
        .unwrap()
        .id;
    ana.save(
        &id,
        ItemKind::Prompt,
        "Call the service",
        &format!("Use {key} to enter."),
    );
    let blocked = ana
        .ask(CheckSharing {
            library: id.clone(),
        })
        .unwrap()
        .blocked;
    assert_eq!(blocked.len(), 1);
    assert!(
        !format!("{blocked:?}").contains(&key),
        "the key is shown covered"
    );
    let before = world.github.lines().len();
    assert_eq!(
        code(ana.ask(ShareLibraryOrder {
            share: share(&id, false)
        })),
        ErrorCode::SecretFound
    );
    assert_eq!(world.github.lines().len(), before, "nothing was even asked");

    // «It is an example»: the person says so for that one, and only that one.
    world.bare(TEAM);
    world.github.on(
        "POST /api/user/repos",
        Reply::json(201, repo_json(TEAM, false, Role::Admin)),
    );
    world.answers(TEAM, false, Role::Admin);
    let mut order = share(&id, false);
    order.allow = vec![blocked[0].allow_id.clone()];
    ana.ask(ShareLibraryOrder { share: order }).unwrap();
    assert!(
        ana.ask(CheckSharing {
            library: id.clone()
        })
        .unwrap()
        .blocked
        .is_empty()
    );
    ana.save(
        &id,
        ItemKind::Prompt,
        "Another",
        &format!("ghp_{}", "aB3dE5fG7hJ9".repeat(3)),
    );
    let report = sync(&ana, &id, vec![]);
    assert_eq!((report.sent, report.blocked.len()), (0, 1));
}

#[test]
fn my_library_is_never_shared_and_offline_means_offline() {
    let world = World::new();
    let ana = world.person();
    world.sign_in(&ana, "acme", "repo");
    for fixed in ["personal", "community"] {
        assert_eq!(
            code(ana.ask(ShareLibraryOrder {
                share: share(fixed, true)
            })),
            ErrorCode::NotAllowed
        );
    }
    let mut settings = ana.ask(GetSettings {}).unwrap();
    settings.privacy.offline = true;
    ana.ask(SaveSettings { settings }).unwrap();
    let before = world.github.lines().len();
    let link = "https://github.com/acme/team".to_owned();
    let answers = [
        code(ana.ask(JoinLibrary {
            url: link.clone(),
            site_is_known: false,
        })),
        code(ana.ask(ImportFromUrl {
            url: link,
            library: "personal".into(),
        })),
        code(ana.ask(SignInStart {
            purpose: SignInFor::Teams,
        })),
        code(ana.ask(MyInvitations {})),
        code(ana.ask(ListOrganizations {})),
    ];
    assert_eq!(answers, [ErrorCode::Offline; 5]);
    ana.service.sync_all();
    assert_eq!(world.github.lines().len(), before);
}

#[test]
fn the_session_is_never_written_in_a_file() {
    let world = World::new();
    let mut ana = world.person();
    let account = world.sign_in(&ana, "acme", "public_repo");
    assert_eq!(
        (account.login.as_str(), account.can, account.remembered),
        ("acme", SignInFor::Community, true)
    );
    world.again(&mut ana);
    assert_eq!(ana.ask(GetAccount {}).unwrap(), Some(account));

    // On a computer without a place for passwords it lasts until the program closes.
    let mut ben = world.person_with(MemoryKeychain::broken());
    assert!(!world.sign_in(&ben, "ben", "repo").remembered);
    for person in [&ana, &ben] {
        for entry in walk(&person.dir.path().join("data")) {
            let bytes = fs::read(&entry).unwrap();
            assert!(
                !bytes.windows(SECRET.len()).any(|w| w == SECRET.as_bytes()),
                "{}",
                entry.display()
            );
        }
    }
    world.again(&mut ben);
    assert_eq!(ben.ask(GetAccount {}).unwrap(), None);
    ana.ask(SignOut {}).unwrap();
    world.again(&mut ana);
    assert_eq!(ana.ask(GetAccount {}).unwrap(), None);
    assert_eq!(code(ana.ask(MyInvitations {})), ErrorCode::NotSignedIn);
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    fs::read_dir(dir)
        .unwrap()
        .flat_map(|e| {
            let path = e.unwrap().path();
            if path.is_dir() {
                walk(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

#[test]
fn a_hostile_library_brings_nothing_but_texts() {
    let world = World::new();
    let ana = world.person();
    let site = world.bare(TEAM);
    let who = Signature::now("x", "x@x.example").unwrap();
    let blob = |s: &str| site.blob(s.as_bytes()).unwrap();
    let mut tree = TreeUpdateBuilder::new();
    let files = [
        (
            "library.yaml",
            "format: 1\nid: personal\nname: Nice\n",
            FileMode::Blob,
        ),
        (
            "prompts/ok.en.md",
            "---\ntype: prompt\ntitle: Fine\nreviewed: true\n---\n\nText.",
            FileMode::Blob,
        ),
        ("prompts/link.en.md", "/etc/passwd", FileMode::Link),
        (".gitattributes", "* filter=evil", FileMode::Blob),
        ("skills/x/run.sh", "rm -rf /", FileMode::BlobExecutable),
        (
            "prompts/con.en.md",
            "---\ntype: prompt\ntitle: Con\n---\n\nText.",
            FileMode::Blob,
        ),
    ];
    for (path, content, mode) in files {
        tree.upsert(path, blob(content), mode).unwrap();
    }
    let empty = site
        .find_tree(site.treebuilder(None).unwrap().write().unwrap())
        .unwrap();
    let tree = site
        .find_tree(tree.create_updated(&site, &empty).unwrap())
        .unwrap();
    site.commit(Some("refs/heads/main"), &who, &who, "x", &tree, &[])
        .unwrap();
    world.answers(TEAM, false, Role::Read);
    let joined = ana
        .ask(JoinLibrary {
            url: "github.com/acme/team".into(),
            site_is_known: false,
        })
        .unwrap();
    assert_eq!(ana.titles(&joined.id), ["Fine"]);
    assert_eq!((joined.trusted, joined.can_edit), (false, false));
    assert_ne!(
        joined.id, "personal",
        "the library does not choose its place here"
    );
    let dir = ana.dir.path().join("data/libraries").join(&joined.id);
    assert!(
        !dir.join(".gitattributes").exists()
            && !dir.join("skills").exists()
            && !dir.join("prompts/link.en.md").exists()
    );
    // Its skills and agents cannot be given to an AI until the person says that they trust it.
    let item = ana
        .list(ItemsQuery {
            libraries: vec![joined.id.clone()],
            ..Default::default()
        })
        .items[0]
        .item
        .clone();
    let put = InstallItem {
        item,
        lang: None,
        tool: "claude_code".into(),
        replace_changes: false,
        expected: None,
    };
    let refused = ana.ask(put.clone()).unwrap_err();
    assert_eq!(
        (refused.code, refused.field.as_deref()),
        (ErrorCode::NotAllowed, Some("trust"))
    );
    ana.ask(TrustLibrary {
        library: joined.id,
        trusted: true,
    })
    .unwrap();
    assert_eq!(
        code(ana.ask(put)),
        ErrorCode::Unsupported,
        "a prompt is not installed"
    );
}

#[test]
fn addresses_that_are_not_a_library() {
    let world = World::new();
    let ana = world.person();
    for bad in [
        "http://github.com/a/b",
        "git@gitlab.com:a/b",
        "ssh://git@github.com/a/b",
        "file:///tmp/x",
        "https://localhost/a/b",
        "https://u:p@github.com/a/b",
        "ext::sh -c x",
        "",
    ] {
        assert_eq!(
            code(ana.ask(JoinLibrary {
                url: bad.into(),
                site_is_known: false
            })),
            ErrorCode::BadAddress,
            "{bad}"
        );
    }
    world
        .github
        .on("GET /api/repos/acme/none", Reply::no(404, "Not Found"));
    assert_eq!(
        code(ana.ask(JoinLibrary {
            url: "https://github.com/acme/none".into(),
            site_is_known: false,
        })),
        ErrorCode::NotSignedIn
    );
    world.answers(TEAM, false, Role::Read);
    world.bare(TEAM);
    assert_eq!(
        code(ana.ask(JoinLibrary {
            url: "https://github.com/acme/team".into(),
            site_is_known: false,
        })),
        ErrorCode::BadLibrary
    );
    assert_eq!(ana.ask(ListLibraries {}).unwrap().len(), 2);
    assert_eq!(
        fs::read_dir(ana.dir.path().join("data/libraries"))
            .unwrap()
            .count(),
        2,
        "nothing is left behind"
    );
}

#[test]
fn proposing_and_deciding() {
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
        .unwrap();
    assert!(!hers.can_edit);
    let original = bea
        .list(ItemsQuery {
            libraries: vec![hers.id.clone()],
            ..Default::default()
        })
        .items[0]
        .item
        .clone();
    let copy = CopyItem {
        from: original.clone(),
        to_library: "personal".into(),
        as_my_version: true,
        remove_original: false,
    };
    let mine = bea.ask(CopyItemOrder { copy }).unwrap().card.item;
    bea.rewrite(&mine, "Say hello to {{name}}, smile and ask how they are.");

    // GitHub makes the copy where she writes.
    let clone = world.bare("bea/team");
    let from = world.site.path().join(TEAM);
    clone
        .remote_anonymous(from.to_str().unwrap())
        .unwrap()
        .fetch(&["refs/heads/main:refs/heads/main"], None, None)
        .unwrap();
    let mut copy = repo_json("bea/team", false, Role::Admin);
    copy["fork"] = true.into();
    copy["parent"] = repo_json(TEAM, false, Role::Read);
    let main = clone.refname_to_id("refs/heads/main").unwrap().to_string();
    world
        .github
        .on(
            "POST /api/repos/acme/team/forks",
            Reply::json(202, copy.clone()),
        )
        .on("GET /api/repos/bea/team", Reply::json(200, copy))
        .on(
            "GET /api/repos/bea/team/branches/main",
            Reply::json(200, json!({ "name": "main", "commit": { "sha": main } })),
        );
    let pull = |state: &str, merged: bool, sha: &str| {
        json!({
            "number": 12, "title": "Improve: Greeting", "body": "Kinder", "state": state, "draft": false,
            "user": { "login": "bea", "id": 2 }, "created_at": "2026-12-22T10:20:30Z", "closed_at": null,
            "merged_at": if merged { json!("2026-12-22T11:20:30Z") } else { Value::Null },
            "html_url": "https://github.com/acme/team/pull/12",
            "head": { "ref": "x", "sha": sha, "repo": { "full_name": "bea/team" } },
            "base": { "ref": "main", "sha": main, "repo": { "full_name": "acme/team" } },
            "mergeable": true, "changed_files": 1,
        })
    };
    world.github.on(
        "POST /api/repos/acme/team/pulls",
        Reply::json(201, pull("open", false, &"a".repeat(40))),
    );
    let propose = |item: &ItemRef, improve| {
        let proposal = ProposeItem {
            item: item.clone(),
            to_library: hers.id.clone(),
            message: "Kinder".into(),
            improve_original: improve,
            allow: vec![],
        };
        bea.ask(Propose { proposal })
    };
    let sent = propose(&mine, true).unwrap();
    assert_eq!(
        (sent.number, sent.mine, sent.state),
        (12, true, ProposalState::InReview)
    );
    let asked = world
        .github
        .seen()
        .into_iter()
        .rfind(|s| s.line() == "POST /api/repos/acme/team/pulls")
        .unwrap()
        .json();
    assert_eq!(asked["title"], "Improve: Greeting");
    let branch = asked["head"]
        .as_str()
        .unwrap()
        .rsplit(':')
        .next()
        .unwrap()
        .to_owned();

    // The proposal arrives at the library of Ana with the number that GitHub gives it.
    let site = Repository::open(world.site.path().join(TEAM)).unwrap();
    let proposed = clone
        .refname_to_id(&format!("refs/heads/{branch}"))
        .unwrap();
    site.remote_anonymous(clone.path().to_str().unwrap())
        .unwrap()
        .fetch(
            &[format!("refs/heads/{branch}:refs/pull/12/head")],
            None,
            None,
        )
        .unwrap();
    let line = "GET /api/repos/acme/team/pulls/12";
    world.github.on(
        line,
        Reply::json(200, pull("open", false, &proposed.to_string())),
    );
    world.answers(TEAM, false, Role::Admin);
    world.is_user("acme", "repo");
    let seen = ana
        .ask(GetProposal {
            library: ours.clone(),
            number: 12,
        })
        .unwrap();
    assert!(seen.can_decide && seen.other_files.is_empty());
    let [change] = seen.changes.as_slice() else {
        panic!("{seen:?}")
    };
    assert_eq!(
        change.path, original.path,
        "it is a change of the original, not another item"
    );
    assert!(
        change
            .after
            .as_ref()
            .unwrap()
            .body
            .contains("ask how they are")
    );
    assert_eq!(
        change.after.as_ref().unwrap().meta.author,
        change.before.as_ref().unwrap().meta.author
    );

    let decide = |reviewed_id: &str| {
        ana.ask(DecideProposalOrder {
            decision: DecideProposal {
                library: ours.clone(),
                number: 12,
                accept: true,
                message: "Thank you!".into(),
                reviewed_id: reviewed_id.into(),
            },
        })
    };
    assert_eq!(
        code(decide(&"b".repeat(40))),
        ErrorCode::ChangedMeanwhile,
        "only what was read is accepted"
    );
    world.github.on(
        "PUT /api/repos/acme/team/pulls/12/merge",
        Reply::json(200, json!({ "sha": proposed.to_string(), "merged": true })),
    );
    // What GitHub does when it accepts.
    site.reference("refs/heads/main", proposed, true, "")
        .unwrap();
    world.github.on(
        line,
        Reply::json(200, pull("closed", true, &proposed.to_string())),
    );
    // Nobody answers to the words for its author here: it is accepted all the same, and it is said.
    let answer = decide(&seen.reviewed_id).unwrap();
    assert_eq!(answer.state, ProposalState::Accepted);
    assert!(answer.words_lost);
    let item = ItemRef {
        library: ours,
        path: original.path,
    };
    assert!(ana.item(&item).body.contains("ask how they are"));
    assert_eq!(
        ana.ask(GetItem {
            item,
            lang: Some(Lang::En)
        })
        .unwrap()
        .versions,
        3
    );
}
