//! What a person pastes to open a library: the address alone, without `https://`, with what the browser adds after it, or
//! the whole message in which somebody sent it.

use app_shared::{LibraryInfo, PROJECT_URL};

/// The address of a library, written clean again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub url: String,
    /// `github.com`, or another site where people keep them.
    pub site: String,
    pub owner: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    Empty,
    Library(Place),
    /// The page of somebody: it lacks which one of their libraries.
    Person(String),
    Nothing,
}

/// The longest address that the program accepts.
const LONGEST: usize = 2_000;

/// Looks for an address in what was pasted.
pub fn read(text: &str) -> Link {
    let text = text.trim();
    if text.is_empty() {
        return Link::Empty;
    }
    // `ana/recetas`, as some people write it. Inside a message, «and/or» is not a library.
    let alone = !text.contains(char::is_whitespace);
    let found: Vec<Link> = text
        .split(|c: char| c.is_whitespace() || "<>\"«»“”「」()[]。、，：".contains(c))
        .map(|word| word.trim_matches(|c: char| ".,;:!?*'`".contains(c)))
        .filter(|word| !word.is_empty() && word.len() <= LONGEST)
        .filter_map(|word| address(word, alone))
        .collect();
    // A message that explains how to begin also says where the program is.
    let program =
        |link: &Link| matches!(link, Link::Library(p) if p.url.eq_ignore_ascii_case(PROJECT_URL));
    let places = || found.iter().filter(|l| matches!(l, Link::Library(_)));
    places()
        .find(|l| !program(l))
        .or_else(|| places().next())
        .or(found.first())
        .cloned()
        .unwrap_or(Link::Nothing)
}

fn address(word: &str, alone: bool) -> Option<Link> {
    if let Some(rest) = word.strip_prefix("git@github.com:") {
        return github(rest);
    }
    let (scheme, rest) = match word.split_once("://") {
        Some((scheme, rest)) => (Some(scheme), rest),
        None => (None, word),
    };
    if scheme.is_some_and(|s| {
        !["https", "http"]
            .iter()
            .any(|ok| s.eq_ignore_ascii_case(ok))
    }) {
        return None;
    }
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let (site, path) = rest.split_once('/').unwrap_or((rest, ""));
    let site = site.to_ascii_lowercase();
    let site = site.strip_prefix("www.").unwrap_or(&site);
    if site == "github.com" {
        return github(path);
    }
    if !is_site(site) {
        let short = alone && scheme.is_none() && path.split('/').count() == 1;
        return short
            .then(|| github(rest))
            .flatten()
            .filter(|l| matches!(l, Link::Library(_)));
    }
    let pieces: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    let (name, owners) = pieces.split_last()?;
    let name = name.strip_suffix(".git").unwrap_or(name);
    let owner = owners.last()?;
    pieces.iter().all(|p| is_name(p)).then(|| {
        Link::Library(Place {
            url: format!("https://{site}/{}/{name}", owners.join("/")),
            site: site.to_owned(),
            owner: (*owner).to_owned(),
            name: name.to_owned(),
        })
    })
}

/// `owner/name` and whatever the page that was open adds: any page of a library leads to it.
fn github(path: &str) -> Option<Link> {
    let mut pieces = path.split('/').filter(|p| !p.is_empty());
    let owner = pieces.next().filter(|p| is_name(p) && !p.contains('.'))?;
    let Some(name) = pieces.next() else {
        return Some(Link::Person(owner.to_owned()));
    };
    let name = name.strip_suffix(".git").unwrap_or(name);
    (is_name(name) && name != "." && name != "..").then(|| {
        Link::Library(Place {
            url: format!("https://github.com/{owner}/{name}"),
            site: "github.com".to_owned(),
            owner: owner.to_owned(),
            name: name.to_owned(),
        })
    })
}

fn is_name(piece: &str) -> bool {
    !piece.is_empty()
        && piece
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

/// `gitlab.com`. The program checks it again before going there.
fn is_site(site: &str) -> bool {
    let mut parts = site.rsplit('.');
    let end = parts.next().unwrap_or_default();
    end.len() >= 2
        && end.bytes().all(|b| b.is_ascii_alphabetic())
        && parts.clone().next().is_some()
        && parts.all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
}

/// The library of this computer that is a copy of that one.
pub fn already_here<'a>(place: &Place, libraries: &'a [LibraryInfo]) -> Option<&'a LibraryInfo> {
    libraries.iter().find(|l| {
        l.remote
            .as_ref()
            .is_some_and(|r| r.url.eq_ignore_ascii_case(&place.url))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> Option<String> {
        match read(text) {
            Link::Library(place) => Some(place.url),
            _ => None,
        }
    }

    #[test]
    fn a_library_is_found_however_it_was_pasted() {
        for text in [
            "https://github.com/panaderia-sol/ventas",
            "  https://github.com/panaderia-sol/ventas/ \n",
            "http://github.com/panaderia-sol/ventas",
            "github.com/panaderia-sol/ventas",
            "www.github.com/panaderia-sol/ventas",
            "HTTPS://GitHub.com/panaderia-sol/ventas",
            "https://github.com/panaderia-sol/ventas.git",
            "git@github.com:panaderia-sol/ventas.git",
            "https://github.com/panaderia-sol/ventas/tree/main",
            "https://github.com/panaderia-sol/ventas/blob/main/README.md?plain=1#L3",
            "https://github.com/panaderia-sol/ventas?tab=readme-ov-file",
            "<https://github.com/panaderia-sol/ventas>",
            "(https://github.com/panaderia-sol/ventas).",
            "panaderia-sol/ventas",
            "Hola, es esta: https://github.com/panaderia-sol/ventas, ¿la ves?",
            "これです。https://github.com/panaderia-sol/ventas 、見てください",
        ] {
            assert_eq!(
                url(text).as_deref(),
                Some("https://github.com/panaderia-sol/ventas"),
                "{text}"
            );
        }
    }

    #[test]
    fn a_whole_message_gives_the_library_and_not_the_program() {
        let message = format!(
            "1. Instala el programa: {PROJECT_URL}\n2. Pega esto:\nhttps://github.com/ana/recetas\n"
        );
        assert_eq!(
            url(&message).as_deref(),
            Some("https://github.com/ana/recetas")
        );
        assert_eq!(url(PROJECT_URL).as_deref(), Some(PROJECT_URL));
    }

    #[test]
    fn other_sites_need_the_whole_address() {
        let Link::Library(place) = read("gitlab.com/equipos/ventas/textos.git") else {
            panic!("not a library")
        };
        assert_eq!(
            (
                place.url.as_str(),
                place.owner.as_str(),
                place.name.as_str()
            ),
            (
                "https://gitlab.com/equipos/ventas/textos",
                "ventas",
                "textos"
            )
        );
    }

    #[test]
    fn what_is_not_a_library_is_told_apart() {
        assert_eq!(read("  \n"), Link::Empty);
        assert_eq!(read("https://github.com/ana"), Link::Person("ana".into()));
        for text in [
            "hola",
            "ventas",
            "no sé cuál es",
            "esto y/o aquello",
            "https://",
            "https://example.com",
            "https://ana:clave@example.com/a/b",
            "ssh://github.com/a/b",
            "file:///home/ana/x",
            "https://127.0.0.1/a/b",
            "C:\\Users\\ana",
            "/home/ana",
        ] {
            assert_eq!(read(text), Link::Nothing, "{text}");
        }
    }
}
