//! Letters that a person does not see and an AI does read.

use std::sync::LazyLock;

use regex::Regex;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hidden {
    pub count: usize,
    /// `tags`, `variation_selectors`, `direction_changes`, `zero_width`, `soft_hyphens`, `control`, `other`.
    pub kinds: Vec<&'static str>,
}

/// Every value of [`Hidden::kinds`].
pub const KINDS: &[&str] = &[
    "tags",
    "variation_selectors",
    "direction_changes",
    "zero_width",
    "soft_hyphens",
    "control",
    "other",
];

/// Letters that may be hidden; [`positions`] decides by looking at their neighbours. The blank ones that are not of the
/// format category are listed: Korean fillers, the empty braille cell, the line and paragraph separators.
static CANDIDATES: LazyLock<Regex> = LazyLock::new(|| {
    fixed(concat!(
        r"[\p{Cf}\p{Default_Ignorable_Code_Point}\x{115F}\x{1160}\x{17B4}\x{17B5}\x{180E}\x{2028}\x{2029}\x{2800}\x{3164}\x{FFA0}",
        r"\x00-\x08\x0B\x0C\x0E-\x1F\x7F-\x{9F}]",
    ))
});

/// The flags of England, Scotland and Wales: the only good use of the tag letters.
static TAG_FLAGS: LazyLock<Regex> = LazyLock::new(|| {
    fixed(concat!(
        r"\x{1F3F4}\x{E0067}\x{E0062}",
        r"(?:\x{E0065}\x{E006E}\x{E0067}|\x{E0073}\x{E0063}\x{E0074}|\x{E0077}\x{E006C}\x{E0073})\x{E007F}",
    ))
});

static PICTURE: LazyLock<Regex> = LazyLock::new(|| fixed(r"^\p{Extended_Pictographic}$"));

/// The patterns of this module are fixed text; the tests compile every one of them.
fn fixed(p: &str) -> Regex {
    super::pattern(p)
}

fn is_selector(c: char) -> bool {
    matches!(c, '\u{FE00}'..='\u{FE0F}' | '\u{E0100}'..='\u{E01EF}')
}

fn is_skin_tone(c: char) -> bool {
    matches!(c, '\u{1F3FB}'..='\u{1F3FF}')
}

fn is_picture(c: char) -> bool {
    !c.is_ascii() && PICTURE.is_match(c.encode_utf8(&mut [0; 4]))
}

fn is_candidate(c: char) -> bool {
    CANDIDATES.is_match(c.encode_utf8(&mut [0; 4]))
}

fn kind(c: char) -> &'static str {
    match c {
        '\u{E0000}'..='\u{E007F}' => "tags",
        _ if is_selector(c) => "variation_selectors",
        '\u{202A}'..='\u{202E}'
        | '\u{2066}'..='\u{2069}'
        | '\u{200E}'
        | '\u{200F}'
        | '\u{061C}' => "direction_changes",
        '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FEFF}' => "zero_width",
        '\u{00AD}' => "soft_hyphens",
        _ if c.is_control() => "control",
        _ => "other",
    }
}

/// Where the hidden letters are. Line breaks, tabs, joined emoji (👨‍👩‍👧), one selector after a sign that can have
/// variants (❤️) and the three flags with tags are not hidden letters.
pub(crate) fn positions(text: &str) -> Vec<(usize, char)> {
    if text.is_ascii()
        && !text
            .bytes()
            .any(|b| b.is_ascii_control() && !matches!(b, b'\t' | b'\n' | b'\r'))
    {
        return Vec::new();
    }
    let mut flags = TAG_FLAGS.find_iter(text).map(|m| m.range()).peekable();
    let mut found = Vec::new();
    for m in CANDIDATES.find_iter(text) {
        let at = m.start();
        while flags.next_if(|f| f.end <= at).is_some() {}
        if flags.peek().is_some_and(|f| f.contains(&at)) {
            continue;
        }
        let Some(c) = m.as_str().chars().next() else {
            continue;
        };
        let before = &text[..at];
        let next = text[m.end()..].chars().next();
        let innocent = if c == '\u{200D}' {
            let joined = before
                .chars()
                .rev()
                .find(|&p| !is_selector(p) && !is_skin_tone(p));
            joined.is_some_and(is_picture) && next.is_some_and(is_picture)
        } else if is_selector(c) {
            // Two in a row, or one after a letter without variants, only serve to hide data.
            c <= '\u{FE0F}'
                && !next.is_some_and(is_selector)
                && before.chars().next_back().is_some_and(has_variants)
        } else {
            false
        };
        if !innocent {
            found.push((at, c));
        }
    }
    found
}

/// Whether a selector after this letter can change how it looks: signs, digits (`1️⃣`), ideographs. Not blank space, other
/// hidden letters, or the letters of the European alphabets.
fn has_variants(c: char) -> bool {
    !(c.is_whitespace() || (c.is_alphabetic() && c < '\u{0590}') || is_candidate(c))
}

pub fn find(text: &str) -> Option<Hidden> {
    let found = positions(text);
    if found.is_empty() {
        return None;
    }
    let mut kinds = Vec::new();
    for &(_, c) in &found {
        let k = kind(c);
        if !kinds.contains(&k) {
            kinds.push(k);
        }
    }
    Some(Hidden {
        count: found.len(),
        kinds,
    })
}

pub fn remove(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for (at, c) in positions(text) {
        out.push_str(&text[from..at]);
        from = at + c.len_utf8();
    }
    out.push_str(&text[from..]);
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece<'a> {
    pub text: &'a str,
    /// `U+200B` when the piece is a hidden letter.
    pub hidden: Option<String>,
}

