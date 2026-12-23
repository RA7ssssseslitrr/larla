//! Where a text has what somebody searched, to show it.

use super::{LONGEST_QUERY, SHORTEST_PREFIX, words};

/// How many letters are left before the word that was found, and how many are shown in all. The lists are narrow: with
/// more letters before it, the word would not be seen.
const BEFORE: usize = 12;
const MOST: usize = 200;

/// The line that has most words of the query, without the marks of Markdown at its start and cut if it is long. `None`:
/// what was found is a synonym, or has a typo.
pub fn line_with(query: &str, text: &str) -> Option<String> {
    let mut normal = String::new();
    words::normalize(query, &mut normal);
    let mut wanted = Vec::new();
    words::split(&normal, &mut wanted);
    wanted.truncate(LONGEST_QUERY);
    let mut buffer = String::new();
    let mut count = |piece: &str| {
        words::normalize(piece, &mut buffer);
        let mut there = Vec::new();
        words::split(&buffer, &mut there);
        let has = |word: &&&str| {
            let begins = word.chars().count() >= SHORTEST_PREFIX;
            there
                .iter()
                .any(|t| t == *word || (begins && t.starts_with(**word)))
        };
        wanted.iter().filter(has).count()
    };
    let mut best = (0, "");
    for line in text.lines() {
        let words = count(line);
        if words > best.0 {
            best = (words, line);
        }
    }
    if best.0 == 0 {
        return None;
    }
    let line = best
        .1
        .trim_start_matches(|c: char| c.is_whitespace() || "#>-*+|".contains(c));
    let ends = |c: char| c.is_whitespace() || "。、！？".contains(c);
    let mut starts = Vec::new();
    let mut at = 0;
    for piece in line.split_inclusive(ends) {
        starts.push(at);
        if count(piece) > 0 {
            break;
        }
        at += piece.chars().count();
    }
    let found = starts.last().copied().unwrap_or_default();
    // Whole words, unless there is none that is near enough.
    let near = |start: &&usize| found - **start <= BEFORE;
    let start = if found <= BEFORE {
        0
    } else {
        starts.iter().find(near).copied().unwrap_or(found)
    };
    let mut shown = String::new();
    if start > 0 {
        shown.push('…');
    }
    let mut rest = line.chars().skip(start);
    shown.extend(rest.by_ref().take(MOST));
    if rest.next().is_some() {
        shown.push('…');
    }
    Some(shown.trim_end().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_with_most_words_is_shown() {
        let text = "Enciende el horno.\n\n## Los jueves\n\n- Mezcla la **harina** y deja el horno a 200 grados.\n";
        let line = |query: &str| line_with(query, text);
        assert_eq!(line("HÓRNO").unwrap(), "Enciende el horno.");
        assert_eq!(
            line("horno harina").unwrap(),
            "Mezcla la **harina** y deja el horno a 200 grados."
        );
        assert_eq!(line("juev").unwrap(), "Los jueves");
        assert_eq!(line("pan"), None);
        assert_eq!(line(""), None);
    }

    #[test]
    fn a_long_line_is_cut_around_the_word() {
        let long = format!("{}el horno {}", "palabra ".repeat(100), "otra ".repeat(100));
        let line = line_with("horno", &long).unwrap();
        assert!(line.starts_with("…palabra el horno"), "{line}");
        assert!(
            line.contains("el horno otra") && line.ends_with('…'),
            "{line}"
        );
        assert!(line.chars().count() < 210);
        let japanese = format!("{}会議の議事録を作成します。", "文章です。".repeat(60));
        let line = line_with("議事録", &japanese).unwrap();
        assert!(
            line.starts_with("…文章です。") && line.contains("議事録"),
            "{line}"
        );
        // Without a place to cut before it.
        let wall = format!("{}horno", "あ".repeat(500));
        assert!(line_with("horno", &wall).is_some());
    }
}
