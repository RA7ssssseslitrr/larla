use std::collections::BTreeMap;

use library_core::{ItemKind, License};
use library_forge::detect::{self, Entry, EntryKind, Format, LicenseSource};
use library_forge::import::{Limits, SkipReason};
use library_forge::testing::{FakeGitHub, Reply};
use library_forge::{Address, ForgeError, GitHubAddress};
use serde_json::{Value, json};

use crate::{TEAMS, repo, repo_json, sha, with};

const SKILL: &str = "---\nname: resumir-actas\ndescription: Resume las actas de una reunión.\nallowed-tools: Bash, Read\n---\n\n# Resumir actas\n\nHaz un resumen.\n";
const MIT: &str = "MIT License\n\nCopyright (c) 2026 Quien Sea\n\nPermission is hereby granted, free of charge, to any person obtaining a copy\nof this software…\n\nTHE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND.";
const PROMPT: &str = "---\ndescription: Pide un presupuesto.\nmode: agent\n---\nEscribe un correo a ${input:proveedor}.\n";

fn address(s: &str) -> GitHubAddress {
    match Address::parse(s) {
        Ok(Address::GitHub(a)) => a,
        other => panic!("{other:?}"),
    }
}

/// A public repository with these files in a branch.
fn publish(
    fake: &FakeGitHub,
    name: &str,
    branch: &str,
    commit: &str,
    license: Value,
    files: &[(&str, &str)],
) {
    let info = with(
        repo_json(name),
        json!({ "default_branch": branch, "license": license }),
    );
    fake.on(&format!("GET /api/repos/{name}"), Reply::json(200, info));
    add_branch(fake, name, branch, commit, files);
}

fn add_branch(fake: &FakeGitHub, name: &str, branch: &str, commit: &str, files: &[(&str, &str)]) {
    fake.on(
        &format!("GET /api/repos/{name}/branches/{branch}"),
        Reply::json(200, json!({ "commit": { "sha": commit } })),
    );
    let mut tree: BTreeMap<String, Value> = BTreeMap::new();
    for (path, text) in files {
        for (at, _) in path.match_indices('/') {
            tree.insert(
                path[..at].to_owned(),
                json!({ "path": path[..at], "type": "tree", "mode": "040000", "sha": sha('0') }),
            );
        }
        tree.insert((*path).to_owned(), json!({ "path": path, "type": "blob", "mode": "100644", "size": text.len(), "sha": sha('0') }));
        fake.on(
            &format!("GET /raw/{name}/{commit}/{}", path.replace(' ', "%20")),
            Reply::bytes(200, *text),
        );
    }
    let tree: Vec<Value> = tree.into_values().collect();
    fake.on(
        &format!("GET /api/repos/{name}/git/trees/{commit}?recursive=1"),
        Reply::json(
            200,
            json!({ "sha": commit, "tree": tree, "truncated": false }),
        ),
    );
}

fn mit() -> Value {
    json!({ "key": "mit", "spdx_id": "MIT" })
}

fn scene() -> FakeGitHub {
    let fake = FakeGitHub::start();
    publish(
        &fake,
        "Acme/ia-util",
        "main",
        &sha('1'),
        mit(),
        &[
            ("README.md", "# IA útil"),
            ("LICENSE", MIT),
            ("skills/resumir-actas/SKILL.md", SKILL),
            ("skills/resumir-actas/scripts/contar.py", "print(1)"),
            (
                "skills/resumir-actas/references/un ejemplo.md",
                "\u{feff}Un ejemplo de acta.",
            ),
            ("skills/privada/SKILL.md", SKILL),
            (
                "skills/privada/LICENSE.txt",
                "© 2026 Acme. Todos los derechos reservados.",
            ),
            (".github/prompts/presupuesto.prompt.md", PROMPT),
            (
                ".claude/agents/revisor.md",
                "---\nname: revisor\nlicense: \"apache-2.0\"\n---\nEres un revisor.",
            ),
            ("node_modules/x/SKILL.md", SKILL),
            (".oculto/SKILL.md", SKILL),
        ],
    );
    add_branch(
        &fake,
        "Acme/ia-util",
        "release/v2",
        &sha('2'),
        &[("skills/resumir-actas/SKILL.md", SKILL)],
    );
    fake
}

