//! What the person took out of the name or the description of a library is not left in what people see first there.

use super::*;
use crate::safe_sync::write_there;
use crate::team::sync;

const OLD: &str = "For the case of Juan Perez (1)";

fn describe(who: &Person, library: &str, description: &str) {
    let draft = LibraryDraft {
        name: "Team".into(),
        description: description.into(),
        color: String::new(),
    };
    let library = library.to_owned();
    who.ask(UpdateLibrary { library, draft }).unwrap();
}

fn page(world: &World) -> String {
    let files = there(world, TEAM, "refs/heads/main");
    files.into_iter().find(|(p, _)| p == "README.md").unwrap().1
}

/// The description that GitHub shows.
fn github_says(world: &World, description: &str, role: Role) {
    let mut repo = repo_json(TEAM, false, role);
    repo["description"] = description.into();
    let line = format!("GET /api/repos/{TEAM}");
    world.github.forget(&line).on(&line, Reply::json(200, repo));
}

fn told(who: &Person) -> Vec<(NoticeKind, Vec<String>)> {
    let all = who.ask(ListNotices {}).unwrap();
    all.into_iter().map(|n| (n.what, n.values)).collect()
}

#[test]
fn the_page_of_a_library_follows_its_description() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", OLD);
    share_it(&world, &ana, &ours, vec![]).unwrap();
    assert!(page(&world).contains("Juan Perez"));
    github_says(&world, OLD, Role::Admin);
    let change = format!("PATCH /api/repos/{TEAM}");
    world.github.on(
        &change,
        Reply::json(200, repo_json(TEAM, false, Role::Admin)),
    );

    describe(&ana, &ours, "Letters");
    sync(&ana, &ours, vec![]);
    let now = page(&world);
    assert!(now.contains("Letters") && !now.contains("Juan"), "{now}");
    let asked = world.github.seen();
    let asked = asked.iter().find(|r| r.line() == change).unwrap();
    assert_eq!(asked.json(), json!({ "description": "Letters" }));
    assert_eq!(told(&ana), []);
}

#[test]
fn what_somebody_added_to_the_page_or_another_version_wrote_stays() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", OLD);
    share_it(&world, &ana, &ours, vec![]).unwrap();
    let change = format!("PATCH /api/repos/{TEAM}");
    let repo = repo_json(TEAM, false, Role::Admin);
    world.github.on(&change, Reply::json(200, repo));
    let write = |rest: &str| {
        let ours = page(&world);
        let (start, _) = ours.split_at(ours.find("This is").unwrap());
        let page = format!("{start}{rest}\n");
        write_there(&world, &[("README.md".into(), page)], false);
    };
    write("This is made with a program of another name.");
    github_says(&world, OLD, Role::Admin);
    describe(&ana, &ours, "Letters");
    sync(&ana, &ours, vec![]);
    assert_eq!(
        page(&world),
        "# Team\n\nLetters\n\nThis is made with a program of another name.\n"
    );
    assert_eq!(told(&ana), []);

    // What they added says it too, and that is of whoever wrote it.
    write("This is it: Letters and more.");
    github_says(&world, "Letters", Role::Admin);
    describe(&ana, &ours, "Post");
    sync(&ana, &ours, vec![]);
    assert_eq!(
        page(&world),
        "# Team\n\nPost\n\nThis is it: Letters and more.\n"
    );
    let told: Vec<_> = told(&ana).into_iter().map(|(what, _)| what).collect();
    assert_eq!(told, [NoticeKind::PageNotChanged]);
}

#[test]
fn what_could_not_follow_the_description_is_told() {
    let world = World::new();
    let ana = world.person();
    let ours = ana.new_library("Team", OLD);
    share_it(&world, &ana, &ours, vec![]).unwrap();
    let by_hand = format!("Hello.\n\n{}", page(&world));
    write_there(&world, &[("README.md".into(), by_hand.clone())], false);
    github_says(&world, OLD, Role::Write);

    describe(&ana, &ours, "Letters");
    sync(&ana, &ours, vec![]);
    assert_eq!(page(&world), by_hand);
    let values = vec!["Team".to_owned(), format!("https://github.com/{TEAM}")];
    let both = [
        NoticeKind::PageNotChanged,
        NoticeKind::DescriptionNotChanged,
    ];
    assert_eq!(told(&ana), both.map(|what| (what, values.clone())));

    // There is nothing of before in them any more, or somebody wrote another one.
    for n in ana.ask(ListNotices {}).unwrap() {
        ana.ask(DismissNotice { id: n.id }).unwrap();
    }
    github_says(&world, "Written there", Role::Admin);
    describe(&ana, &ours, "Post");
    sync(&ana, &ours, vec![]);
    assert_eq!(told(&ana), []);
}
