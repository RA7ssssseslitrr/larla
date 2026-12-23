//! Who writes in a library goes one at a time, also when they are different programs.

use std::fs::File;
use std::path::Path;

use crate::error::Result;

/// Waits until nobody writes in the library with these versions. The rest wait while the answer exists.
pub(crate) fn wait(git_folder: &Path) -> Result<File> {
    let path = git_folder.join("library.lock");
    let mut tries = 0;
    loop {
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)?;
        file.lock()?;
        tries += 1;
        // Some disks do not say twice the same of a file, so it does not ask for ever.
        if tries == 5 || is_still_there(&file, &path) {
            return Ok(file);
        }
    }
}

/// Whether an open file is the one that has that name now: a repair puts other versions in the place of those, and a
/// library can go to the trash.
#[cfg(unix)]
fn is_still_there(file: &File, path: &Path) -> bool {
    use std::fs;
    use std::os::unix::fs::MetadataExt;
    let which = |m: fs::Metadata| (m.dev(), m.ino());
    let there = fs::metadata(path).map(which);
    there.is_ok_and(|there| file.metadata().is_ok_and(|m| which(m) == there))
}

/// Windows does not move a folder where a file is open.
#[cfg(not(unix))]
fn is_still_there(_: &File, _: &Path) -> bool {
    true
}
