//! A library that arrives as loose files: from a backup, or from the copy that comes inside the program. Its files are
//! kept exactly as they are, also the ones that this program does not understand.

use std::collections::{BTreeMap, BTreeSet};

use app_shared::ApiResult;
use library_core::file::{self, MAX_FILE};
use library_core::manifest::{CollectionFile, Manifest};
use library_core::place::{self, Names, Place, disk_key};
use library_core::{ItemPath, ItemText};
use library_store::{Library, Problem, Reason, StoreError, Writer};

use crate::error::store;

/// The files of a library by their path.
pub type Files = BTreeMap<String, Vec<u8>>;

/// The files of a library, with what is known of them.
#[derive(Default)]
pub struct Contents {
    pub manifest: Option<Manifest>,
    pub files: Files,
    /// What another program had put in the place of some of `files`, and nobody understands.
    pub broken: Files,
    /// What was left out (`not_known`, `too_big`), and what is in `files` although nobody can use it now (`not_text`,
    /// `unreadable`).
    pub problems: Vec<Problem>,
}

/// What a library has to receive to have everything that another one has.
#[derive(Debug, Default)]
pub struct Plan {
    pub files: Files,
    /// The same as in [`Contents`].
    pub broken: Files,
    /// Items and collections that were missing, whole or in part.
    pub added: u32,
    /// The ones that were here with something else in them: they go beside.
    pub beside: u32,
    pub left_out: Vec<Problem>,
}

/// The files that go together: an item in every language with its support files, or a collection.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Unit {
    Item(ItemPath),
    Collection(String),
}

/// The files of one, by the name that a disk gives them: two that differ only in the capitals are the same one.
type Own<'a> = BTreeMap<String, (Place, &'a [u8])>;
type Units<'a> = BTreeMap<Unit, Own<'a>>;

/// How much of an item there is in a place.
#[derive(Clone, Copy, PartialEq, Eq)]
enum There {
    Whole,
    /// Some files are missing, and the others are the same.
    Part,
    Other,
}

/// `slug`, `slug-2`, `slug-3`…: the place of what cannot be in its own.
pub fn numbered(slug: &str, n: u32) -> String {
    if n < 2 {
        return slug.to_owned();
    }
    let number = format!("-{n}");
    let keep = slug.len().min(place::MAX_SLUG - number.len());
    let start = slug.get(..keep).unwrap_or(slug).trim_end_matches('-');
    format!("{start}{number}")
}

/// Where it is looked for something that was put beside.
const MOST_BESIDE: u32 = 100;

impl Unit {
    fn numbered(&self, n: u32) -> Unit {
        match self {
            Unit::Item(path) => Unit::Item(ItemPath {
                kind: path.kind,
                slug: numbered(&path.slug, n),
            }),
            Unit::Collection(slug) => Unit::Collection(numbered(slug, n)),
        }
    }
}

/// The files that can be together in every disk, and the rest.
fn units(files: &Files) -> (Units<'_>, Vec<(Unit, String)>) {
    let (mut units, mut same_name) = (Units::new(), Vec::new());
    let mixed = place::same_names(files.keys().map(String::as_str), |_| false);
    for (path, bytes) in files {
        let (unit, place) = match place::understand(path) {
            Some(Place::Collection(slug)) => {
                (Unit::Collection(slug.clone()), Place::Collection(slug))
            }
            Some(place @ (Place::Text { .. } | Place::Support { .. })) => match &place {
                Place::Text { path, .. } | Place::Support { path, .. } => {
                    (Unit::Item(path.clone()), place)
                }
                _ => continue,
            },
            _ => continue,
        };
        if mixed.contains(path) {
            same_name.push((unit, path.clone()));
            continue;
        }
        units
            .entry(unit)
            .or_default()
            .insert(disk_key(path), (place, bytes.as_slice()));
    }
    (units, same_name)
}

