//! Puts inside the program the part of the community library that is ready to be handed out, as a ZIP.

use std::collections::BTreeMap;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::{env, fs};

use library_core::checks::SupportFiles;
use library_core::place::{self, Place};
use library_core::{ItemPath, ItemText, checks, file};
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;

fn walk(folder: &Path, root: &Path, files: &mut BTreeMap<String, String>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            walk(&path, root, files);
            continue;
        }
        let name = path
            .strip_prefix(root)
            .unwrap()
            .to_str()
            .unwrap()
            .replace('\\', "/");
        if place::understand(&name).is_some() {
            // Windows may have changed the line endings when it brought the code.
            files.insert(
                name,
                fs::read_to_string(&path).unwrap().replace("\r\n", "\n"),
            );
        }
    }
}

fn main() {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../library");
    println!("cargo::rerun-if-changed={}", root.display());
    println!("cargo::rerun-if-changed=build.rs");
    let mut files = BTreeMap::new();
    walk(&root, &root, &mut files);

    let mut items: BTreeMap<ItemPath, Vec<(String, ItemText)>> = BTreeMap::new();
    let mut support: BTreeMap<ItemPath, SupportFiles> = BTreeMap::new();
    for (name, content) in &files {
        match place::understand(name) {
            Some(Place::Text { path, lang }) => {
                let text = file::read(content, lang).unwrap_or_else(|e| panic!("{name}: {e}"));
                items.entry(path).or_default().push((name.clone(), text));
            }
            Some(Place::Support { path, file }) => {
                let of_it = support.entry(path).or_default();
                of_it.insert(file, content.clone());
            }
            _ => {}
        }
    }
    // The files of the texts that are ready, by their item.
    let mut ready: BTreeMap<ItemPath, Vec<String>> = BTreeMap::new();
    for (path, texts) in items {
        let (names, texts): (Vec<String>, Vec<ItemText>) = texts.into_iter().unzip();
        let langs = checks::ready_langs(&texts, support.entry(path.clone()).or_default());
        for (name, text) in names.into_iter().zip(&texts) {
            if langs.contains(&text.lang) {
                ready.entry(path.clone()).or_default().push(name);
            }
        }
    }
    files.retain(|name, _| match place::understand(name) {
        Some(Place::Text { path, .. }) => ready.get(&path).is_some_and(|r| r.contains(name)),
        Some(Place::Support { path, .. }) => ready.contains_key(&path),
        _ => true,
    });

    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    // The same library gives the same bytes, whenever and wherever it is built.
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default())
        .unix_permissions(0o644);
    let mut hash = Sha256::new();
    for (name, content) in &files {
        zip.start_file(name.as_str(), options).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
        hash.update(format!("{name}\n{}\n", content.len()));
        hash.update(content);
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(
        out.join("community.zip"),
        zip.finish().unwrap().into_inner(),
    )
    .unwrap();
    let hash: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    println!("cargo::rustc-env=COMMUNITY_CONTENT={hash}");
}
