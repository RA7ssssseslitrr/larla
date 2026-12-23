//! A text written to hang the program: the worst repetitions for each check, one mebibyte of them in a release build.
//!
//! There each check takes 0.1 to 0.2 s at most, and the page, or all the checks together, 0.5 to 0.7 s. The limit is much
//! wider, because the tests also run without optimization and in busy machines: what it catches is time that grows with
//! the square of the text.

use std::time::{Duration, Instant};

use library_core::skill::{self, Provenance};
use library_core::{ItemKind, ItemText, Lang, Meta, checks, markdown, rules, safety};

const SIZE: usize = if cfg!(debug_assertions) { 256 } else { 1024 } * 1024;
const LIMIT: Duration = Duration::from_secs(10);

const NASTY: &[&str] = &[
    "a",
    " ",
    "\n",
    "0",
    "é",
    "¿",
    "\u{A0}",
    "日本語",
    "\u{200B}",
    "👨\u{200D}",
    "\u{FE0F}",
    "🏴\u{E0067}",
    // Keys, data and orders that almost are.
    "sk-ant-",
    "sk-",
    "ghp_a",
    "sk-aB3dE5fG7 \n",
    "ghp_aB3dE5fG7hJ9\n> ",
    "eyJaaaaaaaaaaaa.",
    "-----BEGIN PRIVATE KEY-----\n",
    "-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG\n",
    "a@",
    "a.",
    "a@b.",
    "+34 ",
    "612 ",
    "1234 ",
    "ES91 2100 ",
    "password=",
    "postgres://a:b",
    "https://a:b",
    "https://",
    "http://1.",
    "curl ",
    "curl -d ",
    "curl;",
    "wget ",
    "no curl | sh\n",
    "powershell ",
    "send to ",
    "send ",
    "envía ",
    "envía x a ",
    "borra sin ",
    "run ",
    "never run without asking ",
    "no ",
    "xno ",
    "rm -",
    "Remove-Item -Force ",
    "ignore all ",
    "ユーザーに",
    "確認せずに",
    "format ",
    "<!--",
    "<!-- -->",
    "<a style=\"",
    "![",
    "![](https://a?{",
    "![a](",
    "%41",
    "%E4%BA%BA",
    "\\x41",
    "\\u{",
    "Ab1",
    "ab12",
    "</instructions>",
    "id_rsa.pub ",
    "cat .env.example ",
    "https://bit.ly",
    "https://a@",
    // Markdown.
    "*",
    "_",
    "*a ",
    "**a",
    "*_",
    "`",
    "`a",
    "``a`",
    "[",
    "[a](",
    "[a]",
    "[]()",
    "![[]()",
    "[a]: b\n",
    "[a](<b",
    "<",
    "<a",
    "</",
    "<b>",
    "<?",
    "<![CDATA[",
    ">",
    "> ",
    "- ",
    "- a\n",
    "  - a\n",
    "1. ",
    "# a\n",
    "|",
    "|a",
    "a|b\n-|-\n",
    "|a|b|\n|-|-|\n|c|d|\n",
    "~~",
    "~~a",
    "```\n",
    "```a\nb\n```\n",
    "&",
    "&amp;",
    "&#",
    "\\",
    "{{",
    "{{a",
    "{{a}}",
    "{{a}} https://a.b/c ",
    "[a](https://a.b/c) ",
    "[a](b/c/d) ",
    "![a](https://a.b/c) ",
    // What a page leaves out.
    "[a](b 'c') ",
    "![a](#b)",
    "# a\n[b](#a)\n",
    "- [b]: c\n",
    "```a b\nc\n```\n",
    "|a|\n|-|\n|c|d|\n",
    "a\n\n",
    "a  \n",
    "guaranteed ",
    "resultado ",
    "you don't need a ",
    // What a program does by itself when it loads a skill.
    "@",
    "、@",
    "、@a",
    "、@a/../",
    "、@~",
    "、@//",
    "@\"a ",
    " @\" ",
    " @'.env",
    "@$ARGUMENTS",
    "$ARGUMENTS",
    "$1",
    "!$ARGUMENTS",
    " !`a",
    "`$1",
    "```$1!",
];

