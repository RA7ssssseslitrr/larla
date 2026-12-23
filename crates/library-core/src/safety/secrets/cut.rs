//! The keys that a terminal, an e-mail or a PDF cut in several lines.

use std::ops::Range;
use std::sync::LazyLock;

use regex::{Regex, RegexSet};

use super::super::pattern;
use super::examples::{is_made_up, is_mixed};
use super::rules::{RULES, Rule};

/// No key is longer.
const LONGEST: usize = 1_000;

/// The lines of each key, in order and without what separates them. Each piece can be of any size and does not have to
/// look like a key by itself: what counts is that all together have the exact shape of one.
pub(super) fn keys_in_lines(text: &str) -> Vec<Vec<Range<usize>>> {
    static CAN_BE_CUT: LazyLock<Vec<&Rule>> =
        LazyLock::new(|| RULES.iter().filter(|r| !r.start.is_empty()).collect());
    static ANY: LazyLock<Regex> = LazyLock::new(|| {
        let starts: Vec<_> = CAN_BE_CUT.iter().map(|r| r.start.as_str()).collect();
        pattern(&starts.join("|"))
    });
    static EACH: LazyLock<RegexSet> = LazyLock::new(|| {
        RegexSet::new(CAN_BE_CUT.iter().map(|r| format!("^(?:{})", r.start))).unwrap_or_default()
    });
    /// A text made to keep the program busy can have a hundred of them in each line.
    const MOST_STARTS: usize = 4;
    let mut keys = Vec::new();
    let mut from = 0;
    let (mut end, mut tried) = (0, 0);
    while let Some(start) = ANY.find_at(text, from) {
        // Another one can start inside: `_secret_` in `aws_secret_access_key`.
        from = start.start() + 1;
        if start.end() > end {
            (end, tried) = (end_of_piece(text, start.end()), 0);
        }
        let first = start.start()..end;
        if first.len() > LONGEST || next_line(text, end).is_none() || tried == MOST_STARTS {
            continue;
        }
        tried += 1;
        if has_words(&text[start.end()..end]) {
            continue;
        }
        let rules: Vec<&Rule> = EACH
            .matches(&text[first.clone()])
            .iter()
            .filter_map(|i| CAN_BE_CUT.get(i).copied())
            .collect();
        if let Some(lines) = lines_of_key(text, &text[start.range()], first, &rules) {
            from = lines.last().map_or(from, |l| l.end);
            keys.push(lines);
        }
    }
    keys
}

fn lines_of_key(
    text: &str,
    start: &str,
    first: Range<usize>,
    rules: &[&Rule],
) -> Option<Vec<Range<usize>>> {
    /// A key of 500 letters, in the narrowest page.
    const MOST_LINES: usize = 10;
    let mut joined = text[first.clone()].to_owned();
    // It is whole in its line: it was already seen there.
    if rules.iter().any(|r| goes_over(r, &joined, 0)) {
        return None;
    }
    let width = width(text, &first);
    let mut lines = vec![first];
    let mut whole = None;
    while lines.len() < MOST_LINES && joined.len() < LONGEST {
        let before = lines.last()?.clone();
        let Some(next) = next_line(text, before.end) else {
            break;
        };
        // A sentence goes on in the next line, and a list has a word in each one.
        if next.len() > LONGEST
            || ends_in_word(&text[before.clone()])
            || starts_with_word(&text[next.clone()])
        {
            break;
        }
        let is_full = width == self::width(text, &before);
        let cut = joined.len();
        joined.push_str(&text[next.clone()]);
        let is_key = rules.iter().any(|r| goes_over(r, &joined, cut));
        // Another one starts there: a list of them is not one key.
        if !is_key && text[next.clone()].starts_with(start) {
            break;
        }
        // Many shapes have no end: once it is whole, only what has to be more of the same goes with it.
        let alone = text[next.end..]
            .lines()
            .next()
            .is_none_or(|l| l.trim().is_empty());
        let is_more = is_mixed(&text[next.clone()]) || (is_full && alone);
        if whole.is_some() && !(is_key && is_more) {
            break;
        }
        lines.push(next);
        if is_key {
            whole = Some(lines.len());
        }
    }
    lines.truncate(whole?);
    Some(lines)
}

/// Whether it is a key of that rule from its first letter, and it goes past the last cut.
fn goes_over(rule: &Rule, joined: &str, cut: usize) -> bool {
    let Some(found) = rule.re.captures(joined) else {
        return false;
    };
    let starts_it = found.get(0).is_some_and(|m| m.start() == 0);
    let key = found.get(1).or(found.get(0));
    starts_it
        && key.is_some_and(|k| {
            k.end() > cut && is_made_up(k.as_str()) && !(rule.is_example)(k.as_str())
        })
}

/// In which column it ends.
fn width(text: &str, piece: &Range<usize>) -> usize {
    piece.end - text[..piece.start].rfind('\n').map_or(0, |at| at + 1)
}

fn is_key_letter(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"_-./+=:".contains(&b)
}

fn end_of_piece(text: &str, from: usize) -> usize {
    let rest = &text.as_bytes()[from..];
    from + rest.iter().take_while(|b| is_key_letter(**b)).count()
}

/// The letters of a key that start the next line, when this one ends here. An e-mail puts `>` before what it answers.
fn next_line(text: &str, end: usize) -> Option<Range<usize>> {
    let blank = |b: &&u8| matches!(b, b' ' | b'\t');
    let bytes = text.as_bytes();
    let mut at = end + bytes[end..].iter().take_while(blank).count();
    at += usize::from(bytes.get(at) == Some(&b'\r'));
    if bytes.get(at) != Some(&b'\n') {
        return None;
    }
    at += 1;
    at += bytes[at..]
        .iter()
        .take_while(|b| blank(b) || **b == b'>')
        .count();
    let next = at..end_of_piece(text, at);
    (!next.is_empty()).then_some(next)
}

fn ends_in_word(line: &str) -> bool {
    line.rsplit(|c: char| !c.is_ascii_alphanumeric())
        .next()
        .is_some_and(is_word)
}

fn starts_with_word(line: &str) -> bool {
    line.split(|c: char| !c.is_ascii_alphanumeric())
        .next()
        .is_some_and(is_word)
}

/// `administrators` or `Administrators`: a piece of a key with so many letters has something else inside.
fn is_word(run: &str) -> bool {
    run.len() >= 6 && is_lower(&run[1..])
}

/// `-for-the-class-`: the name of a file, and not the letters of a key.
fn has_words(rest: &str) -> bool {
    let mut pieces = rest.split(['-', '_', '.']);
    // The last one is what the end of the line cut.
    pieces.next_back();
    pieces.any(|p| p.len() >= 3 && is_lower(p))
}

fn is_lower(letters: &str) -> bool {
    letters.bytes().all(|b| b.is_ascii_lowercase())
}
