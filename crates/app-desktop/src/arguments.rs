//! What the program was started for.

use std::ffi::OsStr;

/// Opens the quick window of the program that is already running. Under Wayland no program can take a shortcut for
/// itself: the person ties this one to a key in the settings of their desktop.
pub const QUICK: &str = "--quick";
/// How the system starts it when the person signs in: without a window, if they chose to keep it ready.
pub const BACKGROUND: &str = "--background";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Attends an AI by the standard input and output.
    Connector,
    Help,
    Version,
    Windows {
        background: bool,
        quick: bool,
    },
}

pub fn help(program: &str) -> String {
    format!(
        "Usage: {program} [option]

Without an option it opens the window, or brings forward the one that is open.

  --quick        open the small window to search and copy, or close it
  --background   start without a window, if you chose to keep the program ready
  mcp            answer an AI program that started this one; for that program, not for you
  -V, --version  say the version
  -h, --help     say this"
    )
}

/// `arguments` without the name of the program. The unknown ones are for the system (GTK, macOS): they are left alone.
pub fn understand<A: AsRef<OsStr>>(arguments: &[A]) -> Mode {
    let has = |name: &str| arguments.iter().any(|a| a.as_ref() == name);
    // Only in the first place: a file called «mcp» is not an order.
    if arguments
        .first()
        .is_some_and(|a| a.as_ref() == app_service::CONNECTOR_ARGUMENT)
    {
        Mode::Connector
    } else if has("--help") || has("-h") {
        Mode::Help
    } else if has("--version") || has("-V") {
        Mode::Version
    } else {
        Mode::Windows {
            background: has(BACKGROUND),
            quick: has(QUICK),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_way_of_starting() {
        let windows = |background, quick| Mode::Windows { background, quick };
        for (arguments, expected) in [
            (&[][..], windows(false, false)),
            (&["mcp"], Mode::Connector),
            (&["mcp", "--version"], Mode::Connector),
            (&["mcp", "--help"], Mode::Connector),
            (&["--version"], Mode::Version),
            (&["-V"], Mode::Version),
            (&["--help"], Mode::Help),
            (&["-h", "--quick"], Mode::Help),
            (&["--background"], windows(true, false)),
            (&["--quick"], windows(false, true)),
            (&["notes", "mcp"], windows(false, false)),
            (&["--gtk-debug=all", "-psn_0_1"], windows(false, false)),
        ] {
            assert_eq!(understand(arguments), expected, "{arguments:?}");
        }
    }

    #[test]
    fn the_help_says_every_way_of_starting() {
        let help = help("x");
        for way in [QUICK, BACKGROUND, app_service::CONNECTOR_ARGUMENT] {
            assert!(help.contains(&format!("\n  {way} ")), "{way}");
        }
    }
}