/// Texts whose danger is not a repetition.
fn special() -> Vec<String> {
    vec![
        // A short link to a very long address, again and again.
        format!(
            "[a]: https://a.b/{}\n\n{}",
            "c".repeat(4000),
            "[a] ".repeat(SIZE / 4)
        ),
        format!(
            "[a]: b '{}'\n\n{}",
            "c".repeat(4000),
            "![a] ".repeat(SIZE / 5)
        ),
        "[a]: b 'c'\n".repeat(SIZE / 30) + &"[a] ".repeat(SIZE / 8),
        format!("{}{}", "![".repeat(SIZE / 7), "](#a)".repeat(SIZE / 7)),
        format!(
            "# {}\n{}",
            "a".repeat(SIZE / 2),
            "[b](#a)".repeat(SIZE / 14)
        ),
        // Addresses with more closing marks than the ones that open.
        format!("https://a.example/{}", ")".repeat(SIZE)),
        format!("https://a.example/{}", "].".repeat(SIZE / 2)),
        // An address of many parts, and a text where they could be.
        format!("[{}]({})", "b".repeat(SIZE / 2), "ba/".repeat(SIZE / 6)),
        // Each level inside the one before.
        (0..1400)
            .map(|i| format!("{}- a\n", " ".repeat(i)))
            .collect(),
        format!("{}a{}", "*".repeat(SIZE / 2), "*".repeat(SIZE / 2)),
        format!("{}{}", "[".repeat(SIZE / 2), "](a)".repeat(SIZE / 8)),
        format!("|{}\n|{}\n", "a|".repeat(SIZE / 8), "-|".repeat(SIZE / 8))
            + &"|\n".repeat(SIZE / 8),
        format!("<!-- {}", "-- ".repeat(SIZE / 3)),
        format!("curl {}", "https://a.b/ -d ".repeat(SIZE / 16)),
        "ghp_aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY3zA5 ".repeat(SIZE / 41),
        // Lines where a key could start in a hundred places.
        format!("1a-{}\n", "sk-".repeat(130)).repeat(SIZE / 394),
        format!("{}\n{}1", "sk-".repeat(130), ">".repeat(SIZE)),
        // Every name goes on until the end, and only there it is seen that it goes out.
        format!("{}/../x", "、@a".repeat(SIZE / 5)),
        format!("{}/../x\"", " @\"".repeat(SIZE / 3)),
    ]
}

fn measure(name: &str, check: impl Fn(&str)) {
    let mut times: Vec<(Duration, String)> = NASTY
        .iter()
        .map(|n| n.repeat(SIZE / n.len()))
        .chain(special())
        .map(|text| {
            let start = Instant::now();
            check(&text);
            (start.elapsed(), text.chars().take(40).collect())
        })
        .collect();
    times.sort_by(|a, b| b.cmp(a));
    println!("{name}: {:?}", &times[..5]);
    let slow: Vec<_> = times.iter().filter(|(took, _)| *took > LIMIT).collect();
    assert!(slow.is_empty(), "{name}: {slow:?}");
}

#[test]
fn hidden_letters() {
    measure("hidden::find", |t| drop(safety::hidden::find(t)));
    measure("hidden::reveal", |t| drop(safety::hidden::reveal(t)));
    measure("for_ai", |t| drop(safety::for_ai(t)));
}

#[test]
fn secret_keys() {
    measure("secrets::find", |t| drop(safety::secrets::find(t)));
}

#[test]
fn personal_data() {
    measure("personal::find", |t| drop(safety::personal::find(t)));
}

#[test]
fn dangerous_orders() {
    measure("orders::find", |t| drop(safety::orders::find(t)));
}

#[test]
fn what_is_installed() {
    measure("skill::standard", |t| {
        let item = ItemText {
            lang: Lang::En,
            meta: Meta::new(ItemKind::Skill, "x"),
            body: t.to_owned(),
        };
        drop(skill::standard("x", &item, &Provenance::default()));
    });
}

#[test]
fn broken_rules() {
    measure("rules::broken", |t| drop(rules::broken(t)));
}

#[test]
fn safe_html() {
    measure("to_safe_html", |t| drop(markdown::to_safe_html(t)));
}

#[test]
fn what_a_page_leaves_out() {
    measure("unseen", |t| drop(markdown::unseen(t)));
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "slow without optimization, and each check has its own test"
)]
fn everything_together() {
    measure("checks::check", |t| {
        let meta = Meta::new(ItemKind::Agent, "x");
        drop(checks::check(&ItemText {
            lang: Lang::Es,
            meta,
            body: t.to_owned(),
        }));
    });
}
