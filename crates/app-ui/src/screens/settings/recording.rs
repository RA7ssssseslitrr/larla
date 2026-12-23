//! From the keys that somebody presses to a shortcut that can be used, or to the reason why not.

use app_shared::{Shortcuts, is_of_every_program};

use crate::keys::{Held, Shortcut};

/// Each shortcut that can be changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    QuickWindow,
    Search,
    NewItem,
    Copy,
}

impl Which {
    pub const ALL: &'static [Which] = &[
        Which::QuickWindow,
        Which::Search,
        Which::NewItem,
        Which::Copy,
    ];

    /// Its name in the settings and in the search.
    pub fn id(self) -> &'static str {
        match self {
            Which::QuickWindow => "quick_window",
            Which::Search => "search",
            Which::NewItem => "new_item",
            Which::Copy => "copy",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Which::QuickWindow => "settings.shortcut_quick_window",
            Which::Search => "settings.shortcut_search",
            Which::NewItem => "settings.shortcut_new_item",
            Which::Copy => "settings.shortcut_copy",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Which::QuickWindow => "settings.shortcut_quick_window_hint",
            Which::Search => "settings.shortcut_search_hint",
            Which::NewItem => "settings.shortcut_new_item_hint",
            Which::Copy => "settings.shortcut_copy_hint",
        }
    }

    pub fn of(self, all: &Shortcuts) -> &str {
        match self {
            Which::QuickWindow => &all.quick_window,
            Which::Search => &all.search,
            Which::NewItem => &all.new_item,
            Which::Copy => &all.copy,
        }
    }

    pub fn put(self, all: &mut Shortcuts, keys: String) {
        *match self {
            Which::QuickWindow => &mut all.quick_window,
            Which::Search => &mut all.search,
            Which::NewItem => &mut all.new_item,
            Which::Copy => &mut all.copy,
        } = keys;
    }

    /// It works in every program, so it takes those keys away from all of them.
    pub fn is_global(self) -> bool {
        self == Which::QuickWindow
    }
}

/// Why some keys cannot be a shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Without Ctrl or Alt, that key writes.
    Writes,
    /// For every program, one key more is needed.
    NeedsTwo,
    /// It is copying, pasting, closing the window…
    OfTheSystem,
    /// Nearly every program does something of its own with them.
    OfEveryProgram,
    /// Those keys together write a sign, or are not the same in every keyboard.
    Sign,
    Taken(Which),
}

/// What was understood of a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// Only Ctrl, Alt or Shift: the other key is missing.
    More,
    /// Esc: leave it as it was.
    Stop,
    /// Tab goes on to the next control, as everywhere.
    Leave,
    Keys(String),
    Refused(Refused),
}

/// Keys that the system, the webview or any text field already use. `main` is Ctrl, or Cmd on a Mac.
const TAKEN_BY_THE_SYSTEM: &[&str] = &[
    "CmdOrCtrl+C",
    "CmdOrCtrl+V",
    "CmdOrCtrl+X",
    "CmdOrCtrl+A",
    "CmdOrCtrl+Z",
    "CmdOrCtrl+Y",
    "CmdOrCtrl+Shift+Z",
    "CmdOrCtrl+Shift+V",
    "CmdOrCtrl+Q",
    "CmdOrCtrl+W",
    "CmdOrCtrl+R",
    "CmdOrCtrl+Shift+R",
    "CmdOrCtrl+Alt+Delete",
    "CmdOrCtrl+Up",
    "CmdOrCtrl+Down",
    "CmdOrCtrl+Left",
    "CmdOrCtrl+Right",
    "CmdOrCtrl+Shift+Up",
    "CmdOrCtrl+Shift+Down",
    "CmdOrCtrl+Shift+Left",
    "CmdOrCtrl+Shift+Right",
    "Alt+Left",
    "Alt+Right",
    "Alt+F4",
    "Alt+Space",
    "F5",
    "F12",
];
const TAKEN_BY_MACS: &[&str] = &[
    "CmdOrCtrl+H",
    "CmdOrCtrl+M",
    "CmdOrCtrl+Space",
    "CmdOrCtrl+Alt+Space",
    "Ctrl+Space",
    "Ctrl+Up",
    "Ctrl+Down",
    "Ctrl+Left",
    "Ctrl+Right",
    "CmdOrCtrl+Shift+3",
    "CmdOrCtrl+Shift+4",
    "CmdOrCtrl+Shift+5",
];