#[test]
fn what_there_is_without_bringing_anything_yet() {
    let fake = scene();
    let found = fake
        .client()
        .look(&address("https://github.com/Acme/ia-util"))
        .unwrap();
    assert_eq!(
        (
            found.repo.to_string().as_str(),
            found.branch.as_str(),
            found.commit.as_str(),
            found.inside.as_str()
        ),
        ("Acme/ia-util", "main", sha('1').as_str(), "")
    );
    assert_eq!(
        (found.license.name.as_deref(), found.license.source.clone()),
        (Some("MIT"), LicenseSource::Repository)
    );
    let list: Vec<_> = found
        .candidates
        .iter()
        .map(|c| (c.path.as_str(), c.kind, c.support.len(), c.left_out.len()))
        .collect();
    assert_eq!(
        list,
        [
            ("skills/privada/SKILL.md", ItemKind::Skill, 1, 0),
            ("skills/resumir-actas/SKILL.md", ItemKind::Skill, 1, 1),
            (".claude/agents/revisor.md", ItemKind::Agent, 0, 0),
            (
                ".github/prompts/presupuesto.prompt.md",
                ItemKind::Prompt,
                0,
                0
            ),
        ]
    );
    assert!(!found.incomplete && found.more == 0);
    assert!(fake.lines().iter().all(|l| !l.contains("/raw/")));
}

#[test]
fn the_texts_come_from_the_exact_commit_with_their_license_and_without_the_session() {
    let fake = scene();
    let github = fake.signed_in(TEAMS);
    let found = github.look(&address("Acme/ia-util")).unwrap();
    let all: Vec<_> = found.candidates.iter().collect();
    let bag = github.bring(&found, &all, Limits::default()).unwrap();

    let licenses: Vec<_> = bag
        .items
        .iter()
        .map(|i| {
            (
                i.path.as_str(),
                i.license.name.as_deref(),
                i.license.source.clone(),
            )
        })
        .collect();
    assert_eq!(
        licenses,
        [
            // The one of its folder counts, and it does not let it be shared.
            (
                "skills/privada/SKILL.md",
                Some("© 2026 Acme. Todos los derechos reservados."),
                LicenseSource::Folder("skills/privada/LICENSE.txt".into())
            ),
            (
                "skills/resumir-actas/SKILL.md",
                Some("MIT"),
                LicenseSource::Repository
            ),
            (
                ".claude/agents/revisor.md",
                Some("Apache-2.0"),
                LicenseSource::Header
            ),
            (
                ".github/prompts/presupuesto.prompt.md",
                Some("MIT"),
                LicenseSource::Repository
            ),
        ]
    );
    let skill = &bag.items[1];
    assert_eq!(skill.text, SKILL);
    assert_eq!(skill.format, Format::Skill);
    assert_eq!(
        skill.url,
        format!(
            "https://github.com/Acme/ia-util/blob/{}/skills/resumir-actas/SKILL.md",
            sha('1')
        )
    );
    assert_eq!(
        skill.support,
        [(
            "references/un ejemplo.md".to_owned(),
            "Un ejemplo de acta.".to_owned()
        )]
    );
    assert_eq!(
        bag.skipped,
        [(
            "skills/resumir-actas/scripts/contar.py".to_owned(),
            SkipReason::CodeFile
        )]
    );

    let raw: Vec<_> = fake
        .seen()
        .into_iter()
        .filter(|s| s.target.starts_with("/raw/"))
        .collect();
    assert_eq!(raw.len(), 6);
    assert!(
        raw.iter()
            .all(|s| s.header("authorization").is_none() && s.target.contains(&sha('1')))
    );
}

