//! Which names may become part of an address, and how they are written in it.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::{ForgeError, Result};

const MAX_LOGIN: usize = 39;
const MAX_REPO: usize = 100;
const MAX_BRANCH: usize = 255;
const MAX_PATH: usize = 1000;
const MAX_SEGMENTS: usize = 40;
const MAX_SEGMENT: usize = 255;

/// The name of a person or an organization. Accounts managed by a company carry an underscore (`ana_acme`).
pub fn is_login(s: &str) -> bool {
    (1..=MAX_LOGIN).contains(&s.len())
        && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// The name of a repository, without `.git`.
pub fn is_repository(s: &str) -> bool {
    (1..=MAX_REPO).contains(&s.len())
        && s != "."
        && s != ".."
        && !s.to_ascii_lowercase().ends_with(".git")
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// A branch or a tag, with the rules of Git (`git check-ref-format`).
pub fn is_branch(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_BRANCH
        && s != "@"
        && !s.starts_with('-')
        && !s.ends_with('.')
        && !s.contains("..")
        && !s.contains("@{")
        && !s
            .chars()
            .any(|c| c.is_control() || matches!(c, ' ' | '~' | '^' | ':' | '?' | '*' | '[' | '\\'))
        && s.split('/')
            .all(|part| !part.is_empty() && !part.starts_with('.') && !part.ends_with(".lock"))
}

/// A whole commit (or any other object of Git): 40 lower case hexadecimal digits, or 64 in the new repositories.
pub fn is_commit(s: &str) -> bool {
    matches!(s.len(), 40 | 64) && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// One piece of a path that stays where it is.
pub fn is_segment(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_SEGMENT
        && s != "."
        && s != ".."
        && !s.chars().any(|c| c.is_control() || matches!(c, '/' | '\\'))
}

/// A path of a file or a folder inside a repository, with `/`, that cannot get out of it.
pub fn is_path(s: &str) -> bool {
    s.len() <= MAX_PATH && s.split('/').count() <= MAX_SEGMENTS && s.split('/').all(is_segment)
}

/// Which repository: its owner and its name, already checked.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct RepoName {
    owner: String,
    name: String,
}

impl RepoName {
    pub fn new(owner: &str, name: &str) -> Result<Self> {
        if !is_login(owner) {
            return Err(ForgeError::Invalid("owner"));
        }
        if !is_repository(name) {
            return Err(ForgeError::Invalid("repository"));
        }
        Ok(RepoName {
            owner: owner.to_owned(),
            name: name.to_owned(),
        })
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// GitHub does not tell capitals apart.
    pub fn same_as(&self, other: &RepoName) -> bool {
        self.owner.eq_ignore_ascii_case(&other.owner) && self.name.eq_ignore_ascii_case(&other.name)
    }

    pub fn web_url(&self) -> String {
        format!("https://github.com/{self}")
    }

    /// The address that Git uses.
    pub fn clone_url(&self) -> String {
        format!("https://github.com/{self}.git")
    }

    /// The address of a file as it was in a commit, which never changes.
    pub fn file_url(&self, commit: &str, path: &str) -> String {
        format!(
            "https://github.com/{self}/blob/{}/{}",
            encode(commit),
            encode_path(path)
        )
    }
}

impl fmt::Display for RepoName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.owner, self.name)
    }
}

/// `owner/name`.
impl FromStr for RepoName {
    type Err = ForgeError;
    fn from_str(s: &str) -> Result<Self> {
        let (owner, name) = s.split_once('/').ok_or(ForgeError::Invalid("repository"))?;
        RepoName::new(owner, name)
    }
}

impl TryFrom<String> for RepoName {
    type Error = ForgeError;
    fn try_from(s: String) -> Result<Self> {
        s.parse()
    }
}

impl From<RepoName> for String {
    fn from(r: RepoName) -> String {
        r.to_string()
    }
}

/// Writes one piece of an address: everything but letters, digits and `-._~` as `%XX`.
pub(crate) fn encode(piece: &str) -> String {
    let mut out = String::with_capacity(piece.len());
    for b in piece.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(b));
        } else {
            const HEX: &[u8; 16] = b"0123456789ABCDEF";
            out.push('%');
            out.push(char::from(HEX[usize::from(b >> 4)]));
            out.push(char::from(HEX[usize::from(b & 15)]));
        }
    }
    out
}

