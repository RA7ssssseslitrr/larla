//! Every word of the index in alphabetical order, to find it whole, by its beginning or with typos.

use std::collections::HashMap;

/// With more typos than these it is another word.
pub(super) const MOST_TYPOS: usize = 2;

pub(super) struct Word {
    pub text: Box<str>,
    /// Which list of the index has the items with this word.
    pub list: u32,
}

#[derive(Default)]
pub(super) struct Dictionary {
    words: Vec<Word>,
    /// How many letters each word shares with the one before it.
    shared: Vec<u8>,
}

impl Dictionary {
    pub fn new(words: HashMap<Box<str>, u32>) -> Self {
        let mut words: Vec<Word> = words
            .into_iter()
            .map(|(text, list)| Word { text, list })
            .collect();
        words.sort_unstable_by(|a, b| a.text.cmp(&b.text));
        let mut dictionary = Dictionary {
            shared: vec![0; words.len()],
            words,
        };
        for i in 0..dictionary.words.len() {
            dictionary.measure(i);
        }
        dictionary
    }

    fn measure(&mut self, i: usize) {
        if i < self.words.len() {
            self.shared[i] = if i == 0 {
                0
            } else {
                shared_letters(&self.words[i - 1].text, &self.words[i].text)
            };
        }
    }

    fn place(&self, word: &str) -> Result<usize, usize> {
        self.words.binary_search_by(|w| (*w.text).cmp(word))
    }

    pub fn get(&self, word: &str) -> Option<u32> {
        self.place(word).ok().map(|i| self.words[i].list)
    }

    /// The list of a word. A new word gets this one.
    pub fn get_or_add(&mut self, word: &str, list: u32) -> u32 {
        match self.place(word) {
            Ok(i) => self.words[i].list,
            Err(i) => {
                self.words.insert(
                    i,
                    Word {
                        text: word.into(),
                        list,
                    },
                );
                self.shared.insert(i, 0);
                self.measure(i);
                self.measure(i + 1);
                list
            }
        }
    }

    /// The words that start with these letters, the word itself included.
    pub fn starting_with(&self, start: &str) -> impl Iterator<Item = &Word> {
        let from = self.place(start).unwrap_or_else(|i| i);
        self.words[from..]
            .iter()
            .take_while(move |w| w.text.starts_with(start))
    }

    /// The words at most `most` typos away: a letter more, a letter less, another letter or two neighbours swapped.
    ///
    /// It walks the words in order keeping what it knew of the letters shared with the previous one, and jumps over
    /// every word that starts like one that already had too many typos. So it reads a small part of the dictionary.
    pub fn similar_to(&self, word: &str, most: usize, mut found: impl FnMut(&Word, usize)) {
        let Some(pattern) = Pattern::new(word, most) else {
            return;
        };
        let mut path = vec![(' ', pattern.start())];
        // Letters shared with the last word that was read, and how many were enough to give up on it.
        let mut common = 0;
        let mut dead_at = usize::MAX;
        for (candidate, shared) in self.words.iter().zip(&self.shared) {
            common = common.min(usize::from(*shared));
            if common >= dead_at {
                continue;
            }
            path.truncate(common + 1);
            dead_at = usize::MAX;
            for c in candidate.text.chars().skip(path.len() - 1) {
                let next = pattern.step(&path, c);
                path.push((c, next));
                if next.iter().all(|s| *s == 0) {
                    dead_at = path.len() - 1;
                    break;
                }
            }
            common = path.len() - 1;
            let typos = path.last().and_then(|(_, state)| pattern.typos(state));
            if let Some(typos) = typos.filter(|_| dead_at == usize::MAX) {
                found(candidate, typos);
            }
        }
    }
}

fn shared_letters(a: &str, b: &str) -> u8 {
    let n = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
    u8::try_from(n).unwrap_or(u8::MAX)
}

/// For each number of typos, one bit for each beginning of the pattern that the letters read so far could be.
type State = [u64; MOST_TYPOS + 1];

/// The word that is looked for, ready to be compared letter by letter with all its typos at once (Wu and Manber, 1992).
struct Pattern {
    /// Where each different letter is.
    letters: Vec<(char, u64)>,
    end: u64,
    all: u64,
    most: usize,
}

impl Pattern {
    fn new(word: &str, most: usize) -> Option<Self> {
        let mut letters: Vec<(char, u64)> = Vec::new();
        let mut length = 0;
        for c in word.chars() {
            let bit = 1u64 << length;
            match letters.iter_mut().find(|(l, _)| *l == c) {
                Some((_, places)) => *places |= bit,
                None => letters.push((c, bit)),
            }
            length += 1;
            if length > 62 {
                return None;
            }
        }
        let end = 1u64 << length;
        Some(Pattern {
            letters,
            end,
            all: end | (end - 1),
            most: most.min(MOST_TYPOS),
        })
    }

