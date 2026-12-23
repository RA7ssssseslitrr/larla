//! The site where a library is kept: whether many people use it, and whether its name could be taken for another.

use app_shared::KNOWN_SITES;

pub fn is_known(site: &str) -> bool {
    KNOWN_SITES.iter().any(|s| s.eq_ignore_ascii_case(site))
}

/// Why the name of a site deserves a second look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// `g1thub.com`, `github.com.example.org`: it could be taken for this one.
    Like(&'static str),
    /// It has letters of other alphabets, that can be drawn as the usual ones.
    OtherLetters,
}

pub fn doubt(site: &str) -> Option<Doubt> {
    if is_known(site) {
        return None;
    }
    let site = site.to_ascii_lowercase();
    if !site.is_ascii() || site.split('.').any(|part| part.starts_with("xn--")) {
        return Some(Doubt::OtherLetters);
    }
    // `gitlab` in `gitlab.example.org` is a copy of that program in the house of somebody: there are many, and honest.
    let own = site.rsplit('.').nth(1).unwrap_or_default();
    KNOWN_SITES
        .iter()
        .find(|known| {
            let name = known.split('.').next().unwrap_or_default();
            site.contains(*known) || own.contains(name) || nearly(&drawn(own), &drawn(name))
        })
        .map(|known| Doubt::Like(known))
}

/// The letters as they are seen at a glance.
fn drawn(name: &str) -> String {
    name.replace("rn", "m")
        .replace("vv", "w")
        .replace(['1', 'i', '|'], "l")
        .replace('0', "o")
        .replace('-', "")
}

/// Equal but for one letter, or for two that changed places.
fn nearly(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let start = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[start..], &b[start..]);
    let end = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    match (&a[..a.len() - end], &b[..b.len() - end]) {
        ([x1, x2], [y1, y2]) => x1 == y2 && x2 == y1,
        (a, b) => a.len() <= 1 && b.len() <= 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_could_be_taken_for_another_is_noticed() {
        for site in [
            "g1thub.com",
            "glthub.com",
            "githud.com",
            "gihtub.com",
            "git-hub.com",
            "github.co",
            "github-login.com",
            "github.com.example.org",
            "www-github.com",
        ] {
            assert_eq!(doubt(site), Some(Doubt::Like("github.com")), "{site}");
        }
        assert_eq!(doubt("gitiab.com"), Some(Doubt::Like("gitlab.com")));
        assert_eq!(doubt("xn--gthub-n4a.com"), Some(Doubt::OtherLetters));
        assert_eq!(doubt("gıthub.com"), Some(Doubt::OtherLetters));
    }

    #[test]
    fn an_honest_name_is_left_alone() {
        for site in [
            "github.com",
            "GitHub.com",
            "codeberg.org",
            "gitlab.example.org",
            "git.example.org",
            "sr.ht",
            "example.com",
            "localhost",
            "",
        ] {
            assert_eq!(doubt(site), None, "{site}");
        }
        assert!(is_known("GitLab.com") && !is_known("gitlab.example.org"));
    }
}
