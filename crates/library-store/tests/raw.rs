//! Taking the files of a library as they are.

use std::fs;

use library_core::manifest::Manifest;
use library_core::{ItemKind, ItemPath};
use library_store::{Library, Reason, Writer, raw_files};

const MOST: u64 = 10_000_000;

fn library(dir: &std::path::Path) -> Library {
    let manifest = Manifest {
        format: 1,
        id: "abc".into(),
        name: "Mine".into(),
        description: String::new(),
        color: String::new(),
    };
    Library::create(dir, &manifest, &Writer::local("Ana")).unwrap()
}

/// Longer than what the program would write, and in another order.
const ODD: &str =
    "---\r\ntitle:   \"One\"\r\ntype: prompt\r\ntags: [a,a]\r\n---\r\nText\r\n\r\n\r\n";

#[test]
fn a_file_goes_in_and_out_byte_by_byte() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("l");
    let library = library(&home);
    let broken = "---\ntitle: \"not closed\n---\n";
    library
        .edit(&Writer::local("Ana"), Reason::Imported, |d| {
            d.put_raw("prompts/one.en.md", ODD.as_bytes())?;
            d.put_raw("prompts/broken.en.md", broken.as_bytes())?;
            assert!(d.put_raw("../out.md", b"x").is_err());
            assert!(d.put_raw("prompts/two.en.md", b"\xff").is_err());
            assert_eq!(d.raw()?.len(), 3);
            Ok(())
        })
        .unwrap();
    library
        .leave_file("skills/s/data.csv", b"\xff\xfe")
        .unwrap();
    let one = ItemPath {
        kind: ItemKind::Prompt,
        slug: "one".into(),
    };
    assert!(library.read(None).unwrap().items.contains_key(&one));
    let raw = raw_files(&home, MOST).unwrap();
    assert!(!raw.damaged);
    assert_eq!(raw.files["prompts/one.en.md"], ODD.as_bytes());
    assert_eq!(raw.files["prompts/broken.en.md"], broken.as_bytes());
    assert_eq!(raw.files["skills/s/data.csv"], b"\xff\xfe");
    assert!(raw_files(&home, 20).is_err(), "there is a limit");
}

#[test]
fn a_damaged_library_gives_the_files_of_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("l");
    library(&home);
    fs::create_dir_all(home.join("prompts")).unwrap();
    fs::write(home.join("prompts/one.en.md"), ODD).unwrap();
    fs::write(home.join("prompts/big.en.md"), vec![b'x'; 2_000_000]).unwrap();
    #[cfg(unix)]
    {
        fs::write(dir.path().join("secret.md"), "secret").unwrap();
        std::os::unix::fs::symlink(dir.path().join("secret.md"), home.join("prompts/s.en.md"))
            .unwrap();
    }
    fs::remove_dir_all(home.join(".git/objects")).unwrap();
    let raw = raw_files(&home, MOST).unwrap();
    assert!(raw.damaged);
    let names: Vec<&str> = raw.files.keys().map(String::as_str).collect();
    assert_eq!(names, ["library.yaml", "prompts/one.en.md"]);
    assert!(raw.left_out.iter().any(|p| p.reason == "too_big"));
    assert!(raw_files(&dir.path().join("none"), MOST).is_err());
}

#[test]
fn an_older_text_never_goes_in_the_place_of_the_one_of_today_without_a_word() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("l");
    let library = library(&home);
    library
        .edit(&Writer::local("Ana"), Reason::Imported, |d| {
            d.put_raw("prompts/old.en.md", ODD.as_bytes())?;
            d.put_raw("prompts/broken.en.md", ODD.as_bytes())?;
            d.put_raw("prompts/big.en.md", ODD.as_bytes())
        })
        .unwrap();
    // Saved with an old editor, in the letters of Windows.
    let today = b"---\ntype: prompt\ntitle: One\n---\n\ncaf\xe9, a week of work\n";
    fs::write(home.join("prompts/old.en.md"), today).unwrap();
    let broken = "---\ntype: prompt\ntitle: One: two\n---\n\na week of work\n";
    fs::write(home.join("prompts/broken.en.md"), broken).unwrap();
    fs::write(home.join("prompts/big.en.md"), "x".repeat(2_000_000)).unwrap();
    let raw = raw_files(&home, MOST).unwrap();
    assert_eq!(raw.files["prompts/old.en.md"], today);
    assert_eq!(raw.files["prompts/broken.en.md"], broken.as_bytes());
    assert_eq!(raw.files["prompts/big.en.md"], ODD.as_bytes());
    // The library goes on showing the last good ones.
    let shown: Vec<&str> = raw.shown.keys().map(String::as_str).collect();
    assert_eq!(shown, ["prompts/broken.en.md", "prompts/old.en.md"]);
    assert!(raw.shown.values().all(|good| good == ODD.as_bytes()));
    let told: Vec<_> = raw.left_out.iter().map(|p| (&*p.path, p.reason)).collect();
    assert_eq!(told, [("prompts/big.en.md", "too_big")]);
}
