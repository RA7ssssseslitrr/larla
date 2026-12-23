//! Words that count as the same one: «correo», «email» and «メール».

use std::sync::LazyLock;

use serde::Deserialize;

/// A group of `synonyms.json`.
pub(super) struct Group {
    /// The words in Spanish and English.
    pub words: Vec<String>,
    /// The words in the other languages. They count as the whole group; the group does not count as them.
    pub more: Vec<String>,
}

pub(super) fn all() -> &'static [Group] {
    static GROUPS: LazyLock<Vec<Group>> = LazyLock::new(|| read(include_str!("synonyms.json")));
    &GROUPS
}

#[derive(Deserialize)]
struct File {
    groups: Vec<Line>,
}

#[derive(Deserialize)]
struct Line {
    words: Vec<String>,
    #[serde(default, rename = "pt-BR")]
    portuguese: Vec<String>,
    #[serde(default, rename = "ja")]
    japanese: Vec<String>,
}

/// A file that cannot be read gives no synonyms: the search still works. A test checks the one that is built in.
fn read(json: &str) -> Vec<Group> {
    let Ok(file) = serde_json::from_str::<File>(json) else {
        return Vec::new();
    };
    file.groups
        .into_iter()
        .map(|line| {
            let mut more = line.portuguese;
            more.extend(line.japanese);
            Group {
                words: line.words,
                more,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::super::words;
    use super::*;

    #[test]
    fn the_built_in_file_is_complete_and_clean() {
        assert!(all().len() >= 254, "{} groups", all().len());
        let mut seen = HashSet::new();
        for group in all() {
            assert!(group.words.len() > 1, "{:?} says nothing", group.words);
            for word in group.words.iter().chain(&group.more) {
                assert!(
                    seen.insert(word),
                    "«{word}» is in two groups or twice in one"
                );
                let mut normal = String::new();
                words::normalize(word, &mut normal);
                assert_eq!(&normal, word, "write it in lower case and without accents");
                let mut pieces = Vec::new();
                words::split(&normal, &mut pieces);
                assert!(
                    pieces.contains(&word.as_str()),
                    "the search never cuts out «{word}»"
                );
            }
        }
    }

    #[test]
    fn a_broken_file_gives_no_synonyms() {
        assert!(read("{").is_empty());
        assert!(read(r#"{"groups": 3}"#).is_empty());
    }
}
