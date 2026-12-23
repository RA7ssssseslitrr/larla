//! `library.yaml` and `collections/<slug>.yaml`.

use serde::{Deserialize, Serialize};

use crate::file::{MAX_FILE, MAX_FRONT_MATTER, from_yaml, to_yaml};
use crate::place::{is_slug, item_path};

/// The version of the format of the folders that this program writes.
pub const FORMAT: u32 = 1;

/// The longest name and description that are kept, in characters.
pub const MAX_NAME: usize = 100;
pub const MAX_DESCRIPTION: usize = 500;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    /// Random identifier, so that two copies of the same library know each other.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// `#rrggbb`.
    #[serde(default)]
    pub color: String,
}

/// A list of items of the same library, in the order the person chose.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionFile {
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// `prompts/meeting-minutes`. What no longer exists is ignored when read.
    #[serde(default)]
    pub items: Vec<String>,
}

impl Manifest {
    /// Reads a manifest that anybody may have written. The identifier names a folder in the disk, so it has to be a
    /// slug. A colour that is not `#rrggbb` is left empty, and the name and the description are left in one line.
    ///
    /// A library with a newer format is read as well as possible: ask [`Manifest::is_newer`] before writing in it.
    pub fn read(yaml: &str) -> Result<Self, String> {
        if yaml.len() > MAX_FRONT_MATTER {
            return Err("the file is too big".into());
        }
        let mut manifest: Manifest = from_yaml(yaml)?;
        if manifest.format == 0 {
            return Err("the format is not valid".into());
        }
        if !is_slug(&manifest.id) {
            return Err("the identifier is not valid".into());
        }
        manifest.name = one_line(&manifest.name, MAX_NAME);
        if manifest.name.is_empty() {
            return Err("the library has no name".into());
        }
        manifest.description = one_line(&manifest.description, MAX_DESCRIPTION);
        if !is_color(&manifest.color) {
            manifest.color.clear();
        }
        Ok(manifest)
    }

    pub fn write(&self) -> String {
        to_yaml(self)
    }

    /// It was written by a newer version of the program: writing in it could lose something.
    pub fn is_newer(&self) -> bool {
        self.format > FORMAT
    }
}

impl CollectionFile {
    /// Reads a collection. What is not the place of an item, or is repeated, is left out.
    pub fn read(yaml: &str) -> Result<Self, String> {
        if yaml.len() > MAX_FILE {
            return Err("the file is too big".into());
        }
        let mut collection: CollectionFile = from_yaml(yaml)?;
        collection.name = one_line(&collection.name, MAX_NAME);
        if collection.name.is_empty() {
            return Err("the collection has no name".into());
        }
        collection.description = one_line(&collection.description, MAX_DESCRIPTION);
        let mut seen = std::collections::HashSet::new();
        collection
            .items
            .retain(|item| item_path(item).is_some() && seen.insert(item.clone()));
        Ok(collection)
    }

    pub fn write(&self) -> String {
        to_yaml(self)
    }
}

