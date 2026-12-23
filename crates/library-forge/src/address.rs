//! What a person pastes: the address of a repository, a folder or a file of GitHub, or of a Git repository somewhere
//! else. The address that is used later is always written again from the parts that were checked, so nothing hidden in
//! what was pasted (a password, another port, orders after `?`) gets through.

use url::Host;

use crate::error::{ForgeError, Result};
use crate::names::{self, RepoName};

const MAX_ADDRESS: usize = 2000;
/// Some sites put repositories inside groups of groups.
const MAX_GIT_SEGMENTS: usize = 12;

/// An address the program can use.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Address {
    GitHub(GitHubAddress),
    /// A Git repository at another site.
    Git(GitAddress),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GitHubAddress {
    pub repo: RepoName,
    pub inside: Inside,
}

/// Which part of the repository. A branch can have `/` in its name, so where it ends and the path begins is only known
/// by asking GitHub: the pieces come together.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Inside {
    Everything,
    /// What comes after `/tree/`: the branch or tag and, maybe, a folder.
    Folder(Vec<String>),
    /// What comes after `/blob/`: the branch or tag and the file.
    File(Vec<String>),
}

/// The address of a Git repository at a site other than GitHub.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GitAddress {
    /// `https://` and the host. Only tests have anything else here.
    base: String,
    path: String,
}

impl GitAddress {
    /// In lower case; names with other letters are shown as they travel (`xn--…`), so that a copy of a known name written
    /// with look-alike letters is easy to notice.
    pub fn host(&self) -> &str {
        self.base
            .split_once("://")
            .map(|(_, host)| host)
            .unwrap_or_default()
    }

    /// The groups and the name of the repository, without `/` at the start.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The last part of the path without `.git`.
    pub fn name(&self) -> &str {
        let last = self.path.rsplit('/').next().unwrap_or_default();
        last.strip_suffix(".git").unwrap_or(last)
    }

    /// What comes before the name: a person, a team or several groups. It can be empty.
    pub fn owner(&self) -> &str {
        self.path
            .rsplit_once('/')
            .map(|(owner, _)| owner)
            .unwrap_or_default()
    }

    pub fn clone_url(&self) -> String {
        format!("{}/{}", self.base, self.path)
    }
}

impl Address {
    /// Reads what somebody pasted. Accepted:
    /// - `owner/repo`;
    /// - `https://github.com/owner/repo`, also without `https://`, with `www.` or with `.git`;
    /// - the same with `/tree/<branch>/<folder>` or `/blob/<branch>/<file>`;
    /// - `git@github.com:owner/repo.git`, which becomes an `https` address;
    /// - `https://<another site>/<path of a Git repository>`.
    pub fn parse(pasted: &str) -> Result<Address> {
        let s = pasted.trim();
        if s.is_empty()
            || s.len() > MAX_ADDRESS
            || s.chars()
                .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
        {
            return Err(BAD);
        }
        if let Some(rest) = s.strip_prefix("git@github.com:") {
            return short_name(rest);
        }
        // An owner never has a dot, so `github.com/x` is not a short name.
        if !s.contains(':')
            && s.split_once('/')
                .is_some_and(|(owner, _)| !owner.contains('.'))
        {
            return short_name(s);
        }
        let rest = match s.split_once("://") {
            Some((scheme, rest)) if scheme.eq_ignore_ascii_case("https") => rest,
            Some(_) => return Err(BAD),
            None if is_github(s.split('/').next().unwrap_or_default()) => s,
            None => return Err(BAD),
        };
        let (host, rest) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
        let path = rest.split(['?', '#']).next().unwrap_or_default();
        // A name before the host, a password or a port are either a trick or a secret that does not belong here.
        if host.contains(['@', ':']) {
            return Err(BAD);
        }
        // Reads the host like a browser does: `0x7f.1` is an IP and `%67ithub.com` is GitHub.
        let Ok(Host::Domain(host)) = Host::parse(host) else {
            return Err(BAD);
        };
        let pieces = pieces(path)?;
        if is_github(&host) {
            return github(&pieces);
        }
        if !is_public_host(&host) {
            return Err(BAD);
        }
        if pieces.len() > MAX_GIT_SEGMENTS || !pieces.iter().all(|p| is_git_piece(p)) {
            return Err(BAD);
        }
        Ok(Address::Git(GitAddress {
            base: format!("https://{host}"),
            path: pieces.join("/"),
        }))
    }

