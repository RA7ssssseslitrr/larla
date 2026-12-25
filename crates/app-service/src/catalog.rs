//! Everything there is in every library, in memory: what lists, filters and searches look at.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

use app_shared::{Facet, Facets, ItemCard, ItemRef, ItemsPage, ItemsQuery, Sort};
use library_core::checks::Severity;
use library_core::safety::for_a_list;
use library_core::search::{Doc, Index, line_with};
use library_core::{ItemKind, ItemPath, Lang, checks, text};
use library_store::{Snapshot, StoredItem, StoredText};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::given::handed;
use crate::state::{Activity, key};

/// One text inside the search index.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TextId {
    pub library: Arc<str>,
    pub path: ItemPath,
    pub lang: Lang,
}

/// What is looked at to find a text and to put it in order.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Words {
    title: String,
    description: String,
    searches: Vec<String>,
    tags: Vec<String>,
    body: String,
}

/// The texts of a library that an AI does not receive as they are, because they have a key or something that is not seen.
/// They are found and put in order by what is given of them: with the rest, an AI that asks many times reads it letter by
/// letter. There are few or none.
type Covered = BTreeMap<ItemPath, Vec<(Lang, Words)>>;

pub struct Shelf {
    pub snapshot: Arc<Snapshot>,
    pub looked_at: Instant,
    covered: Arc<Covered>,
}

#[derive(Default)]
pub struct Catalog {
    pub shelves: BTreeMap<String, Shelf>,
    index: Option<Index<TextId>>,
    /// Whether a text has something to look at before using it, by its content.
    warnings: HashMap<String, bool>,
    pub support: crate::support::Known,
}

/// How well a text answers a search.
#[derive(Clone, Copy, Default)]
struct Found {
    score: f32,
    /// Some of the words is in the title, the searches, the description or the tags.
    beyond_body: bool,
}

/// To sort titles as people do: without capitals or accents.
fn fold(s: &str) -> String {
    s.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}

/// The text and its help, which an AI reads apart: a block of code can begin in one and end in the other.
fn parts(body: &str) -> [&str; 2] {
    text::split_help(body).into()
}

/// The words of a text as an AI receives them, if they are not the ones that it has.
fn covered(t: &StoredText) -> Option<Words> {
    let of = |texts: &[String]| texts.iter().map(|t| handed(t)).collect();
    let meta = &t.item.meta;
    let body = parts(&t.item.body);
    let given = body.map(handed);
    let words = Words {
        title: handed(&meta.title),
        description: handed(&meta.description),
        searches: of(&meta.searches),
        tags: of(&meta.tags),
        body: given.join("\n"),
    };
    let same = words.title == meta.title
        && words.description == meta.description
        && words.searches == meta.searches
        && words.tags == meta.tags
        && given == body;
    (!same).then_some(words)
}

/// The same for many texts. Every word is read, so when there are many each processor takes a part.
fn covered_all(texts: &[&StoredText]) -> Vec<Option<Words>> {
    let processors = std::thread::available_parallelism().map_or(1, usize::from);
    let size = texts.len().div_ceil(processors).max(50);
    let of = |part: &[&StoredText]| -> Vec<Option<Words>> {
        part.iter().map(|text| covered(text)).collect()
    };
    if texts.len() <= size {
        return of(texts);
    }
    std::thread::scope(|scope| {
        let parts = texts.chunks(size);
        let parts: Vec<_> = parts.map(|p| (p, scope.spawn(move || of(p)))).collect();
        let done = parts
            .into_iter()
            .map(|(p, thread)| thread.join().unwrap_or_else(|_| of(p)));
        done.flatten().collect()
    })
}

fn words_in<'a>(all: &'a Covered, path: &ItemPath, lang: Lang) -> Option<&'a Words> {
    let of_it = all.get(path)?.iter().find(|(l, _)| *l == lang);
    of_it.map(|(_, words)| words)
}

fn title<'a>(all: &'a Covered, path: &ItemPath, t: &'a StoredText) -> &'a str {
    let covered = words_in(all, path, t.item.lang).map(|words| &words.title);
    covered.unwrap_or(&t.item.meta.title)
}

/// One that only has letters that are not seen would leave an empty line.
pub fn title_to_show(title: &str, path: &ItemPath) -> String {
    Some(for_a_list(title))
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| path.slug.clone())
}

