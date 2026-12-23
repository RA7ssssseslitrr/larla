//! From the choices of the person (`Look`) to colours. Pure Rust: the browser part is in `look.rs`.
//!
//! Whatever the person chooses —an accent, somebody else's theme, a dark picture behind the panels— the text stays
//! readable: every colour that carries text is moved towards black or white until it reaches the contrast it needs.

use app_shared::{BackgroundKind, Look, Palette, Theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

const BLACK: Rgb = Rgb(0, 0, 0);
const WHITE: Rgb = Rgb(255, 255, 255);

impl Rgb {
    /// `#rrggbb` only. Colours arrive from files of other people: nothing else is ever handed to the style of the page.
    pub fn parse(text: &str) -> Option<Rgb> {
        let digits = text.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let part = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();
        Some(Rgb(part(0)?, part(2)?, part(4)?))
    }

    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }

    fn with_alpha(self, alpha: f32) -> String {
        format!("rgb({} {} {} / {:.3})", self.0, self.1, self.2, alpha)
    }

    /// `amount` 0 is `self`, 1 is `other`.
    pub fn mix(self, other: Rgb, amount: f32) -> Rgb {
        let one = |a: u8, b: u8| {
            (f32::from(a) + (f32::from(b) - f32::from(a)) * amount)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Rgb(
            one(self.0, other.0),
            one(self.1, other.1),
            one(self.2, other.2),
        )
    }

    fn luminance(self) -> f32 {
        let one = |c: u8| {
            let c = f32::from(c) / 255.0;
            if c <= 0.040_45 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * one(self.0) + 0.7152 * one(self.1) + 0.0722 * one(self.2)
    }
}

/// The contrast ratio of WCAG, from 1 to 21.
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let (a, b) = (a.luminance() + 0.05, b.luminance() + 0.05);
    if a > b { a / b } else { b / a }
}

pub fn worst(color: Rgb, behind: &[Rgb]) -> f32 {
    behind
        .iter()
        .map(|b| contrast(color, *b))
        .fold(21.0, f32::min)
}

/// `color`, moved as little as possible towards black or white until it reads on everything in `behind`.
pub fn readable(color: Rgb, behind: &[Rgb], minimum: f32) -> Rgb {
    let mut best = (worst(color, behind), color);
    for step in 0..=50 {
        for end in [BLACK, WHITE] {
            let tried = color.mix(end, step as f32 / 50.0);
            let ratio = worst(tried, behind);
            if ratio >= minimum {
                return tried;
            }
            if ratio > best.0 {
                best = (ratio, tried);
            }
        }
    }
    best.1
}

/// Text for on top of `fill`: the one the theme prefers if it reads, otherwise black or white (one always does).
pub fn text_on(fill: Rgb, preferred: Option<Rgb>) -> Rgb {
    match preferred {
        Some(p) if contrast(p, fill) >= 4.5 => p,
        _ if contrast(WHITE, fill) >= contrast(BLACK, fill) => WHITE,
        _ => BLACK,
    }
}

type Row = [&'static str; 11];

/// Identifier, light and dark: ground, surface, raised, line, text, muted, accent, on accent, good, warn, bad.
const BUILT_IN: &[(&str, Row, Row)] = &[
    (
        "default",
        [
            "#eceef2", "#ffffff", "#f4f5f8", "#d9dce3", "#1c1e22", "#5a606b", "#2a5fc4", "#ffffff",
            "#1f7444", "#805300", "#b3261e",
        ],
        [
            "#141518", "#1c1e22", "#282b31", "#383c44", "#eceef1", "#a5abb6", "#79a5f5", "#0b1220",
            "#6cc48d", "#e0b05a", "#f4968e",
        ],
    ),
    (
        "forest",
        [
            "#e2ebe4", "#fbfdfb", "#eef4ef", "#cbd8ce", "#17231c", "#4b5d52", "#2f6f5e", "#ffffff",
            "#2a6e36", "#7a5000", "#a8322a",
        ],
        [
            "#0f1713", "#16201b", "#212e27", "#33443b", "#e6efe9", "#9fb3a7", "#7cc4ab", "#0a1a14",
            "#86cc8f", "#dcb566", "#f09a90",
        ],
    ),
    (
        "sea",
        [
            "#dbeaee", "#f9fdfe", "#e9f3f6", "#bcd4da", "#0d262d", "#435e67", "#0a6780", "#ffffff",
            "#1b6e4d", "#745100", "#ac2f33",
        ],
        [
            "#0a161c", "#102029", "#1b313c", "#2c4754", "#e0eff3", "#96b3bd", "#5fc3dc", "#03181f",
            "#6fcba2", "#e2b865", "#f59a98",
        ],
    ),
    (
        "dusk",
        [
            "#e6e4f4", "#fcfbff", "#f1eff9", "#d0ccea", "#1d1936", "#585374", "#5a45b8", "#ffffff",
            "#27704a", "#7b5000", "#ad2a49",
        ],
        [
            "#121126", "#1a1931", "#282646", "#3f3c64", "#ebe9fb", "#aeaad0", "#b0a2ff", "#160f36",
            "#7dcba0", "#e4b769", "#f797ab",
        ],
    ),
    (
        "plum",
        [
            "#efe6ec", "#fffafd", "#f7eff4", "#dccbd6", "#2a1824", "#67515f", "#8c2f69", "#ffffff",
            "#2f6d3d", "#7d4f00", "#b0231f",
        ],
        [
            "#1a1119", "#241922", "#332531", "#4a3744", "#f4e9f0", "#bba5b4", "#eb9ac9", "#2a0c1d",
            "#8fcb95", "#e5b565", "#f79a8f",
        ],
    ),
    (
        "sand",
        [
            "#eae4d6", "#fffdf8", "#f5f0e4", "#d8cfba", "#2a2417", "#635942", "#35508f", "#ffffff",
            "#3c6b2c", "#7c4f00", "#a5321f",
        ],
        [
            "#19160f", "#231f16", "#322d20", "#4b4431", "#f3ecdb", "#baae94", "#9db4ee", "#10182e",
            "#a5c97f", "#e6b45f", "#f29c84",
        ],
    ),
    (
        "ink",
        [
            "#efefef", "#ffffff", "#f5f5f5", "#d2d2d2", "#0a0a0a", "#525252", "#1a1a1a", "#ffffff",
            "#1c6b38", "#745000", "#a81e1e",
        ],
        [
            "#000000", "#0e0e0e", "#1f1f1f", "#3d3d3d", "#f6f6f6", "#adadad", "#f0f0f0", "#000000",
            "#7bcf98", "#e5bb63", "#ff9b93",
        ],
    ),
    (
        "contrast",
        [
            "#ffffff", "#ffffff", "#ebebeb", "#000000", "#000000", "#262626", "#0033aa", "#ffffff",
            "#00501b", "#533400", "#850000",
        ],
        [
            "#000000", "#000000", "#1c1c1c", "#ffffff", "#ffffff", "#e2e2e2", "#ffe14d", "#000000",
            "#86ffac", "#ffd75c", "#ffaca5",
        ],
    ),
];

/// The backgrounds that `styles/backgrounds.css` draws.
pub const BACKGROUNDS: &[&str] = &["hills", "waves", "letter", "dots", "glow", "facets"];

/// Accents to choose from. All of them have the same strength, so each one reads in every theme, light and dark, without
/// being corrected, and takes white letters. People see `settings.accent_<name>`.
pub const ACCENTS: &[(&str, &str)] = &[
    ("blue", "#1f73e7"),
    ("teal", "#00857e"),
    ("green", "#1e8843"),
    ("amber", "#a76900"),
    ("orange", "#c85203"),
    ("red", "#db393b"),
    ("pink", "#d5377a"),
    ("purple", "#a251d4"),
    ("indigo", "#7561eb"),
    ("graphite", "#707783"),
];

/// The themes that come with the program. Their `name` is their identifier: people see `settings.theme_<id>`.
pub fn built_in_themes() -> Vec<Theme> {
    let palette = |r: &Row| Palette {
        ground: r[0].into(),
        surface: r[1].into(),
        raised: r[2].into(),
        line: r[3].into(),
        text: r[4].into(),
        muted: r[5].into(),
        accent: r[6].into(),
        on_accent: r[7].into(),
        good: r[8].into(),
        warn: r[9].into(),
        bad: r[10].into(),
    };
    BUILT_IN
        .iter()
        .map(|(id, light, dark)| Theme {
            id: (*id).into(),
            name: (*id).into(),
            light: palette(light),
            dark: palette(dark),
        })
        .collect()
}

/// The theme in use: one of the person, one built in, or the default if it no longer exists.
pub fn theme_of(look: &Look) -> Theme {
    let built_in = built_in_themes();
    let find = |list: &[Theme], id: &str| list.iter().find(|t| t.id == id).cloned();
    find(&built_in, &look.theme)
        .or_else(|| find(&look.custom_themes, &look.theme))
        .or_else(|| find(&built_in, "default"))
        .unwrap_or_else(|| built_in[0].clone())
}

/// What the system asks for, besides what the person chose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Conditions {
    pub dark: bool,
    /// `prefers-contrast: more`.
    pub more_contrast: bool,
}

/// The colours of the page, as CSS custom properties.
#[derive(Clone, Debug, PartialEq)]
pub struct Colors {
    pub surface: Rgb,
    pub ground: Rgb,
    pub raised: Rgb,
    pub line: Rgb,
    pub field_line: Rgb,
    pub text: Rgb,
    pub muted: Rgb,
    pub accent: Rgb,
    pub on_accent: Rgb,
    pub accent_text: Rgb,
    pub good: Rgb,
    pub warn: Rgb,
    pub bad: Rgb,
    /// How much of the background each kind of panel lets through, from 0 to 1.
    pub side_through: f32,
    pub panel_through: f32,
}

/// `styles/shell.css` flattens whatever is behind a panel into this range before it is seen through it
/// (`contrast(.4)`, then `brightness(1.4)` or `brightness(.45)`), so the worst case is known whatever the picture.
const BEHIND_LIGHT: [Rgb; 2] = [Rgb(107, 107, 107), Rgb(250, 250, 250)];
const BEHIND_DARK: [Rgb; 2] = [Rgb(34, 34, 34), Rgb(81, 81, 81)];

/// How strong the background of a chosen row is.
const SELECTED: f32 = 0.13;

pub fn colors(look: &Look, now: Conditions) -> Colors {
    let theme = theme_of(look);
    let fallback = theme_of(&Look::default());
    let (palette, spare) = if now.dark {
        (&theme.dark, &fallback.dark)
    } else {
        (&theme.light, &fallback.light)
    };
    let pick = |value: &str, spare: &str| {
        Rgb::parse(value)
            .or_else(|| Rgb::parse(spare))
            .unwrap_or(BLACK)
    };

    let ground = pick(&palette.ground, &spare.ground);
    let surface = pick(&palette.surface, &spare.surface);
    let raised = pick(&palette.raised, &spare.raised);

    let through = if look.background.kind == BackgroundKind::None || now.more_contrast {
        0.0
    } else {
        f32::from(look.background.see_through.min(60)) / 100.0
    };
    let (side_through, panel_through) = (through, through * 0.4);

    let chosen = look.accent.as_deref().and_then(Rgb::parse);
    let accent = readable(
        chosen.unwrap_or_else(|| pick(&palette.accent, &spare.accent)),
        &[surface, ground, raised],
        3.0,
    );
    let on_accent = text_on(
        accent,
        if chosen.is_none() {
            Rgb::parse(&palette.on_accent)
        } else {
            // Black would also read on many middle tones, but white is what people expect on a button.
            Some(WHITE)
        },
    );

    // Everything that text can be on: the flat colours, what the panels let through, and all of that when chosen.
    let mut behind = vec![surface, ground, raised];
    if through > 0.0 {
        for end in if now.dark { BEHIND_DARK } else { BEHIND_LIGHT } {
            behind.push(ground.mix(end, side_through));
            behind.push(surface.mix(end, panel_through));
        }
    }
    let selected: Vec<Rgb> = behind.iter().map(|b| b.mix(accent, SELECTED)).collect();
    behind.extend(selected);

    let (normal, soft) = if now.more_contrast {
        (10.0, 7.0)
    } else {
        (7.0, 4.5)
    };
    let text = readable(pick(&palette.text, &spare.text), &behind, normal);
    let muted = readable(pick(&palette.muted, &spare.muted), &behind, soft);
    let accent_text = readable(accent, &behind, soft);
    let state = |value: &str, spare: &str| readable(pick(value, spare), &behind, soft);
    let line = pick(&palette.line, &spare.line);
    let field_line = readable(line, &[surface, raised, ground], 3.0);

    Colors {
        good: state(&palette.good, &spare.good),
        warn: state(&palette.warn, &spare.warn),
        bad: state(&palette.bad, &spare.bad),
        line: if now.more_contrast { field_line } else { line },
        surface,
        ground,
        raised,
        field_line,
        text,
        muted,
        accent,
        on_accent,
        accent_text,
        side_through,
        panel_through,
    }
}

impl Colors {
    pub fn css(&self) -> Vec<(&'static str, String)> {
        // Where the detail rests: between the ground and the panels.
        let desk = self.surface.mix(self.ground, 0.55);
        vec![
            ("--ground", self.ground.hex()),
            ("--surface", self.surface.hex()),
            ("--raised", self.raised.hex()),
            ("--desk", desk.with_alpha(1.0 - self.panel_through)),
            ("--panel", self.surface.with_alpha(1.0 - self.panel_through)),
            ("--side", self.ground.with_alpha(1.0 - self.side_through)),
            ("--line", self.line.hex()),
            ("--field-line", self.field_line.hex()),
            ("--text", self.text.hex()),
            ("--muted", self.muted.hex()),
            ("--accent", self.accent.hex()),
            ("--on-accent", self.on_accent.hex()),
            ("--accent-text", self.accent_text.hex()),
            ("--accent-soft", self.accent.with_alpha(SELECTED)),
            ("--accent-faint", self.accent.with_alpha(0.07)),
            ("--hover", self.text.with_alpha(0.06)),
            ("--press", self.text.with_alpha(0.11)),
            ("--good", self.good.hex()),
            ("--good-soft", self.good.with_alpha(0.10)),
            ("--warn", self.warn.hex()),
            ("--warn-soft", self.warn.with_alpha(0.10)),
            ("--bad", self.bad.hex()),
            ("--bad-soft", self.bad.with_alpha(0.09)),
        ]
    }
}

/// The colour of a library, if it is one: it comes from a file that another person may have written.
pub fn safe_color(text: &str) -> Option<String> {
    Rgb::parse(text).map(Rgb::hex)
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_shared::Background;

    fn c(text: &str) -> Rgb {
        Rgb::parse(text).unwrap_or_else(|| panic!("{text} is not a colour"))
    }

    #[test]
    fn contrast_is_the_one_of_wcag() {
        assert!((contrast(BLACK, WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(c("#777777"), WHITE) - 4.48).abs() < 0.01);
    }

    #[test]
    fn only_six_digit_colours_are_read() {
        for bad in [
            "",
            "#",
            "#fff",
            "red",
            "#12345g",
            "#1234567",
            "url(x)",
            "#ñ2345",
            "#12345 ",
            "; color: red",
        ] {
            assert_eq!(Rgb::parse(bad), None, "{bad}");
            assert_eq!(safe_color(bad), None);
        }
        assert_eq!(safe_color("#AbCdEf").as_deref(), Some("#abcdef"));
    }

    #[test]
    fn every_palette_reads_as_it_was_designed() {
        let themes = built_in_themes();
        assert!(themes.len() >= 6);
        for theme in themes {
            for (mode, p) in [("light", &theme.light), ("dark", &theme.dark)] {
                let behind = [c(&p.ground), c(&p.surface), c(&p.raised)];
                let check = |what: &str, color: &str, minimum: f32| {
                    let ratio = worst(c(color), &behind);
                    assert!(
                        ratio >= minimum,
                        "{} {mode}: {what} {ratio:.2} < {minimum}",
                        theme.id
                    );
                };
                check("text", &p.text, 10.0);
                check("muted", &p.muted, 4.5);
                check("accent", &p.accent, 4.5);
                check("good", &p.good, 4.5);
                check("warn", &p.warn, 4.5);
                check("bad", &p.bad, 4.5);
                let on = contrast(c(&p.on_accent), c(&p.accent));
                assert!(on >= 4.5, "{} {mode}: on accent {on:.2}", theme.id);
            }
        }
    }

    /// Text, over anything it can be over.
    fn assert_readable(look: &Look, now: Conditions, minimum: f32) {
        let got = colors(look, now);
        let mut behind = vec![got.surface, got.ground, got.raised];
        for end in if now.dark { BEHIND_DARK } else { BEHIND_LIGHT } {
            behind.push(got.ground.mix(end, got.side_through));
            behind.push(got.surface.mix(end, got.panel_through));
        }
        for color in [
            got.text,
            got.muted,
            got.accent_text,
            got.good,
            got.warn,
            got.bad,
        ] {
            assert!(
                worst(color, &behind) >= minimum - 0.01,
                "{look:?} {now:?} {color:?} {}",
                worst(color, &behind)
            );
        }
        assert!(
            contrast(got.on_accent, got.accent) >= 4.5,
            "{look:?} {now:?}"
        );
        assert!(worst(got.accent, &[got.surface, got.ground, got.raised]) >= 3.0);
        assert!(worst(got.field_line, &[got.surface, got.raised]) >= 3.0);
    }

    fn every_condition() -> impl Iterator<Item = Conditions> {
        [false, true].into_iter().flat_map(|dark| {
            [false, true].map(|more_contrast| Conditions {
                dark,
                more_contrast,
            })
        })
    }

    #[test]
    fn any_accent_is_corrected_until_it_reads() {
        for accent in [
            "#ffff00",
            "#ffffff",
            "#000000",
            "#ff0000",
            "#00ff00",
            "#0000ff",
            "#7f7f7f",
            "#ffd1dc",
            "#101010",
            "not a colour",
        ] {
            for theme in built_in_themes() {
                let look = Look {
                    theme: theme.id,
                    accent: Some(accent.into()),
                    ..Look::default()
                };
                for now in every_condition() {
                    assert_readable(&look, now, 4.5);
                }
            }
        }
    }

    #[test]
    fn the_suggested_accents_read_in_every_theme_as_they_are() {
        for (name, accent) in ACCENTS {
            for theme in built_in_themes() {
                let look = Look {
                    theme: theme.id.clone(),
                    accent: Some((*accent).into()),
                    ..Look::default()
                };
                for dark in [false, true] {
                    let now = Conditions {
                        dark,
                        more_contrast: false,
                    };
                    let got = colors(&look, now);
                    assert_eq!(got.accent, c(accent), "{name} in {} dark={dark}", theme.id);
                    assert_eq!(got.on_accent, WHITE, "{name} in {}", theme.id);
                }
            }
        }
    }

    #[test]
    fn text_reads_over_any_picture_even_with_the_most_see_through_panels() {
        for theme in built_in_themes() {
            for see_through in [0, 20, 60, 255] {
                let background = Background {
                    kind: BackgroundKind::Picture,
                    name: String::new(),
                    blur: 0,
                    see_through,
                };
                let look = Look {
                    theme: theme.id.clone(),
                    background,
                    ..Look::default()
                };
                for now in every_condition() {
                    assert_readable(&look, now, 4.5);
                }
            }
        }
    }

    #[test]
    fn a_theme_of_somebody_else_with_bad_colours_still_reads() {
        let same = "#808080".to_string();
        let broken = Palette {
            ground: same.clone(),
            surface: "javascript:alert(1)".into(),
            raised: same.clone(),
            line: same.clone(),
            text: same.clone(),
            muted: same.clone(),
            accent: same.clone(),
            on_accent: same.clone(),
            good: String::new(),
            warn: same.clone(),
            bad: same,
        };
        let theme = Theme {
            id: "mine".into(),
            name: "Mine".into(),
            light: broken.clone(),
            dark: broken,
        };
        let look = Look {
            theme: "mine".into(),
            custom_themes: vec![theme],
            ..Look::default()
        };
        let got = colors(&look, Conditions::default());
        assert_eq!(
            got.surface, WHITE,
            "a colour that is not one falls back to the default theme"
        );
        // Grey ground and white panels: what reads on both is close to black.
        assert!(contrast(got.text, c("#808080")) >= 4.5);
        for (_, value) in got.css() {
            assert!(!value.contains("javascript"));
        }
    }

    #[test]
    fn a_theme_that_no_longer_exists_is_the_default_one() {
        assert_eq!(
            theme_of(&Look {
                theme: "gone".into(),
                ..Look::default()
            })
            .id,
            "default"
        );
    }

    #[test]
    fn a_theme_cannot_take_the_place_of_a_built_in_one() {
        let mut fake = theme_of(&Look {
            theme: "ink".into(),
            ..Look::default()
        });
        fake.id = "default".into();
        assert_ne!(
            theme_of(&Look {
                custom_themes: vec![fake.clone()],
                ..Look::default()
            }),
            fake
        );
    }
}
