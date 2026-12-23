use std::path::Path;
use std::{env, fs, io};

const NO_LICENSES: &str = "The licenses of what this program carries inside were not gathered when it was built, so it \
is not for handing out.\nWrite them with `.github/scripts/licenses.sh crates/app-desktop/THIRD-PARTY-LICENSES.txt` and \
build it again.\n";

/// What an interface with the demo or the bridge of the developers has inside.
const FOR_TRYING: &str = include_str!("../app-ui/src/transport/mark.txt");

/// Whether that interface is for trying things: the demo invents its answers, and the bridge takes orders from an address.
fn is_for_trying(dist: &Path) -> io::Result<bool> {
    let mark = FOR_TRYING.trim().as_bytes();
    for file in fs::read_dir(dist)? {
        let path = file?.path();
        if path.extension().is_some_and(|e| e == "wasm")
            && fs::read(&path)?.windows(mark.len()).any(|w| w == mark)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn main() {
    let dist = Path::new("../app-ui/dist");
    let page = &dist.join("index.html");
    let is_release = env::var("PROFILE").as_deref() == Ok("release");
    if is_release {
        // Another interface can come between two builds.
        println!("cargo::rerun-if-changed={}", dist.display());
        let problem = match is_for_trying(dist) {
            Ok(false) => None,
            Ok(true) => Some("the interface has the demo or the bridge inside, and it is not for handing out: run `trunk build --release` in crates/app-ui".to_owned()),
            // That there is none is said below.
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => Some(format!("cannot read {}: {e}", dist.display())),
        };
        if let Some(problem) = problem {
            println!("cargo::error={problem}");
            return;
        }
    }
    if !page.exists() {
        if is_release {
            println!(
                "cargo::error=the interface is not built: run `trunk build --release` in crates/app-ui"
            );
            return;
        }
        // Checking or testing the whole workspace should not need Trunk.
        let written = fs::create_dir_all("../app-ui/dist")
            .and_then(|()| fs::write(page, "<!doctype html><title>Not built</title><p>Run <code>trunk build</code> in crates/app-ui."));
        if let Err(e) = written {
            println!("cargo::error=cannot write {}: {e}", page.display());
            return;
        }
    }
    // The licenses of what the program carries go inside the installer. Gathering them needs another tool, so a program
    // that nobody is going to hand out can be built without them.
    let licenses = Path::new("THIRD-PARTY-LICENSES.txt");
    if !licenses.exists()
        && let Err(e) = fs::write(licenses, NO_LICENSES)
    {
        println!("cargo::error=cannot write {}: {e}", licenses.display());
        return;
    }
    // Once the commands are named here, a window can only call the ones of its capability.
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(&["order"]));
    if let Err(e) = tauri_build::try_build(attributes) {
        println!("cargo::error={e:#}");
    }
}
