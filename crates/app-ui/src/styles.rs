//! All the style sheets apply to all the screens: two of them that give the same name to different things break each
//! other in silence.

use std::collections::BTreeMap;
use std::path::Path;

fn selectors(sheet: &str) -> impl Iterator<Item = &str> {
    sheet.split('}').filter_map(|rule| {
        let before = rule.rsplit_once('{')?.0;
        Some(before.rsplit(['{', ';', '/']).next()?.trim())
    })
}

fn is_name(text: &str) -> bool {
    !text.is_empty() && (text.chars()).all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// The classes that a sheet styles on their own: `.card { … }`, and not `.page .card` nor `.card, .row`.
fn own_classes(sheet: &str) -> impl Iterator<Item = &str> {
    selectors(sheet)
        .filter_map(|selector| selector.strip_prefix('.'))
        .filter(|name| is_name(name))
}

/// The ones that say how something else is: `apart` in `.menu-item.apart`.
fn added_classes(sheet: &str) -> impl Iterator<Item = &str> {
    selectors(sheet)
        .flat_map(|s| s.split([' ', ',', '>', '+', '~', ':', '(', ')', '[']))
        .filter_map(|s| s.strip_prefix('.'))
        .flat_map(|s| s.split('.').skip(1))
        .filter(|name| is_name(name))
}

fn sheets() -> Vec<(String, String)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("styles");
    let read = |entry: std::io::Result<std::fs::DirEntry>| {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        (name, std::fs::read_to_string(&path).unwrap())
    };
    std::fs::read_dir(folder).unwrap().map(read).collect()
}

#[test]
fn a_class_belongs_to_one_style_sheet() {
    let sheets = sheets();
    let mut owners: BTreeMap<String, String> = BTreeMap::new();
    let mut twice = Vec::new();
    for (name, sheet) in &sheets {
        for class in own_classes(sheet) {
            let owner = owners.entry(class.to_owned()).or_insert(name.clone());
            if owner != name {
                twice.push(format!(".{class}: {owner} and {name}"));
            }
        }
    }
    // `.danger { display: grid }` for a warning also breaks `.menu-item.danger`, that is only red.
    for (name, sheet) in &sheets {
        for class in added_classes(sheet).filter(|c| !c.starts_with("mood-")) {
            if let Some(owner) = owners.get(class).filter(|owner| *owner != name) {
                twice.push(format!(".{class}: {owner}, and added to another in {name}"));
            }
        }
    }
    assert!(owners.len() > 200, "the search found almost nothing");
    // The first one gives them their place in the page, and the second their size there.
    twice.retain(|t| !t.starts_with(".see-all:"));
    assert_eq!(twice, Vec::<String>::new());
}