impl Catalog {
    pub fn put(&mut self, library: &str, snapshot: Arc<Snapshot>) {
        let id: Arc<str> = library.into();
        let (before, known) = match self.shelves.remove(library) {
            Some(shelf) => (Some(shelf.snapshot), shelf.covered),
            None => (None, Arc::default()),
        };
        let contents = |s: &Snapshot| -> HashMap<TextId, String> {
            s.items
                .iter()
                .flat_map(|(path, item)| item.texts.iter().map(move |t| (path, t)))
                .map(|(path, t)| {
                    (
                        TextId {
                            library: id.clone(),
                            path: path.clone(),
                            lang: t.item.lang,
                        },
                        t.content_id(),
                    )
                })
                .collect()
        };
        let old = before.as_deref().map(contents).unwrap_or_default();
        let new = contents(&snapshot);
        let gone: Vec<TextId> = old
            .keys()
            .filter(|id| !new.contains_key(*id))
            .cloned()
            .collect();
        let mut changed = Vec::new();
        let mut now = Covered::new();
        let mut keep = |path: &ItemPath, lang: Lang, words: Option<Words>| {
            if let Some(words) = words {
                now.entry(path.clone()).or_default().push((lang, words));
            }
        };
        for (path, item) in &snapshot.items {
            for t in &item.texts {
                let lang = t.item.lang;
                let id = TextId {
                    library: id.clone(),
                    path: path.clone(),
                    lang,
                };
                if old.get(&id) == Some(&t.content_id()) {
                    keep(path, lang, words_in(&known, path, lang).cloned());
                } else {
                    changed.push((id, path, t));
                }
            }
        }
        let texts: Vec<&StoredText> = changed.iter().map(|(_, _, t)| *t).collect();
        for ((_, path, t), words) in changed.iter().zip(covered_all(&texts)) {
            keep(path, t.item.lang, words);
        }
        // Changing a few is quick; when most of them change, starting again is quicker.
        let few = self
            .index
            .as_mut()
            .filter(|index| changed.len() * 4 < index.len());
        let changed = changed
            .into_iter()
            .map(|(id, path, t)| (id, t.item.lang, doc(&now, path, t)));
        let again = few.map(|index| index.update(&gone, changed)).is_none();
        self.shelves.insert(
            library.to_owned(),
            Shelf {
                snapshot,
                looked_at: Instant::now(),
                covered: Arc::new(now),
            },
        );
        if again {
            self.index = Some(Index::build(self.shelves.iter().flat_map(
                |(library, shelf)| {
                    let id: Arc<str> = library.as_str().into();
                    shelf.snapshot.items.iter().flat_map(move |(path, item)| {
                        let id = id.clone();
                        item.texts.iter().map(move |t| {
                            (
                                TextId {
                                    library: id.clone(),
                                    path: path.clone(),
                                    lang: t.item.lang,
                                },
                                t.item.lang,
                                doc(&shelf.covered, path, t),
                            )
                        })
                    })
                },
            )));
        }
    }

    pub fn remove(&mut self, library: &str) {
        if let (Some(shelf), Some(index)) = (self.shelves.remove(library), self.index.as_mut()) {
            let id: Arc<str> = library.into();
            let texts = shelf
                .snapshot
                .items
                .iter()
                .flat_map(|(path, item)| item.texts.iter().map(move |t| (path, t.item.lang)));
            let gone: Vec<TextId> = texts
                .map(|(path, lang)| TextId {
                    library: id.clone(),
                    path: path.clone(),
                    lang,
                })
                .collect();
            index.update(&gone, []);
        }
    }

    pub fn has_warnings(&mut self, t: &StoredText) -> bool {
        *self.warnings.entry(t.content_id()).or_insert_with(|| {
            checks::check(&t.item)
                .safety
                .iter()
                .any(|f| f.severity >= Severity::Warning)
        })
    }

    pub fn card(
        &mut self,
        library: &str,
        path: &ItemPath,
        item: &StoredItem,
        t: &StoredText,
        activity: &Activity,
    ) -> ItemCard {
        let key = key(library, path);
        let meta = &t.item.meta;
        ItemCard {
            item: ItemRef {
                library: library.to_owned(),
                path: path.clone(),
            },
            lang: t.item.lang,
            langs: item.texts.iter().map(|t| t.item.lang).collect(),
            title: title_to_show(&meta.title, path),
            description: for_a_list(&meta.description),
            category: meta.category.clone(),
            tags: meta.tags.clone(),
            level: meta.level,
            author: meta.author.as_deref().map(for_a_list),
            country: meta.country.clone(),
            ai_generated: meta.ai_generated,
            favorite: activity.favorites.contains(&key),
            used: activity.used.get(&key).map_or(0, |u| u.times),
            updated_at: t.updated_at,
            variables: text::blanks(text::split_help(&t.item.body).0).len() as u32,
            preview: text::beginning(&t.item.body, app_shared::PREVIEW),
            has_warnings: self.has_warnings(t),
            // Only the history knows it: see `Service::say_who_wrote`.
            written_by_ai: false,
            found_in: None,
        }
    }