#[test]
fn a_branch_with_slashes_and_a_folder() {
    let fake = scene();
    let github = fake.client();
    let found = github
        .look(&address(
            "https://github.com/Acme/ia-util/tree/release/v2/skills",
        ))
        .unwrap();
    assert_eq!(
        (found.branch.as_str(), found.commit, found.inside.as_str()),
        ("release/v2", sha('2'), "skills")
    );
    let one = github
        .look(&address(
            "https://github.com/Acme/ia-util/blob/main/skills/resumir-actas/SKILL.md",
        ))
        .unwrap();
    assert_eq!(one.candidates.len(), 1);
    assert_eq!(
        one.candidates[0].support,
        ["skills/resumir-actas/references/un ejemplo.md"]
    );
    // The exact address of a file is enough to bring it, even if it is about the repository.
    let readme = github
        .look(&address(
            "https://github.com/Acme/ia-util/blob/main/README.md",
        ))
        .unwrap();
    assert_eq!(readme.candidates[0].format, Format::Markdown);
    for missing in [
        "tree/main/nothing",
        "tree/nothing",
        "blob/main/skills",
        "blob/main/x.md",
        "tree/main/README.md",
    ] {
        assert_eq!(
            github.look(&address(&format!(
                "https://github.com/Acme/ia-util/{missing}"
            ))),
            Err(ForgeError::NotFound),
            "{missing}"
        );
    }
    // A picture has nothing to bring.
    assert!(
        github
            .look(&address(
                "https://github.com/Acme/ia-util/blob/main/LICENSE"
            ))
            .unwrap()
            .candidates
            .is_empty()
    );
}

#[test]
fn a_loose_commit_could_be_of_another_person() {
    let fake = scene();
    let pasted = address(&format!(
        "https://github.com/Acme/ia-util/tree/{}/skills",
        sha('1')
    ));
    assert_eq!(fake.client().look(&pasted), Err(ForgeError::BadAddress));
}

#[test]
fn tags_with_and_without_message() {
    let fake = scene();
    let git = "/api/repos/Acme/ia-util/git";
    fake.on(
        &format!("GET {git}/ref/tags/v1"),
        Reply::json(
            200,
            json!({ "object": { "sha": sha('2'), "type": "commit" } }),
        ),
    )
    .on(
        &format!("GET {git}/ref/tags/v2"),
        Reply::json(200, json!({ "object": { "sha": sha('7'), "type": "tag" } })),
    )
    .on(
        &format!("GET {git}/tags/{}", sha('7')),
        Reply::json(
            200,
            json!({ "object": { "sha": sha('1'), "type": "commit" } }),
        ),
    )
    .on(
        &format!("GET {git}/ref/tags/tree"),
        Reply::json(
            200,
            json!({ "object": { "sha": sha('8'), "type": "tree" } }),
        ),
    )
    .on(
        &format!("GET {git}/ref/tags/bad"),
        Reply::json(
            200,
            json!({ "object": { "sha": "../x", "type": "commit" } }),
        ),
    );
    let github = fake.client();
    let lib = repo("Acme/ia-util");
    assert_eq!(github.commit_of(&lib, "v1"), Ok(Some(sha('2'))));
    assert_eq!(github.commit_of(&lib, "v2"), Ok(Some(sha('1'))));
    assert_eq!(github.commit_of(&lib, "tree"), Ok(None));
    assert_eq!(github.commit_of(&lib, "nothing"), Ok(None));
    assert!(matches!(
        github.commit_of(&lib, "bad"),
        Err(ForgeError::BadAnswer(_))
    ));
}

#[test]
fn a_private_repository_is_not_imported_even_if_the_session_can_see_it() {
    let fake = FakeGitHub::start();
    fake.on(
        "GET /api/repos/acme/secret",
        Reply::json(
            200,
            with(
                repo_json("acme/secret"),
                json!({ "private": true, "visibility": "private" }),
            ),
        ),
    );
    assert_eq!(
        fake.signed_in(TEAMS).look(&address("acme/secret")),
        Err(ForgeError::NotPublic)
    );
    assert_eq!(
        fake.client().look(&address("acme/nothing")),
        Err(ForgeError::NotFound)
    );
}

