//! Comparing two texts line by line, with the changed words marked.

use serde::{Deserialize, Serialize};
use similar::{Algorithm, DiffOp, capture_diff_slices};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffKind {
    Same,
    Added,
    Removed,
}

/// A line of a comparison, cut into pieces so that the changed words stand out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: DiffKind,
    /// All together they are the line. An empty line has none.
    pub pieces: Vec<DiffPiece>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffPiece {
    pub text: String,
    /// The words that changed in a line that is partly on the other side too. In a line that is new or gone as a whole
    /// nothing is marked: its `kind` already says it.
    pub changed: bool,
}

/// With more lines than these in the part that changed, all of it is shown as removed and added again: finding which
/// lines match would take too long, and nobody reads such a comparison line by line.
const MOST_LINES: usize = 20_000;
/// The same for the words of a group of changed lines.
const MOST_WORDS: usize = 20_000;
/// A line that keeps less than this part of its letters is another line, and marking nearly all of it is only noise.
const LEAST_KEPT: f32 = 0.35;

/// The lines of `before` that are gone and the lines of `after` that are new, among the ones that stay. Line endings do
/// not count as a change.
pub fn compare(before: &str, after: &str) -> Vec<DiffLine> {
    let old: Vec<&str> = before.lines().collect();
    let new: Vec<&str> = after.lines().collect();
    let start = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let end = old[start..]
        .iter()
        .rev()
        .zip(new[start..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let (old_middle, new_middle) = (&old[start..old.len() - end], &new[start..new.len() - end]);

    let mut out = Vec::with_capacity(old.len().max(new.len()));
    whole(&old[..start], DiffKind::Same, &mut out);
    if old_middle.len() + new_middle.len() > MOST_LINES {
        whole(old_middle, DiffKind::Removed, &mut out);
        whole(new_middle, DiffKind::Added, &mut out);
    } else {
        for op in capture_diff_slices(Algorithm::Patience, old_middle, new_middle) {
            let (old, new) = (&old_middle[op.old_range()], &new_middle[op.new_range()]);
            match op {
                DiffOp::Equal { .. } => whole(old, DiffKind::Same, &mut out),
                DiffOp::Delete { .. } => whole(old, DiffKind::Removed, &mut out),
                DiffOp::Insert { .. } => whole(new, DiffKind::Added, &mut out),
                DiffOp::Replace { .. } => changed(old, new, &mut out),
            }
        }
    }
    whole(&old[old.len() - end..], DiffKind::Same, &mut out);
    out
}

fn whole(lines: &[&str], kind: DiffKind, out: &mut Vec<DiffLine>) {
    out.extend(lines.iter().map(|line| DiffLine {
        kind,
        pieces: unmarked(line),
    }));
}

fn unmarked(line: &str) -> Vec<DiffPiece> {
    if line.is_empty() {
        Vec::new()
    } else {
        vec![DiffPiece {
            text: line.to_owned(),
            changed: false,
        }]
    }
}

/// Some lines that were written again: their words are compared all together, because a paragraph may have been cut
/// in another place.
fn changed(old: &[&str], new: &[&str], out: &mut Vec<DiffLine>) {
    let (mut old_words, mut new_words) = (Words::of(old), Words::of(new));
    if old_words.texts.len() + new_words.texts.len() > MOST_WORDS {
        whole(old, DiffKind::Removed, out);
        whole(new, DiffKind::Added, out);
        return;
    }
    for op in capture_diff_slices(Algorithm::Patience, &old_words.texts, &new_words.texts) {
        if let DiffOp::Equal { .. } = op {
            old_words.kept[op.old_range()].fill(true);
            new_words.kept[op.new_range()].fill(true);
        }
    }
    old_words.write(old, DiffKind::Removed, out);
    new_words.write(new, DiffKind::Added, out);
}

/// The words of some lines, one line after another. Blanks and signs are words too, so nothing is lost, and Japanese is
/// cut letter by letter except for the words in katakana. A letter is never cut from its accents, nor an emoji in two.
struct Words<'a> {
    texts: Vec<&'a str>,
    /// Which ones are on the other side too.
    kept: Vec<bool>,
    /// Where each line ends.
    ends: Vec<usize>,
}

impl<'a> Words<'a> {
    fn of(lines: &[&'a str]) -> Self {
        let mut texts = Vec::new();
        let mut ends = Vec::with_capacity(lines.len());
        for line in lines {
            texts.extend(line.split_word_bounds());
            ends.push(texts.len());
        }
        Words {
            kept: vec![false; texts.len()],
            texts,
            ends,
        }
    }

    fn write(&self, lines: &[&str], kind: DiffKind, out: &mut Vec<DiffLine>) {
        let mut start = 0;
        for (line, end) in lines.iter().zip(&self.ends) {
            let words = &self.texts[start..*end];
            let pieces = mark(words, &self.kept[start..*end]).unwrap_or_else(|| unmarked(line));
            out.push(DiffLine { kind, pieces });
            start = *end;
        }
    }
}

fn says_something(word: &str) -> bool {
    word.chars().any(char::is_alphanumeric)
}

/// Cuts a line into kept and changed pieces. `None` if too little of it is kept to be the same line.
fn mark(words: &[&str], kept: &[bool]) -> Option<Vec<DiffPiece>> {
    let letters = |keep: bool| -> usize {
        words
            .iter()
            .zip(kept)
            .filter(|(w, k)| (**k || !keep) && says_something(w))
            .map(|(w, _)| w.len())
            .sum()
    };
    if (letters(true) as f32) < letters(false) as f32 * LEAST_KEPT {
        return None;
    }
    let mut pieces: Vec<DiffPiece> = Vec::new();
    for (word, kept) in words.iter().zip(kept) {
        match pieces.last_mut() {
            Some(last) if last.changed != *kept => last.text.push_str(word),
            _ => pieces.push(DiffPiece {
                text: (*word).to_owned(),
                changed: !kept,
            }),
        }
    }
    // «two new words» are one change, not two around a blank; and one letter in the middle of a rewritten sentence
    // matches by chance.
    let mut tidy: Vec<DiffPiece> = Vec::with_capacity(pieces.len());
    let mut rest = pieces.into_iter().peekable();
    while let Some(piece) = rest.next() {
        let between =
            tidy.last().is_some_and(|p| p.changed) && rest.peek().is_some_and(|p| p.changed);
        let joins = piece.changed
            || (between && (!says_something(&piece.text) || piece.text.chars().count() == 1));
        match tidy.last_mut() {
            Some(last) if last.changed && joins => last.text.push_str(&piece.text),
            _ => tidy.push(piece),
        }
    }
    Some(tidy)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each line with its sign, and the changed words between brackets.
    fn show(before: &str, after: &str) -> Vec<String> {
        compare(before, after)
            .iter()
            .map(|line| {
                let sign = match line.kind {
                    DiffKind::Same => ' ',
                    DiffKind::Added => '+',
                    DiffKind::Removed => '-',
                };
                let piece = |p: &DiffPiece| {
                    if p.changed {
                        format!("[{}]", p.text)
                    } else {
                        p.text.clone()
                    }
                };
                format!(
                    "{sign}{}",
                    line.pieces.iter().map(piece).collect::<String>()
                )
            })
            .collect()
    }

    /// The text of one of the sides.
    fn side(lines: &[DiffLine], gone: DiffKind) -> Vec<String> {
        let text = |l: &DiffLine| l.pieces.iter().map(|p| p.text.as_str()).collect::<String>();
        lines.iter().filter(|l| l.kind != gone).map(text).collect()
    }

    #[test]
    fn marks_the_words_that_changed() {
        assert_eq!(
            show(
                "Title\nWrite a short email.\nEnd",
                "Title\nWrite a long email.\nEnd"
            ),
            [
                " Title",
                "-Write a [short] email.",
                "+Write a [long] email.",
                " End"
            ]
        );
        assert_eq!(
            show("one\ntwo", "one\ntwo\nthree"),
            [" one", " two", "+three"]
        );
        assert_eq!(
            show("one\ntwo\nthree", "one\nthree"),
            [" one", "-two", " three"]
        );
    }

    #[test]
    fn several_changed_words_together_are_one_change() {
        assert_eq!(
            show(
                "Answer in a very friendly tone, please.",
                "Answer in a cold and formal tone, please."
            ),
            [
                "-Answer in a [very friendly] tone, please.",
                "+Answer in a [cold and formal] tone, please."
            ]
        );
    }

    #[test]
    fn another_line_has_no_marks() {
        assert_eq!(
            show("Buy milk and bread", "¿Qué hora es?"),
            ["-Buy milk and bread", "+¿Qué hora es?"]
        );
        // Next to a line that only changed one word.
        let lines = show(
            "Keep every name as it is.\nA",
            "Keep every date as it is.\nNothing to do with the other one, really",
        );
        assert_eq!(lines[0], "-Keep every [name] as it is.");
        assert!(
            lines.contains(&"+Keep every [date] as it is.".to_owned()),
            "{lines:?}"
        );
        assert_eq!(
            lines.last().unwrap(),
            "+Nothing to do with the other one, really"
        );
    }

    #[test]
    fn a_paragraph_cut_in_another_place_is_followed() {
        assert_eq!(
            show("first half second half", "first half\nsecond half"),
            ["-first half[ ]second half", "+first half", "+second half"]
        );
    }

    #[test]
    fn japanese_has_no_blanks_and_is_marked_too() {
        assert_eq!(
            show(
                "丁寧なメールを書いてください。",
                "短いメールを書いてください。"
            ),
            [
                "-[丁寧な]メールを書いてください。",
                "+[短い]メールを書いてください。"
            ]
        );
        assert_eq!(
            show("ミーティングの議事録", "プロジェクトの議事録"),
            ["-[ミーティング]の議事録", "+[プロジェクト]の議事録"]
        );
    }

    #[test]
    fn letters_are_never_cut() {
        let before = "familia 👨‍👩‍👧 y bandera 🇪🇸 cafe\u{301} हिन्दी 한국어 が";
        let after = "familia 👨‍👩‍👦 y bandera 🇲🇽 cafe हिन्दु 한국말 か";
        for line in compare(before, after) {
            let text: String = line.pieces.iter().map(|p| p.text.as_str()).collect();
            let whole: Vec<usize> = text.grapheme_indices(true).map(|(i, _)| i).collect();
            let mut at = 0;
            for piece in &line.pieces {
                assert!(
                    whole.contains(&at),
                    "{:?} starts inside a letter",
                    piece.text
                );
                at += piece.text.len();
            }
        }
    }

    #[test]
    fn nothing_changed_and_nothing_at_all() {
        assert_eq!(compare("", ""), []);
        assert_eq!(show("a\n\nb", "a\n\nb"), [" a", " ", " b"]);
        assert_eq!(show("", "a"), ["+a"]);
        assert_eq!(show("a", ""), ["-a"]);
        assert_eq!(show("a\r\nb\r\n", "a\nb"), [" a", " b"]);
        assert!(compare("a\n\nb", "a\n\nb")[1].pieces.is_empty());
    }

    #[test]
    fn both_texts_can_be_read_back() {
        let mut seed = 11u32;
        let mut next = move |n: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) % n
        };
        let words = [
            "uno", "dos", " ", "  ", "。", "会議", "é", "\n", "\n", "🎉", "{{name}}", "\t", "-",
        ];
        for _ in 0..400 {
            let mut text = || {
                (0..next(30))
                    .map(|_| words[next(13) as usize])
                    .collect::<String>()
            };
            let (before, after) = (text(), text());
            let lines = compare(&before, &after);
            assert_eq!(
                side(&lines, DiffKind::Added),
                before.lines().collect::<Vec<_>>()
            );
            assert_eq!(
                side(&lines, DiffKind::Removed),
                after.lines().collect::<Vec<_>>()
            );
            assert!(
                lines
                    .iter()
                    .flat_map(|l| &l.pieces)
                    .all(|p| !p.text.is_empty())
            );
        }
    }

    #[test]
    fn huge_texts_do_not_take_long() {
        let start = std::time::Instant::now();
        let numbers = |from: usize, count: usize| {
            (from..from + count)
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
        };
        // A million lines, only one different.
        let mut a = numbers(0, 500_000);
        let b = a.join("\n");
        a[250_000] = "other".into();
        assert_eq!(compare(&a.join("\n"), &b).len(), 500_001);
        // Everything different, over and under the limit, and a single endless line.
        assert_eq!(
            compare(
                &numbers(0, 100_000).join("\n"),
                &numbers(200_000, 100_000).join("\n")
            )
            .len(),
            200_000
        );
        assert_eq!(
            compare(
                &numbers(0, 9_000).join("\n"),
                &numbers(20_000, 9_000).join("\n")
            )
            .len(),
            18_000
        );
        assert_eq!(
            compare(
                &numbers(0, 100_000).join(" "),
                &numbers(1, 100_000).join(" ")
            )
            .len(),
            2
        );
        // The worst for the algorithm: the same few lines again and again, in another order.
        let few = |step: usize| {
            (0..9_000)
                .map(|n| ((n * step) % 7).to_string())
                .collect::<Vec<_>>()
                .join("\n")
        };
        compare(&few(1), &few(3));
        let few = |step: usize| {
            (0..4_500)
                .map(|n| ((n * n * step) % 7).to_string())
                .collect::<Vec<_>>()
                .join(" ")
        };
        compare(&few(1), &few(3));
        assert!(start.elapsed().as_secs() < 10, "{:?}", start.elapsed());
    }
}
