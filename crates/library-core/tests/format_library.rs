//! The real library, read with the format: what is written in `library/` has to go and come back whole.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use library_core::place::{Place, disk_key, understand};
use library_core::{
    ItemKind, ItemPath, ItemText, Lang, file, fingerprint, manifest, permissions, skill, text,
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../library")
}

/// Every file of the library, with its path as the format writes it.
fn files(dir: &Path, prefix: &str, out: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = format!("{prefix}{}", entry.file_name().into_string().unwrap());
        if entry.file_type().unwrap().is_dir() {
            files(&entry.path(), &format!("{path}/"), out);
        } else {
            out.push((path, fs::read_to_string(entry.path()).unwrap()));
        }
    }
}

fn library() -> Vec<(String, String)> {
    let mut out = Vec::new();
    files(&root(), "", &mut out);
    out.sort();
    out
}

fn items() -> Vec<(ItemPath, ItemText, String)> {
    library()
        .into_iter()
        .filter_map(|(path, content)| match understand(&path) {
            Some(Place::Text { path: place, lang }) => {
                let item = file::read(&content, lang).unwrap_or_else(|e| panic!("{path}: {e}"));
                Some((place, item, content))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn every_file_has_a_place() {
    let files = library();
    let mut keys = HashSet::new();
    for (path, _) in &files {
        let place = understand(path).unwrap_or_else(|| panic!("{path} is not in the format"));
        assert_eq!(&place.file(), path);
        assert!(
            keys.insert(disk_key(path)),
            "{path} is the same file as another one in some disks"
        );
    }
    // What is not in its place is not a text for anybody, and nothing says it: only a skill can have more files.
    let lost: Vec<_> = files
        .iter()
        .map(|(path, _)| path)
        .filter(|path| path.ends_with(".md") && !path.starts_with("skills/"))
        .filter(|path| !matches!(understand(path), Some(Place::Text { .. })))
        .collect();
    assert!(lost.is_empty(), "{lost:?}");
    let texts = items().len();
    assert!(texts >= 150, "is this the whole library? {texts} texts");
}

#[test]
fn every_item_goes_and_comes_back() {
    let mut rewritten = Vec::new();
    for (path, item, content) in items() {
        let written = file::write(&item);
        assert_eq!(
            file::read(&written, Some(item.lang)).as_ref(),
            Ok(&item),
            "{path}"
        );
        assert_eq!(item.meta.kind, path.kind, "{path}");
        assert!(item.meta.extra.is_empty(), "{path}: {:?}", item.meta.extra);
        // `2026-11-28` or `"2026-11-28"`, `9` or `9.0`: the same thing in other signs.
        let notation = |file: &str| file.replace(['"', '\''], "").replace(".0\n", "\n");
        if notation(&written) != notation(&content) {
            let line = written.lines().zip(content.lines()).find(|(a, b)| a != b);
            rewritten.push(format!("{path} ({}): {line:?}", item.lang));
        }
    }
    // Opening an item and saving it does not move its lines around: a version only shows what the person changed.
    assert!(
        rewritten.is_empty(),
        "{} files would change: {:?}",
        rewritten.len(),
        &rewritten[..rewritten.len().min(5)]
    );
}

/// Other programs wrote the hashes of the library: if this one cut or tidied the texts in another way, nearly none would
/// be good. The few that are not belong to texts that changed after their test.
#[test]
fn the_hashes_written_before_are_understood() {
    let items = items();
    let originals: HashMap<(&ItemPath, Lang), &ItemText> =
        items.iter().map(|(p, i, _)| ((p, i.lang), i)).collect();
    let (mut tested, mut test_is_good, mut translated, mut translation_is_good) = (0, 0, 0, 0);
    for (path, item, _) in &items {
        if let Some(hash) = &item.meta.tested_hash {
            tested += 1;
            test_is_good +=
                usize::from(*hash == fingerprint::of_text(text::split_help(&item.body).0));
        }
        if let Some(from) = &item.meta.translated_from {
            translated += 1;
            let original = originals
                .get(&(path, from.lang))
                .unwrap_or_else(|| panic!("{path} is a translation of a text that is gone"));
            translation_is_good += usize::from(from.hash == fingerprint::of_text(&original.body));
        }
    }
    println!(
        "tests: {test_is_good} of {tested}; translations: {translation_is_good} of {translated}"
    );
    assert!(
        tested > 50 && test_is_good * 4 > tested * 3,
        "{test_is_good} of {tested}"
    );
    assert!(
        translated > 50 && translation_is_good * 10 > translated * 9,
        "{translation_is_good} of {translated}"
    );
}

#[test]
fn the_declared_blanks_are_the_ones_of_the_text() {
    for (path, item, _) in items() {
        let declared: HashSet<&String> = item.meta.variables.iter().collect();
        let found = text::blanks(&item.body);
        assert_eq!(
            found.iter().collect::<HashSet<_>>(),
            declared,
            "{path} ({})",
            item.lang
        );
        let filled = text::fill(&item.body, |_| Some("x"));
        assert!(
            filled.missing.is_empty() && !filled.text.contains("{{"),
            "{path} ({})",
            item.lang
        );
    }
}

#[test]
fn fingerprints_tell_the_items_apart() {
    let mut seen = HashSet::new();
    for (path, item, _) in items() {
        let print = fingerprint::of(&item);
        assert_eq!(
            print,
            fingerprint::of(&file::read(&file::write(&item), Some(item.lang)).unwrap())
        );
        assert!(seen.insert(print), "{path} ({})", item.lang);
    }
}

#[test]
fn the_manifest_is_good() {
    let written = fs::read_to_string(root().join("library.yaml")).unwrap();
    let read = manifest::Manifest::read(&written).unwrap();
    assert_eq!(
        (read.format, read.id.as_str(), read.color.as_str()),
        (manifest::FORMAT, "community", "#2f6f5e")
    );
    assert_eq!(manifest::Manifest::read(&read.write()), Ok(read));
}

#[test]
fn the_skills_and_the_agents_can_leave_the_library() {
    for (path, item, _) in items() {
        match path.kind {
            ItemKind::Skill => {
                let out = skill::standard(&path.slug, &item, &skill::Provenance::default());
                // Its description is the one written so that an AI knows when to use it.
                assert_eq!(Some(&out.description), item.meta.trigger.as_ref());
                assert_eq!(out.name, path.slug);
                let back = skill::from_standard(&out.skill_md, Lang::En).unwrap();
                assert_eq!((back.lang, &back.meta.name), (item.lang, &item.meta.name));
                assert_eq!(back.body, text::split_help(&item.body).0);
                // Only what it needs goes in the standard file: the reasons are for the person who reads it here.
                let ids = |item: &ItemText| {
                    item.meta
                        .permissions
                        .as_ref()
                        .map(|p| p.iter().map(|p| p.id).collect::<Vec<_>>())
                };
                assert_eq!(ids(&back), ids(&item));
            }
            ItemKind::Agent => {
                let out = skill::claude_code_agent(&path.slug, &item);
                assert!(
                    out.starts_with(&format!("---\nname: {}\ndescription: ", path.slug)),
                    "{path}"
                );
                assert!(
                    !out.contains("\n## How to use") && !out.contains("\n## Cómo usar"),
                    "{path}"
                );
                let limits = permissions::claude_code_limits(item.meta.permissions.as_deref());
                assert!(
                    limits
                        .iter()
                        .all(|line| out.contains(&format!("\n{line}\n"))),
                    "{path}"
                );
            }
            _ => {}
        }
    }
}
