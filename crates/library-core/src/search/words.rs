//! Cutting a text into the words that the search compares.

use std::cmp::Reverse;
use std::collections::HashSet;
use std::sync::LazyLock;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::decompose_compatible;

use super::synonyms;

/// Longer words are cut here: nobody types them, and a wall of letters must not fill the index.
const LONGEST_WORD: usize = 40;

static STOP_WORDS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    include_str!("stop_words.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .flat_map(str::split_whitespace)
        .collect()
});

/// Lower case, without accents and with one width of letter: «ＡＢＣ» is «abc» and «ﾒｰﾙ» is «メール». Only the marks of
/// alphabets like the Latin one go away: in Japanese «か» and «が» are different letters.
pub(super) fn normalize(text: &str, out: &mut String) {
    out.clear();
    let mut recompose = false;
    for c in text.chars() {
        match c {
            c if c.is_ascii() => out.push(c.to_ascii_lowercase()),
            // Invisible letters inside a word that comes from a web page or a PDF.
            '\u{ad}' | '\u{200c}' | '\u{200d}' | '\u{2060}' | '\u{feff}' => {}
            c if is_ready(c) => out.push(c),
            c => decompose_compatible(c, |d| {
                if ('\u{300}'..='\u{36f}').contains(&d) {
                    return;
                }
                recompose |= (d != c && d >= '\u{590}') || joins_the_previous(d);
                out.extend(d.to_lowercase());
            }),
        }
    }
    if recompose {
        *out = out.nfc().collect();
    }
}

/// Japanese letters that are already in their final form: most of a Japanese text.
fn is_ready(c: char) -> bool {
    matches!(c, '\u{3001}'..='\u{3096}' | '\u{30a1}'..='\u{30fe}' | '\u{4e00}'..='\u{9fff}')
}

/// The voiced marks of Japanese and the pieces of Korean syllables, when they come apart.
fn joins_the_previous(c: char) -> bool {
    matches!(c, '\u{3099}' | '\u{309a}' | '\u{1100}'..='\u{11ff}')
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Script {
    Kanji,
    Hiragana,
    Katakana,
    /// Every alphabet that separates its words.
    Other,
}

impl Script {
    /// `None` for what separates words.
    fn of(c: char) -> Option<Self> {
        Some(match c {
            '0'..='9' | 'a'..='z' => Script::Other,
            '\0'..='\u{7f}' => return None,
            '\u{3041}'..='\u{3096}' | '\u{309d}'..='\u{309f}' => Script::Hiragana,
            '\u{30a1}'..='\u{30fa}' | '\u{30fc}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' => {
                Script::Katakana
            }
            '\u{3005}' | '\u{3007}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' => {
                Script::Kanji
            }
            '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{3ffff}' => Script::Kanji,
            c if c.is_alphanumeric() => Script::Other,
            _ => return None,
        })
    }
}

/// Whether a word is written in Japanese letters: there, one different letter is another word and not a typo.
pub(super) fn is_japanese(word: &str) -> bool {
    word.chars()
        .next()
        .and_then(Script::of)
        .is_some_and(|s| s != Script::Other)
}

/// The useful words of a [normalized](normalize) text, in order.
pub(super) fn split<'a>(text: &'a str, out: &mut Vec<&'a str>) {
    let mut start = 0;
    let mut japanese: Option<bool> = None;
    for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
        let now = Script::of(c).map(|s| s != Script::Other);
        if now == japanese {
            continue;
        }
        match japanese {
            Some(true) => split_japanese(&text[start..i], out),
            Some(false) => push_word(&text[start..i], out),
            None => {}
        }
        start = i;
        japanese = now;
    }
}

fn push_word<'a>(word: &'a str, out: &mut Vec<&'a str>) {
    let word = match word.char_indices().nth(LONGEST_WORD) {
        Some((end, _)) => &word[..end],
        None => word,
    };
    if word.chars().nth(1).is_some() && !STOP_WORDS.contains(word) {
        out.push(word);
    }
}