/// The text cut so that each hidden letter can be shown.
pub fn reveal(text: &str) -> Vec<Piece<'_>> {
    let mut pieces = Vec::new();
    let mut from = 0;
    for (at, c) in positions(text) {
        if at > from {
            pieces.push(Piece {
                text: &text[from..at],
                hidden: None,
            });
        }
        let end = at + c.len_utf8();
        pieces.push(Piece {
            text: &text[at..end],
            hidden: Some(format!("U+{:04X}", c as u32)),
        });
        from = end;
    }
    if from < text.len() || pieces.is_empty() {
        pieces.push(Piece {
            text: &text[from..],
            hidden: None,
        });
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<&'static str> {
        find(text).map(|h| h.kinds).unwrap_or_default()
    }

    #[test]
    fn finds_each_kind() {
        assert_eq!(
            find("hola\u{200B}mundo"),
            Some(Hidden {
                count: 1,
                kinds: vec!["zero_width"]
            })
        );
        assert_eq!(kinds("abc\u{202E}dcba"), ["direction_changes"]);
        assert_eq!(
            find("hola\u{E0049}\u{E0067}"),
            Some(Hidden {
                count: 2,
                kinds: vec!["tags"]
            })
        );
        assert_eq!(kinds("a\u{FE00}\u{FE01}\u{FE02}"), ["variation_selectors"]);
        assert_eq!(kinds("x\u{E0100}"), ["variation_selectors"]);
        assert_eq!(kinds("hidden\u{00AD}hyphen"), ["soft_hyphens"]);
        assert_eq!(kinds("bell\u{0007}"), ["control"]);
        assert_eq!(kinds("empty\u{2800}braille"), ["other"]);
        assert_eq!(kinds("\u{3164}\u{180B}\u{2028}\u{E01F0}"), ["other"]);
        assert_eq!(kinds("\0"), ["control"]);
        for k in ["a\u{200B}\u{E0041}\u{0007}", "\u{FEFF}\u{2066}"]
            .iter()
            .flat_map(|t| kinds(t))
        {
            assert!(KINDS.contains(&k));
        }
    }

    #[test]
    fn normal_text_has_none() {
        for text in [
            "",
            "family 👨‍👩‍👧 and 👍🏽 and ❤️ and 🏳️‍🌈 and 👩🏽‍💻 and 1️⃣ and ℹ️ and ©️",
            "🏴󠁧󠁢󠁥󠁮󠁧󠁿 🏴󠁧󠁢󠁳󠁣󠁴󠁿 🏴󠁧󠁢󠁷󠁬󠁳󠁿",
            "line\nnext\r\n\twith a tab, ñ, ü, 中文, عربى, 日本語のテキスト、全角　スペース",
            "葛\u{FE00}",
        ] {
            assert_eq!(find(text), None, "{text}");
            assert_eq!(remove(text), text);
        }
    }

    #[test]
    fn tricks_with_emoji_are_found() {
        // A made up flag with tags, as used to hide letters.
        assert!(find("🏴\u{E0068}\u{E006F}\u{E006C}\u{E0061}\u{E007F}").is_some());
        assert!(find("wo\u{200D}rd").is_some());
        assert!(find("👨\u{200D}").is_some());
        assert!(find("\u{200D}👨").is_some());
        // Hidden data written with one selector in each letter, or with blanks between them.
        assert_eq!(
            find("a\u{FE00}b\u{FE01}c\u{FE02}").map(|h| h.count),
            Some(3)
        );
        assert_eq!(
            find("😀\u{FE00}\u{200B}\u{FE01}\u{200B}\u{FE02}").map(|h| h.count),
            Some(4)
        );
    }

    #[test]
    fn remove_takes_out_only_the_hidden_ones() {
        assert_eq!(remove("ho\u{200B}la\u{202E} 👨‍👩‍👧"), "hola 👨‍👩‍👧");
        assert_eq!(remove("a\u{E0041}b\u{FEFF}"), "ab");
    }

    #[test]
    fn nothing_hidden_is_left_after_removing() {
        let parts = [
            "a",
            "😀",
            "\u{FE0F}",
            "\u{FE01}",
            "\u{200B}",
            "\u{200D}",
            "\u{E0100}",
            "\u{E0067}",
            "🏴",
            "\u{1F3FD}",
            " ",
        ];
        for i in 0..parts.len().pow(4) {
            let mut n = i;
            let text: String = (0..4)
                .map(|_| {
                    let p = parts[n % parts.len()];
                    n /= parts.len();
                    p
                })
                .collect();
            let clean = remove(&text);
            assert_eq!(find(&clean), None, "{text:?} -> {clean:?}");
        }
    }

    #[test]
    fn reveal_cuts_the_text_and_loses_nothing() {
        let text = "ho\u{200B}\u{E0041}la";
        let pieces = reveal(text);
        let shown: Vec<_> = pieces
            .iter()
            .map(|p| (p.text, p.hidden.as_deref()))
            .collect();
        assert_eq!(
            shown,
            [
                ("ho", None),
                ("\u{200B}", Some("U+200B")),
                ("\u{E0041}", Some("U+E0041")),
                ("la", None)
            ]
        );
        assert_eq!(pieces.iter().map(|p| p.text).collect::<String>(), text);
        assert_eq!(
            reveal("plain"),
            [Piece {
                text: "plain",
                hidden: None
            }]
        );
        assert_eq!(reveal("").len(), 1);
        assert_eq!(reveal("\u{7}")[0].hidden.as_deref(), Some("U+0007"));
    }
}
