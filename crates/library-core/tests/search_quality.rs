//! The search has to answer what people really type at least as well as the first version of the library did, which
//! had a dictionary to cut Japanese and passed these same exams.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use library_core::search::{Doc, Index};
use library_core::{Lang, file};
use serde::Deserialize;

#[derive(Deserialize)]
struct Item {
    slug: String,
    title: String,
    description: String,
    searches: Vec<String>,
    tags: Vec<String>,
    #[serde(default)]
    body: String,
}

#[derive(Deserialize)]
struct Query {
    id: String,
    lang: Option<Lang>,
    query: String,
    /// Empty: the library has nothing for it.
    expected: Vec<String>,
}

#[derive(Deserialize)]
struct Exam {
    items: Vec<Item>,
    queries: Vec<Query>,
}

type Library = Vec<(Lang, Item)>;
type LibraryIndex<'a> = Index<(&'a str, Lang)>;

fn data(name: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data")
            .join(name),
    )
    .unwrap()
}

fn exam<T: serde::de::DeserializeOwned>(name: &str) -> T {
    serde_saphyr::from_str(&data(name)).unwrap()
}

fn files(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}

/// The items of the library of this repository, in every language.
fn library(keep: impl Fn(&str) -> bool) -> Library {
    let mut paths = Vec::new();
    files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../library"),
        &mut paths,
    );
    paths.sort();
    let mut items = Vec::new();
    for path in paths {
        let name = path.file_name().unwrap().to_str().unwrap();
        let folder = path
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap();
        let parts: Vec<&str> = name.split('.').collect();
        let slug = if parts[0] == "SKILL" {
            folder
        } else {
            parts[0]
        };
        if !keep(slug) {
            continue;
        }
        let lang = if parts.len() == 3 {
            Lang::parse_loose(parts[1])
        } else {
            None
        };
        let text = file::read(&fs::read_to_string(&path).unwrap(), lang)
            .unwrap_or_else(|e| panic!("{path:?}: {e}"));
        let (slug, meta) = (slug.to_owned(), text.meta);
        let item = Item {
            slug,
            title: meta.title,
            description: meta.description,
            searches: meta.searches,
            tags: meta.tags,
            body: text.body,
        };
        items.push((text.lang, item));
    }
    items
}