/// The same shortcut written in two ways is the same: outside a Mac, `CmdOrCtrl` and `Ctrl` are one key.
fn same(one: &str, other: &str, mac: bool) -> bool {
    let read = |text: &str| {
        Shortcut::parse(text).map(|mut s| {
            if !mac {
                s.main |= s.control;
                s.control = false;
            }
            s
        })
    };
    let one = read(one);
    one.is_some() && one == read(other)
}

/// The other shortcut that already has those keys.
pub fn taken(keys: &str, mac: bool, which: Which, all: &Shortcuts) -> Option<Which> {
    let mut others = Which::ALL.iter().copied().filter(|w| *w != which);
    others.find(|w| same(w.of(all), keys, mac))
}

/// The name that Tauri gives to a key, from what the browser says of it (`KeyboardEvent.key` and `code`).
fn named(key: &str, code: &str) -> Option<String> {
    let known = match key {
        " " | "\u{a0}" => Some("Space"),
        "Enter" => Some("Enter"),
        "ArrowUp" => Some("Up"),
        "ArrowDown" => Some("Down"),
        "ArrowLeft" => Some("Left"),
        "ArrowRight" => Some("Right"),
        "Home" | "End" | "PageUp" | "PageDown" | "Insert" | "Delete" | "Backspace" => Some(key),
        _ => None,
    };
    if let Some(name) = known {
        return Some(name.to_owned());
    }
    if is_function(key) || is_plain(key) {
        return Some(key.to_uppercase());
    }
    // With Alt or Shift the key says the sign that it would write; `code` still says which one it is.
    let place = code
        .strip_prefix("Key")
        .or_else(|| code.strip_prefix("Digit"))?;
    is_plain(place).then(|| place.to_owned())
}

fn is_function(key: &str) -> bool {
    key.strip_prefix('F')
        .and_then(|n| n.parse::<u8>().ok())
        .is_some_and(|n| (1..=24).contains(&n))
}

