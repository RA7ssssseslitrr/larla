//! What happens to a set of colours when the person changes one of them, and how well each one reads.

use app_shared::Palette;

use crate::theme::{Rgb, built_in_themes, readable, text_on, worst};

/// Each colour of a theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Ground,
    Surface,
    Text,
    Accent,
    Raised,
    Line,
    Muted,
    OnAccent,
    Good,
    Warn,
    Bad,
}

impl Part {
    /// Those that make a theme: the others follow them.
    pub const MAIN: &'static [Part] = &[Part::Surface, Part::Ground, Part::Text, Part::Accent];
    pub const MORE: &'static [Part] = &[
        Part::Muted,
        Part::Raised,
        Part::Line,
        Part::OnAccent,
        Part::Good,
        Part::Warn,
        Part::Bad,
    ];
    /// Those that are worked out from the main ones until the person chooses them.
    const FOLLOW: &'static [Part] = &[Part::Raised, Part::Line, Part::Muted, Part::OnAccent];

    /// The key of its name.
    pub fn label(self) -> &'static str {
        match self {
            Part::Ground => "settings.color_ground",
            Part::Surface => "settings.color_surface",
            Part::Text => "settings.color_text",
            Part::Accent => "settings.color_accent",
            Part::Raised => "settings.color_raised",
            Part::Line => "settings.color_line",
            Part::Muted => "settings.color_muted",
            Part::OnAccent => "settings.color_on_accent",
            Part::Good => "settings.color_good",
            Part::Warn => "settings.color_warn",
            Part::Bad => "settings.color_bad",
        }
    }

    pub fn of(self, palette: &Palette) -> &str {
        match self {
            Part::Ground => &palette.ground,
            Part::Surface => &palette.surface,
            Part::Text => &palette.text,
            Part::Accent => &palette.accent,
            Part::Raised => &palette.raised,
            Part::Line => &palette.line,
            Part::Muted => &palette.muted,
            Part::OnAccent => &palette.on_accent,
            Part::Good => &palette.good,
            Part::Warn => &palette.warn,
            Part::Bad => &palette.bad,
        }
    }

    fn put(self, palette: &mut Palette, color: String) {
        *match self {
            Part::Ground => &mut palette.ground,
            Part::Surface => &mut palette.surface,
            Part::Text => &mut palette.text,
            Part::Accent => &mut palette.accent,
            Part::Raised => &mut palette.raised,
            Part::Line => &mut palette.line,
            Part::Muted => &mut palette.muted,
            Part::OnAccent => &mut palette.on_accent,
            Part::Good => &mut palette.good,
            Part::Warn => &mut palette.warn,
            Part::Bad => &mut palette.bad,
        } = color;
    }
}

/// The colour that goes with the main ones, for those that follow them.
fn following(part: Part, palette: &Palette) -> Option<String> {
    let color = |part: Part| Rgb::parse(part.of(palette));
    let (surface, ground, text) = (
        color(Part::Surface)?,
        color(Part::Ground)?,
        color(Part::Text)?,
    );
    let raised = surface.mix(text, 0.05);
    Some(
        match part {
            Part::Raised => raised,
            Part::Line => surface.mix(text, 0.16),
            Part::Muted => readable(text.mix(surface, 0.32), &[surface, ground, raised], 4.5),
            Part::OnAccent => text_on(color(Part::Accent)?, None),
            _ => return None,
        }
        .hex(),
    )
}

/// Those that no longer follow the main ones, because somebody chose them. A copy of a theme of the program has colours
/// that were chosen too, but not by the person: they follow.
pub fn chosen_by_hand(palette: &Palette) -> Vec<Part> {
    let ours: Vec<Palette> = built_in_themes()
        .into_iter()
        .flat_map(|t| [t.light, t.dark])
        .collect();
    let own = |p: &Part| {
        following(*p, palette).is_some_and(|c| c != p.of(palette))
            && ours.iter().all(|o| p.of(o) != p.of(palette))
    };
    Part::FOLLOW.iter().copied().filter(own).collect()
}

/// The palette with another colour in one of its parts, and with those that follow it.
pub fn paint(palette: &Palette, part: Part, color: Rgb, by_hand: &[Part]) -> Palette {
    let mut painted = palette.clone();
    part.put(&mut painted, color.hex());
    if Part::MAIN.contains(&part) {
        for follower in Part::FOLLOW.iter().filter(|f| !by_hand.contains(f)) {
            // The accent only decides the letters on top of it.
            if part == Part::Accent && *follower != Part::OnAccent {
                continue;
            }
            if part != Part::Accent && *follower == Part::OnAccent {
                continue;
            }
            if let Some(color) = following(*follower, &painted) {
                follower.put(&mut painted, color);
            }
        }
    }
    painted
}