/// Japanese does not separate its words. Without a dictionary of the language, which takes megabytes, the letters
/// already tell a lot: words are written in kanji or katakana and grammar in hiragana. So each stretch of one kind of
/// letter is a word, the known grammar goes away, and long words also give their pieces of two letters, as in the
/// search engines that have no dictionary: «議事» finds «議事録» too.
fn split_japanese<'a>(run: &'a str, out: &mut Vec<&'a str>) {
    let mut rest = run;
    let mut after_word = false;
    while let Some(script) = rest.chars().next().and_then(Script::of) {
        // The long vowel mark belongs to katakana, but it also appears in hiragana («らーめん»).
        let same = |c: char| c == 'ー' || Script::of(c) == Some(script);
        if script == Script::Hiragana {
            let (piece, next) = rest.split_at(rest.find(|c| !same(c)).unwrap_or(rest.len()));
            split_hiragana(piece, after_word, out);
            after_word = false;
            rest = next;
        } else if let Some(grammar) = JAPANESE.grammar.longest_at(rest) {
            after_word = false;
            rest = &rest[grammar.len()..];
        } else {
            let (piece, next) = rest.split_at(rest.find(|c| !same(c)).unwrap_or(rest.len()));
            push_pieces(piece, out);
            after_word = true;
            rest = next;
        }
    }
    push_known(run, out);
}

/// Takes the grammar out of a stretch of hiragana. The words of one letter («は», «が»…) only count as grammar right
/// after a word, because anywhere else they are a letter of something longer.
fn split_hiragana<'a>(piece: &'a str, mut after_word: bool, out: &mut Vec<&'a str>) {
    let mut start = 0;
    let mut at = 0;
    while let Some(letter) = piece[at..].chars().next() {
        let one_letter = letter.len_utf8();
        let grammar = JAPANESE
            .grammar
            .at(&piece[at..])
            .find(|w| w.len() > one_letter || *w == "を" || after_word);
        if let Some(grammar) = grammar {
            push_pieces(&piece[start..at], out);
            at += grammar.len();
            start = at;
        } else {
            at += one_letter;
        }
        after_word = false;
    }
    push_pieces(&piece[start..], out);
}

/// A word of one kind of letter and, if it is long, its pieces of two letters.
fn push_pieces<'a>(word: &'a str, out: &mut Vec<&'a str>) {
    match word.chars().count() {
        0 => {}
        // A kanji is a word or the root of a verb; one letter of the others says nothing.
        1 if word.chars().next().and_then(Script::of) != Some(Script::Kanji) => {}
        1 | 2 => out.push(word),
        letters => {
            if letters <= LONGEST_WORD {
                out.push(word);
            }
            let starts = word.char_indices().map(|(i, _)| i);
            let ends = starts.clone().skip(2).chain([word.len()]);
            out.extend(starts.zip(ends).map(|(from, to)| &word[from..to]));
        }
    }
}

/// The words of the synonyms, also where the letters cut them in another way: «書き», «打ち合わせ», «文字起こし».
fn push_known<'a>(run: &'a str, out: &mut Vec<&'a str>) {
    let mut before = None;
    for (i, letter) in run.char_indices() {
        if let Some(word) = JAPANESE.known.longest_at(&run[i..]) {
            let after = run[i + word.len()..].chars().next().and_then(Script::of);
            let script = one_script(word);
            let already = script.is_some()
                && (word.chars().count() == 2 || (before != script && after != script));
            if !already {
                out.push(&run[i..i + word.len()]);
            }
        }
        before = Script::of(letter);
    }
}

fn one_script(word: &str) -> Option<Script> {
    let mut scripts = word.chars().map(Script::of);
    let first = scripts.next()?;
    scripts.all(|s| s == first).then_some(first)?
}

struct Japanese {
    grammar: ByFirstLetter,
    known: ByFirstLetter,
}

static JAPANESE: LazyLock<Japanese> = LazyLock::new(|| {
    let known = synonyms::all()
        .iter()
        .flat_map(|g| &g.more)
        .map(String::as_str);
    Japanese {
        grammar: ByFirstLetter::new(STOP_WORDS.iter().copied().filter(|w| is_japanese(w))),
        known: ByFirstLetter::new(known.filter(|w| is_japanese(w))),
    }
});

