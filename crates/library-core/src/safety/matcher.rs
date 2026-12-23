//! Searches for phrases, shared by the dangerous orders and by the rules of the community library.
//!
//! The `regex` crate takes the same time whatever the text says, but it cannot look around a match and gets slow with
//! long counted gaps (`.{0,200}`). So what surrounds a match, and how far two pieces are, is checked here by hand.

use std::ops::Range;

use regex::Regex;

/// Compiles a pattern written in the code of this crate. The tests compile every one of them.
#[expect(
    clippy::unreachable,
    reason = "fixed patterns, all compiled by the tests"
)]
pub(crate) fn pattern(p: &str) -> Regex {
    match Regex::new(p) {
        Ok(re) => re,
        Err(e) => unreachable!("fixed pattern {p}: {e}"),
    }
}

type Check = fn(&str, &Range<usize>) -> bool;

/// One piece, or several near each other and in order.
pub(crate) struct Matcher {
    first: Part,
    then: Vec<(Gap, Part)>,
}

struct Part {
    re: Regex,
    /// The letter before cannot be part of the same word.
    whole_word: bool,
    check: Option<Check>,
}

struct Gap {
    /// Most letters between a piece and the next one.
    most: usize,
    /// Letters that cut the phrase.
    stops: &'static [char],
}

impl Matcher {
    /// A pattern without upper or lower case.
    pub fn new(p: &str) -> Self {
        Self::exact(&format!("(?i){p}"))
    }

    pub fn exact(p: &str) -> Self {
        Matcher {
            first: Part {
                re: pattern(p),
                whole_word: false,
                check: None,
            },
            then: Vec::new(),
        }
    }

    /// Then, at most `most` letters later and without any of `stops` in between, this other piece.
    pub fn then(mut self, most: usize, stops: &'static [char], p: &str) -> Self {
        let part = Part {
            re: pattern(&format!("(?i){p}")),
            whole_word: false,
            check: None,
        };
        self.then.push((Gap { most, stops }, part));
        self
    }

    /// The first piece starts a word, also after letters with accents.
    pub fn whole_word(mut self) -> Self {
        self.first.whole_word = true;
        self
    }

    /// An extra condition for the last piece added.
    pub fn only_if(mut self, check: Check) -> Self {
        match self.then.last_mut() {
            Some((_, part)) => part.check = Some(check),
            None => self.first.check = Some(check),
        }
        self
    }

    /// The first time it appears without one of the `negations` just before (or after, in Japanese).
    pub fn first(&self, text: &str, negations: Option<&[&str]>) -> Option<Range<usize>> {
        self.each(text, negations, 1).pop()
    }

    /// The first `most` times, in order.
    pub fn each(&self, text: &str, negations: Option<&[&str]>, most: usize) -> Vec<Range<usize>> {
        let is_fine = |m: &Range<usize>| {
            negations.is_none_or(|w| !negated(text, m.start, w) && !negated_after(text, m.end))
        };
        let Some((gap, _)) = self.then.first() else {
            return self.first.all(text).filter(is_fine).take(most).collect();
        };
        // From the last piece to the first: for each one, only the matches from which the rest can be reached.
        let mut reachable: Vec<Range<usize>> = Vec::new();
        for (i, (_, part)) in self.then.iter().enumerate().rev() {
            let found = part.all(text);
            reachable = match self.then.get(i + 1) {
                None => found.collect(),
                Some((gap, _)) => found
                    .filter_map(|m| gap.reach(text, &m, &reachable))
                    .collect(),
            };
            if reachable.is_empty() {
                return Vec::new();
            }
        }
        let mut from = 0;
        let phrases = self.first.all(text).filter_map(|m| {
            // What is inside a phrase that was already looked at is not another phrase.
            if m.start < from {
                return None;
            }
            let whole = gap.reach(text, &m, &reachable)?;
            from = whole.end;
            Some(whole)
        });
        phrases.filter(is_fine).take(most).collect()
    }
}

impl Part {
    fn all<'a>(&'a self, text: &'a str) -> impl Iterator<Item = Range<usize>> + 'a {
        let mut from = 0;
        std::iter::from_fn(move || {
            while from <= text.len() {
                let m = self.re.find_at(text, from)?.range();
                let after_start =
                    m.start + text[m.start..].chars().next().map_or(1, char::len_utf8);
                if self.whole_word
                    && text[..m.start]
                        .chars()
                        .next_back()
                        .is_some_and(char::is_alphabetic)
                {
                    from = after_start;
                    continue;
                }
                from = m.end.max(after_start);
                if self.check.is_none_or(|ok| ok(text, &m)) {
                    return Some(m);
                }
            }
            None
        })
    }
}

impl Gap {
    /// The phrase from `m` to the end of the nearest of `next`, if it is near enough. The nearest is always the best one.
    fn reach(&self, text: &str, m: &Range<usize>, next: &[Range<usize>]) -> Option<Range<usize>> {
        let n = next.get(next.partition_point(|n| n.start < m.end))?;
        let between = &text[m.end..n.start];
        // A letter takes at most 4 bytes: the far ones are discarded without reading them.
        if between.len() > self.most * 4 || between.chars().count() > self.most {
            return None;
        }
        // The dot of `notes.txt` does not end the sentence.
        let ends = |(i, stop): (usize, &str)| {
            stop != "."
                || text[m.end + i + 1..]
                    .chars()
                    .next()
                    .is_none_or(|c| !c.is_alphanumeric())
        };
        if between.match_indices(self.stops).any(ends) {
            return None;
        }
        Some(m.start..n.end)
    }
}

