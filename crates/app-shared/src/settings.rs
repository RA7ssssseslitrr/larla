//! What a person can change. It is kept in `settings.json`; a missing or unknown value falls back to the default, so an
//! old or a newer file never stops the program.

use library_core::{ItemKind, Lang};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The welcome steps are done.
    pub onboarded: bool,
    /// `None`: the language of the system.
    pub language: Option<Lang>,
    /// The name that signs what the person writes.
    pub author_name: String,
    pub look: Look,
    pub layout: Layout,
    pub shortcuts: Shortcuts,
    pub privacy: Privacy,
    pub ai: AiAccess,
    pub running: Running,
}

/// When the program is running without its window. The quick window needs it to open from any other program.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Running {
    /// Closing the window leaves it ready, with an icon beside the clock.
    pub keep_in_background: bool,
    pub open_at_login: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorMode {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    Compact,
    #[default]
    Normal,
    Roomy,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FontChoice {
    #[default]
    System,
    Rounded,
    Serif,
    Mono,
    /// Letters that are easier to tell apart.
    Legible,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Corners {
    Square,
    #[default]
    Soft,
    Round,
}

/// Colours, letters and background.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    /// Identifier of a built-in theme or of one of `custom_themes`.
    pub theme: String,
    pub mode: ColorMode,
    /// Overrides the accent of the theme (`#rrggbb`).
    pub accent: Option<String>,
    pub font: FontChoice,
    /// Percentage, 80 to 160.
    pub text_size: u16,
    pub density: Density,
    pub corners: Corners,
    pub background: Background,
    pub reduce_motion: bool,
    pub custom_themes: Vec<Theme>,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            theme: "default".into(),
            mode: ColorMode::System,
            accent: None,
            font: FontChoice::System,
            text_size: 100,
            density: Density::Normal,
            corners: Corners::Soft,
            background: Background::default(),
            reduce_motion: false,
            custom_themes: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Background {
    pub kind: BackgroundKind,
    /// For `built_in`, which one. For `picture`, unused: the program keeps one copy of the picture.
    pub name: String,
    /// 0 (sharp) to 40.
    pub blur: u8,
    /// How much the panels let through, 0 (nothing) to 60 per cent.
    pub see_through: u8,
}

impl Default for Background {
    fn default() -> Self {
        Background {
            kind: BackgroundKind::None,
            name: String::new(),
            blur: 0,
            see_through: 20,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundKind {
    #[default]
    None,
    BuiltIn,
    Picture,
}

/// A theme: two sets of colours. It can be saved as a file and shared; it holds only colours, never CSS.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub light: Palette,
    pub dark: Palette,
}

/// Every colour is `#rrggbb`; anything else is refused when a theme is imported.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Palette {
    /// Behind everything.
    pub ground: String,
    /// Panels and cards.
    pub surface: String,
    /// Raised or hovered things.
    pub raised: String,
    pub line: String,
    pub text: String,
    /// Secondary text.
    pub muted: String,
    pub accent: String,
    /// Text on top of the accent.
    pub on_accent: String,
    pub good: String,
    pub warn: String,
    pub bad: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListView {
    List,
    #[default]
    Cards,
    Table,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SidebarBlock {
    Home,
    Favorites,
    Libraries,
    Kinds,
    Collections,
    Categories,
    Tags,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeBlock {
    Search,
    Favorites,
    Recent,
    Categories,
    Collections,
    NewInLibraries,
    Tips,
}

/// Something that can be hidden and moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placed<T> {
    pub what: T,
    pub shown: bool,
}

/// What appears and where.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    pub view: ListView,
    pub sidebar: Vec<Placed<SidebarBlock>>,
    pub home: Vec<Placed<HomeBlock>>,
    pub sidebar_width: u16,
    pub list_width: u16,
    /// Kinds of item that the person does not want to see.
    pub hidden_kinds: Vec<ItemKind>,
    /// Show items in languages other than the person's.
    pub other_languages: bool,
}

impl Default for Layout {
    fn default() -> Self {
        let show = |what| Placed { what, shown: true };
        Layout {
            view: ListView::Cards,
            sidebar: vec![
                show(SidebarBlock::Home),
                show(SidebarBlock::Favorites),
                show(SidebarBlock::Libraries),
                show(SidebarBlock::Kinds),
                show(SidebarBlock::Collections),
                Placed {
                    what: SidebarBlock::Categories,
                    shown: true,
                },
                Placed {
                    what: SidebarBlock::Tags,
                    shown: false,
                },
            ],
            home: vec![
                Placed {
                    what: HomeBlock::Search,
                    shown: true,
                },
                Placed {
                    what: HomeBlock::Favorites,
                    shown: true,
                },
                Placed {
                    what: HomeBlock::Recent,
                    shown: true,
                },
                Placed {
                    what: HomeBlock::Categories,
                    shown: true,
                },
                Placed {
                    what: HomeBlock::Collections,
                    shown: false,
                },
                Placed {
                    what: HomeBlock::NewInLibraries,
                    shown: true,
                },
                Placed {
                    what: HomeBlock::Tips,
                    shown: true,
                },
            ],
            sidebar_width: 248,
            list_width: 380,
            hidden_kinds: Vec::new(),
            other_languages: true,
        }
    }
}

/// Written as Tauri accelerators (`CmdOrCtrl+Shift+Space`). An empty text turns the shortcut off.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shortcuts {
    /// Works in every program: opens the quick window.
    pub quick_window: String,
    pub search: String,
    pub new_item: String,
    pub copy: String,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Shortcuts {
            quick_window: "CmdOrCtrl+Shift+Space".into(),
            search: "CmdOrCtrl+K".into(),
            new_item: "CmdOrCtrl+N".into(),
            copy: "CmdOrCtrl+Enter".into(),
        }
    }
}

/// Whether those are the keys with which nearly every program copies, saves, searches or closes. A shortcut that works
/// everywhere would take them away from all of them.
pub fn is_of_every_program(keys: &str) -> bool {
    /// With Ctrl, or with Cmd on a Mac.
    const ALONE: &[&str] = &[
        "A", "C", "F", "N", "O", "P", "Q", "S", "T", "V", "W", "X", "Y", "Z",
    ];
    /// The ones that are something also with Shift: undo, save as, paste without colours, open what was closed…
    const WITH_SHIFT: &[&str] = &["C", "N", "P", "Q", "S", "T", "V", "W", "Z"];
    let keys = keys.to_ascii_uppercase();
    let mut held: Vec<&str> = keys.split('+').map(str::trim).collect();
    let key = held.pop().unwrap_or_default();
    // The system calls «KeyC» the letter C.
    let key = key.strip_prefix("KEY").unwrap_or(key);
    let with_shift = held.contains(&"SHIFT");
    held.retain(|one| *one != "SHIFT");
    // Ctrl with Alt, or with Cmd, is not of anybody.
    matches!(held[..], [one] if one != "ALT" && one != "OPTION")
        && if with_shift { WITH_SHIFT } else { ALONE }.contains(&key)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Privacy {
    /// Cuts every connection of the program.
    pub offline: bool,
    /// Bring changes of shared libraries by itself every so many minutes; 0 is only by hand.
    pub sync_every_minutes: u16,
    /// Remember the items used lately, to show them at home.
    pub remember_recent: bool,
    /// Ask once a day if there is a newer version of the program. It is never installed by itself.
    pub check_updates: bool,
}

impl Default for Privacy {
    fn default() -> Self {
        Privacy {
            offline: false,
            sync_every_minutes: 15,
            remember_recent: true,
            check_updates: true,
        }
    }
}

/// What the AIs of this computer can do through the connector. It starts closed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiAccess {
    pub enabled: bool,
    /// Identifiers of the libraries that AIs can read.
    pub libraries: Vec<String>,
    /// The only library in which AIs can create and correct items; `None`, nowhere. It has to live only on this
    /// computer: what an AI writes never leaves without the person taking it to a shared one. They can never delete.
    pub write_to: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_that_every_program_uses() {
        for keys in [
            "CmdOrCtrl+C",
            "Ctrl+v",
            "Cmd+Q",
            "Super+KeyW",
            "Control+T",
            " Ctrl + S ",
            "CmdOrCtrl+Shift+Z",
            "shift+control+KeyV",
            "Ctrl+Shift+N",
        ] {
            assert!(is_of_every_program(keys), "{keys}");
        }
        let usual = Shortcuts::default().quick_window;
        for keys in [
            &usual,
            "",
            "C",
            "Ctrl+K",
            "Alt+C",
            "Ctrl+Alt+C",
            "CmdOrCtrl+Ctrl+C",
            "Ctrl+Shift+Y",
            "Ctrl+F4",
            "Ctrl+Shift+Alt+S",
        ] {
            assert!(!is_of_every_program(keys), "{keys}");
        }
    }
}