/// The same file in the place of another unit.
fn in_unit(place: &Place, unit: &Unit) -> Place {
    match (place, unit) {
        (Place::Text { lang, .. }, Unit::Item(path)) => Place::Text {
            path: path.clone(),
            lang: *lang,
        },
        (Place::Support { file, .. }, Unit::Item(path)) => Place::Support {
            path: path.clone(),
            file: file.clone(),
        },
        (_, Unit::Collection(slug)) => Place::Collection(slug.clone()),
        (place, _) => place.clone(),
    }
}

fn text_of(place: &Place, bytes: &[u8]) -> Option<ItemText> {
    let Place::Text { path, lang } = place else {
        return None;
    };
    let text = file::read(std::str::from_utf8(bytes).ok()?, *lang).ok()?;
    (text.meta.kind == path.kind).then_some(text)
}

fn collection_of(bytes: &[u8]) -> Option<CollectionFile> {
    CollectionFile::read(std::str::from_utf8(bytes).ok()?).ok()
}

/// Whether two files say the same. The name of a skill does not count: it is the one of its folder.
fn same_file(place: &Place, a: &[u8], b: &[u8]) -> bool {
    let text = |bytes| {
        text_of(place, bytes).map(|mut t| {
            t.meta.name = None;
            t
        })
    };
    a == b || text(a).is_some_and(|a| Some(a) == text(b))
}

/// Whether two collections say the same, also if an item of the first one is now beside its place.
fn same_collection(own: &[u8], there: &[u8]) -> bool {
    let stands_for = |own: &str, there: &str| {
        own == there
            || there
                .rsplit_once('-')
                .and_then(|(_, n)| n.parse().ok())
                .zip(own.split_once('/'))
                .is_some_and(|(n, (kind, slug))| format!("{kind}/{}", numbered(slug, n)) == there)
    };
    own == there
        || collection_of(own)
            .zip(collection_of(there))
            .is_some_and(|(a, b)| {
                a.name == b.name
                    && a.description == b.description
                    && a.items.len() == b.items.len()
                    && a.items.iter().zip(&b.items).all(|(a, b)| stands_for(a, b))
            })
}

/// How much of `own` there is in the place `unit` of another library.
fn compare(own: &Own, unit: &Unit, all: &Units) -> There {
    let Some(there) = all.get(unit) else {
        return There::Other;
    };
    let is_text = |place: &Place| matches!(place, Place::Text { .. });
    let (mut missing, mut common) = (false, false);
    for (place, bytes) in own.values() {
        if let Unit::Collection(_) = unit {
            let same = there.values().any(|(_, b)| same_collection(bytes, b));
            return if same { There::Whole } else { There::Other };
        }
        match there.get(&disk_key(&in_unit(place, unit).file())) {
            None => missing = true,
            Some((_, b)) if same_file(place, bytes, b) => common |= is_text(place),
            Some(_) => return There::Other,
        }
    }
    // Two items that only have the name in common are not one in two languages.
    let one = common || !there.values().any(|(place, _)| is_text(place));
    match (missing, one) {
        (false, _) => There::Whole,
        (true, true) => There::Part,
        (true, false) => There::Other,
    }
}

impl Contents {
    pub fn read(files: Files) -> Contents {
        let mut contents = Contents::default();
        for (path, bytes) in files {
            let place = place::understand(&path);
            let reason = match &place {
                None => Some("not_known"),
                Some(_) if bytes.len() > MAX_FILE => Some("too_big"),
                Some(place) => contents.problem_of(place, &bytes),
            };
            if let Some(reason) = reason {
                contents.problems.push(Problem::new(&path, reason));
            }
            if place.is_some() && bytes.len() <= MAX_FILE {
                contents.files.insert(path, bytes);
            }
        }
        contents
    }