    /// Like [`Address::parse`], but `http://127.0.0.1:<port>/…` and `file:///…` are fine too.
    #[cfg(feature = "testing")]
    pub fn parse_for_tests(pasted: &str) -> Result<Address> {
        let base_end = if pasted.starts_with("http://127.0.0.1:") {
            pasted["http://".len()..]
                .find('/')
                .map(|i| i + "http://".len())
        } else if pasted.starts_with("file:///") {
            Some("file://".len())
        } else {
            return Self::parse(pasted);
        };
        let (base, path) = pasted.split_at(base_end.ok_or(BAD)?);
        Ok(Address::Git(GitAddress {
            base: base.to_owned(),
            path: path.trim_matches('/').to_owned(),
        }))
    }

    /// The address that Git uses.
    pub fn clone_url(&self) -> String {
        match self {
            Address::GitHub(a) => a.repo.clone_url(),
            Address::Git(a) => a.clone_url(),
        }
    }

    /// The address to open in the browser or to send to somebody.
    pub fn web_url(&self) -> String {
        match self {
            Address::GitHub(a) => a.repo.web_url(),
            Address::Git(a) => {
                let url = a.clone_url();
                url.strip_suffix(".git").map(str::to_owned).unwrap_or(url)
            }
        }
    }

    pub fn host(&self) -> &str {
        match self {
            Address::GitHub(_) => "github.com",
            Address::Git(a) => a.host(),
        }
    }
}

const BAD: ForgeError = ForgeError::BadAddress;

fn is_github(host: &str) -> bool {
    host.eq_ignore_ascii_case("github.com") || host.eq_ignore_ascii_case("www.github.com")
}

/// `owner/repo`, and nothing more.
fn short_name(s: &str) -> Result<Address> {
    let pieces = pieces(s)?;
    // `/home/ana` is a folder of this computer.
    if pieces.len() != 2 || s.starts_with('/') {
        return Err(BAD);
    }
    github(&pieces)
}

fn github(pieces: &[String]) -> Result<Address> {
    let [owner, name, rest @ ..] = pieces else {
        return Err(BAD);
    };
    let name = match name.len().checked_sub(".git".len()) {
        Some(cut) if name.is_char_boundary(cut) && name[cut..].eq_ignore_ascii_case(".git") => {
            &name[..cut]
        }
        _ => name,
    };
    let repo = RepoName::new(owner, name).map_err(|_| BAD)?;
    let inside = match rest {
        [] => Inside::Everything,
        [mode, rest @ ..] if mode == "tree" && !rest.is_empty() => Inside::Folder(rest.to_vec()),
        [mode, rest @ ..] if mode == "blob" && rest.len() >= 2 => Inside::File(rest.to_vec()),
        // Issues, releases, settings… are not something that can be brought.
        _ => return Err(BAD),
    };
    Ok(Address::GitHub(GitHubAddress { repo, inside }))
}

/// The pieces of a path, decoded. A `/` at the end is fine; one more, or a piece that moves to another folder, is not.
fn pieces(path: &str) -> Result<Vec<String>> {
    let path = path.strip_prefix('/').unwrap_or(path);
    let path = path.strip_suffix('/').unwrap_or(path);
    if path.is_empty() {
        return Err(BAD);
    }
    let pieces = path
        .split('/')
        .map(|p| decode(p).filter(|p| names::is_segment(p)))
        .collect::<Option<Vec<_>>>()
        .ok_or(BAD)?;
    if !names::is_path(&pieces.join("/")) {
        return Err(BAD);
    }
    Ok(pieces)
}

