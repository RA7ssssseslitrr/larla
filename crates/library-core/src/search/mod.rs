//! Search for people who do not know the exact words: accents, capitals, small typos, synonyms, four languages and
//! Japanese without blanks between words.

mod dictionary;
mod line;
mod synonyms;
mod words;

use std::collections::{HashMap, HashSet};

use dictionary::{Dictionary, MOST_TYPOS};
pub use line::line_with;

use crate::Lang;

/// What the search reads of an item in one language.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Doc<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub searches: &'a [String],
    pub tags: &'a [String],
    pub body: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit<Id> {
    pub id: Id,
    pub score: f32,
    /// None of the words is in the title, the searches, the description or the tags.
    pub only_in_body: bool,
}

const FIELDS: usize = 5;
/// How much a word counts in the title, the searches, the description, the tags and the body.
const FIELD_WEIGHTS: [f32; FIELDS] = [3.0, 3.0, 2.0, 1.0, 0.5];
/// Long as it is, almost every body has some word of the query, or one that looks like it. So typos do not count in it,
/// and an item is found by its body alone only if all the words are there. This cannot depend on what the other items
/// say: an AI that asks many times would learn it from what is found.
const BODY: usize = 4;

// The formula is BM25+, the usual one in search engines, with its usual numbers.
/// How slowly a repeated word stops counting.
const REPETITION: f32 = 1.2;
/// How much a long text loses compared with a short one.
const LENGTH: f32 = 0.7;
/// What a match is worth at the very least, however long the text.
const FLOOR: f32 = 0.5;

/// What a longer word that starts like the one in the query is worth, next to the word itself.
const PREFIX_WEIGHT: f32 = 0.375;
/// What a word with a typo is worth.
const TYPO_WEIGHT: f32 = 0.45;
/// Shorter words are not completed: «no» would find «notario».
const SHORTEST_PREFIX: usize = 3;

/// A query with more words is a whole text pasted by mistake: the rest is not read.
const LONGEST_QUERY: usize = 100;

/// An item that has a word, and how many times in each field.
#[derive(Clone, Copy)]
struct Posting {
    item: u32,
    times: [u8; FIELDS],
}

/// The items with a word, or with any word of a group of synonyms.
#[derive(Default)]
struct List {
    postings: Vec<Posting>,
    /// How many items have it in each field.
    items: [u32; FIELDS],
}

/// A list to read for a word of the query, and how much it counts.
struct Wanted {
    list: u32,
    weight: f32,
    /// It is only there because the word can have a typo.
    is_typo: bool,
}

impl Wanted {
    fn new(list: u32, weight: f32) -> Self {
        Wanted {
            list,
            weight,
            is_typo: false,
        }
    }
}

/// An index in memory. `Id` is whatever tells an item and its language apart for whoever uses it: give each one once.
pub struct Index<Id> {
    /// The items by their number. A removed item leaves its number free for the next one.
    ids: Vec<Option<Id>>,
    /// How many different words each item has in each field, counting the synonyms.
    lengths: Vec<[u16; FIELDS]>,
    total_lengths: [u64; FIELDS],
    count: usize,
    dictionary: Dictionary,
    /// Two lists for each group of synonyms ([`main_list`] and [`other_list`]) and then one for each other word.
    lists: Vec<List>,
}

/// The items with any word of a group of synonyms.
const fn main_list(group: usize) -> usize {
    group * 2
}

/// The items with a word of a group in the languages that only reach out (see `synonyms.json`).
const fn other_list(group: usize) -> usize {
    group * 2 + 1
}

/// The words of an item, field by field. It is reused from one item to the next.
#[derive(Default)]
struct Reader {
    joined: String,
    fields: [String; FIELDS],
}

impl Reader {
    fn read(&mut self, doc: &Doc<'_>) {
        let [title, searches, description, tags, body] = &mut self.fields;
        words::normalize(doc.title, title);
        words::normalize(doc.description, description);
        words::normalize(doc.body, body);
        for (list, out) in [(doc.searches, searches), (doc.tags, tags)] {
            self.joined.clear();
            for text in list {
                self.joined.push_str(text);
                self.joined.push('\n');
            }
            words::normalize(&self.joined, out);
        }
    }
}

