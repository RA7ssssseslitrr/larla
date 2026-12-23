//! What is only in the folder of a library: files that the program cannot use, so they are in none of its versions.
//! Nobody else has them, and they go away with the folder.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::disk;
use crate::git::is_library_folder;
use crate::library::Problem;
use crate::raw::RawFiles;
use crate::repair::ASIDE;

/// The files and folders that a look at the folder left out, and the ones that somebody put next to those of the
/// library, where the program does not look. Not the hidden ones, nor the damaged versions that the program put aside.
pub(crate) fn paths<'a>(
    dir: &Path,
    problems: impl IntoIterator<Item = &'a Problem>,
) -> BTreeSet<String> {
    let left_out = problems
        .into_iter()
        .filter(|p| p.reason != "not_written")
        .map(|p| p.path.clone());
    let next_to_it = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| {
            let is_ours = name == "library.yaml" || is_library_folder(name);
            !is_ours && !name.starts_with('.') && !name.starts_with(ASIDE)
        });
    left_out.chain(next_to_it).collect()
}

/// Adds to the copy of a library what is only in its folder, up to `most` bytes with the rest. Returns how many stay out:
/// links, folders, and what cannot be read or does not fit.
pub fn add_apart(dir: &Path, raw: &mut RawFiles, most: u64) -> u32 {
    let looked = match disk::scan(dir, |_| true) {
        Ok(scan) => scan.problems,
        Err(_) => vec![Problem::new("", "unreadable")],
    };
    // The rest of what `raw` left out is of the versions.
    let not_read = |p: &&Problem| matches!(p.reason, "not_text" | "unreadable");
    let apart = paths(
        dir,
        looked.iter().chain(raw.left_out.iter().filter(not_read)),
    );
    let used: u64 = raw.files.values().map(|f| f.len() as u64).sum();
    let mut left = most.saturating_sub(used);
    let mut stay_out = 0;
    for path in apart {
        let Some(bytes) = disk::read_file(dir, &path, left) else {
            stay_out += 1;
            continue;
        };
        if raw.files.values().any(|f| *f == bytes) {
            continue;
        }
        // The copy can have an older text with that name.
        let names = (2..1_000).map(|n| disk::beside_name(&path, n));
        let mut names = [path.clone()].into_iter().chain(names);
        match names.find(|name| !raw.files.contains_key(name)) {
            Some(name) => {
                left = left.saturating_sub(bytes.len() as u64);
                raw.files.insert(name, bytes);
            }
            None => stay_out += 1,
        }
    }
    stay_out
}
