//! The language, the name of the person and how the program stays at hand.

use leptos::html;
use leptos::prelude::*;
use library_core::Lang;

use super::{SectionHead, give_focus_back, keep_focus};
use crate::i18n::{self, t, tf};
use crate::nav::{Route, Section};
use crate::state::app;
use crate::ui::{Button, Go, Group, Keys, Select, Switch, TextField, Tone};

#[component]
pub fn GeneralSection() -> impl IntoView {
    let app = app();
    let name = RwSignal::new(app.settings.with_untracked(|s| s.author_name.clone()));
    Effect::new(move |before: Option<()>| {
        let name = name.get();
        // The first time it only reads what there was.
        if before.is_some() {
            app.change_settings(|s| s.author_name = name);
        }
    });
    let field = NodeRef::<html::Input>::new();
    // The name of the account is offered and not put by itself: it is what others will read under each text.
    let known = Memo::new(move |_| {
        app.account
            .with(|a| a.as_ref().and_then(|a| a.name.clone()))
            .filter(|n| !n.trim().is_empty() && name.with(|name| name.trim().is_empty()))
    });
    let use_known = move || {
        if let Some(known) = known.get_untracked() {
            name.set(known);
        }
        if let Some(field) = field.get_untracked() {
            let _ = field.focus();
        }
    };
    let quick = Signal::derive(move || app.settings.with(|s| s.shortcuts.quick_window.clone()));
    let by_hand = untrack(|| app.quick_command().is_some());
    let mut note = t("settings.at_hand_note");
    if !by_hand {
        // The command of the other systems also starts the program.
        note = i18n::both(&note, &t("settings.at_hand_note_open"));
    }

    view! {
        <SectionHead title=t("settings.section_general") />
        <Group>
            <div class="row row-select" data-setting="language">
                <LanguageSelect />
            </div>
            <div class="row row-select" data-setting="author_name">
                <TextField label=t("settings.author_name") value=name hint=t("settings.author_name_hint") max=80 node=field />
                <Show when=move || known.with(Option::is_some)>
                    <Button tone=Tone::Quiet class="author-known" on_press=use_known>
                        {move || known.get().map(|name| tf("settings.author_name_use", &[("name", &name)]))}
                    </Button>
                </Show>
            </div>
        </Group>
        <Group title=t("settings.at_hand") note=note>
            <Show when=move || by_hand>
                <div class="row">
                    <span class="row-text">
                        <span class="row-title">{t("settings.at_hand_quick")}</span>
                        <span class="row-sub">
                            {t("settings.keys_by_hand")} {i18n::gap()}
                            <Go to=Route::Settings(Section::Shortcuts) class="text-link">
                                {t("settings.keys_by_hand_how")}
                            </Go>
                        </span>
                    </span>
                </div>
            </Show>
            <Show when=move || !by_hand && quick.with(|q| !q.is_empty())>
                <div class="row at-hand">
                    <span class="row-text">{t("settings.at_hand_quick")}</span>
                    <span class="row-end"><Keys shortcut=quick /></span>
                    <Show when=move || !app.quick_keys_work()>
                        <p class="at-hand-idle">
                            {t("settings.keys_idle")} {i18n::gap()}
                            <Go to=Route::Settings(Section::Shortcuts) class="text-link">
                                {t("settings.quick_keys_choose")}
                            </Go>
                        </p>
                    </Show>
                </div>
            </Show>
            <div class="row" data-setting="keep_in_background">
                <Switch
                    label=t("settings.keep_in_background")
                    hint=t("settings.keep_in_background_hint")
                    on=move || app.settings.with(|s| s.running.keep_in_background)
                    on_change=move |on| app.change_settings(|s| s.running.keep_in_background = on)
                />
            </div>
            <div class="row" data-setting="open_at_login">
                <Switch
                    label=t("settings.open_at_login")
                    hint=t("settings.open_at_login_hint")
                    on=move || app.settings.with(|s| s.running.open_at_login)
                    on_change=move |on| app.change_settings(|s| s.running.open_at_login = on)
                />
            </div>
        </Group>
    }
}

/// The language of the interface. Whoever draws it puts it inside `data-setting="language"`: the whole window is drawn
/// again when it changes, and that is how the keyboard comes back here.
#[component]
pub fn LanguageSelect() -> impl IntoView {
    let app = app();
    let system = app
        .info
        .with_untracked(|i| i.as_ref().map_or(Lang::En, |i| i.system_language));
    let mut languages = vec![(
        None,
        tf(
            "settings.language_system",
            &[("name", &i18n::lang_name(system))],
        ),
    )];
    languages.extend(
        Lang::ALL
            .iter()
            .map(|l| (Some(*l), i18n::lang_name(*l).to_owned())),
    );

    give_focus_back();
    view! {
        <Select
            label=t("settings.language")
            value=move || app.settings.with(|s| s.language)
            options=languages
            on_change=move |language| {
                keep_focus("[data-setting=language] select");
                app.change_settings(|s| s.language = language);
            }
        />
    }
}