    fn problem_of(&mut self, place: &Place, bytes: &[u8]) -> Option<&'static str> {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return Some("not_text");
        };
        let understood = match place {
            Place::Manifest => {
                self.manifest = Manifest::read(text).ok();
                self.manifest.is_some()
            }
            Place::Collection(_) => CollectionFile::read(text).is_ok(),
            Place::Text { .. } => text_of(place, bytes).is_some(),
            Place::Support { .. } => true,
        };
        (!understood).then_some("unreadable")
    }

    /// What `here` needs to have all of this. What is already in one of `others` is not brought again.
    pub fn joining(&self, here: &Files, others: &[Files]) -> Plan {
        let (own, same_name) = units(&self.files);
        let (here, _) = units(here);
        let others: Vec<Units> = others.iter().map(|o| units(o).0).collect();
        let mut plan = Plan::default();
        let mut taken: BTreeSet<Unit> = here.keys().chain(own.keys()).cloned().collect();
        // Where the items that could not go to their place are.
        let mut moved: BTreeMap<String, String> = BTreeMap::new();
        // The items are before the collections, which name them.
        for (unit, files) in &own {
            let look = |all: &Units, wanted: There| {
                (1..=MOST_BESIDE)
                    .map(|n| unit.numbered(n))
                    .find(|place| compare(files, place, all) == wanted)
            };
            let mut go = |to: &Unit| {
                if let (Unit::Item(from), Unit::Item(to)) = (unit, to)
                    && from != to
                {
                    moved.insert(from.to_string(), to.to_string());
                }
            };
            if let Some(place) = look(&here, There::Whole) {
                go(&place);
                continue;
            }
            if others.iter().any(|o| look(o, There::Whole).is_some()) {
                continue;
            }
            let (to, beside) = if let Some(place) = look(&here, There::Part) {
                (place, false)
            } else if !here.contains_key(unit) {
                (unit.clone(), false)
            } else {
                let mut n = 2;
                while taken.contains(&unit.numbered(n)) {
                    n += 1;
                }
                (unit.numbered(n), true)
            };
            go(&to);
            taken.insert(to.clone());
            let of_unit = same_name.iter().filter(|(u, _)| u == unit);
            let mixed = of_unit.map(|(_, path)| Problem::new(path, "same_name"));
            plan.left_out.extend(mixed);
            let before = plan.files.len();
            let mut names = Names::default();
            for (place, _) in here.get(&to).into_iter().flat_map(|h| h.values()) {
                names.take(&place.file());
            }
            for (place, bytes) in files.values() {
                let path = in_unit(place, &to).file();
                if here
                    .get(&to)
                    .is_some_and(|h| h.contains_key(&disk_key(&path)))
                {
                    continue;
                }
                // With a number, a long name can stop fitting.
                if place::understand(&path).is_none() {
                    plan.left_out.push(Problem::new(path, "unsafe_path"));
                    continue;
                }
                // Its folder can be written here in another way.
                if !names.take(&path) {
                    plan.left_out.push(Problem::new(path, "same_name"));
                    continue;
                }
                let bytes = match place {
                    Place::Collection(_) => pointing(bytes, &moved),
                    _ => bytes.to_vec(),
                };
                let broken = self.broken.get(&place.file());
                plan.broken
                    .extend(broken.map(|b| (path.clone(), b.clone())));
                plan.files.insert(path, bytes);
            }
            if plan.files.len() > before {
                plan.beside += u32::from(beside);
                plan.added += u32::from(!beside);
            }
        }
        plan
    }
}

/// A collection that names the items by the place where they are now.
fn pointing(bytes: &[u8], moved: &BTreeMap<String, String>) -> Vec<u8> {
    if let Some(mut collection) = collection_of(bytes)
        && collection.items.iter().any(|i| moved.contains_key(i))
    {
        for item in &mut collection.items {
            if let Some(new) = moved.get(item) {
                item.clone_from(new);
            }
        }
        return collection.write().into_bytes();
    }
    bytes.to_vec()
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// The texts that are brought, in the place where they will be.
    pub fn texts(&self) -> impl Iterator<Item = (ItemPath, ItemText)> {
        self.files.iter().filter_map(|(path, bytes)| {
            let place = place::understand(path)?;
            let text = text_of(&place, bytes)?;
            match place {
                Place::Text { path, .. } => Some((path, text)),
                _ => None,
            }
        })
    }
}