impl<Id: Clone> Index<Id> {
    pub fn build<'a>(docs: impl IntoIterator<Item = (Id, Lang, Doc<'a>)>) -> Self {
        let groups = synonyms::all();
        let mut index = Index {
            ids: Vec::new(),
            lengths: Vec::new(),
            total_lengths: [0; FIELDS],
            count: 0,
            dictionary: Dictionary::default(),
            lists: Vec::new(),
        };
        index.lists.resize_with(groups.len() * 2, List::default);

        // A map is faster than the sorted dictionary while everything is new.
        let mut known: HashMap<Box<str>, u32> = HashMap::new();
        for (i, group) in groups.iter().enumerate() {
            known.extend(
                group
                    .words
                    .iter()
                    .map(|w| (w.as_str().into(), main_list(i) as u32)),
            );
            known.extend(
                group
                    .more
                    .iter()
                    .map(|w| (w.as_str().into(), other_list(i) as u32)),
            );
        }
        let mut reader = Reader::default();
        for (id, _, doc) in docs {
            reader.read(&doc);
            index.ids.push(Some(id));
            index.lengths.push([0; FIELDS]);
            index.fill(index.ids.len() - 1, &reader, |word, new| {
                match known.get(word) {
                    Some(list) => *list,
                    None => {
                        known.insert(word.into(), new);
                        new
                    }
                }
            });
        }
        for list in &mut index.lists {
            list.postings.shrink_to_fit();
        }
        index.dictionary = Dictionary::new(known);
        index
    }

    /// Notes the words of an item. `list_of` gives the list of a word; if the word is new, the number it is given.
    fn fill(&mut self, item: usize, reader: &Reader, mut list_of: impl FnMut(&str, u32) -> u32) {
        let groups = synonyms::all();
        let mut lengths = [0u16; FIELDS];
        let mut words = Vec::new();
        for (field, text) in reader.fields.iter().enumerate() {
            words.clear();
            words::split(text, &mut words);
            let mut length = 0;
            for word in &words {
                let list = list_of(word, self.lists.len() as u32) as usize;
                if list == self.lists.len() {
                    self.lists.push(List::default());
                }
                // A word counts as its whole group, so the length counts the whole group too.
                match groups.get(list / 2) {
                    Some(group) => {
                        if self.note(main_list(list / 2), item, field) {
                            length += group.words.len();
                        }
                        if list == other_list(list / 2) && self.note(list, item, field) {
                            length += group.more.len();
                        }
                    }
                    None => length += usize::from(self.note(list, item, field)),
                }
            }
            lengths[field] = u16::try_from(length).unwrap_or(u16::MAX);
            self.total_lengths[field] += u64::from(lengths[field]);
        }
        self.lengths[item] = lengths;
        self.count += 1;
    }

    /// Notes one word of an item. True if it is the first time in that field.
    fn note(&mut self, list: usize, item: usize, field: usize) -> bool {
        let list = &mut self.lists[list];
        let item = item as u32;
        // The words of an item are noted together, so if the item is already here, it is the last one.
        if list.postings.last().is_none_or(|p| p.item != item) {
            list.postings.push(Posting {
                item,
                times: [0; FIELDS],
            });
        }
        let Some(posting) = list.postings.last_mut() else {
            return false;
        };
        let first = posting.times[field] == 0;
        posting.times[field] = posting.times[field].saturating_add(1);
        list.items[field] += u32::from(first);
        first
    }

    /// The best first. Empty if the query has no useful word. Equal scores keep the order of the items in the index.
    pub fn search(&self, query: &str) -> Vec<Hit<Id>> {
        let mut scores = Scores {
            sums: vec![0.0; self.ids.len()],
            words: vec![(0, 0); self.ids.len()],
            beyond_body: vec![false; self.ids.len()],
        };
        let wanted = self.read_query(query);
        for (i, lists) in wanted.iter().enumerate() {
            for list in lists {
                self.score(list, i as u16 + 1, &mut scores);
            }
        }
        // An item with all the words of the query goes before one that repeats a single word many times.
        let mut best: Vec<Hit<&Id>> = Vec::new();
        for (i, id) in self.ids.iter().enumerate() {
            let words = scores.words[i].1;
            let score = scores.sums[i] * f32::from(words);
            let only_in_body = !scores.beyond_body[i];
            if let Some(id) = id
                && score > 0.0
                && (!only_in_body || usize::from(words) == wanted.len())
            {
                best.push(Hit {
                    id,
                    score,
                    only_in_body,
                });
            }
        }
        best.sort_by(|a, b| b.score.total_cmp(&a.score));
        best.into_iter()
            .map(|hit| Hit {
                id: hit.id.clone(),
                score: hit.score,
                only_in_body: hit.only_in_body,
            })
            .collect()
    }

    /// For each word of the query, the lists to read and how much each one counts.
    fn read_query(&self, query: &str) -> Vec<Vec<Wanted>> {
        let mut text = String::new();
        words::normalize(query, &mut text);
        let mut words = Vec::new();
        words::split(&text, &mut words);
        let mut seen = HashSet::new();
        words.retain(|w| seen.insert(*w));
        words.truncate(LONGEST_QUERY);
        words
            .iter()
            .map(|word| self.lists_for(word, &words))
            .collect()
    }

    fn lists_for(&self, word: &str, query: &[&str]) -> Vec<Wanted> {
        let mut wanted = Vec::new();
        if let Some(list) = self.dictionary.get(word) {
            wanted.push(Wanted::new(list, 1.0));
            self.add_group(list, query, &mut wanted);
        }
        // In Japanese one different letter is another word, and the pieces of two letters already find the longer ones.
        if !words::is_japanese(word) {
            self.add_similar(word, &mut wanted);
        }
        // Words of the same group share their list, and reading it once is enough.
        let mut merged: Vec<Wanted> = Vec::with_capacity(wanted.len());
        let mut places = HashMap::new();
        for one in wanted {
            match places
                .get(&one.list)
                .and_then(|p: &usize| merged.get_mut(*p))
            {
                Some(same) => {
                    same.weight += one.weight;
                    same.is_typo &= one.is_typo;
                }
                None => {
                    places.insert(one.list, merged.len());
                    merged.push(one);
                }
            }
        }
        merged
    }

    /// Words that start like this one, and words that are this one with a typo.
    fn add_similar(&self, word: &str, wanted: &mut Vec<Wanted>) {
        let letters = word.chars().count();
        let completes = letters >= SHORTEST_PREFIX;
        if completes {
            for found in self
                .dictionary
                .starting_with(word)
                .filter(|w| w.text.len() > word.len())
            {
                let length = found.text.chars().count();
                let extra = (length - letters) as f32;
                wanted.push(Wanted::new(
                    found.list,
                    PREFIX_WEIGHT * length as f32 / (length as f32 + 0.3 * extra),
                ));
            }
        }
        let most = match letters {
            0..=3 => return,
            4..=7 => 1,
            _ => MOST_TYPOS,
        };
        self.dictionary.similar_to(word, most, |found, typos| {
            if typos > 0 && !(completes && found.text.starts_with(word)) {
                let length = found.text.chars().count() as f32;
                wanted.push(Wanted {
                    list: found.list,
                    weight: TYPO_WEIGHT * length / (length + typos as f32),
                    is_typo: true,
                });
            }
        });
    }

    /// A word in Portuguese or Japanese also asks for its synonyms, to reach what is written in Spanish and English.
    /// All of them together count as much as the word itself: if not, they would bury what is in its own language.
    fn add_group(&self, list: u32, query: &[&str], wanted: &mut Vec<Wanted>) {
        let place = list as usize / 2;
        let Some(group) = synonyms::all()
            .get(place)
            .filter(|_| list as usize == other_list(place))
        else {
            return;
        };
        let missing = |words: &[String]| {
            words
                .iter()
                .filter(|w| !query.contains(&w.as_str()))
                .count() as f32
        };
        let (main, other) = (missing(&group.words), missing(&group.more));
        if main + other > 0.0 {
            wanted.push(Wanted::new(main_list(place) as u32, main / (main + other)));
            wanted.push(Wanted::new(list, other / (main + other)));
        }
    }

    /// Adds what a list is worth to the items in it. `word` is the number of the word of the query, from one.
    fn score(&self, wanted: &Wanted, word: u16, scores: &mut Scores) {
        let list = &self.lists[wanted.list as usize];
        let fields = if wanted.is_typo { BODY } else { FIELDS };
        let count = self.count as f32;
        let mut worth = [0.0; FIELDS];
        let mut per_length = [0.0; FIELDS];
        for field in 0..fields {
            let items = list.items[field] as f32;
            let rarity = (1.0 + (count - items + 0.5) / (items + 0.5)).ln();
            worth[field] = wanted.weight * FIELD_WEIGHTS[field] * rarity;
            let average = self.total_lengths[field] as f32 / count;
            per_length[field] = if average > 0.0 {
                REPETITION * LENGTH / average
            } else {
                0.0
            };
        }
        for posting in &list.postings {
            let item = posting.item as usize;
            let mut sum = 0.0;
            for field in 0..fields {
                if posting.times[field] > 0 {
                    let times = f32::from(posting.times[field]);
                    let length = f32::from(self.lengths[item][field]);
                    let slow = REPETITION * (1.0 - LENGTH) + per_length[field] * length;
                    sum += worth[field] * (FLOOR + times * (REPETITION + 1.0) / (times + slow));
                }
            }
            let has = |fields: &[u8]| fields.iter().any(|times| *times > 0);
            if !has(&posting.times[..fields]) {
                continue;
            }
            scores.sums[item] += sum;
            scores.beyond_body[item] |= has(&posting.times[..BODY]);
            let (last, words) = &mut scores.words[item];
            if *last != word {
                *last = word;
                *words += 1;
            }
        }
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
}