/// A path or a branch: each piece on its own, so that the `/` between them stay.
pub(crate) fn encode_path(path: &str) -> String {
    path.split('/').map(encode).collect::<Vec<_>>().join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owners_and_repositories() {
        for good in ["ana", "A-1", "ana_acme", &"a".repeat(39)] {
            assert!(is_login(good), "{good}");
        }
        for bad in [
            "",
            "-ana",
            "ana.b",
            "ana/b",
            "ána",
            "a b",
            "a%2f",
            &"a".repeat(40),
        ] {
            assert!(!is_login(bad), "{bad}");
        }
        for good in ["b", ".github", "my.lib_1-x", &"b".repeat(100)] {
            assert!(is_repository(good), "{good}");
        }
        for bad in [
            "",
            ".",
            "..",
            "a/b",
            "x.git",
            "x.GIT",
            "a b",
            "a?b",
            "a#b",
            "é",
            &"b".repeat(101),
        ] {
            assert!(!is_repository(bad), "{bad}");
        }
        assert_eq!(RepoName::new("..", "x"), Err(ForgeError::Invalid("owner")));
        assert_eq!(
            "ana/..".parse::<RepoName>(),
            Err(ForgeError::Invalid("repository"))
        );
        assert_eq!(
            "ana/b/c".parse::<RepoName>(),
            Err(ForgeError::Invalid("repository"))
        );
        assert!(
            RepoName::new("Ana", "Lib")
                .unwrap()
                .same_as(&RepoName::new("ana", "lib").unwrap())
        );
    }

    #[test]
    fn a_repository_name_is_checked_when_it_is_read_from_a_file() {
        assert_eq!(
            serde_json::from_str::<RepoName>("\"ana/lib\"")
                .unwrap()
                .to_string(),
            "ana/lib"
        );
        assert!(serde_json::from_str::<RepoName>("\"ana/../../x\"").is_err());
    }

    #[test]
    fn branches_follow_the_rules_of_git() {
        for good in ["main", "release/v2", "propose/acta-3f9a2c", "año", "a.b"] {
            assert!(is_branch(good), "{good}");
        }
        for bad in [
            "", "@", "-x", "a..b", "a b", "a:b", "a?b", "a*b", "a[b", "a\\b", "a^", "a~1", "/a",
            "a/", "a//b", ".a", "a/.b", "a.lock", "a.", "a@{1}", "a\nb", "a\u{7f}",
        ] {
            assert!(!is_branch(bad), "{bad:?}");
        }
    }

    #[test]
    fn paths_do_not_leave_the_repository() {
        for good in [
            "a",
            ".github/prompts/x.prompt.md",
            "una carpeta/ñ.md",
            "a..b/c",
        ] {
            assert!(is_path(good), "{good}");
        }
        for bad in [
            "",
            "/a",
            "a/",
            "a//b",
            "../a",
            "a/../b",
            "a/./b",
            "a\\b",
            "a\0b",
            "a\nb",
            &"a/".repeat(60),
            &"a".repeat(300),
        ] {
            assert!(!is_path(bad), "{bad:?}");
        }
    }

    #[test]
    fn commits_are_whole() {
        assert!(is_commit(&"a1".repeat(20)) && is_commit(&"0".repeat(64)));
        for bad in [
            "",
            "main",
            &"a".repeat(39),
            &"A".repeat(40),
            &"g".repeat(40),
        ] {
            assert!(!is_commit(bad), "{bad}");
        }
    }

    #[test]
    fn nothing_gets_into_an_address_without_being_written_properly() {
        assert_eq!(encode("a b/../?x=1#&%"), "a%20b%2F..%2F%3Fx%3D1%23%26%25");
        assert_eq!(encode_path("una carpeta/ñ.md"), "una%20carpeta/%C3%B1.md");
        let repo = RepoName::new("ana", "lib").unwrap();
        assert_eq!(
            repo.file_url(&"1".repeat(40), "a b.md"),
            format!(
                "https://github.com/ana/lib/blob/{}/a%20b.md",
                "1".repeat(40)
            )
        );
    }
}