/// `#2f6f5e`: the colour ends up in the styles of the interface, so nothing else can go through.
pub fn is_color(color: &str) -> bool {
    color
        .strip_prefix('#')
        .is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// One line without hidden letters: these texts are shown in lists and titles, where a trick would pass for the program.
fn one_line(text: &str, max: usize) -> String {
    let visible = crate::safety::hidden::remove(text);
    let line = visible
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|w| !w.is_empty());
    let line = line.collect::<Vec<_>>().join(" ");
    line.chars()
        .take(max)
        .collect::<String>()
        .trim_end()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> Manifest {
        Manifest {
            format: FORMAT,
            id: "3f9a2c71b0de".into(),
            name: "Marketing: «plantillas» #1".into(),
            description: "Para el equipo".into(),
            color: "#2f6f5e".into(),
        }
    }

    #[test]
    fn a_manifest_goes_and_comes_back() {
        let written = manifest().write();
        assert!(
            written.starts_with("format: 1\nid: 3f9a2c71b0de\n"),
            "{written}"
        );
        assert_eq!(Manifest::read(&written), Ok(manifest()));
        // An identifier made only of digits is still a text.
        let digits = Manifest {
            id: "0123456789".into(),
            name: "yes".into(),
            ..manifest()
        };
        assert_eq!(Manifest::read(&digits.write()), Ok(digits));
    }

    #[test]
    fn only_format_id_and_name_are_needed() {
        let read = Manifest::read("format: 1\nid: a\nname: B\ncolor:\nsomething: new\n").unwrap();
        assert_eq!((read.description.as_str(), read.color.as_str()), ("", ""));
        assert!(Manifest::read("format: 1\nname: B").is_err());
        assert!(Manifest::read("format: 1\nid: a").is_err());
        assert!(Manifest::read("format: 1\nid: a\nname: '  '").is_err());
        assert!(Manifest::read("format: 0\nid: a\nname: B").is_err());
        assert!(Manifest::read("format: -1\nid: a\nname: B").is_err());
        assert!(Manifest::read("").is_err());
    }

    #[test]
    fn a_newer_format_is_read_and_can_be_told() {
        let newer = Manifest::read("format: 2\nid: a\nname: B").unwrap();
        assert!(newer.is_newer() && !manifest().is_newer());
    }

    #[test]
    fn an_identifier_cannot_name_another_folder() {
        for id in [
            "../../x", "..", "/etc", "a/b", "a\\b", "C:", ".git", "con", "", "a b", "A", "~",
        ] {
            let yaml = Manifest {
                id: id.into(),
                ..manifest()
            }
            .write();
            assert!(Manifest::read(&yaml).is_err(), "{id:?}");
        }
    }

    #[test]
    fn a_colour_cannot_carry_styles() {
        for color in [
            "red",
            "#fff",
            "#2f6f5e;background:url(https://x)",
            "#2f6f5g",
            "2f6f5e",
        ] {
            let yaml = Manifest {
                color: color.into(),
                ..manifest()
            }
            .write();
            assert_eq!(Manifest::read(&yaml).unwrap().color, "", "{color}");
        }
        assert!(is_color("#2F6f5e") && !is_color("#２f6f5e"));
    }

    #[test]
    fn names_are_one_short_line() {
        let long = Manifest {
            name: format!("  a\n\tb\u{0}{}", "x".repeat(500)),
            ..manifest()
        };
        let read = Manifest::read(&long.write()).unwrap();
        assert!(
            read.name.starts_with("a b") && read.name.chars().count() == MAX_NAME,
            "{}",
            read.name
        );
        let tricky = Manifest {
            name: "Com\u{200b}mun\u{202e}ity".into(),
            ..manifest()
        };
        assert_eq!(Manifest::read(&tricky.write()).unwrap().name, "Community");
    }

    #[test]
    fn a_file_that_grows_is_refused() {
        let bomb = "format: 1\nid: a\nname: &a [x,x,x,x]\nb: &b [*a,*a,*a,*a]\nc: [*b,*b,*b,*b]\n";
        assert!(Manifest::read(bomb).is_err());
        assert!(
            Manifest::read(&format!(
                "format: 1\nid: a\nname: {}",
                "x".repeat(MAX_FRONT_MATTER)
            ))
            .is_err()
        );
    }

    #[test]
    fn a_collection_keeps_its_order_and_drops_what_is_not_an_item() {
        let yaml = "name: For Monday\nitems:\n  - skills/b\n  - prompts/a\n  - ../../etc/passwd\n  - prompts/a\n  - nothing/a\n  - prompts/a.en.md\n";
        let read = CollectionFile::read(yaml).unwrap();
        assert_eq!(read.items, ["skills/b", "prompts/a"]);
        assert_eq!(CollectionFile::read(&read.write()), Ok(read));
        let empty = CollectionFile::read("name: x\nitems:\n").unwrap();
        assert!(empty.items.is_empty() && empty.description.is_empty());
        assert_eq!(CollectionFile::read(&empty.write()), Ok(empty));
        assert!(CollectionFile::read("items: []").is_err());
    }
}