/// The items of the first two exams.
fn examined() -> HashSet<String> {
    data("search-exam-items.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

fn index(items: &Library) -> LibraryIndex<'_> {
    Index::build(items.iter().map(|(lang, i)| {
        let doc = Doc {
            title: &i.title,
            description: &i.description,
            searches: &i.searches,
            tags: &i.tags,
            body: &i.body,
        };
        ((i.slug.as_str(), *lang), *lang, doc)
    }))
}

/// How many queries find what they expect in the first place, among the first three and among the first twenty, and the
/// mean of one divided by that place (1 is perfect).
#[derive(Debug, Clone, Copy)]
struct Marks {
    queries: usize,
    first: usize,
    top3: usize,
    top20: usize,
    mean: f64,
}

/// The mean moves a little with things that nobody notices, like how two numbers are added.
const TOLERANCE: f64 = 0.002;

/// How much of an exam can be missing: a text of the library can be deleted, and then nobody can find it.
fn is_nearly_whole(missing: usize, of: usize) -> bool {
    missing * 10 <= of
}

/// Fails if the marks are worse than `least`, which is what the first version got. The queries for a text that is no
/// longer there count as good.
fn examine(name: &str, items: &Library, queries: &[Query], lang: Option<Lang>, least: Marks) {
    let index = index(items);
    let mut marks = Marks {
        queries: 0,
        first: 0,
        top3: 0,
        top20: 0,
        mean: 0.0,
    };
    let mut not_first = Vec::new();
    for q in queries
        .iter()
        .filter(|q| items.iter().any(|(_, i)| q.expected.contains(&i.slug)))
    {
        let lang = q.lang.or(lang);
        let found = index
            .search(&q.query)
            .into_iter()
            .map(|h| h.id)
            .filter(|(_, l)| Some(*l) == lang);
        let place = found
            .map(|(slug, _)| slug)
            .position(|slug| q.expected.iter().any(|e| e == slug))
            .map(|p| p + 1);
        marks.queries += 1;
        marks.first += usize::from(place == Some(1));
        marks.top3 += usize::from(place.is_some_and(|p| p <= 3));
        marks.top20 += usize::from(place.is_some_and(|p| p <= 20));
        marks.mean += place.map_or(0.0, |p| 1.0 / p as f64);
        if place != Some(1) {
            not_first.push(format!(
                "{} ({})",
                q.id,
                place.map_or("not found".into(), |p| p.to_string())
            ));
        }
    }
    let gone = least.queries.saturating_sub(marks.queries);
    let mean = (marks.mean + gone as f64) / (marks.queries + gone) as f64;
    marks.mean /= marks.queries as f64;
    println!(
        "{name}: {marks:?}\n  not in the first place: {}",
        not_first.join(", ")
    );
    assert!(
        is_nearly_whole(gone, least.queries),
        "{name}: {gone} queries have no answer now. If the items were renamed, rename them in the exams too"
    );
    assert!(
        marks.first + gone >= least.first
            && marks.top3 + gone >= least.top3
            && marks.top20 + gone >= least.top20
            && mean >= least.mean - TOLERANCE,
        "{name}: {marks:?} is worse than {least:?}\nnot in the first place: {}",
        not_first.join(", ")
    );
}

#[test]
fn spanish_and_english() {
    let examined = examined();
    let items = library(|slug| examined.contains(slug));
    // With fewer texts among which to look, the exam is easier.
    let is_there = |slug: &String| items.iter().any(|(_, i)| i.slug == *slug);
    let missing: Vec<_> = examined.iter().filter(|slug| !is_there(slug)).collect();
    assert!(
        is_nearly_whole(missing.len(), examined.len()),
        "if they were renamed, rename them in the exams too: {missing:?}"
    );
    let least = Marks {
        queries: 26,
        first: 19,
        top3: 23,
        top20: 25,
        mean: 0.8145,
    };
    examine(
        "exam 1",
        &items,
        &exam::<Vec<Query>>("search-exam-1.yaml"),
        None,
        least,
    );
    let least = Marks {
        queries: 52,
        first: 46,
        top3: 51,
        top20: 52,
        mean: 0.9365,
    };
    examine(
        "exam 2",
        &items,
        &exam::<Vec<Query>>("search-exam-2.yaml"),
        None,
        least,
    );
}

/// Alone, and lost among hundreds of items in Spanish and English.
fn another_language(file: &str, lang: Lang, alone: Marks, with_library: Marks) {
    let exam: Exam = exam(file);
    let mut items: Library = exam.items.into_iter().map(|i| (lang, i)).collect();
    examine(
        &format!("{lang} alone"),
        &items,
        &exam.queries,
        Some(lang),
        alone,
    );
    let examined = examined();
    items.extend(library(|slug| examined.contains(slug)));
    examine(
        &format!("{lang} with the library"),
        &items,
        &exam.queries,
        Some(lang),
        with_library,
    );
}

#[test]
fn japanese() {
    another_language(
        "search-exam-ja.yaml",
        Lang::Ja,
        Marks {
            queries: 60,
            first: 53,
            top3: 57,
            top20: 57,
            mean: 0.9139,
        },
        Marks {
            queries: 60,
            first: 54,
            top3: 57,
            top20: 57,
            mean: 0.9222,
        },
    );
}

#[test]
fn portuguese() {
    another_language(
        "search-exam-pt.yaml",
        Lang::PtBr,
        Marks {
            queries: 30,
            first: 27,
            top3: 29,
            top20: 29,
            mean: 0.9333,
        },
        Marks {
            queries: 30,
            first: 26,
            top3: 29,
            top20: 29,
            mean: 0.9167,
        },
    );
}