#[test]
fn the_license_of_the_repository_is_said_also_when_nobody_knows_it() {
    let license = |said: Value, file: Option<&str>| {
        let fake = FakeGitHub::start();
        let mut files = vec![("prompts/correo.prompt.md", PROMPT)];
        files.extend(file.map(|text| ("LICENSE.md", text)));
        publish(&fake, "nobody/x", "main", &sha('3'), said, &files);
        let found = fake.client().look(&address("nobody/x")).unwrap();
        (found.license.name, found.license.source)
    };
    let there = |name: Option<&str>| (name.map(str::to_owned), LicenseSource::Repository);
    assert_eq!(license(Value::Null, None), (None, LicenseSource::Nothing));
    let gpl = json!({ "spdx_id": "GPL-3.0" });
    assert_eq!(license(gpl, None), there(Some("GPL-3.0")));
    // There is one, and GitHub does not know which.
    let other = |file| license(json!({ "spdx_id": "NOASSERTION" }), file);
    assert_eq!(other(None), there(None));
    let business = "# Business Source License 1.1\n\nParameters";
    let said = there(Some("Business Source License 1.1"));
    assert_eq!(other(Some(business)), said);
    // With one more condition it is not MIT, although its text is there.
    let changed = format!("{MIT}\n\nIt cannot be sold.");
    assert_eq!(other(Some(&changed)), there(Some("LICENSE.md")));
}

#[test]
fn limits_of_what_is_brought() {
    let fake = FakeGitHub::start();
    let big = "x".repeat(250 * 1024);
    let half = "y".repeat(600);
    publish(
        &fake,
        "a/b",
        "main",
        &sha('4'),
        mit(),
        &[
            ("p/1.md", &half),
            ("p/2.md", &half),
            ("p/3.md", &half),
            ("p/big.md", &big),
            ("p/photo.md", "will be replaced"),
            ("p/gone.md", "x"),
        ],
    );
    let raw = |name: &str| format!("GET /raw/a/b/{}/p/{name}", sha('4'));
    fake.forget(&raw("photo.md")).on(
        &raw("photo.md"),
        Reply::bytes(200, vec![0xff, 0xd8, 0xff, 0x00]),
    );
    fake.forget(&raw("gone.md"));
    let github = fake.client();
    let found = github.look(&address("a/b")).unwrap();
    let all: Vec<_> = found.candidates.iter().collect();
    let bag = github.bring(&found, &all, Limits::default()).unwrap();
    assert_eq!(bag.items.len(), 3);
    let mut skipped = bag.skipped.clone();
    skipped.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        skipped,
        [
            ("p/big.md".to_owned(), SkipReason::TooBig),
            ("p/gone.md".to_owned(), SkipReason::Unreadable),
            ("p/photo.md".to_owned(), SkipReason::NotText)
        ]
    );
    assert!(
        fake.lines().iter().all(|l| !l.ends_with("big.md")),
        "what is known to be too big is not even asked for"
    );

    let first = |limits| github.bring(&found, &all[..3], limits).unwrap().items.len();
    assert_eq!(
        first(Limits {
            total: 1300,
            ..Limits::default()
        }),
        2
    );
    assert_eq!(
        first(Limits {
            files: 1,
            ..Limits::default()
        }),
        1
    );
    assert_eq!(
        first(Limits {
            each: 100,
            ..Limits::default()
        }),
        0
    );

    // The list said that it was small, and it is not.
    fake.forget(&raw("1.md"))
        .on(&raw("1.md"), Reply::bytes(200, big.as_str()));
    let bag = github.bring(&found, &all[..1], Limits::default()).unwrap();
    assert_eq!((bag.items.len(), bag.skipped[0].1), (0, SkipReason::TooBig));
}

