//! The same text as somebody will read it later. A key is not always written as it is: a file of JSON writes the line
//! break before it as `\n`, Markdown puts a `\` before each `_`, an address writes `%5F`, a web page `&#95;`, and a
//! letter that nobody sees can cut it in two. Each view knows where each of its letters was in the text it comes from.

use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use super::super::{hidden, pattern};
use super::cut::keys_in_lines;

pub(super) struct View {
    pub text: String,
    pieces: Vec<Piece>,
}

struct Piece {
    /// Where it starts in the view.
    at: usize,
    /// What it was: a piece copied as it is, or what was written instead of one letter.
    from: Range<usize>,
}

impl View {
    /// `None` when nothing is written in another way. Something written twice (JSON inside JSON) needs two passes.
    pub fn decoded(text: &str) -> Option<View> {
        static MARKS: LazyLock<Regex> = LazyLock::new(|| pattern(r"[\\&%]"));
        let mut out = Copy::new(text);
        let mut hidden = hidden::positions(text).into_iter().peekable();
        let mut marks = MARKS.find_iter(text).map(|m| m.start()).peekable();
        loop {
            // What is inside something already read does not count.
            while hidden.next_if(|(i, _)| *i < out.done).is_some() {}
            while marks.next_if(|i| *i < out.done).is_some() {}
            let mark = marks.peek().copied();
            if let Some((i, c)) = hidden.next_if(|(i, _)| mark.is_none_or(|m| *i < m)) {
                out.replace(i..i + c.len_utf8(), None);
                continue;
            }
            let Some(at) = marks.next() else {
                break;
            };
            let rest = &text[at..];
            let read = match rest.as_bytes().first() {
                Some(b'\\') => escape(rest),
                Some(b'&') => entity(rest),
                _ => percent(rest),
            };
            if let Some((len, c)) = read {
                out.replace(at..at + len, c);
            }
        }
        out.finish()
    }

    /// Only the keys that something cut in several lines, each one in one line again.
    pub fn joined(text: &str) -> Option<View> {
        let mut out = Copy::new(text);
        for lines in keys_in_lines(text) {
            for line in lines {
                out.skip_to(line.start);
                out.copy_to(line.end);
            }
            out.break_here();
        }
        out.skip_to(text.len());
        out.finish()
    }

    /// Where a piece of the view is in the text it comes from.
    pub fn original(&self, r: Range<usize>) -> Range<usize> {
        self.place(r.start, false)..self.place(r.end, true)
    }

    fn place(&self, at: usize, is_end: bool) -> usize {
        // The end of a key belongs to its last letter and not to what comes after it.
        let look_for = if is_end { at.saturating_sub(1) } else { at };
        let i = self.pieces.partition_point(|p| p.at <= look_for);
        let Some(piece) = i.checked_sub(1).and_then(|i| self.pieces.get(i)) else {
            return 0;
        };
        let next = self.pieces.get(i).map_or(self.text.len(), |p| p.at);
        if is_end && at >= next {
            piece.from.end
        } else {
            (piece.from.start + (at - piece.at)).min(piece.from.end)
        }
    }
}

/// Copies a text and changes some pieces on the way.
struct Copy<'a> {
    text: &'a str,
    /// Up to where it is already copied.
    done: usize,
    changed: bool,
    view: View,
}

impl<'a> Copy<'a> {
    fn new(text: &'a str) -> Self {
        Copy {
            text,
            done: 0,
            changed: false,
            view: View {
                text: String::new(),
                pieces: Vec::new(),
            },
        }
    }

    fn copy_to(&mut self, at: usize) {
        if at > self.done {
            self.view.pieces.push(Piece {
                at: self.view.text.len(),
                from: self.done..at,
            });
            self.view.text.push_str(&self.text[self.done..at]);
            self.done = at;
        }
    }

    fn skip_to(&mut self, at: usize) {
        self.done = self.done.max(at);
        self.changed = true;
    }

    fn replace(&mut self, what: Range<usize>, by: Option<char>) {
        self.copy_to(what.start);
        if let Some(c) = by {
            self.view.pieces.push(Piece {
                at: self.view.text.len(),
                from: what.clone(),
            });
            self.view.text.push(c);
        }
        self.skip_to(what.end);
    }

