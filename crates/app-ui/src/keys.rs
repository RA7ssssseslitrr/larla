//! Shortcuts written as Tauri accelerators (`CmdOrCtrl+Shift+K`): reading them, showing them and knowing when they are
//! pressed.

/// A shortcut, already understood.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shortcut {
    /// `Cmd` on a Mac, `Ctrl` everywhere else.
    pub main: bool,
    /// `Ctrl` also on a Mac.
    pub control: bool,
    pub alt: bool,
    pub shift: bool,
    /// As the browser names it, in lower case: `k`, `enter`, ` `.
    pub key: String,
}

/// The keys held down in an event of the keyboard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub ctrl: bool,
    pub meta: bool,
    pub alt: bool,
    pub shift: bool,
}

/// Names of the accelerators that the browser calls something else.
const NAMES: &[(&str, &str)] = &[
    ("space", " "),
    ("esc", "escape"),
    ("return", "enter"),
    ("up", "arrowup"),
    ("down", "arrowdown"),
    ("left", "arrowleft"),
    ("right", "arrowright"),
    ("plus", "+"),
    ("comma", ","),
    ("period", "."),
    ("slash", "/"),
];

impl Shortcut {
    /// `None`: it is empty (turned off) or it has no key.
    pub fn parse(text: &str) -> Option<Shortcut> {
        let mut out = Shortcut::default();
        for part in text.split('+').map(|p| p.trim().to_lowercase()) {
            match part.as_str() {
                "" => return None,
                "cmdorctrl" | "commandorcontrol" | "cmdorcontrol" | "commandorctrl" => {
                    out.main = true
                }
                "cmd" | "command" | "super" | "meta" => out.main = true,
                "ctrl" | "control" => out.control = true,
                "alt" | "option" => out.alt = true,
                "shift" => out.shift = true,
                key if out.key.is_empty() => {
                    let known = NAMES
                        .iter()
                        .find(|(name, _)| *name == key)
                        .map(|(_, browser)| *browser);
                    out.key = known.unwrap_or(key).to_owned();
                }
                _ => return None,
            }
        }
        (!out.key.is_empty()).then_some(out)
    }

    /// `key` is what the browser says (`KeyboardEvent.key`).
    pub fn pressed(&self, key: &str, held: Held, mac: bool) -> bool {
        let (main, control) = if mac {
            (held.meta, held.ctrl)
        } else {
            (held.ctrl, held.ctrl)
        };
        let modifiers = if mac {
            main == self.main && control == self.control
        } else {
            control == (self.main || self.control) && !held.meta
        };
        modifiers
            && held.alt == self.alt
            && held.shift == self.shift
            && key.to_lowercase() == self.key
    }

    /// The keys, one by one, as they are written on the keyboard of the person.
    pub fn caps(&self, mac: bool) -> Vec<String> {
        let mut out = Vec::new();
        let mut add = |on: bool, on_mac: &str, elsewhere: &str| {
            if on {
                out.push(if mac { on_mac } else { elsewhere }.to_owned());
            }
        };
        add(self.control || (self.main && !mac), "⌃", "Ctrl");
        add(self.alt, "⌥", "Alt");
        add(self.shift, "⇧", &crate::i18n::t("settings.key_shift"));
        add(self.main && mac, "⌘", "");
        out.push(match self.key.as_str() {
            " " => crate::i18n::t("common.key_space"),
            "enter" => "↵".into(),
            "escape" => "Esc".into(),
            "arrowup" => "↑".into(),
            "arrowdown" => "↓".into(),
            "arrowleft" => "←".into(),
            "arrowright" => "→".into(),
            key => {
                let mut letters = key.chars();
                letters
                    .next()
                    .map(|first| first.to_uppercase().chain(letters).collect())
                    .unwrap_or_default()
            }
        });
        out
    }
}

/// `Ctrl + Alt + P`, as it is written on the keyboard of the person. Empty: there are none.
pub fn said(keys: &str, mac: bool) -> String {
    Shortcut::parse(keys).map_or_else(|| keys.to_owned(), |s| s.caps(mac).join(" + "))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CTRL: Held = Held {
        ctrl: true,
        meta: false,
        alt: false,
        shift: false,
    };
    const CMD: Held = Held {
        ctrl: false,
        meta: true,
        alt: false,
        shift: false,
    };

    #[test]
    fn reads_the_default_shortcuts() {
        let all = app_shared::Shortcuts::default();
        for text in [all.quick_window, all.search, all.new_item, all.copy] {
            assert!(Shortcut::parse(&text).is_some(), "{text}");
        }
    }

    #[test]
    fn what_is_not_a_shortcut_is_nothing() {
        for text in ["", " ", "+", "Ctrl+", "Ctrl", "A+B", "Shift+Alt", "++"] {
            assert_eq!(Shortcut::parse(text), None, "{text}");
        }
    }

    #[test]
    fn main_key_is_cmd_on_a_mac_and_ctrl_elsewhere() {
        let search = Shortcut::parse("CmdOrCtrl+K").unwrap();
        assert!(search.pressed("k", CTRL, false));
        assert!(search.pressed("K", CTRL, false), "with caps lock on");
        assert!(search.pressed("k", CMD, true));
        assert!(!search.pressed("k", CTRL, true));
        assert!(!search.pressed("k", CMD, false));
        assert!(!search.pressed("k", Held::default(), false));
        assert!(!search.pressed(
            "k",
            Held {
                shift: true,
                ..CTRL
            },
            false
        ));
    }

    #[test]
    fn shows_the_keys_of_each_system() {
        crate::i18n::use_lang(library_core::Lang::En);
        let quick = Shortcut::parse("CmdOrCtrl+Shift+Space").unwrap();
        assert_eq!(quick.caps(false), ["Ctrl", "Shift", "Space"]);
        assert_eq!(quick.caps(true), ["⇧", "⌘", "Space"]);
        assert_eq!(
            Shortcut::parse("CmdOrCtrl+Enter").unwrap().caps(false),
            ["Ctrl", "↵"]
        );
    }
}