#[test]
fn a_lost_connection_stops_everything() {
    let fake = scene();
    let github = fake.client();
    let found = github.look(&address("Acme/ia-util")).unwrap();
    let all: Vec<_> = found.candidates.iter().collect();
    let line = format!("GET /raw/Acme/ia-util/{}/skills/privada/SKILL.md", sha('1'));
    fake.forget(&line).on(&line, Reply::hang_up());
    assert!(matches!(
        github.bring(&found, &all, Limits::default()),
        Err(ForgeError::NoConnection(_))
    ));
    fake.forget(&line).on(
        &line,
        Reply::no(429, "too many").header("retry-after", "30"),
    );
    assert_eq!(
        github.bring(&found, &all, Limits::default()),
        Err(ForgeError::RateLimited {
            retry_at: library_forge::testing::FakeClock::START + 30
        })
    );
}

#[test]
fn a_tree_made_to_trick_the_program() {
    let fake = FakeGitHub::start();
    publish(&fake, "a/b", "main", &sha('5'), mit(), &[]);
    let line = format!("GET /api/repos/a/b/git/trees/{}?recursive=1", sha('5'));
    let file = |path: &str, mode: &str, kind: &str| json!({ "path": path, "mode": mode, "type": kind, "size": 5, "sha": sha('0') });
    fake.forget(&line).on(
        &line,
        Reply::json(
            200,
            json!({ "truncated": true, "tree": [
                file("../../etc/passwd.md", "100644", "blob"),
                file("/abs.md", "100644", "blob"),
                file("a\\b.md", "100644", "blob"),
                file("a\nb.md", "100644", "blob"),
                file("link/SKILL.md", "120000", "blob"),
                file("other", "160000", "commit"),
                file("good.md", "100644", "blob"),
            ]}),
        ),
    );
    let found = fake.client().look(&address("a/b")).unwrap();
    assert_eq!(
        found
            .candidates
            .iter()
            .map(|c| c.path.as_str())
            .collect::<Vec<_>>(),
        ["good.md"]
    );
    assert!(found.incomplete);
    assert_eq!(
        fake.client()
            .look(&address("https://github.com/a/b/tree/main/far/away")),
        Err(ForgeError::TooBig),
        "it may be in what was not listed"
    );
}

fn entries(paths: &[&str]) -> Vec<Entry> {
    paths
        .iter()
        .map(|p| Entry {
            path: (*p).to_owned(),
            kind: EntryKind::File,
            size: Some(10),
        })
        .collect()
}

fn paths(found: &detect::Candidates) -> Vec<&str> {
    found.found.iter().map(|c| c.path.as_str()).collect()
}

#[test]
fn loose_markdown_only_counts_when_there_is_nothing_better() {
    let list = entries(&[
        "README.md",
        "readme.es.md",
        "prompts/one.md",
        "CHANGELOG.md",
        "photo.png",
        "notes.TXT",
    ]);
    assert_eq!(
        paths(&detect::in_folder(&list, "")),
        ["notes.TXT", "prompts/one.md"]
    );
    let list = entries(&[
        "prompts/one.md",
        "x.agent.md",
        "y.chatmode.md",
        ".claude/commands/z.md",
        ".github/agents/w.md",
    ]);
    assert_eq!(
        paths(&detect::in_folder(&list, "")),
        [
            ".github/agents/w.md",
            "x.agent.md",
            "y.chatmode.md",
            ".claude/commands/z.md"
        ]
    );
}

#[test]
fn a_skill_inside_another_keeps_its_own_files() {
    let list = entries(&[
        "SKILL.md",
        "a.md",
        "inner/SKILL.md",
        "inner/b.md",
        "inner/run.sh",
        "deep/er/c.md",
    ]);
    let found = detect::in_folder(&list, "");
    assert_eq!(paths(&found), ["SKILL.md", "inner/SKILL.md"]);
    assert_eq!(found.found[0].support, ["a.md", "deep/er/c.md"]);
    assert_eq!(
        (
            found.found[1].support.clone(),
            found.found[1].left_out.clone()
        ),
        (
            vec!["inner/b.md".to_owned()],
            vec!["inner/run.sh".to_owned()]
        )
    );
}