/// Writes in a library what `plan` says that it needs, from the files that it has at that moment. `beside_versions` are
/// the ones that are only in its folder.
pub fn pour(
    library: &Library,
    who: &Writer,
    beside_versions: &Files,
    plan: impl FnOnce(&Files) -> Plan,
) -> ApiResult<Plan> {
    let mut plan = library
        .edit(who, Reason::Imported, |d| {
            let mut here = beside_versions.clone();
            here.extend(d.raw()?);
            let mut plan = plan(&here);
            let mut refused = Vec::new();
            for (path, bytes) in &plan.files {
                if std::str::from_utf8(bytes).is_err() {
                    continue;
                }
                match d.put_raw(path, bytes) {
                    Ok(()) => {}
                    // One file does not stop the rest.
                    Err(StoreError::AlreadyExists) => refused.push((path.clone(), "same_name")),
                    Err(StoreError::Invalid(_)) => refused.push((path.clone(), "unsafe_path")),
                    Err(e) => return Err(e),
                }
            }
            for (path, why) in refused {
                plan.files.remove(&path);
                plan.left_out.push(Problem::new(path, why));
            }
            Ok(plan)
        })
        .map_err(store)?;
    let not_text = |bytes: &[u8]| std::str::from_utf8(bytes).is_err();
    let loose = plan.files.iter().filter(|(_, bytes)| not_text(bytes));
    // The good text is already a version: the person finds the other one where they left it.
    let there = |path| plan.files.contains_key(path);
    let broken = plan.broken.iter().filter(|(path, _)| there(*path));
    for (path, bytes) in loose.chain(broken) {
        if library.leave_file(path, bytes).is_err() {
            plan.left_out.push(Problem::new(path, "unreadable"));
        }
    }
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use library_core::ItemKind;

    use super::*;

    fn text(title: &str, body: &str) -> String {
        format!("---\ntype: prompt\ntitle: {title}\n---\n\n{body}\n")
    }

    fn files(list: &[(&str, &str)]) -> Files {
        let bytes = |(p, c): &(&str, &str)| (p.to_string(), c.as_bytes().to_vec());
        list.iter().map(bytes).collect()
    }

    /// Joins until nothing changes, and checks that it is already so the second time.
    fn join(own: &Files, here: &mut Files) -> (u32, u32) {
        let own = Contents::read(own.clone());
        let plan = own.joining(here, &[]);
        here.extend(plan.files);
        assert!(own.joining(here, &[]).is_empty(), "twice is once");
        (plan.added, plan.beside)
    }

    #[test]
    fn what_is_missing_is_added_and_what_differs_goes_beside() {
        let (one, other) = (text("One", "x"), text("One", "y"));
        let own = files(&[("prompts/a.en.md", &one), ("prompts/a.es.md", &one)]);
        let mut here = files(&[("prompts/a.en.md", &one)]);
        assert_eq!(join(&own, &mut here), (1, 0));
        assert_eq!(here.len(), 2, "the translation goes to its item");
        let mut here = files(&[("prompts/a.en.md", &other), ("prompts/a-2.en.md", &other)]);
        assert_eq!(join(&own, &mut here), (0, 1));
        assert!(here.contains_key("prompts/a-3.es.md"));
        assert_eq!(here["prompts/a.en.md"], other.as_bytes());
        // An item in another language is not a translation of this one.
        let mut here = files(&[("prompts/a.ja.md", &other)]);
        assert_eq!(join(&own, &mut here), (0, 1));
    }

    #[test]
    fn one_file_that_cannot_be_written_does_not_stop_the_rest() {
        let home = tempfile::tempdir().unwrap();
        let who = Writer::local("Ana");
        let manifest = Manifest::read("format: 1\nid: a\nname: A\n").unwrap();
        let library = Library::create(&home.path().join("l"), &manifest, &who).unwrap();
        let plan = Plan {
            files: files(&[
                ("prompts/a.en.md", &text("A", "x")),
                ("skills/s/Notes.md", "1"),
                ("skills/s/notes.md", "2"),
                ("../out.md", "3"),
            ]),
            ..Plan::default()
        };
        let done = pour(&library, &who, &Files::new(), |_| plan).unwrap();
        let written: Vec<&String> = done.files.keys().collect();
        assert_eq!(written, ["prompts/a.en.md", "skills/s/Notes.md"]);
        let left_out: Vec<_> = done.left_out.iter().map(|p| (&*p.path, p.reason)).collect();
        assert_eq!(
            left_out,
            [
                ("../out.md", "unsafe_path"),
                ("skills/s/notes.md", "same_name")
            ]
        );
    }

    #[test]
    fn names_that_some_disk_mixes_are_one_file() {
        let text = "---\ntype: skill\ntitle: S\ntrigger: x\n---\n\nx\n";
        let skill = |more: &[(&str, &str)]| {
            let mut all = vec![("skills/s/SKILL.md", text)];
            all.extend(more);
            files(&all)
        };
        let own = skill(&[
            ("skills/s/Notes.md", "1"),
            ("skills/s/notes.md", "2"),
            ("skills/s/refs/a.md", "3"),
        ]);
        let mut here = Files::new();
        assert_eq!(join(&own, &mut here), (1, 0));
        assert!(!here.contains_key("skills/s/notes.md"));
        let left_out = |here: &Files| {
            let plan = Contents::read(own.clone()).joining(here, &[]);
            assert!(plan.files.is_empty() && plan.added + plan.beside == 0);
            let left_out = plan.left_out.into_iter();
            left_out.map(|p| (p.path, p.reason)).collect::<Vec<_>>()
        };
        assert_eq!(left_out(&here), []);
        // The same notes, and a folder written in another way with something else in it.
        let there = skill(&[("skills/s/NOTES.md", "1"), ("skills/s/Refs/b.md", "4")]);
        assert_eq!(
            left_out(&there),
            [
                ("skills/s/notes.md".to_owned(), "same_name"),
                ("skills/s/refs/a.md".to_owned(), "same_name")
            ]
        );
        let mut there = skill(&[("skills/s/NOTES.md", "other")]);
        assert_eq!(join(&own, &mut there), (0, 1));
        assert_eq!(there["skills/s-2/Notes.md"], b"1");
    }

    #[test]
    fn a_number_never_takes_the_place_of_another_item_of_the_same_copy() {
        let (one, two, here) = (text("A", "1"), text("A", "2"), text("A", "3"));
        let own = files(&[("prompts/a.en.md", &one), ("prompts/a-2.en.md", &two)]);
        let mut here = files(&[("prompts/a.en.md", &here)]);
        assert_eq!(join(&own, &mut here), (1, 1));
        assert_eq!(here["prompts/a-2.en.md"], two.as_bytes());
        assert_eq!(here["prompts/a-3.en.md"], one.as_bytes());
    }

    #[test]
    fn what_another_library_has_is_not_brought() {
        let one = text("A", "1");
        let own = Contents::read(files(&[
            ("prompts/a.en.md", &one),
            ("prompts/b.en.md", &one),
        ]));
        let there = files(&[("prompts/a.en.md", &one)]);
        let plan = own.joining(&Files::new(), &[there]);
        assert_eq!(plan.files.keys().collect::<Vec<_>>(), ["prompts/b.en.md"]);
    }

    #[test]
    fn numbers_fit_in_a_name() {
        assert_eq!(numbered("a", 1), "a");
        assert_eq!(numbered("a", 12), "a-12");
        let long = "a".repeat(place::MAX_SLUG);
        assert!(place::is_slug(&numbered(&long, 100)));
        let kind = ItemKind::Prompt.folder();
        let list = |item: &str| format!("name: L\nitems:\n- {kind}/{item}\n");
        assert!(same_collection(
            list("a").as_bytes(),
            list("a-2").as_bytes()
        ));
        assert!(!same_collection(
            list("a").as_bytes(),
            list("b-2").as_bytes()
        ));
        assert!(!same_collection(
            list("a-2").as_bytes(),
            list("a").as_bytes()
        ));
    }
}
