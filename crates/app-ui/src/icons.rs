//! One set of icons, drawn for this program on a grid of 24 with a single line of 1.6 and round ends. Each one is a
//! single path, so a row of them weighs the same and they take the colour of the text beside them.

use leptos::prelude::*;
use library_core::{ItemKind, PermissionId};

macro_rules! icons {
    ($($(#[$doc:meta])* $name:ident = $path:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Icon { $($(#[$doc])* $name),+ }

        impl Icon {
            pub const ALL: &'static [(&'static str, Icon)] = &[$((stringify!($name), Icon::$name)),+];

            pub const fn path(self) -> &'static str {
                match self { $(Icon::$name => $path),+ }
            }
        }
    };
}

icons! {
    // ── Kinds of item ──
    /// A text with a gap to fill in.
    Prompt = "M4 6h16M4 11h5M13.5 11H20M4 16h9M10 13.2h2.5",
    /// A sheet that an AI takes from its place when it needs it.
    Skill = "M7 3.5h7l4 4V13M14 3.5V7.5h4M7 3.5A1.5 1.5 0 0 0 5.5 5v14A1.5 1.5 0 0 0 7 20.5h4M17 15l1 2.3 2.3 1-2.3 1-1 2.3-1-2.3-2.3-1 2.3-1z",
    /// Somebody with a role.
    Agent = "M12 3.5a3.7 3.7 0 1 0 0 7.4a3.7 3.7 0 1 0 0-7.4M4.5 20.5c0-3.8 3-6.3 7.5-6.3s7.5 2.5 7.5 6.3M9.5 17.5l2.5 3 2.5-3",
    /// Steps, one below the other.
    Process = "M5 5.2l1.4 1.3L9 3.9M5 12.2l1.4 1.3L9 10.9M12.5 5.5H20M12.5 12.5H20M12.5 19.5H20M5.2 19.5h2.6",
    /// An open book.
    Guide = "M12 6.5C10 5 7 4.5 3.5 4.5v13c3.5 0 6.5.5 8.5 2 2-1.5 5-2 8.5-2v-13C17 4.5 14 5 12 6.5zM12 6.5v13",
    Plugin = "M9 3.5V8M15 3.5V8M6 8h12v3.5a6 6 0 0 1-12 0zM12 17.5v3",
    /// Boxes that hand things to each other.
    Flow = "M4 4h5.5v5.5H4zM14.5 14.5H20V20h-5.5zM9.5 6.75H15a2.2 2.2 0 0 1 2.2 2.2v5.55M14.7 12l2.5 2.5 2.5-2.5",

    // ── Places ──
    Home = "M4 11l8-7 8 7M6 9.5V20h12V9.5M10 20v-5.5h4V20",
    Library = "M4 4.5h4V20H4zM8 4.5h4V20H8zM13.2 6l3.8-1.1L20.9 19l-3.8 1.1z",
    Collection = "M4 8.5h16V20H4zM6 5.5h12M8 2.8h8",
    Proposals = "M3.5 13.5l3-8.5h11l3 8.5V19.5h-17zM3.5 13.5H8.5c.3 1.8 1.6 2.8 3.5 2.8s3.2-1 3.5-2.8h5",
    /// Two ways to go on.
    Decide = "M12 20.5V14L5.5 7.5M12 14l6.5-6.5M5.5 12V7.5H10M14 7.5h4.5V12",
    Settings = "M4 7h9M17 7h3M4 17h3M11 17h9M15 4.8a2.2 2.2 0 1 0 0 4.4a2.2 2.2 0 1 0 0-4.4M9 14.8a2.2 2.2 0 1 0 0 4.4a2.2 2.2 0 1 0 0-4.4",
    /// The AI programs of this computer.
    Ai = "M12 3.5l1.9 5.1L19 10.5l-5.1 1.9L12 17.5l-1.9-5.1L5 10.5l5.1-1.9zM18.5 16v4M16.5 18h4",
    Folder = "M3.5 6h6l2 2.5h9V19h-17z",
    File = "M6 3.5h8l4 4v13H6zM14 3.5v4h4",
    Computer = "M4 5h16v11H4zM9 20h6M12 16v4",

    // ── Things to do ──
    Search = "M10.5 4a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13M15.5 15.5l5 5",
    Plus = "M12 5v14M5 12h14",
    Minus = "M5 12h14",
    Close = "M6 6l12 12M18 6L6 18",
    Check = "M5 12.5l4.5 4.5L19 7.5",
    Copy = "M9 9h11v11H9zM15 9V4H4v11h5",
    Edit = "M4 20l1-4.5L16.5 4l3.5 3.5L8.5 19zM14 6.5l3.5 3.5",
    /// My version of something.
    MyVersion = "M13 4H4v14h5M9 8.5h0M19.2 9.3l-7.7 7.7-1 4 4-1 7.2-7.2a1.7 1.7 0 0 0-2.5-3.5M7.5 8.5h5M7.5 12.5h3",
    Trash = "M4 6.5h16M9 6.5V4h6v2.5M6 6.5L7 20h10l1-13.5M10.2 10.5v5.5M13.8 10.5v5.5",
    Share = "M9 4a3.2 3.2 0 1 0 0 6.4a3.2 3.2 0 1 0 0-6.4M2.5 19.5c0-3.3 2.6-5.5 6.5-5.5s6.5 2.2 6.5 5.5M18.5 8v6M15.5 11h6",
    /// Out of the program.
    Export = "M12 15V3.5M8 7.5l4-4 4 4M5 12v8h14v-8",
    /// Into the program.
    Import = "M12 3.5V15M8 11l4 4 4-4M5 12v8h14v-8",
    /// Into an AI program.
    Install = "M12 3v8.5M8.8 8.5l3.2 3 3.2-3M4 14h16v6H4zM7.5 17h0M11 17h5.5",
    Send = "M4 12L20 4.5 15 20l-3.5-6.5zM11.5 13.5L20 4.5",
    Versions = "M4.3 9A8.2 8.2 0 1 1 4 14M4 4.5V9h4.5M12 7.5V12l3 2",
    Undo = "M4 9h10a5.5 5.5 0 0 1 0 11H9M8 5L4 9l4 4",
    Sync = "M19.8 10A8 8 0 0 0 5.5 7L4 8.5M4 4.5v4h4M4.2 14a8 8 0 0 0 14.3 3l1.5-1.5M20 19.5v-4h-4",
    External = "M13.5 4H20v6.5M20 4l-9 9M17 13.5V20H4V7h6.5",
    Link = "M10 14a4 4 0 0 0 5.7 0l3.6-3.6a4 4 0 0 0-5.7-5.7L12.3 6M14 10a4 4 0 0 0-5.7 0l-3.6 3.6a4 4 0 0 0 5.7 5.7L11.7 18",
    SignOut = "M14 4H5v16h9M10 12h10.5M17 8.5l3.5 3.5-3.5 3.5",
    Filter = "M4 6h16M7 12h10M10 18h4",
    Sort = "M8 5v14M4.5 15.5L8 19l3.5-3.5M16 19V5M12.5 8.5L16 5l3.5 3.5",
    More = "M4.5 12a1 1 0 1 0 2 0a1 1 0 1 0-2 0M11 12a1 1 0 1 0 2 0a1 1 0 1 0-2 0M17.5 12a1 1 0 1 0 2 0a1 1 0 1 0-2 0",
    Grip = "M8.5 6a.5.5 0 1 0 1 0a.5.5 0 1 0-1 0M14.5 6a.5.5 0 1 0 1 0a.5.5 0 1 0-1 0M8.5 12a.5.5 0 1 0 1 0a.5.5 0 1 0-1 0M14.5 12a.5.5 0 1 0 1 0a.5.5 0 1 0-1 0M8.5 18a.5.5 0 1 0 1 0a.5.5 0 1 0-1 0M14.5 18a.5.5 0 1 0 1 0a.5.5 0 1 0-1 0",

    // ── Directions ──
    Back = "M14.5 5l-7 7 7 7",
    Forward = "M9.5 5l7 7-7 7",
    ChevronDown = "M6.5 9.5l5.5 5.5 5.5-5.5",
    ChevronUp = "M6.5 14.5L12 9l5.5 5.5",
    ChevronRight = "M9.5 6.5L15 12l-5.5 5.5",

    // ── How a list looks ──
    ViewList = "M4 6h.01M8 6h12M4 12h.01M8 12h12M4 18h.01M8 18h12",
    ViewCards = "M4 4.5h6.5V11H4zM13.5 4.5H20V11h-6.5zM4 14h6.5v6H4zM13.5 14H20v6h-6.5z",
    ViewTable = "M4 5h16v14H4zM4 9.7h16M4 14.3h16M10 5v14",

    // ── States ──
    Star = "M12 3.8l2.5 5.3 5.8.7-4.3 4 1.2 5.7L12 16.6l-5.2 2.9L8 13.8l-4.3-4 5.8-.7z",
    Info = "M12 3.5a8.5 8.5 0 1 0 0 17a8.5 8.5 0 1 0 0-17M12 11v5.5M12 7.7h.01",
    Warning = "M12 4L21 19.5H3zM12 10v4.5M12 17h.01",
    Shield = "M12 3.5l7 2.5v5.5c0 4.5-2.8 7.5-7 9-4.2-1.5-7-4.5-7-9V6z",
    ShieldAlert = "M12 3.5l7 2.5v5.5c0 4.5-2.8 7.5-7 9-4.2-1.5-7-4.5-7-9V6zM12 8v4.5M12 15.5h.01",
    Cloud = "M7.5 18.5a4.3 4.3 0 0 1-.6-8.5 5.5 5.5 0 0 1 10.5 1.2 3.7 3.7 0 0 1-.4 7.3z",
    Offline = "M9.5 6.5a5.5 5.5 0 0 1 7.9 4.7 3.7 3.7 0 0 1 2.3 5.8M16.5 18.5h-9a4.3 4.3 0 0 1-.6-8.5M4 4l16 16",
    Clock = "M12 3.5a8.5 8.5 0 1 0 0 17a8.5 8.5 0 1 0 0-17M12 7.5V12l3 2",
    Lock = "M6 11h12v9H6zM8.5 11V8a3.5 3.5 0 0 1 7 0v3",
    Globe = "M12 3.5a8.5 8.5 0 1 0 0 17a8.5 8.5 0 1 0 0-17M3.5 12h17M12 3.5c-5 5.5-5 11.5 0 17M12 3.5c5 5.5 5 11.5 0 17",
    Person = "M12 4a3.7 3.7 0 1 0 0 7.4a3.7 3.7 0 1 0 0-7.4M4.5 20c0-3.5 3-5.8 7.5-5.8s7.5 2.3 7.5 5.8",
    People = "M9 4.5a3.2 3.2 0 1 0 0 6.4a3.2 3.2 0 1 0 0-6.4M2.5 19.5c0-3.3 2.6-5.3 6.5-5.3s6.5 2 6.5 5.3M15.5 4.8a3.1 3.1 0 0 1 0 5.9M18 14.7c2.2.8 3.5 2.5 3.5 4.8",
    Eye = "M2.5 12c2.3-4.3 5.5-6.5 9.5-6.5s7.2 2.2 9.5 6.5c-2.3 4.3-5.5 6.5-9.5 6.5S4.8 16.3 2.5 12M12 9.3a2.7 2.7 0 1 0 0 5.4a2.7 2.7 0 1 0 0-5.4",
    EyeOff = "M9.5 5.8a10 10 0 0 1 2.5-.3c4 0 7.2 2.2 9.5 6.5a16 16 0 0 1-2.6 3.5M6 7.7A15 15 0 0 0 2.5 12c2.3 4.3 5.5 6.5 9.5 6.5a9.7 9.7 0 0 0 4.3-1M4 4l16 16",
    Key = "M8 11.5a4 4 0 1 0 0 8a4 4 0 1 0 0-8M11 12.7L19.5 4.2M16 7.7l2.8 2.8",

    // ── Settings ──
    Look = "M12 3.5a8.5 8.5 0 1 0 0 17c1.5 0 2-1 1.6-2.2-.6-1.8.4-2.8 2.2-2.8h2c1.7 0 2.7-1.2 2.7-3.2 0-5-3.8-8.8-8.5-8.8M7.7 12.5h.01M9.3 8.3h.01M14 7.5h.01",
    Letters = "M3.5 18.5L8.5 5.5l5 13M5.2 14h6.6M17.8 11.5a3.3 3.5 0 1 0 0 7a3.3 3.5 0 1 0 0-7M21 11.5v7",
    Sun = "M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8M12 2.8v2M12 19.2v2M2.8 12h2M19.2 12h2M5.5 5.5l1.4 1.4M17.1 17.1l1.4 1.4M18.5 5.5l-1.4 1.4M6.9 17.1l-1.4 1.4",
    Moon = "M19.5 14.5A8 8 0 0 1 9.5 4.5a8 8 0 1 0 10 10",
    Keyboard = "M3 6.5h18v11H3zM6.5 10h.01M10 10h.01M13.5 10h.01M17 10h.01M8 14h8",
    Language = "M3.5 6h10M8.5 3.8V6M11.5 6c-.8 4-3.5 7-7.5 8.7M5.5 9c1.3 2.5 3.5 4.5 6 5.5M12 20.5l4.2-10.5 4.3 10.5M13.5 17h5.5",
    Panels = "M3.5 5h17v14h-17zM9.5 5v14M5.8 8.5h1.4M5.8 11.5h1.4",
    Backup = "M4 5h16v5H4zM5.5 10v10h13V10M10 13.5h4",

    // ── Categories ──
    Work = "M3.5 8h17v11.5h-17zM8.5 8V5h7v3M3.5 13h17M12 12v2",
    Study = "M12 5l10 4.5L12 14 2 9.5zM6 11.5V16c1.5 1.7 3.5 2.5 6 2.5s4.5-.8 6-2.5v-4.5M22 9.5v5",
    Writing = "M4 20c1-6.5 5-13 16-16-1 7.5-5.5 12-12.5 12.5M4 20c2.5-4.5 5.5-7.5 9.5-9.5",
    DailyLife = "M5 9h11v6.5A4.5 4.5 0 0 1 11.5 20h-2A4.5 4.5 0 0 1 5 15.5zM16 10.5h1.5a2.5 2.5 0 0 1 0 5H16M8.5 3.5v2.5M12.5 3.5v2.5",
    Creativity = "M9 17.5c0-2.5-3-3.5-3-7.5a6 6 0 0 1 12 0c0 4-3 5-3 7.5zM9.7 20.5h4.6",
    Pictures = "M3.5 5h17v14h-17zM3.5 16l5-5 4 4 2.5-2.5 5.5 5.5M15.5 9h.01",
    Health = "M12 20C6 16 3.5 12.8 3.5 9.3A4.6 4.6 0 0 1 12 7a4.6 4.6 0 0 1 8.5 2.3C20.5 12.8 18 16 12 20z",
    Chip = "M7 7h10v10H7zM10 3.5V7M14 3.5V7M10 17v3.5M14 17v3.5M3.5 10H7M3.5 14H7M17 10h3.5M17 14h3.5",
    Code = "M8.5 7.5L4 12l4.5 4.5M15.5 7.5L20 12l-4.5 4.5M13.5 5l-3 14",
    Law = "M12 4v16M8 20h8M5 6.5h14M5 6.5L2.5 13.5h5zM19 6.5l-2.5 7h5zM2.5 13.5a2.5 2 0 0 0 5 0M16.5 13.5a2.5 2 0 0 0 5 0",
    Tax = "M5.5 3.5h13v17l-2.2-1.5-2.1 1.5-2.2-1.5-2.2 1.5-2.1-1.5-2.2 1.5zM9.5 14l5-6M9.5 8.5h.01M14.5 13.5h.01",
    Employment = "M4 5h16v14H4zM9 9a1.8 1.8 0 1 0 0 3.6a1.8 1.8 0 1 0 0-3.6M6.3 16.5c.3-1.4 1.3-2 2.7-2s2.4.6 2.7 2M14.5 10h3M14.5 13.5h3",
    Money = "M3.5 6.5h17v11h-17zM12 9.5a2.5 2.5 0 1 0 0 5a2.5 2.5 0 1 0 0-5M6.5 12h.01M17.5 12h.01",
    Marketing = "M4 10v4h3.5L16 18.5v-13L7.5 10zM8 14l1.5 5.5H12L10.7 15.5M19 9.5c1.2 1.5 1.2 3.5 0 5",
    Tag = "M4 4h8l8.5 8.5-8 8L4 12zM8.2 8.2h.01",
}