#[test]
fn a_folder_is_not_confused_with_another_that_begins_the_same() {
    let list = entries(&["skills/a/SKILL.md", "skills-old/b/SKILL.md"]);
    assert_eq!(
        paths(&detect::in_folder(&list, "skills")),
        ["skills/a/SKILL.md"]
    );
    // A hidden folder that was asked for on purpose is fine.
    let list = entries(&[".cursor/skills/a/SKILL.md"]);
    assert!(detect::in_folder(&list, "").found.is_empty());
    assert_eq!(detect::in_folder(&list, ".cursor").found.len(), 1);
}

#[test]
fn a_huge_repository_is_read_quickly_and_offers_a_part() {
    let list: Vec<Entry> = (0..100_000)
        .map(|n| Entry {
            path: format!(
                "s/{}/{}",
                n / 10,
                if n % 10 == 0 {
                    "SKILL.md".to_owned()
                } else {
                    format!("{n}.md")
                }
            ),
            kind: EntryKind::File,
            size: None,
        })
        .collect();
    let start = std::time::Instant::now();
    let found = detect::in_folder(&list, "");
    assert!(start.elapsed().as_secs() < 10, "{:?}", start.elapsed());
    assert_eq!(
        (found.found.len(), found.more),
        (detect::MAX_CANDIDATES, 10_000 - detect::MAX_CANDIDATES)
    );
}

#[test]
fn an_item_library_offers_its_items() {
    let list = entries(&[
        "library.yaml",
        "README.md",
        "prompts/acta.es.md",
        "agents/reviewer.en.md",
        "skills/voice/SKILL.md",
        "skills/voice/references/style.md",
        "code/run.sh",
    ]);
    let found = detect::in_folder(&list, "");
    let kinds: Vec<_> = found
        .found
        .iter()
        .map(|c| (c.path.as_str(), c.format, c.kind, c.support.len()))
        .collect();
    assert_eq!(
        kinds,
        [
            ("agents/reviewer.en.md", Format::Library, ItemKind::Agent, 0),
            ("prompts/acta.es.md", Format::Library, ItemKind::Prompt, 0),
            ("skills/voice/SKILL.md", Format::Library, ItemKind::Skill, 1),
        ]
    );
}

#[test]
fn accepted_licenses_are_recognized_by_their_text() {
    let is = detect::recognize_license;
    assert_eq!(is(MIT), Some(License::Mit));
    assert_eq!(
        is(
            "Apache License\nVersion 2.0, January 2004\n\nTERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION"
        ),
        Some(License::Apache2)
    );
    assert_eq!(
        is("Creative Commons Legal Code\n\nCC0 1.0 Universal"),
        Some(License::Cc0)
    );
    assert_eq!(is("Attribution 4.0 International"), Some(License::CcBy4));
    for other in [
        "© Acme. All rights reserved.",
        "Attribution-ShareAlike 4.0 International",
        "Attribution-NonCommercial 4.0 International",
        "",
    ] {
        assert_eq!(is(other), None, "{other}");
    }
    let starts = detect::first_line;
    let gpl = "\u{feff}\n    ---\n    GNU GENERAL PUBLIC LICENSE\n  Version 3";
    assert_eq!(starts(gpl), Some("GNU GENERAL PUBLIC LICENSE"));
    // It says the name of one, and its text is not the one of that license.
    assert_eq!(starts("MIT License\n\nOnly on Mondays."), None);
    assert_eq!(starts(" \n"), None);
}

#[test]
fn the_license_that_a_file_says() {
    let is = detect::license_in_header;
    assert_eq!(is("---\nname: x\nlicense: MIT\n---\ntext"), Some("MIT"));
    assert_eq!(
        is("\u{feff}---\r\nlicense: 'Apache-2.0'\r\n---\r\ntext"),
        Some("Apache-2.0")
    );
    for none in [
        "license: MIT",
        "---\nname: x\n---\nlicense: MIT",
        "---\nlicense: MIT\nno end",
        "---\nlicense:\n---\n",
        "",
    ] {
        assert_eq!(is(none), None, "{none:?}");
    }
}