/// The palette with an accent that was chosen apart from the theme. What is not a colour changes nothing.
pub fn with_accent(palette: &Palette, accent: &str) -> Palette {
    Rgb::parse(accent).map_or_else(
        || palette.clone(),
        |accent| paint(palette, Part::Accent, accent, &[]),
    )
}

/// How well a colour reads where it goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    VeryWell,
    Well,
    /// The program corrects it when it draws it (`theme::colors`).
    Badly,
}

/// `None`: nobody has to read it.
pub fn reading(part: Part, palette: &Palette) -> Option<Reading> {
    let color = |part: Part| Rgb::parse(part.of(palette));
    let panels = [
        color(Part::Surface)?,
        color(Part::Ground)?,
        color(Part::Raised)?,
    ];
    // The same that `theme::colors` asks of each one.
    let (ratio, enough) = match part {
        Part::Text => (worst(color(part)?, &panels), 7.0),
        Part::Muted | Part::Good | Part::Warn | Part::Bad => (worst(color(part)?, &panels), 4.5),
        Part::Accent => (worst(color(part)?, &panels), 3.0),
        Part::OnAccent => (worst(color(part)?, &[color(Part::Accent)?]), 4.5),
        Part::Ground | Part::Surface | Part::Raised | Part::Line => return None,
    };
    Some(match ratio {
        r if r < enough => Reading::Badly,
        r if r >= 7.0 => Reading::VeryWell,
        _ => Reading::Well,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::contrast;

    fn c(text: &str) -> Rgb {
        Rgb::parse(text).unwrap()
    }

    fn plain() -> Palette {
        built_in_themes().swap_remove(0).light
    }

    #[test]
    fn the_others_follow_the_main_ones() {
        let night = paint(&plain(), Part::Surface, c("#101820"), &[]);
        let night = paint(&night, Part::Ground, c("#0a0f14"), &[]);
        let night = paint(&night, Part::Text, c("#f0f4f8"), &[]);
        assert_ne!(night.raised, plain().raised);
        assert_eq!(reading(Part::Text, &night), Some(Reading::VeryWell));
        assert_ne!(reading(Part::Muted, &night), Some(Reading::Badly));
        // The accent was not touched, nor the letters on it.
        assert_eq!(night.accent, plain().accent);
        assert_eq!(night.on_accent, plain().on_accent);
        let yellow = paint(&night, Part::Accent, c("#ffe14d"), &[]);
        assert!(contrast(c(&yellow.on_accent), c("#ffe14d")) >= 4.5);
        assert_eq!(yellow.muted, night.muted);
    }

    #[test]
    fn what_was_chosen_by_hand_is_not_touched() {
        let own = paint(&plain(), Part::Muted, c("#123456"), &[]);
        let after = paint(&own, Part::Surface, c("#fff0e0"), &[Part::Muted]);
        assert_eq!(after.muted, "#123456");
        assert_ne!(after.line, own.line);
    }

    #[test]
    fn it_is_known_later_which_ones_were_chosen_by_hand() {
        let all = paint(&plain(), Part::Surface, c("#fff8f0"), &[]);
        assert_eq!(chosen_by_hand(&all), []);
        let own = paint(&all, Part::Line, c("#ff0000"), &[]);
        assert_eq!(chosen_by_hand(&own), [Part::Line]);
        assert_eq!(
            chosen_by_hand(&plain()),
            [],
            "a copy that nobody has touched"
        );
    }

    #[test]
    fn says_what_does_not_read() {
        let grey = paint(&plain(), Part::Text, c("#bbbbbb"), &[]);
        assert_eq!(reading(Part::Text, &grey), Some(Reading::Badly));
        assert_eq!(reading(Part::Surface, &grey), None);
        let pale = paint(&plain(), Part::Accent, c("#fff3b0"), &[]);
        assert_eq!(reading(Part::Accent, &pale), Some(Reading::Badly));
        assert_eq!(reading(Part::OnAccent, &pale), Some(Reading::VeryWell));
    }

    #[test]
    fn a_colour_that_is_not_one_stops_nothing() {
        let broken = Palette {
            surface: "nothing".into(),
            ..plain()
        };
        assert_eq!(reading(Part::Text, &broken), None);
        assert_eq!(chosen_by_hand(&broken), []);
        let painted = paint(&broken, Part::Accent, c("#112233"), &[]);
        assert_eq!(painted.accent, "#112233");
    }
}