/// Icons go beside a text or inside a button that has a name: on their own they say nothing to a screen reader.
#[component]
pub fn Glyph(
    #[prop(into)] icon: Signal<Icon>,
    #[prop(optional)] filled: Option<Signal<bool>>,
) -> impl IntoView {
    view! {
        <svg
            class="icon"
            class:filled=move || filled.is_some_and(|f| f.get())
            viewBox="0 0 24 24"
            aria-hidden="true"
            focusable="false"
        >
            <path d=move || icon.get().path()></path>
        </svg>
    }
}

pub fn of_kind(kind: ItemKind) -> Icon {
    match kind {
        ItemKind::Prompt => Icon::Prompt,
        ItemKind::Skill => Icon::Skill,
        ItemKind::Agent => Icon::Agent,
        ItemKind::Process => Icon::Process,
        ItemKind::Guide => Icon::Guide,
        ItemKind::Plugin => Icon::Plugin,
        ItemKind::Flow => Icon::Flow,
    }
}

pub fn of_category(id: &str) -> Icon {
    match id {
        "work" => Icon::Work,
        "study" => Icon::Study,
        "writing" => Icon::Writing,
        "daily-life" => Icon::DailyLife,
        "creativity" => Icon::Creativity,
        "images-video" => Icon::Pictures,
        "health" => Icon::Health,
        "local-ai" => Icon::Chip,
        "ai-setup" => Icon::Settings,
        "development" => Icon::Code,
        "legal" => Icon::Law,
        "tax" => Icon::Tax,
        "employment" => Icon::Employment,
        "finance" => Icon::Money,
        "marketing" => Icon::Marketing,
        _ => Icon::Tag,
    }
}

pub fn of_permission(id: PermissionId) -> Icon {
    match id {
        PermissionId::ReadFiles => Icon::File,
        PermissionId::ChangeFiles => Icon::Edit,
        PermissionId::Internet => Icon::Globe,
        PermissionId::RunPrograms => Icon::Computer,
        PermissionId::ReadAccounts => Icon::Person,
        PermissionId::ActForYou => Icon::Send,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_a_different_drawing_inside_the_grid() {
        let mut seen = std::collections::HashMap::new();
        for (name, icon) in Icon::ALL {
            let path = icon.path();
            assert!(path.starts_with('M'), "{name}");
            assert!(
                path.bytes()
                    .all(|b| b.is_ascii_digit() || b"MLHVCSAZmlhvcsaz .-".contains(&b)),
                "{name}"
            );
            if let Some(other) = seen.insert(path, name) {
                panic!("{name} and {other} are the same drawing");
            }
        }
        assert!(Icon::ALL.len() >= 60);
    }

    #[test]
    fn every_known_category_has_its_own_icon() {
        for id in library_core::categories::CATEGORIES {
            assert_ne!(of_category(id), Icon::Tag, "{id}");
        }
    }
}