struct Scores {
    sums: Vec<f32>,
    /// For each item, the last word of the query that was found in it and how many different ones were.
    words: Vec<(u16, u16)>,
    /// Whether some word is in another field than the body.
    beyond_body: Vec<bool>,
}

/// Changing some items without building everything again. The result finds the same as a new index.
impl<Id: Clone + PartialEq> Index<Id> {
    /// Adds an item, or puts it in the place of the one with the same id.
    pub fn upsert(&mut self, id: Id, lang: Lang, doc: Doc<'_>) {
        self.update(&[], [(id, lang, doc)]);
    }

    /// False if it was not there.
    pub fn remove(&mut self, id: &Id) -> bool {
        let before = self.count;
        self.update(std::slice::from_ref(id), []);
        self.count < before
    }

    /// Many changes at once. It reads the whole index once, whether one item changes or hundreds do; if most of them
    /// change, `build` is better.
    pub fn update<'a>(
        &mut self,
        removed: &[Id],
        changed: impl IntoIterator<Item = (Id, Lang, Doc<'a>)>,
    ) {
        let changed: Vec<_> = changed.into_iter().collect();
        let places: Vec<usize> = removed.iter().filter_map(|id| self.place(id)).collect();
        let replaced = changed.iter().filter_map(|(id, _, _)| self.place(id));
        self.forget(&places.iter().copied().chain(replaced).collect());
        for place in places {
            self.ids[place] = None;
        }

        let mut dictionary = std::mem::take(&mut self.dictionary);
        let mut reader = Reader::default();
        for (i, (id, _, doc)) in changed.iter().enumerate() {
            // The same item twice: the last one counts.
            if changed[i + 1..].iter().any(|(later, _, _)| later == id) {
                continue;
            }
            let place = self
                .place(id)
                .or_else(|| self.ids.iter().position(Option::is_none))
                .unwrap_or(self.ids.len());
            if place == self.ids.len() {
                self.ids.push(None);
                self.lengths.push([0; FIELDS]);
            }
            self.ids[place] = Some(id.clone());
            reader.read(doc);
            self.fill(place, &reader, |word, new| dictionary.get_or_add(word, new));
        }
        self.dictionary = dictionary;
    }

    fn place(&self, id: &Id) -> Option<usize> {
        self.ids.iter().position(|i| i.as_ref() == Some(id))
    }

    /// Takes the words of some items out of the lists.
    fn forget(&mut self, places: &HashSet<usize>) {
        if places.is_empty() {
            return;
        }
        let mut gone = vec![false; self.ids.len()];
        for place in places {
            gone[*place] = true;
            for (total, length) in self.total_lengths.iter_mut().zip(self.lengths[*place]) {
                *total -= u64::from(length);
            }
        }
        for list in &mut self.lists {
            let items = &mut list.items;
            list.postings.retain(|p| {
                let stays = !gone[p.item as usize];
                if !stays {
                    for (items, times) in items.iter_mut().zip(p.times) {
                        *items -= u32::from(times > 0);
                    }
                }
                stays
            });
        }
        self.count -= places.len();
    }
}
