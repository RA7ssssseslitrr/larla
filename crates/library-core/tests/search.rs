//! What somebody notices when searching: accents, typos, synonyms, languages, and items that change.

use library_core::Lang;
use library_core::search::{Doc, Index, line_with};

struct Item {
    id: &'static str,
    lang: Lang,
    title: String,
    description: String,
    searches: Vec<String>,
    tags: Vec<String>,
}

fn item(
    id: &'static str,
    lang: Lang,
    title: &str,
    description: &str,
    searches: &[&str],
    tags: &[&str],
) -> Item {
    let own = |list: &[&str]| list.iter().map(|s| s.to_string()).collect();
    Item {
        id,
        lang,
        title: title.into(),
        description: description.into(),
        searches: own(searches),
        tags: own(tags),
    }
}

fn doc(item: &Item) -> Doc<'_> {
    Doc {
        title: &item.title,
        description: &item.description,
        searches: &item.searches,
        tags: &item.tags,
        body: "",
    }
}

#[rustfmt::skip]
fn spanish_and_english() -> Vec<Item> {
    use Lang::{En, Es};
    vec![
        item("reply.es", Es, "Responder a un cliente enfadado", "Escribe una respuesta calmada y profesional a un cliente que se queja.",
            &["quiero responder a un cliente enfadado", "contestar una queja por email", "escribir un email difícil a un cliente"], &["email", "atencion-al-cliente", "quejas"]),
        item("reply.en", En, "Reply to an angry customer", "Writes a calm, professional reply to a customer who is complaining.",
            &["reply to an angry customer", "answer a complaint by email", "write a difficult email to a customer"], &["email", "customer-service", "complaints"]),
        item("summary.es", Es, "Resumir un email largo", "Convierte un email largo en tres puntos clave y una acción.",
            &["resumir un correo muy largo", "qué me piden en este email", "sacar lo importante de un email"], &["email", "resumen"]),
        item("summary.en", En, "Summarise a long email", "Turns a long email into three key points and one action.",
            &["summarise a very long email", "what is this email asking me", "get the important part of an email"], &["email", "summary"]),
        item("ollama.es", Es, "Primeros pasos con Ollama", "Instala una IA que funciona en tu PC sin internet.",
            &["usar una IA sin internet", "instalar una IA en mi ordenador", "configurar una IA en mi PC sin internet"], &["ollama", "ia-local"]),
        item("ollama.en", En, "Getting started with Ollama", "Install an AI that runs on your PC without internet.",
            &["use an AI without internet", "install an AI on my computer", "set up an AI on my PC offline"], &["ollama", "local-ai"]),
        item("contract.es", Es, "Revisor de contratos de alquiler", "Señala las cláusulas de un contrato de alquiler que conviene consultar con un profesional.",
            &["revisar mi contrato de alquiler", "qué cláusulas raras tiene mi contrato", "entender un contrato de piso"], &["alquiler", "contratos"]),
        item("contract.en", En, "Rental contract reviewer", "Points out the clauses in a rental contract worth checking with a professional.",
            &["review my rental contract", "odd clauses in my contract", "understand a flat rental contract"], &["rental", "contracts"]),
        item("agenda.es", Es, "Ideas para una reunión", "Propone temas para el orden del día de una reunión.",
            &["preparar una reunión", "qué temas llevar a una reunión", "orden del día"], &["reuniones"]),
        item("agenda.en", En, "Meeting ideas", "Suggests agenda topics for a meeting.",
            &["prepare a meeting", "what topics to bring to a meeting", "meeting agenda"], &["meetings"]),
    ]
}

#[rustfmt::skip]
fn other_languages() -> Vec<Item> {
    vec![
        item("minutes.ja", Lang::Ja, "会議の議事録を作成する", "会議のメモから、決まったことと担当者がわかる議事録を書きます。", &["議事録を書きたい"], &[]),
        item("sorry.ja", Lang::Ja, "お客様へのお詫びメール", "配送の遅れについて、丁寧なお詫びのメールを書きます。", &["謝罪メールの書き方"], &[]),
        item("upset.pt", Lang::PtBr, "Responder a um cliente irritado", "Escreve uma resposta educada para uma reclamação por email.", &["cliente bravo"], &[]),
    ]
}

fn index(items: &[Item]) -> Index<&'static str> {
    Index::build(items.iter().map(|i| (i.id, i.lang, doc(i))))
}

