//! Puts the look the person chose in the page. The colours are worked out in `theme.rs`; the rest are attributes of
//! `<html>` that `styles/tokens.css` reads.

use app_shared::{BackgroundKind, ColorMode, Corners, Density, FontChoice, GetBackground, Look};
use leptos::prelude::*;

use crate::dom;
use crate::state::App;
use crate::theme::{self, Conditions};
use crate::transport::call;

/// What the system says, followed while the program is open.
#[derive(Clone, Copy)]
pub struct System {
    pub dark: Signal<bool>,
    pub more_contrast: Signal<bool>,
}

impl System {
    pub(crate) fn follow() -> System {
        System {
            dark: dom::media("(prefers-color-scheme: dark)"),
            more_contrast: dom::media("(prefers-contrast: more)"),
        }
    }
}

pub fn is_dark(look: &Look, system: System) -> bool {
    match look.mode {
        ColorMode::System => system.dark.get(),
        ColorMode::Light => false,
        ColorMode::Dark => true,
    }
}

/// Follows the settings: any change is seen at once.
pub(crate) fn follow(app: App) {
    let look = Memo::new(move |_| app.settings.with(|s| s.look.clone()));

    Effect::new(move |_| {
        let look = look.get();
        let now = Conditions {
            dark: is_dark(&look, app.system),
            more_contrast: app.system.more_contrast.get(),
        };
        let Some(root) = dom::root() else { return };
        for (name, value) in theme::colors(&look, now).css() {
            dom::set_property(&root, name, &value);
        }
        dom::set_property(
            &root,
            "--text-size",
            &format!("{}%", look.text_size.clamp(80, 160)),
        );
        dom::set_property(
            &root,
            "--picture-blur",
            &format!("{}px", look.background.blur.min(40)),
        );
        for (name, value) in attributes(&look, now) {
            let _ = root.set_attribute(name, value);
        }
    });

    // The picture is big: it is asked for only when it is chosen, not with every change of colour.
    let has_picture =
        Memo::new(move |_| look.with(|l| l.background.kind == BackgroundKind::Picture));
    let version = app.picture_version;
    Effect::new(move |_| {
        version.track();
        if !has_picture.get() {
            return;
        }
        leptos::task::spawn_local(async move {
            let picture = call(GetBackground {})
                .await
                .ok()
                .flatten()
                .filter(|p| is_picture(p));
            let Some(root) = dom::root() else { return };
            let value = picture.map_or_else(|| "none".to_owned(), |p| format!("url(\"{p}\")"));
            dom::set_property(&root, "--picture", &value);
        });
    });
}

fn attributes(look: &Look, now: Conditions) -> [(&'static str, &'static str); 7] {
    let background = match look.background.kind {
        BackgroundKind::None => "none",
        BackgroundKind::Picture => "picture",
        BackgroundKind::BuiltIn => theme::BACKGROUNDS
            .iter()
            .copied()
            .find(|b| *b == look.background.name)
            .unwrap_or(theme::BACKGROUNDS[0]),
    };
    [
        ("data-mode", if now.dark { "dark" } else { "light" }),
        (
            "data-contrast",
            if now.more_contrast { "more" } else { "normal" },
        ),
        ("data-background", background),
        (
            "data-motion",
            if look.reduce_motion { "less" } else { "normal" },
        ),
        (
            "data-density",
            match look.density {
                Density::Compact => "compact",
                Density::Normal => "normal",
                Density::Roomy => "roomy",
            },
        ),
        (
            "data-corners",
            match look.corners {
                Corners::Square => "square",
                Corners::Soft => "soft",
                Corners::Round => "round",
            },
        ),
        (
            "data-font",
            match look.font {
                FontChoice::System => "system",
                FontChoice::Rounded => "rounded",
                FontChoice::Serif => "serif",
                FontChoice::Mono => "mono",
                FontChoice::Legible => "legible",
            },
        ),
    ]
}

/// A `data:` address of a picture, with nothing that could close the `url("…")` it goes into.
pub(crate) fn is_picture(address: &str) -> bool {
    let Some((kind, data)) = address
        .strip_prefix("data:image/")
        .and_then(|rest| rest.split_once(";base64,"))
    else {
        return false;
    };
    ["png", "jpeg", "webp"].contains(&kind)
        && data
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))
}

#[cfg(test)]
mod tests {
    use super::is_picture;

    #[test]
    fn only_pictures_inside_the_address_are_used() {
        assert!(is_picture("data:image/jpeg;base64,/9j/4AAQ+w=="));
        for bad in [
            "https://example.com/a.png",
            "data:text/html;base64,AAAA",
            "data:image/svg+xml;base64,AAAA",
            "data:image/png;base64,AAAA\") , url(\"https://example.com",
            "data:image/png,AAAA",
            "",
        ] {
            assert!(!is_picture(bad), "{bad}");
        }
    }
}
