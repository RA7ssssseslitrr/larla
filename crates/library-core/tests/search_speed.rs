//! How long the search takes with a big library. Run it on purpose, in release mode:
//! `cargo test --release -p library-core --test search_speed -- --ignored --nocapture`

use std::time::{Duration, Instant};

use library_core::Lang;
use library_core::safety::for_ai;
use library_core::safety::secrets::covered_text;
use library_core::search::{Doc, Index};

struct Item {
    title: String,
    description: String,
    searches: Vec<String>,
    tags: Vec<String>,
    body: String,
}

/// The same numbers every time, without a crate for it.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % n
    }

    /// A few words appear all the time and most of them almost never, as in any language.
    fn word<'a>(&mut self, words: &'a [String]) -> &'a str {
        let part = self.below(1 << 20) as f64 / f64::from(1 << 20);
        &words[((words.len() as f64).powf(part) - 1.0) as usize % words.len()]
    }

    fn text(&mut self, words: &[String], length: usize) -> String {
        (0..length)
            .map(|_| self.word(words))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn vocabulary(dice: &mut Dice, count: usize) -> Vec<String> {
    let common = "contrato alquiler correo email cliente meeting report resumir presupuesto viaje receta código review \
                  difficult customer notes examen foto image wedding plan semana trabajo budget";
    let mut words: Vec<String> = common.split_whitespace().map(str::to_owned).collect();
    let syllables = [
        "ca", "re", "ti", "mó", "sun", "ter", "la", "pre", "con", "do", "vi", "ña", "ble", "gra",
        "lu", "for", "est", "ing",
    ];
    while words.len() < count {
        let parts = 2 + dice.below(4);
        words.push(
            (0..parts)
                .map(|_| syllables[dice.below(syllables.len())])
                .collect(),
        );
    }
    words
}

fn library(items: usize, words_of_body: usize) -> Vec<Item> {
    let mut dice = Dice(42);
    let words = vocabulary(&mut dice, 60_000);
    (0..items)
        .map(|_| Item {
            title: dice.text(&words, 6),
            description: dice.text(&words, 20),
            searches: (0..4).map(|_| dice.text(&words, 6)).collect(),
            tags: (0..4).map(|_| dice.text(&words, 1)).collect(),
            body: dice.text(&words, words_of_body),
        })
        .collect()
}

fn doc(item: &Item) -> Doc<'_> {
    Doc {
        title: &item.title,
        description: &item.description,
        searches: &item.searches,
        tags: &item.tags,
        body: &item.body,
    }
}

#[test]
#[ignore = "only means something in release mode"]
fn a_library_of_twenty_thousand_items_in_two_languages() {
    let (build, slowest, _) = measure(&library(40_000, 0));
    assert!(build < Duration::from_secs(2), "{build:?}");
    assert!(slowest < Duration::from_millis(20), "{slowest:?}");
}

/// As many as somebody can have, with bodies as long as the ones of the community library.
#[test]
#[ignore = "only means something in release mode"]
fn three_thousand_texts_with_their_bodies() {
    let items = library(3_000, 300);
    let start = Instant::now();
    for item in &items {
        // What the program does with each text before the search reads it.
        std::hint::black_box(covered_text(&for_ai(&item.body)));
    }
    println!("bodies as an AI receives them: {:?}", start.elapsed());
    let (build, slowest, change) = measure(&items);
    assert!(build < Duration::from_secs(1), "{build:?}");
    assert!(slowest < Duration::from_millis(20), "{slowest:?}");
    assert!(change < Duration::from_millis(100), "{change:?}");
}

/// How long it takes to build the index, to answer the slowest query and to change one item.
fn measure(items: &[Item]) -> (Duration, Duration, Duration) {
    let docs = || {
        items.iter().enumerate().map(|(i, item)| {
            (
                i as u32,
                if i % 2 == 0 { Lang::Es } else { Lang::En },
                doc(item),
            )
        })
    };

    let start = Instant::now();
    let mut index = Index::build(docs());
    let build = start.elapsed();
    println!("build of {} texts: {build:?}", index.len());

    let queries = [
        "contrato",
        "emial dificil",
        "revisar mi contrato de alquiler",
        "write a difficult email to an angry customer about the report",
        "llevo tres años en la empresa, hago el trabajo de dos personas y cobro lo mismo que cuando entré. Quiero hablar \
         con mi jefa para que me pague más pero me da pánico y no sé ni cómo empezar",
        "会議の議事録を書きたい",
        "preciso resumir um email longo",
    ];
    let mut slowest = Duration::ZERO;
    for query in queries {
        let mut times: Vec<Duration> = (0..21)
            .map(|_| {
                let start = Instant::now();
                std::hint::black_box(index.search(query));
                start.elapsed()
            })
            .collect();
        times.sort();
        slowest = slowest.max(times[10]);
        println!(
            "{:>8.2} ms, {:>5} found: {query}",
            times[10].as_secs_f64() * 1000.0,
            index.search(query).len()
        );
    }

    let start = Instant::now();
    index.upsert(7, Lang::Es, doc(&items[8]));
    let change = start.elapsed();
    println!("one item changed: {change:?}");
    let start = Instant::now();
    index.update(&[], docs().take(500));
    println!("500 items changed: {:?}", start.elapsed());
    (build, slowest, change)
}