/// The items in one language, the best first, as the interface shows them.
fn find(index: &Index<&'static str>, query: &str, lang: Lang) -> Vec<&'static str> {
    let end = match lang {
        Lang::En => ".en",
        Lang::Es => ".es",
        Lang::PtBr => ".pt",
        Lang::Ja => ".ja",
    };
    index
        .search(query)
        .into_iter()
        .map(|h| h.id)
        .filter(|id| id.ends_with(end))
        .collect()
}

#[test]
fn finds_what_people_ask_for_in_their_own_words() {
    let index = index(&spanish_and_english());
    for (query, lang, first) in [
        (
            "quiero que me ayude a escribir un email difícil",
            Lang::Es,
            "reply.es",
        ),
        ("contestar un correo complicado", Lang::Es, "reply.es"),
        ("resumir un correo muy largo", Lang::Es, "summary.es"),
        (
            "configurar una IA en mi PC sin internet",
            Lang::Es,
            "ollama.es",
        ),
        ("revisar mi contrato de alquiler", Lang::Es, "contract.es"),
        ("reply to an angry customer", Lang::En, "reply.en"),
        ("set up AI on my computer offline", Lang::En, "ollama.en"),
    ] {
        assert_eq!(find(&index, query, lang).first(), Some(&first), "{query}");
    }
}

#[test]
fn accents_capitals_and_typos_give_the_same_first_result() {
    let index = index(&spanish_and_english());
    let queries = [
        "email difícil",
        "email dificil",
        "EMAIL DIFÍCIL",
        "emial dificil",
        "Email  difícil!",
        "emal dificill",
        "ｅｍａｉｌ difi\u{301}cil",
    ];
    for query in queries {
        assert_eq!(
            find(&index, query, Lang::Es).first(),
            Some(&"reply.es"),
            "{query}"
        );
    }
}

#[test]
fn the_beginning_of_a_word_is_enough() {
    let index = index(&spanish_and_english());
    assert_eq!(find(&index, "contra", Lang::Es), ["contract.es"]);
    // Two letters are not: they start too many words.
    assert!(index.search("co").is_empty());
}

#[test]
fn synonyms_cross_languages() {
    let index = index(&spanish_and_english());
    assert_eq!(find(&index, "junta", Lang::Es), ["agenda.es"]);
    assert_eq!(
        find(&index, "メールに返信したい", Lang::Es).first(),
        Some(&"reply.es")
    );
    assert_eq!(
        find(&index, "preciso resumir um email longo", Lang::Es).first(),
        Some(&"summary.es")
    );
}

#[test]
fn japanese_and_portuguese_find_their_own_items_first() {
    let mut items = spanish_and_english();
    items.extend(other_languages());
    let index = index(&items);
    for (query, first) in [
        ("会議の議事録を書きたい", "minutes.ja"),
        ("議事録", "minutes.ja"),
        ("お詫びのメールを送りたい", "sorry.ja"),
        ("ｵ詫びﾒｰﾙ", "sorry.ja"),
        ("reclamação de um cliente irritado", "upset.pt"),
        ("resposta educada para um cliente bravo", "upset.pt"),
    ] {
        assert_eq!(
            index.search(query).first().map(|h| h.id),
            Some(first),
            "{query}"
        );
    }
}

#[test]
fn nothing_to_do_with_it_finds_nothing() {
    let mut items = spanish_and_english();
    items.extend(other_languages());
    let index = index(&items);
    for query in [
        "xqzwv plorg",
        "天気予報",
        "",
        "   ",
        "¿?",
        "quiero que me ayude",
        "の",
        "🎉🎉",
        "\u{202e}\u{0}",
    ] {
        assert_eq!(index.search(query), [], "{query}");
    }
}

#[test]
fn an_empty_library() {
    let empty: Index<u8> = Index::build([]);
    assert!(empty.is_empty());
    assert_eq!(empty.search("contrato"), []);
    let blank = Index::build([(1u8, Lang::En, Doc::default())]);
    assert_eq!((blank.len(), blank.search("contrato")), (1, vec![]));
}

#[test]
fn scores_go_down_and_are_numbers() {
    let hits = index(&spanish_and_english()).search("email para un cliente");
    assert!(hits.len() > 2);
    assert!(hits.iter().all(|h| h.score.is_finite() && h.score > 0.0));
    assert!(hits.windows(2).all(|w| w[0].score >= w[1].score));
}

#[test]
fn hostile_texts_neither_break_it_nor_take_long() {
    let wall = "a".repeat(200_000);
    let many = (0..50_000)
        .map(|i| format!("w{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    let kanji = "漢字".repeat(50_000);
    let marks = format!("e{}", "\u{301}".repeat(100_000));
    let strange = "\u{fdfa}\u{0}\u{202e}\u{e0041}﷽ẞİ".repeat(5_000);
    let texts = [wall, many, kanji, marks, strange];
    let index = Index::build(texts.iter().enumerate().map(|(i, t)| {
        (
            i,
            Lang::En,
            Doc {
                title: t,
                description: t,
                body: t,
                ..Doc::default()
            },
        )
    }));
    let start = std::time::Instant::now();
    for text in &texts {
        assert!(index.search(text).len() <= texts.len());
        line_with(text, text);
    }
    assert_eq!(index.search("w31337").first().map(|h| h.id), Some(1));
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}

/// Everything two indexes find for a good number of queries, scores included.
fn answers(index: &Index<&'static str>) -> Vec<Vec<(&'static str, f32)>> {
    let queries = [
        "email",
        "emial dificil",
        "contrato de alquiler",
        "meeting agenda",
        "会議の議事録",
        "メール",
        "resposta cliente",
        "instalar ollama",
        "queja",
    ];
    queries
        .iter()
        .map(|q| {
            let mut hits: Vec<_> = index
                .search(q)
                .into_iter()
                .map(|h| (h.id, h.score))
                .collect();
            // Equal scores follow the order of the index, which depends on its history.
            hits.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
            hits
        })
        .collect()
}

#[test]
fn items_can_change_without_building_everything_again() {
    let mut items = spanish_and_english();
    items.extend(other_languages());
    let whole = answers(&index(&items));

    // Added one by one.
    let mut growing = Index::build([]);
    for i in &items {
        growing.upsert(i.id, i.lang, doc(i));
    }
    assert_eq!(
        (growing.len(), answers(&growing)),
        (items.len(), whole.clone())
    );

    // Changed and put back as it was.
    let other = item(
        "reply.es",
        Lang::Es,
        "Regar las plantas",
        "Cuándo regar cada planta.",
        &["riego"],
        &["email"],
    );
    growing.upsert(other.id, other.lang, doc(&other));
    assert_eq!(growing.len(), items.len());
    assert_eq!(
        growing.search("riego").first().map(|h| h.id),
        Some("reply.es")
    );
    assert!(!find(&growing, "enfadado", Lang::Es).contains(&"reply.es"));
    growing.upsert(items[0].id, items[0].lang, doc(&items[0]));
    assert_eq!(answers(&growing), whole);
    assert!(growing.search("riego").is_empty());

    // Removed.
    assert!(growing.remove(&"contract.es"));
    assert!(!growing.remove(&"contract.es"));
    let fewer: Vec<Item> = spanish_and_english()
        .into_iter()
        .chain(other_languages())
        .filter(|i| i.id != "contract.es")
        .collect();
    assert_eq!(
        (growing.len(), answers(&growing)),
        (fewer.len(), answers(&index(&fewer)))
    );
}

#[test]
fn many_changes_at_once() {
    let items = spanish_and_english();
    let mut changing = index(&items);
    let new = item(
        "plants.es",
        Lang::Es,
        "Regar las plantas",
        "Cuándo regar cada planta.",
        &["riego"],
        &[],
    );
    let old = item(
        "plants.es",
        Lang::Es,
        "Otra cosa",
        "Texto anterior.",
        &[],
        &[],
    );
    let agenda = item(
        "agenda.es",
        Lang::Es,
        "Orden del día",
        "Temas de la reunión.",
        &[],
        &["trabajo"],
    );
    // The same item twice in one go: the last one counts.
    changing.update(
        &["reply.es", "ollama.en", "missing"],
        [&old, &agenda, &new].map(|i| (i.id, i.lang, doc(i))),
    );

    let mut expected: Vec<Item> = items
        .into_iter()
        .filter(|i| !["reply.es", "ollama.en", "agenda.es"].contains(&i.id))
        .collect();
    expected.extend([agenda, new]);
    assert_eq!(changing.len(), expected.len());
    assert_eq!(answers(&changing), answers(&index(&expected)));
    assert!(changing.search("anterior").is_empty());

    let all: Vec<_> = expected.iter().map(|i| i.id).collect();
    changing.update(&all, []);
    assert!(changing.is_empty() && changing.search("email").is_empty());
}

/// What people write themselves often has only a title.
#[test]
fn a_text_is_found_by_what_it_says() {
    let texts = [
        (
            "mine",
            "Pan de los jueves",
            "Enciende el horno. Mezcla la masa madre con 500 g de espelta.",
        ),
        ("other", "Carta a mi madre", "Una carta con cariño."),
        ("oven", "Limpiar el horno", "Usa bicarbonato."),
        ("lathe", "Taller", "Un torno para la madera."),
    ];
    let index = Index::build(texts.iter().map(|(id, title, body)| {
        let doc = Doc {
            title,
            body,
            ..Doc::default()
        };
        (*id, Lang::Es, doc)
    }));
    let found = |query: &str| -> Vec<(&str, bool)> {
        let hits = index.search(query).into_iter();
        hits.map(|h| (h.id, h.only_in_body)).collect()
    };
    // The title goes first. And «torno» is another word.
    assert_eq!(found("horno"), [("oven", false), ("mine", true)]);
    assert_eq!(found("bicarb"), [("oven", true)]);
    // Only one of the words is not enough.
    assert_eq!(found("masa madre")[1..], [("mine", true)][..]);
    assert_eq!(found("espelta con chocolate"), []);
    assert_eq!(found("espelta bicarbonato"), []);
    // Words of the title and of the body add up.
    assert_eq!(found("jueves horno")[0], ("mine", false));
    // Its typos do not count: almost every word is another one with a different letter.
    assert_eq!(found("espleta"), []);
    assert_eq!(found("jueces"), [("mine", false)]);
}