/// `a%20b` → `a b`. `None` if it is badly written or it is not text.
fn decode(piece: &str) -> Option<String> {
    let mut bytes = piece.bytes();
    let mut out = Vec::with_capacity(piece.len());
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let high = char::from(bytes.next()?).to_digit(16)?;
            let low = char::from(bytes.next()?).to_digit(16)?;
            out.push(u8::try_from(high * 16 + low).ok()?);
        } else {
            out.push(b);
        }
    }
    String::from_utf8(out).ok()
}

/// What repositories are called at the usual sites. `-` alone marks the inner pages of GitLab, which are not repositories.
fn is_git_piece(s: &str) -> bool {
    s != "-"
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'~' | b'+' | b'-'))
}

/// A name of the internet, and not one of this computer or of the network of a house or a company.
fn is_public_host(host: &str) -> bool {
    const INNER: &[&str] = &[
        "localhost",
        "local",
        "localdomain",
        "internal",
        "intranet",
        "private",
        "corp",
        "home",
        "lan",
        "arpa",
        "test",
        "example",
        "invalid",
        "onion",
    ];
    match host.rsplit_once('.') {
        Some((name, last)) => !name.is_empty() && !last.is_empty() && !INNER.contains(&last),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn github_parts(s: &str) -> (String, Inside) {
        match Address::parse(s) {
            Ok(Address::GitHub(a)) => (a.repo.to_string(), a.inside),
            other => panic!("{s}: {other:?}"),
        }
    }

    fn list(pieces: &[&str]) -> Vec<String> {
        pieces.iter().map(|p| p.to_string()).collect()
    }

    #[test]
    fn the_ways_to_name_a_repository_of_github() {
        for s in [
            "Acme/ia-util",
            "Acme/ia-util.git",
            "https://github.com/Acme/ia-util",
            "https://github.com/Acme/ia-util/",
            "https://github.com/Acme/ia-util.git",
            "HTTPS://GitHub.com/Acme/ia-util",
            "https://www.github.com/Acme/ia-util",
            "github.com/Acme/ia-util",
            "  https://github.com/Acme/ia-util?tab=readme-ov-file#readme \n",
            "git@github.com:Acme/ia-util.git",
        ] {
            assert_eq!(
                github_parts(s),
                ("Acme/ia-util".into(), Inside::Everything),
                "{s}"
            );
            assert_eq!(
                Address::parse(s).unwrap().clone_url(),
                "https://github.com/Acme/ia-util.git"
            );
            assert_eq!(
                Address::parse(s).unwrap().web_url(),
                "https://github.com/Acme/ia-util"
            );
        }
    }

    #[test]
    fn folders_and_files_of_github() {
        assert_eq!(
            github_parts("github.com/Acme/ia-util/tree/main/skills").1,
            Inside::Folder(list(&["main", "skills"]))
        );
        assert_eq!(
            github_parts("https://github.com/a/b/tree/main").1,
            Inside::Folder(list(&["main"]))
        );
        assert_eq!(
            github_parts("https://github.com/a/b/blob/main/a%20b.md").1,
            Inside::File(list(&["main", "a b.md"]))
        );
        assert_eq!(
            github_parts("https://github.com/a/b/blob/release/v2/%C3%B1.md?plain=1#L3").1,
            Inside::File(list(&["release", "v2", "ñ.md"]))
        );
    }

    #[test]
    fn repositories_at_other_sites() {
        for (s, url, host, owner, name) in [
            (
                "https://gitlab.com/group/sub/repo.git",
                "https://gitlab.com/group/sub/repo.git",
                "gitlab.com",
                "group/sub",
                "repo",
            ),
            (
                "https://Codeberg.org/ana/lib/",
                "https://codeberg.org/ana/lib",
                "codeberg.org",
                "ana",
                "lib",
            ),
            (
                "https://git.sr.ht/~ana/lib?x=1#y",
                "https://git.sr.ht/~ana/lib",
                "git.sr.ht",
                "~ana",
                "lib",
            ),
            (
                "https://git.example.com/lib.git",
                "https://git.example.com/lib.git",
                "git.example.com",
                "",
                "lib",
            ),
        ] {
            let address = Address::parse(s).unwrap();
            assert_eq!(address.clone_url(), url);
            let Address::Git(git) = address else {
                panic!("{s}")
            };
            assert_eq!((git.host(), git.owner(), git.name()), (host, owner, name));
        }
        // Look-alike letters are not GitHub, and it shows.
        assert_eq!(
            Address::parse("https://gіthub.com/a/b").unwrap().host(),
            "xn--gthub-n2e.com"
        );
        assert_eq!(
            Address::parse("https://github.com.evil.example.org/a/b")
                .unwrap()
                .host(),
            "github.com.evil.example.org"
        );
    }

    #[test]
    fn everything_else_is_refused() {
        for bad in [
            "",
            "   ",
            "hello",
            "a/b/c",
            "/a/b",
            "../b",
            "a/..",
            "javascript:alert(1)",
            "https://github.com",
            "https://github.com/a",
            "https://github.com/a/b/issues/1",
            "https://github.com/a/b/tree",
            "https://github.com/a/b/blob/main",
            "https://github.com/a/b/tree/main/../../x",
            "https://github.com/a/b/tree/main/%2e%2e/x",
            "https://github.com/a/b/tree/main/x%2F..%2F..%2Fy",
            "https://github.com/a/b/tree/main/a%0ab",
            "https://github.com/a/b/tree/main/a%zz",
            "https://github.com/a/b/tree/main/%ff",
            "https://github.com/a//b",
            "https://github.com/a b/c",
            "http://github.com/a/b",
            "ssh://git@github.com/a/b.git",
            "git@gitlab.com:a/b.git",
            "git@github.com:a/b/c.git",
            "git://github.com/a/b.git",
            "file:///etc/passwd",
            "ftp://gitlab.com/a/b",
            "https://user:pw@github.com/a/b",
            "https://token@gitlab.com/a/b",
            "https://github.com:8443/a/b",
            "https://gitlab.com:443/a/b",
            "https://gitlab.com@evil.example.org/a/b",
            "https://gitlab.com\\@evil.example.org/a/b",
            "https://gitlab.com",
            "https://gitlab.com/",
            "https://gitlab.com/a/../b",
            "https://gitlab.com/a/b/-/tree/main",
            "https://gitlab.com/a/b;rm",
            "https://gitlab.com/a/b%20c",
            "https://gitlab.com./a/b",
            "gitlab.com/a/b",
            "https://localhost/a/b",
            "https://nas/a/b",
            "https://nas.local/a/b",
            "https://git.corp/a/b",
            "https://git.home.arpa/a/b",
            "https://127.0.0.1/a/b",
            "https://127.1/a/b",
            "https://0x7f.0.0.1/a/b",
            "https://2130706433/a/b",
            "https://192.168.1.10/a/b",
            "https://8.8.8.8/a/b",
            "https://[::1]/a/b",
            "https://[::ffff:127.0.0.1]/a/b",
            "https:///a/b",
            "https://%6cocalhost/a/b",
        ] {
            assert_eq!(Address::parse(bad), Err(ForgeError::BadAddress), "{bad}");
        }
        assert_eq!(
            Address::parse(&format!("https://gitlab.com/{}", "a/".repeat(1500))),
            Err(ForgeError::BadAddress)
        );
    }

    #[test]
    fn only_tests_can_use_this_computer() {
        let address = Address::parse_for_tests("http://127.0.0.1:8080/a/b.git").unwrap();
        assert_eq!(address.clone_url(), "http://127.0.0.1:8080/a/b.git");
        assert_eq!(
            Address::parse_for_tests("file:///tmp/x/lib")
                .unwrap()
                .clone_url(),
            "file:///tmp/x/lib"
        );
        assert_eq!(
            Address::parse("http://127.0.0.1:8080/a/b.git"),
            Err(ForgeError::BadAddress)
        );
        assert!(Address::parse_for_tests("http://example.com/a/b").is_err());
    }
}