/// Words sorted by their first letter, and then the longest first, to find the ones that start at a place of a text.
struct ByFirstLetter(Vec<(char, &'static str)>);

impl ByFirstLetter {
    fn new(words: impl Iterator<Item = &'static str>) -> Self {
        let mut list: Vec<_> = words.filter_map(|w| Some((w.chars().next()?, w))).collect();
        list.sort_by_key(|(first, w)| (*first, Reverse(w.len()), *w));
        ByFirstLetter(list)
    }

    fn at(&self, text: &str) -> impl Iterator<Item = &'static str> {
        let first = text.chars().next();
        let from = self.0.partition_point(|(c, _)| Some(*c) < first);
        let same = self.0[from..]
            .iter()
            .take_while(move |(c, _)| Some(*c) == first);
        same.map(|(_, w)| *w).filter(move |w| text.starts_with(w))
    }

    fn longest_at(&self, text: &str) -> Option<&'static str> {
        self.at(text).next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        let mut normal = String::new();
        normalize(text, &mut normal);
        let mut out = Vec::new();
        split(&normal, &mut out);
        out.into_iter().map(str::to_owned).collect()
    }

    #[test]
    fn capitals_accents_and_words_that_do_not_help() {
        assert_eq!(words("Quiero un EMAIL Difícil"), ["email", "dificil"]);
        assert_eq!(
            words("I want to WRITE a naïve résumé"),
            ["write", "naive", "resume"]
        );
        assert_eq!(words("Preciso de uma reclamação, já!"), ["reclamacao"]);
        // The same accent written as one letter or as two.
        assert_eq!(words("dif\u{ed}cil"), words("difi\u{301}cil"));
        assert_eq!(words("A e y ¿? — … 🎉"), Vec::<String>::new());
    }

    #[test]
    fn one_width_of_letter() {
        assert_eq!(words("ＣｈａｔＧＰＴ　１２３"), ["chatgpt", "123"]);
        assert!(words("ﾒｰﾙ").contains(&"メール".to_owned()));
        // Half-width letters write the voiced mark apart, and so do the file names of a Mac.
        assert!(words("ｶﾞｲﾄﾞ").contains(&"ガイド".to_owned()));
        assert!(words("カ\u{3099}イト\u{3099}").contains(&"ガイド".to_owned()));
        assert!(!words("ガイド").contains(&"カイト".to_owned()));
    }

    #[test]
    fn invisible_letters_do_not_cut_a_word() {
        assert_eq!(words("co\u{ad}rreo \u{feff}email"), ["correo", "email"]);
    }

    #[test]
    fn japanese_is_cut_into_words_and_pairs_without_grammar() {
        let found = words("会議の議事録を書きたい");
        for expected in ["会議", "議事録", "議事", "事録", "書", "書き"] {
            assert!(
                found.contains(&expected.to_owned()),
                "{expected} in {found:?}"
            );
        }
        for grammar in ["の", "を", "たい", "きた"] {
            assert!(
                !found.contains(&grammar.to_owned()),
                "{grammar} in {found:?}"
            );
        }
        assert_eq!(words("これについて教えてください"), Vec::<String>::new());
    }

    #[test]
    fn words_of_the_synonyms_are_found_inside_a_sentence() {
        let count = |text: &str, word: &str| words(text).iter().filter(|w| *w == word).count();
        assert_eq!(count("打ち合わせの録音を文字起こしする", "打ち合わせ"), 1);
        assert_eq!(count("打ち合わせの録音を文字起こしする", "文字起こし"), 1);
        // Each one once, although it is at the same time a stretch of one kind of letter.
        assert_eq!(count("会議", "会議"), 1);
        assert_eq!(count("議事録を作る", "議事録"), 1);
        assert_eq!(count("週間スケジュール表", "スケジュール"), 1);
    }

    #[test]
    fn languages_mixed_in_one_sentence() {
        let found = words("ChatGPTでExcelの表を作る");
        for expected in ["chatgpt", "excel", "表", "作"] {
            assert!(
                found.contains(&expected.to_owned()),
                "{expected} in {found:?}"
            );
        }
        assert!(words("らーめん").contains(&"らーめん".to_owned()));
    }

    #[test]
    fn a_wall_of_letters_gives_words_of_a_sane_size() {
        for wall in [
            "a".repeat(100_000),
            "漢".repeat(100_000),
            "ぬ".repeat(100_000),
            "é".repeat(100_000),
        ] {
            assert!(
                words(&wall)
                    .iter()
                    .all(|w| w.chars().count() <= LONGEST_WORD)
            );
        }
    }

    #[test]
    fn the_list_of_grammar_is_written_as_the_search_compares_it() {
        for word in STOP_WORDS.iter() {
            let mut normal = String::new();
            normalize(word, &mut normal);
            assert_eq!(normal, *word);
        }
        assert!(
            STOP_WORDS.contains("quiero") && STOP_WORDS.contains("の") && !STOP_WORDS.contains("#")
        );
    }
}