/// One letter or number that every keyboard has.
fn is_plain(key: &str) -> bool {
    key.len() == 1 && key.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Reads one key while a shortcut is being recorded for `which`. `all` are the shortcuts of now.
pub fn hear(key: &str, code: &str, held: Held, mac: bool, which: Which, all: &Shortcuts) -> Heard {
    let nothing_held = !(held.ctrl || held.meta || held.alt || held.shift);
    match key {
        "Control" | "Shift" | "Alt" | "Meta" | "AltGraph" | "OS" | "CapsLock" | "Dead"
        | "Process" | "Unidentified" => return Heard::More,
        "Escape" if nothing_held => return Heard::Stop,
        "Tab" if !(held.ctrl || held.meta || held.alt) => return Heard::Leave,
        "Tab" | "Escape" => return Heard::Refused(Refused::OfTheSystem),
        _ => {}
    }
    // The key of Windows belongs to Windows.
    if held.meta && !mac {
        return Heard::Refused(Refused::OfTheSystem);
    }
    let Some(name) = named(key, code) else {
        return Heard::Refused(Refused::Sign);
    };
    if !(held.ctrl || held.meta || held.alt || is_function(key)) {
        return Heard::Refused(Refused::Writes);
    }
    let mut parts = Vec::new();
    if held.meta || (held.ctrl && !mac) {
        parts.push("CmdOrCtrl");
    }
    if held.ctrl && mac {
        parts.push("Ctrl");
    }
    if held.alt {
        parts.push("Alt");
    }
    if held.shift {
        parts.push("Shift");
    }
    let modifiers = parts.len();
    parts.push(&name);
    let keys = parts.join("+");

    let system = TAKEN_BY_THE_SYSTEM.iter();
    let system = system.chain(if mac { TAKEN_BY_MACS } else { &[] });
    if system.clone().any(|s| same(s, &keys, mac)) {
        return Heard::Refused(Refused::OfTheSystem);
    }
    if let Some(by) = taken(&keys, mac, which, all) {
        return Heard::Refused(Refused::Taken(by));
    }
    if which.is_global() {
        if modifiers < 2 && !(is_function(key) && modifiers == 1) {
            return Heard::Refused(Refused::NeedsTwo);
        }
        if is_of_every_program(&keys) {
            return Heard::Refused(Refused::OfEveryProgram);
        }
    } else if !Shortcut::parse(&keys).is_some_and(|s| s.pressed(key, held, mac)) {
        // Inside the window the shortcut is known by what the key writes, and with these it writes something else.
        return Heard::Refused(Refused::Sign);
    }
    Heard::Keys(keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(keys: &str) -> Held {
        Held {
            ctrl: keys.contains('c'),
            meta: keys.contains('m'),
            alt: keys.contains('a'),
            shift: keys.contains('s'),
        }
    }

    fn on(mac: bool, which: Which, keys: &str, key: &str, code: &str) -> Heard {
        hear(key, code, held(keys), mac, which, &Shortcuts::default())
    }

    fn keys(text: &str) -> Heard {
        Heard::Keys(text.into())
    }

    #[test]
    fn what_is_pressed_is_written_as_the_program_reads_it() {
        let search = |held, key, code| on(false, Which::Search, held, key, code);
        assert_eq!(search("c", "j", "KeyJ"), keys("CmdOrCtrl+J"));
        assert_eq!(search("cs", "J", "KeyJ"), keys("CmdOrCtrl+Shift+J"));
        assert_eq!(search("c", "7", "Digit7"), keys("CmdOrCtrl+7"));
        assert_eq!(search("c", " ", "Space"), keys("CmdOrCtrl+Space"));
        assert_eq!(search("", "F8", "F8"), keys("F8"));
        assert_eq!(
            search("cs", "Enter", "Enter"),
            keys("CmdOrCtrl+Shift+Enter")
        );
        let mac = |held, key, code| on(true, Which::Search, held, key, code);
        assert_eq!(mac("m", "j", "KeyJ"), keys("CmdOrCtrl+J"));
        assert_eq!(mac("c", "j", "KeyJ"), keys("Ctrl+J"));
        assert_eq!(mac("mc", "j", "KeyJ"), keys("CmdOrCtrl+Ctrl+J"));
    }

    #[test]
    fn everything_that_is_accepted_works_later() {
        for mac in [false, true] {
            for which in Which::ALL {
                for held_keys in ["", "c", "m", "a", "s", "cs", "ca", "ms", "ma", "as", "cas"] {
                    for (key, code) in
                        [("k", "KeyK"), ("9", "Digit9"), (" ", "Space"), ("F9", "F9")]
                    {
                        if let Heard::Keys(text) = on(mac, *which, held_keys, key, code) {
                            let read = Shortcut::parse(&text);
                            assert!(
                                read.is_some_and(|s| s.pressed(key, held(held_keys), mac)),
                                "{text} mac={mac}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn keys_that_write_need_another_one() {
        let writes = Heard::Refused(Refused::Writes);
        assert_eq!(on(false, Which::Search, "", "k", "KeyK"), writes);
        assert_eq!(on(false, Which::Search, "s", "K", "KeyK"), writes);
        assert_eq!(on(false, Which::Copy, "", "Enter", "Enter"), writes);
    }

    #[test]
    fn ctrl_alone_is_not_enough_and_esc_leaves_it() {
        assert_eq!(
            on(false, Which::Search, "c", "Control", "ControlLeft"),
            Heard::More
        );
        assert_eq!(
            on(false, Which::Search, "", "Escape", "Escape"),
            Heard::Stop
        );
        assert_eq!(on(false, Which::Search, "", "Tab", "Tab"), Heard::Leave);
        assert_eq!(on(false, Which::Search, "s", "Tab", "Tab"), Heard::Leave);
    }

    #[test]
    fn what_everybody_uses_is_not_taken_away() {
        let system = Heard::Refused(Refused::OfTheSystem);
        for (mac, held, key, code) in [
            (false, "c", "c", "KeyC"),
            (false, "cs", "Z", "KeyZ"),
            (false, "a", "F4", "F4"),
            (false, "a", "ArrowLeft", "ArrowLeft"),
            (false, "ms", "K", "KeyK"),
            (false, "a", "Tab", "Tab"),
            (false, "", "F5", "F5"),
            (true, "m", "c", "KeyC"),
            (true, "m", " ", "Space"),
            (true, "m", "q", "KeyQ"),
        ] {
            assert_eq!(
                on(mac, Which::Search, held, key, code),
                system,
                "{held} {key}"
            );
        }
        // On a Mac, Ctrl+C is free.
        assert_eq!(on(true, Which::Search, "c", "c", "KeyC"), keys("Ctrl+C"));
    }

    #[test]
    fn one_that_another_shortcut_has_says_which() {
        let taken = |by| Heard::Refused(Refused::Taken(by));
        assert_eq!(
            on(false, Which::Search, "c", "n", "KeyN"),
            taken(Which::NewItem)
        );
        assert_eq!(
            on(false, Which::NewItem, "cs", " ", "Space"),
            taken(Which::QuickWindow)
        );
        assert_eq!(
            on(false, Which::NewItem, "c", "n", "KeyN"),
            keys("CmdOrCtrl+N"),
            "its own"
        );
        let by_hand = Shortcuts {
            copy: "Ctrl+J".into(),
            search: String::new(),
            ..Shortcuts::default()
        };
        let heard = hear("j", "KeyJ", held("c"), false, Which::NewItem, &by_hand);
        assert_eq!(heard, taken(Which::Copy), "written by hand in another way");
    }

    #[test]
    fn for_every_program_two_keys_are_held() {
        let quick = |held, key, code| on(false, Which::QuickWindow, held, key, code);
        assert_eq!(quick("c", "j", "KeyJ"), Heard::Refused(Refused::NeedsTwo));
        assert_eq!(quick("", "F8", "F8"), Heard::Refused(Refused::NeedsTwo));
        assert_eq!(quick("c", "F8", "F8"), keys("CmdOrCtrl+F8"));
        assert_eq!(quick("ca", "j", "KeyJ"), keys("CmdOrCtrl+Alt+J"));
        // The system looks at the key and not at what it writes: a sign is not a problem.
        assert_eq!(quick("ca", "€", "KeyE"), keys("CmdOrCtrl+Alt+E"));
        assert_eq!(quick("cs", "!", "Digit1"), keys("CmdOrCtrl+Shift+1"));
        let of_all = Heard::Refused(Refused::OfEveryProgram);
        assert_eq!(quick("cs", "S", "KeyS"), of_all);
        assert_eq!(quick("cs", "N", "KeyN"), of_all);
    }

    #[test]
    fn inside_the_window_signs_are_not_used() {
        let sign = Heard::Refused(Refused::Sign);
        assert_eq!(on(false, Which::Search, "ca", "€", "KeyE"), sign);
        assert_eq!(on(false, Which::Search, "cs", "!", "Digit1"), sign);
        assert_eq!(on(true, Which::Search, "a", "˚", "KeyK"), sign);
        assert_eq!(on(false, Which::Search, "c", "ñ", "Semicolon"), sign);
        assert_eq!(on(false, Which::Search, "c", ",", "Comma"), sign);
    }
}