    /// What was copied and what will be are not together.
    fn break_here(&mut self) {
        self.view.pieces.push(Piece {
            at: self.view.text.len(),
            from: self.done..self.done,
        });
        self.view.text.push('\n');
    }

    fn finish(mut self) -> Option<View> {
        self.copy_to(self.text.len());
        (self.changed && !self.view.text.is_empty()).then_some(self.view)
    }
}

type Read = Option<(usize, Option<char>)>;

/// The escapes of JSON, YAML and the languages of programming, and the `\` of Markdown before a sign.
fn escape(rest: &str) -> Read {
    let next = *rest.as_bytes().get(1)?;
    let hex = |digits: usize| {
        let c = u32::from_str_radix(rest.get(2..2 + digits)?, 16).ok()?;
        Some((2 + digits, Some(char::from_u32(c)?)))
    };
    match next {
        // `\u{5f}`
        b'u' if rest.as_bytes().get(2) == Some(&b'{') => {
            let len = rest.bytes().skip(3).take(9).position(|b| b == b'}')?;
            let c = char::from_u32(number(rest.get(3..3 + len)?, 16)?)?;
            Some((len + 4, Some(c)))
        }
        b't' => Some((2, Some('\t'))),
        // Line breaks of several kinds, and controls that nobody sees: all of them end a word.
        b'n' | b'r' | b'0' | b'a' | b'b' | b'e' | b'f' | b'v' | b'L' | b'N' | b'P' => {
            Some((2, Some('\n')))
        }
        b'x' => hex(2),
        b'u' => hex(4),
        b'U' => hex(8),
        // The line goes on in the next one: a terminal, or a text between quotes in YAML.
        b'\n' | b'\r' => {
            let after = rest[1..].trim_start_matches(['\r', '\n', ' ', '\t']);
            Some((rest.len() - after.len(), None))
        }
        b if b.is_ascii_punctuation() => Some((2, Some(char::from(b)))),
        _ => None,
    }
}

/// A code that somebody wrote with digits. Longer than any letter, it is not one.
fn number(digits: &str, base: u32) -> Option<u32> {
    let is_one = digits.len() <= 8 && digits.bytes().all(|b| b.is_ascii_hexdigit());
    is_one.then(|| u32::from_str_radix(digits, base).ok())?
}

/// `&#95;` and `&#x5f;`. The web engines also read them without the `;`.
fn numbered_entity(rest: &str) -> Read {
    let code = rest.strip_prefix("&#")?;
    let hex = code.strip_prefix(['x', 'X']);
    let (digits, base) = hex.map_or((code, 10), |hex| (hex, 16));
    let end = digits
        .find(|c: char| !c.is_digit(base))
        .unwrap_or(digits.len());
    let c = char::from_u32(number(&digits[..end], base)?)?;
    let after = &digits[end..];
    let after = after.strip_prefix(';').unwrap_or(after);
    Some((rest.len() - after.len(), Some(c)))
}

fn entity(rest: &str) -> Read {
    const LONGEST: usize = 10;
    if rest.starts_with("&#") {
        return numbered_entity(rest);
    }
    let len = rest.bytes().take(LONGEST).position(|b| b == b';')?;
    let name = rest.get(1..len)?;
    let c = match name {
        "lowbar" | "UnderBar" => '_',
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        "colon" => ':',
        "sol" => '/',
        "equals" => '=',
        "period" => '.',
        "plus" => '+',
        "commat" => '@',
        "Tab" => '\t',
        "NewLine" => '\n',
        "shy" => '\u{AD}',
        _ => return None,
    };
    Some((len + 1, Some(c)))
}

/// Only plain letters, because a key has no others, and the ones that nobody sees, which can be in the middle of one.
fn percent(rest: &str) -> Read {
    let byte = |i: usize| {
        let digits = rest.get(i * 3..i * 3 + 3)?.strip_prefix('%')?;
        u8::from_str_radix(digits, 16).ok()
    };
    let b = byte(0)?;
    let len = match b {
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        _ => {
            let plain = b.is_ascii_graphic() || matches!(b, b' ' | b'\n' | b'\r' | b'\t');
            return plain.then_some((3, Some(char::from(b))));
        }
    };
    let bytes: Option<Vec<u8>> = (0..len).map(byte).collect();
    let letter = String::from_utf8(bytes?).ok()?;
    (!hidden::positions(&letter).is_empty()).then_some((len * 3, None))
}