    fn places(&self, c: char) -> u64 {
        self.letters
            .iter()
            .find(|(l, _)| *l == c)
            .map_or(0, |(_, places)| *places)
    }

    fn start(&self) -> State {
        let mut state = [0; MOST_TYPOS + 1];
        for (typos, s) in state.iter_mut().enumerate().take(self.most + 1) {
            *s = ((1 << (typos + 1)) - 1) & self.all;
        }
        state
    }

    fn step(&self, path: &[(char, State)], c: char) -> State {
        let mut next = [0; MOST_TYPOS + 1];
        let Some((previous, now)) = path.last() else {
            return next;
        };
        let here = self.places(c);
        next[0] = (now[0] & here) << 1;
        // The state two letters ago, for swapped neighbours; the first entry of the path is not a letter.
        let before = path.len().checked_sub(2).map(|i| &path[i].1);
        let swapped = here & (self.places(*previous) >> 1);
        for t in 1..=self.most {
            let mut s = ((now[t] & here) << 1) | now[t - 1] | ((now[t - 1] | next[t - 1]) << 1);
            if let Some(before) = before {
                s |= (before[t - 1] & swapped) << 2;
            }
            next[t] = s & self.all;
        }
        next
    }

    fn typos(&self, state: &State) -> Option<usize> {
        state
            .iter()
            .take(self.most + 1)
            .position(|s| s & self.end != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dictionary(words: &[&str]) -> Dictionary {
        Dictionary::new(
            words
                .iter()
                .enumerate()
                .map(|(i, w)| (Box::from(*w), i as u32))
                .collect(),
        )
    }

    fn similar(d: &Dictionary, word: &str, most: usize) -> Vec<(String, usize)> {
        let mut out = Vec::new();
        d.similar_to(word, most, |w, t| out.push((w.text.to_string(), t)));
        out
    }

    /// The textbook way: slow and easy to check.
    fn distance(a: &str, b: &str) -> usize {
        let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
        let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
        for i in 0..=a.len() {
            for j in 0..=b.len() {
                d[i][j] = if i == 0 || j == 0 {
                    i + j
                } else {
                    let mut best = (d[i - 1][j] + 1).min(d[i][j - 1] + 1);
                    best = best.min(d[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]));
                    if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                        best = best.min(d[i - 2][j - 2] + 1);
                    }
                    best
                };
            }
        }
        d[a.len()][b.len()]
    }

    /// Words of a tiny alphabet, so that many look alike. The same ones every time.
    fn made_up(count: usize) -> Vec<String> {
        let mut seed = 7u32;
        let mut next = move |n: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) % n
        };
        (0..count)
            .map(|_| {
                (0..1 + next(9))
                    .map(|_| ['a', 'b', 'c', 'ñ', '会'][next(5) as usize])
                    .collect()
            })
            .collect()
    }

    #[test]
    fn finds_the_same_typos_as_the_textbook() {
        let mut words = made_up(1500);
        words.sort();
        words.dedup();
        let d = dictionary(&words.iter().map(String::as_str).collect::<Vec<_>>());
        for query in made_up(60) {
            for most in 1..=MOST_TYPOS {
                let expected: Vec<_> = words
                    .iter()
                    .map(|w| (w.clone(), distance(&query, w)))
                    .filter(|(_, typos)| *typos <= most)
                    .collect();
                assert_eq!(similar(&d, &query, most), expected, "{query} with {most}");
            }
        }
    }

    #[test]
    fn words_added_one_by_one_give_the_same_dictionary() {
        let words = made_up(400);
        let mut one_by_one = Dictionary::default();
        for w in &words {
            one_by_one.get_or_add(w, 0);
        }
        let mut unique = words.clone();
        unique.sort();
        unique.dedup();
        let whole = dictionary(&unique.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(one_by_one.shared, whole.shared);
        assert_eq!(similar(&one_by_one, "abca", 2), similar(&whole, "abca", 2));
        assert_eq!(one_by_one.get("zzz"), None);
    }

    #[test]
    fn beginnings() {
        let d = dictionary(&["contrato", "contratos", "contar", "con", "zeta"]);
        let found: Vec<_> = d
            .starting_with("contr")
            .map(|w| w.text.to_string())
            .collect();
        assert_eq!(found, ["contrato", "contratos"]);
        assert_eq!(d.starting_with("zz").count(), 0);
    }

    #[test]
    fn a_word_that_is_too_long_has_no_typos() {
        let long = "a".repeat(200);
        assert_eq!(similar(&dictionary(&[&long, "a"]), &long, 2), []);
    }
}