    /// The page that a list shows. `lang` is the language of the person; `hidden` are kinds that they do not want to see.
    /// `away` says how far from the person a library is: of two texts with the same title, the nearest goes first.
    pub fn list(
        &mut self,
        query: &ItemsQuery,
        (lang, hidden): (Lang, &[ItemKind]),
        collection: Option<&[ItemRef]>,
        activity: &Activity,
        away: impl Fn(&str) -> u8,
    ) -> ItemsPage {
        struct Row<'a> {
            library: &'a str,
            path: &'a ItemPath,
            item: &'a StoredItem,
            text: &'a StoredText,
            title: &'a str,
            found: Found,
            order: usize,
            away: u8,
        }
        let lang = query.lang.unwrap_or(lang);
        let searching = !query.text.trim().is_empty();
        let mut scores: HashMap<(Arc<str>, ItemPath), Found> = HashMap::new();
        if searching {
            for hit in self.index.iter().flat_map(|i| i.search(&query.text)) {
                let best = scores.entry((hit.id.library, hit.id.path)).or_default();
                best.score = best.score.max(hit.score);
                best.beyond_body |= !hit.only_in_body;
            }
            // Words that the search leaves out («the»), or pieces of a word: whatever has them in its title. What there is in
            // the other libraries does not change what is found in the ones that the person chose; and each of the others
            // counts what it would give by itself.
            let hits = scores.iter().filter(|(_, found)| found.beyond_body);
            let with_hits: HashSet<Arc<str>> = hits.map(|((l, _), _)| l.clone()).collect();
            let chosen =
                |id: &str| query.libraries.is_empty() || query.libraries.iter().any(|l| l == id);
            let found = with_hits.iter().any(|id| chosen(id));
            for (id, shelf) in &self.shelves {
                let enough = if chosen(id) {
                    found
                } else {
                    with_hits.contains(id.as_str())
                };
                if !enough {
                    let wanted = fold(query.text.trim());
                    for (path, item) in &shelf.snapshot.items {
                        if item
                            .texts
                            .iter()
                            .any(|t| fold(title(&shelf.covered, path, t)).contains(&wanted))
                        {
                            let id = (id.as_str().into(), path.clone());
                            scores.entry(id).or_default().beyond_body = true;
                        }
                    }
                }
            }
        }
        let place: Option<HashMap<(&str, &ItemPath), usize>> = collection.map(|c| {
            c.iter()
                .enumerate()
                .map(|(n, i)| ((i.library.as_str(), &i.path), n))
                .collect()
        });

