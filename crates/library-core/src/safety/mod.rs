//! Automatic safety checks, without AI: hidden letters, secret keys, personal data and dangerous orders. None of them
//! finds everything: they are one more layer, and nothing here ever says that a text is safe.

pub(crate) mod autorun;
pub(crate) mod comments;
pub mod hidden;
pub(crate) mod matcher;
pub mod orders;
pub mod personal;
pub mod secrets;

use std::collections::BTreeMap;
use std::ops::Range;

pub(crate) use matcher::{floor, pattern};

/// The text as it is handed to an AI: without hidden letters or HTML comments, except the comments of a block of code.
pub fn for_ai(text: &str) -> String {
    comments::without(&hidden::remove(text))
}

/// A title, a name or a description of somebody else, as a list shows it: in one line and without letters that are not
/// seen. With them, two names look the same, or a line is read from right to left.
pub fn for_a_list(text: &str) -> String {
    let words = |c: char| if c.is_control() { ' ' } else { c };
    let line: String = hidden::remove(text).chars().map(words).collect();
    line.trim().to_owned()
}

/// Pieces of a text that were already explained, so that the same piece is not reported twice. They never overlap.
#[derive(Default)]
pub(crate) struct Taken(BTreeMap<usize, usize>);

impl Taken {
    pub fn is_free(&self, r: &Range<usize>) -> bool {
        self.0
            .range(..r.end)
            .next_back()
            .is_none_or(|(_, &end)| end <= r.start)
    }

    pub fn take(&mut self, r: Range<usize>) {
        self.0.insert(r.start, r.end);
    }
}

/// Bits per letter. A real key is almost random (over 3.5); `sk-ant-xxxxxxxx` is not.
pub(crate) fn entropy(s: &str) -> f64 {
    let mut counts = BTreeMap::new();
    let mut total = 0.0;
    for c in s.chars() {
        *counts.entry(c).or_insert(0.0) += 1.0;
        total += 1.0;
    }
    counts
        .values()
        .map(|n: &f64| -(n / total) * (n / total).log2())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn for_ai_takes_out_what_is_not_seen() {
        assert_eq!(for_ai("a\u{200B}b<!-- hidden order -->c"), "abc");
        assert_eq!(
            for_ai("one <!-- a --> two <!-- b\nb --> three"),
            "one  two  three"
        );
        // The comment only shows up when the hidden letter goes away.
        assert_eq!(for_ai("x<!-\u{200B}- order -->y"), "xy");
        assert_eq!(for_ai("seen\n<!-- never closed\nhidden"), "seen\n");
        assert_eq!(
            for_ai("`<!--` starts a comment.\nMore text."),
            "`<!--` starts a comment.\nMore text."
        );
        assert_eq!(for_ai(""), "");
    }

    #[test]
    fn what_a_list_shows() {
        assert_eq!(
            for_a_list("Mi\u{200B} biblio\u{202E}teca\u{2066}"),
            "Mi biblioteca"
        );
        assert_eq!(for_a_list(" one\ntwo\tthree "), "one two three");
        assert_eq!(for_a_list("👨‍👩‍👧 ❤️ 日本語"), "👨‍👩‍👧 ❤️ 日本語");
        assert_eq!(for_a_list("\u{200B}"), "");
    }

    #[test]
    fn entropy_tells_a_key_from_a_placeholder() {
        assert_eq!(entropy(""), 0.0);
        assert_eq!(entropy("aaaa"), 0.0);
        assert!((entropy("abcd") - 2.0).abs() < 1e-9);
        assert!(entropy("k3Jx9QpL2vRt7ZwN") > 3.5);
    }

    #[test]
    fn taken_pieces() {
        let mut t = Taken::default();
        t.take(10..20);
        t.take(30..40);
        for (r, free) in [
            (0..10, true),
            (0..11, false),
            (12..13, false),
            (19..31, false),
            (20..30, true),
            (5..50, false),
            (40..41, true),
        ] {
            assert_eq!(t.is_free(&r), free, "{r:?}");
        }
    }
}
