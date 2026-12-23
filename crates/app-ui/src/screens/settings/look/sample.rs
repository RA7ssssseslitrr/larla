//! A small window with the colours of a theme, to see it without wearing it.

use app_shared::{Look, Theme};
use leptos::html;
use leptos::prelude::*;

use crate::dom;
use crate::i18n::t;
use crate::icons::{Glyph, Icon};
use crate::theme::{Conditions, colors};

/// What there is inside: enough to judge the text, the buttons and the notices.
#[component]
pub fn SampleWindow() -> impl IntoView {
    view! {
        <span class="sample-side">
            <span class="sample-link sample-here"><Glyph icon=Icon::Home />{t("common.home")}</span>
            <span class="sample-link"><Glyph icon=Icon::Star />{t("common.favorites")}</span>
            <span class="sample-link"><Glyph icon=Icon::Library />{t("common.libraries")}</span>
        </span>
        <span class="sample-page">
            <span class="sample-title">{t("settings.sample_title")}</span>
            <span>{t("settings.sample_text")}</span>
            <span class="muted">{t("settings.sample_small")}</span>
            <span class="sample-button">{t("settings.sample_button")}</span>
        </span>
    }
}

/// The same with the colours of `theme`, whatever the program is wearing.
#[component]
pub fn ThemeSample(#[prop(into)] theme: Signal<Theme>, dark: bool) -> impl IntoView {
    let node = NodeRef::<html::Span>::new();
    Effect::new(move |_| {
        let Some(sample) = node.get() else { return };
        let look = theme.with(|theme| Look {
            // With another name, so that it is never taken for one of those that come with the program.
            theme: "sample".into(),
            custom_themes: vec![Theme {
                id: "sample".into(),
                ..theme.clone()
            }],
            ..Look::default()
        });
        let now = Conditions {
            dark,
            more_contrast: false,
        };
        for (name, value) in colors(&look, now).css() {
            dom::set_property(&sample, name, &value);
        }
    });
    view! {
        <span class="sample" aria-hidden="true" node_ref=node>
            <SampleWindow />
        </span>
    }
}
