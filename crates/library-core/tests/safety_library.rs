//! Every check over the real library: what they find there, and which items the community library could hand out.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use library_core::categories::NEED_REVIEW;
use library_core::checks::{self, CheckReport, Severity};
use library_core::text::split_help;
use library_core::{ItemKind, ItemText, Lang, file, fingerprint, markdown};

type Items = BTreeMap<String, Vec<ItemText>>;

/// Each item with all its languages, by place (`prompts/meeting-minutes`).
fn library() -> Items {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../library");
    let mut items = Items::new();
    let mut add = |place: String, path: &Path, lang: Option<Lang>| {
        let text = fs::read_to_string(path).unwrap();
        let item = file::read(&text, lang).unwrap_or_else(|e| panic!("{}: {e:?}", path.display()));
        items.entry(place).or_default().push(item);
    };
    for kind in ItemKind::ALL {
        let Ok(folder) = fs::read_dir(root.join(kind.folder())) else {
            continue;
        };
        for path in folder.map(|entry| entry.unwrap().path()) {
            let name = path.file_name().unwrap().to_str().unwrap();
            if path.is_dir() {
                for path in fs::read_dir(&path)
                    .unwrap()
                    .map(|entry| entry.unwrap().path())
                {
                    let file = path.file_name().unwrap().to_str().unwrap();
                    let lang = file
                        .strip_prefix("SKILL.")
                        .and_then(|f| f.strip_suffix(".md"))
                        .and_then(|l| l.parse().ok());
                    add(format!("{}/{name}", kind.folder()), &path, lang);
                }
            } else {
                let (slug, lang) = name.strip_suffix(".md").unwrap().rsplit_once('.').unwrap();
                add(
                    format!("{}/{slug}", kind.folder()),
                    &path,
                    Some(lang.parse().unwrap()),
                );
            }
        }
    }
    items
}

fn texts(items: &Items) -> impl Iterator<Item = (String, &ItemText)> {
    items.iter().flat_map(|(place, texts)| {
        texts
            .iter()
            .map(move |t| (format!("{place}.{}", t.lang), t))
    })
}

#[test]
fn nothing_in_the_library_is_marked_as_serious() {
    let items = library();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut read = 0;
    let mut serious = Vec::new();
    for (place, text) in texts(&items) {
        read += 1;
        let CheckReport {
            errors,
            safety,
            community,
        } = checks::check(text);
        let required = community.iter().filter(|f| f.severity > Severity::Info);
        let dangerous = safety.iter().filter(|f| f.severity == Severity::Serious);
        for f in errors.iter().chain(dangerous).chain(required) {
            serious.push(format!("{place}: {f:?}"));
        }
        for f in errors.into_iter().chain(safety).chain(community) {
            if f.severity > Severity::Info {
                println!(
                    "{place}: {} «{}» {:?}",
                    f.code,
                    f.excerpt.unwrap_or_default(),
                    f.values
                );
            }
            *counts.entry(f.code).or_default() += 1;
        }
    }
    println!("{read} texts of {} items: {counts:?}", items.len());
    assert!(read >= 150, "is this the whole library? {read} texts");
    assert!(serious.is_empty(), "{serious:#?}");
}

/// Everything that leaves has what makes it leave, read here from its header and not with the rules, so a rule that lets
/// more in is seen whatever the library has today. The numbers are only minimums, for a rule that lets almost nothing in.
#[test]
fn hands_out_only_what_is_tested_or_reviewed() {
    let items = library();
    let mut why: BTreeMap<Vec<&str>, usize> = BTreeMap::new();
    let (mut ready, mut languages) = (0, 0);
    for (place, texts) in &items {
        let reasons = checks::not_ready(texts, &checks::SupportFiles::new());
        if reasons.is_empty() {
            let original = texts
                .iter()
                .find(|t| t.meta.translated_from.is_none())
                .unwrap_or_else(|| panic!("{place}: no original"));
            let meta = &original.meta;
            let (copied, _) = split_help(&original.body);
            let is_prompt = meta.kind == ItemKind::Prompt;
            let is_tested = meta.score.is_some_and(|score| score >= 8.0)
                && meta.tested_hash.as_deref() == Some(&fingerprint::of_text(copied));
            assert!(is_tested || !is_prompt, "{place}: no test of this text");
            let is_delicate = NEED_REVIEW.contains(&meta.category.as_deref().unwrap_or(""));
            let is_reviewed = meta.reviewed && meta.reviewed_hash.is_some();
            assert!(
                is_reviewed || is_prompt && !is_delicate,
                "{place}: no review"
            );
            ready += 1;
            languages += checks::handed_out(texts).len();
        }
        *why.entry(reasons).or_default() += 1;
    }
    println!("{why:?}");
    assert!(ready >= 50, "only {ready} of {} leave", items.len());
    assert!(languages > ready, "no translation leaves");
}

#[test]
fn every_text_can_be_shown() {
    for (place, text) in texts(&library()) {
        let html = markdown::to_safe_html(&text.body);
        assert!(html.contains("<p>") && !html.contains("{{"), "{place}");
    }
}