        // The snapshots are shared: this copy of the pointers lets `self` be used below.
        let shelves: Vec<(String, Arc<Snapshot>, Arc<Covered>)> = self
            .shelves
            .iter()
            .map(|(id, s)| (id.clone(), s.snapshot.clone(), s.covered.clone()))
            .collect();
        let mut facets = [const { BTreeMap::<String, u32>::new() }; 5];
        let mut rows = Vec::new();
        for (library, snapshot, covered) in &shelves {
            let id: Arc<str> = library.as_str().into();
            let away = away(library);
            for (path, item) in &snapshot.items {
                let found = match (searching, scores.get(&(id.clone(), path.clone()))) {
                    (true, None) => continue,
                    (_, found) => found.copied().unwrap_or_default(),
                };
                let order = match &place {
                    Some(p) => match p.get(&(library.as_str(), path)) {
                        Some(n) => *n,
                        None => continue,
                    },
                    None => 0,
                };
                let text = item.best(Some(lang));
                let meta = &text.item.meta;
                if (query.only_lang && text.item.lang != lang)
                    || (query.favorites && !activity.favorites.contains(&key(library, path)))
                    || query
                        .country
                        .as_ref()
                        .is_some_and(|c| meta.country.as_ref() != Some(c))
                    || (query.kinds.is_empty() && hidden.contains(&path.kind))
                {
                    continue;
                }
                let any = |wanted: &[String], has: Option<&str>| {
                    wanted.is_empty() || has.is_some_and(|h| wanted.iter().any(|w| w == h))
                };
                let passes = [
                    any(&query.libraries, Some(library)),
                    query.kinds.is_empty() || query.kinds.contains(&path.kind),
                    any(&query.categories, meta.category.as_deref()),
                    query.levels.is_empty()
                        || meta.level.is_some_and(|l| query.levels.contains(&l)),
                    query.tags.iter().all(|t| meta.tags.contains(t)),
                ];
                // What each filter would leave: everything that passes the others.
                let others = |n: usize| passes.iter().enumerate().all(|(i, p)| i == n || *p);
                let mut count = |n: usize, value: &str| {
                    if others(n) {
                        *facets[n].entry(value.to_owned()).or_default() += 1;
                    }
                };
                count(0, library);
                count(1, path.kind.as_str());
                if let Some(c) = &meta.category {
                    count(2, c);
                }
                if let Some(l) = meta.level {
                    count(3, l.as_str());
                }
                // Tags add up: each one more leaves fewer.
                if passes.iter().all(|p| *p) {
                    for t in meta.tags.iter().collect::<HashSet<_>>() {
                        *facets[4].entry(t.clone()).or_default() += 1;
                    }
                    rows.push(Row {
                        library,
                        path,
                        item,
                        text,
                        title: title(covered, path, text),
                        found,
                        order,
                        away,
                    });
                }
            }
        }

        // Somebody else can give a text the title of one of the person.
        let title = |r: &Row| (fold(r.title), r.away);
        let typed = fold(query.text.trim());
        match query.sort {
            // Whoever types a title wants that text, although others have those words more times.
            Sort::Best if searching => rows.sort_by_cached_key(|r| {
                let title = title(r);
                let place = if title.0 == typed {
                    (0, r.away)
                } else if typed.chars().nth(2).is_some() && title.0.starts_with(&typed) {
                    (1, 0)
                } else {
                    (2, 0)
                };
                // It is never negative, so its bits are in the same order.
                (place, Reverse(r.found.score.to_bits()), title)
            }),
            Sort::Best if place.is_some() => rows.sort_by_key(|r| r.order),
            Sort::Best | Sort::Title => rows.sort_by_cached_key(title),
            Sort::Newest => rows.sort_by_cached_key(|r| (Reverse(r.text.updated_at), title(r))),
            Sort::MostUsed => rows.sort_by_cached_key(|r| {
                let used = activity
                    .used
                    .get(&key(r.library, r.path))
                    .map_or(0, |u| u.times);
                (Reverse(used), title(r))
            }),
        }
        let limit = match query.limit {
            0 => 60,
            n => n.min(200),
        } as usize;
        let total = rows.len() as u32;
        let items = rows
            .into_iter()
            .skip(query.offset as usize)
            .take(limit)
            .map(|r| {
                let mut card = self.card(r.library, r.path, r.item, r.text, activity);
                if searching && !r.found.beyond_body {
                    // It can be only in another of its languages.
                    let texts = std::iter::once(r.text).chain(&r.item.texts);
                    card.found_in = texts
                        .map(|t| parts(&t.item.body).map(handed).join("\n"))
                        .filter_map(|body| line_with(&query.text, &body))
                        .map(|line| for_a_list(&line))
                        .next();
                }
                card
            })
            .collect();
        let [libraries, kinds, categories, levels, tags] = facets.map(|f| {
            let mut list: Vec<Facet> = f
                .into_iter()
                .map(|(value, count)| Facet { value, count })
                .collect();
            list.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.value.cmp(&b.value)));
            list.truncate(100);
            list
        });
        ItemsPage {
            items,
            total,
            facets: Facets {
                libraries,
                kinds,
                categories,
                levels,
                tags,
            },
        }
    }
}

fn doc<'a>(all: &'a Covered, path: &ItemPath, t: &'a StoredText) -> Doc<'a> {
    let meta = &t.item.meta;
    match words_in(all, path, t.item.lang) {
        Some(words) => Doc {
            title: &words.title,
            description: &words.description,
            searches: &words.searches,
            tags: &words.tags,
            body: &words.body,
        },
        None => Doc {
            title: &meta.title,
            description: &meta.description,
            searches: &meta.searches,
            tags: &meta.tags,
            body: &t.item.body,
        },
    }
}