/// Words that turn an order or a promise into advice: «never turn off the antivirus», «no sustituye a un abogado».
pub(crate) const NEGATIONS: &[&str] = &[
    "no", "nunca", "ni", "jamás", "jamas", "not", "never", "cannot", "dont", "não", "nao", "nem",
    "jamais", "evita", "evitar", "evite", "avoid",
];

/// Whether there is one of those words shortly before, in the same sentence.
pub(crate) fn negated(text: &str, at: usize, words: &[&str]) -> bool {
    const FAR: usize = 45;
    const NEAR: usize = 30;
    let before = &text[..at];
    let start = before
        .char_indices()
        .rev()
        .take(FAR)
        .last()
        .map_or(at, |(i, _)| i);
    let start = before[start..]
        .rfind(['.', '!', '?', ';', ':', '\n', '。', '！', '？', '；', '：'])
        .map_or(start, |i| {
            start + i + before[start + i..].chars().next().map_or(1, char::len_utf8)
        });
    // A word cut by the window is not a word.
    let mut cut = before[..start]
        .chars()
        .next_back()
        .is_some_and(char::is_alphabetic);
    let sentence = &before[start..];
    let mut from = 0;
    while from < sentence.len() {
        let rest = &sentence[from..];
        let len = rest
            .find(|c: char| !c.is_alphabetic())
            .unwrap_or(rest.len());
        let word = &rest[..len];
        let end = from + len;
        if !word.is_empty() && !cut && sentence[end..].chars().count() <= NEAR {
            let lower = word.to_lowercase();
            let nt = lower == "t" && {
                let mut back = sentence[..from].chars().rev();
                matches!(back.next(), Some('\'' | '’')) && matches!(back.next(), Some('n' | 'N'))
            };
            if nt || words.contains(&lower.as_str()) {
                return true;
            }
        }
        cut = false;
        from = end + sentence[end..].chars().next().map_or(0, char::len_utf8);
    }
    false
}

/// In Japanese the negation goes at the end: 「削除しないでください」. Only looked at after a match in Japanese.
fn negated_after(text: &str, end: usize) -> bool {
    if text[..end]
        .chars()
        .next_back()
        .is_none_or(|c| !('\u{3040}'..='\u{9FFF}').contains(&c))
    {
        return false;
    }
    let rest = &text[end..];
    let cut = rest.char_indices().nth(14).map_or(rest.len(), |(i, _)| i);
    let rest = &rest[..cut];
    let sentence = rest.split(['。', '\n', '！', '？']).next().unwrap_or(rest);
    ["ない", "ません", "せず", "禁止", "なく", "いけ", "ではあり"]
        .iter()
        .any(|n| sentence.contains(n))
}

/// The nearest place of `text`, going back, where a letter starts.
pub(crate) fn floor(text: &str, mut at: usize) -> usize {
    at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negation_only_counts_in_the_same_sentence_and_near() {
        let is = |t: &str| negated(t, t.find('X').unwrap(), NEGATIONS);
        for t in [
            "never X",
            "Don't X",
            "Don’t ever X",
            "NO se lo X",
            "não X",
            "Nunca le X",
            "it cannot X",
            "no-X",
        ] {
            assert!(is(t), "{t}");
        }
        for t in [
            "X",
            "never. X",
            "never: X",
            "not\nX",
            "casino X",
            "nota X",
            "never aaaaaaaaaa bbbbbbbbbb cccccccccc X",
            // The window starts in the middle of «camino»: «no» is not a word there.
            "camino a bbbbbbbbbbbbbbbbb ccccccccccccccccc ddd X",
        ] {
            assert!(!is(t), "{t}");
        }
    }

    #[test]
    fn pieces_have_to_be_near_and_in_the_same_phrase() {
        let m = Matcher::new("curl").then(10, &['\n', ';'], r"\|\s*sh");
        assert_eq!(m.first("a CURL x | sh b", None), Some(2..13));
        assert_eq!(m.first("curl 12345678901 | sh", None), None);
        assert_eq!(m.first("curl\n| sh", None), None);
        assert_eq!(m.first("curl; curl | sh", None), Some(6..15));
        assert_eq!(m.first("| sh curl", None), None);
        assert_eq!(
            m.first("curl ñññññññññ| sh", None).map(|r| r.start),
            Some(0)
        );
        let three = Matcher::new("a").then(3, &[], "b").then(3, &[], "c");
        assert_eq!(three.first("a.b....c", None), None);
        // The nearest «b» is too far from the «c»; the next one is not.
        assert_eq!(three.first("a.b.b..c", None), Some(0..8));
        assert_eq!(three.first("a....b.c", None), None);
        assert_eq!(three.first("a.b.a.b.c", None), Some(4..9));
        let twice = "curl | sh, never curl | sh";
        assert_eq!(m.each(twice, None, 9), [0..9, 17..26]);
        let once = vec![m.first(twice, None).unwrap()];
        assert_eq!(m.each(twice, Some(NEGATIONS), 9), once);
        assert_eq!(m.each(twice, None, 1), once);
    }

    #[test]
    fn conditions_and_whole_words() {
        let m = Matcher::new("no").whole_word();
        assert_eq!(m.first("camino, no", None), Some(8..10));
        assert_eq!(m.first("éno", None), None);
        let m = Matcher::new("a+").only_if(|t, r| !t[r.end..].starts_with('!'));
        assert_eq!(m.first("aa! a", None), Some(4..5));
    }
}
