//! What this program is, its version, its licenses and where to get help.

use app_shared::{AppInfo, CopyText, OpenLink, PROJECT_URL};
use leptos::prelude::*;

use super::SectionHead;
use super::updates::{OnlyVersion, Updates};
use crate::i18n::t;
use crate::icons::{Glyph, Icon};
use crate::nav::Route;
use crate::state::app;
use crate::ui::{Button, Group, Row, RowLink, TechnicalDetails};

#[component]
pub fn AboutSection() -> impl IntoView {
    let info = app().info.get_untracked();
    info.map(|info| {
        let details = details(&info);
        let copied = details.clone();
        let folder = info.data_dir.clone();
        view! {
            <SectionHead title=t("settings.section_about") />
            <div class="about-name">
                <span class="about-mark" aria-hidden="true">
                    <Glyph icon=Icon::Library />
                </span>
                <div>
                    <p class="about-title">{info.name.clone()}</p>
                    <p class="muted">{t("settings.about_text")}</p>
                </div>
            </div>
            {if info.updates {
                view! { <Updates version=info.version.clone() /> }.into_any()
            } else {
                view! { <OnlyVersion version=info.version.clone() /> }.into_any()
            }}
            <Group title=t("settings.help")>
                <Row title=t("settings.help_ask") text=t("settings.help_ask_text") attr:data-setting="help">
                    <Outside url=format!("{PROJECT_URL}/issues") />
                </Row>
                <div class="nested-row" data-setting="see_welcome">
                    <RowLink to=Route::Welcome title=t("settings.see_welcome") text=t("settings.see_welcome_text") />
                </div>
            </Group>
            <Group title=t("settings.license") note=t("settings.license_note") attr:data-setting="license">
                <Row title=t("settings.license_program") text=t("settings.license_program_text")>
                    <Outside url=format!("{PROJECT_URL}/blob/HEAD/LICENSE") />
                </Row>
                <Row title=t("settings.license_texts") text=t("settings.license_texts_text")>
                    <Outside url=format!("{PROJECT_URL}/blob/HEAD/LICENSE-CONTENT") />
                </Row>
            </Group>
            <div class="about-technical" data-setting="technical">
                <TechnicalDetails>
                    <pre>{details}</pre>
                    <pre>{format!("data: {folder}")}</pre>
                    <Button
                        icon=Icon::Copy
                        on_press=move || {
                            app()
                                .run_then(
                                    CopyText { text: copied.clone() },
                                    |()| app().toasts.done(t("settings.technical_copied")),
                                );
                        }
                    >
                        {t("settings.technical_copy")}
                    </Button>
                </TechnicalDetails>
            </div>
        }
    })
}

/// A page of the project, in the browser.
#[component]
fn Outside(url: String) -> impl IntoView {
    view! {
        <Button icon=Icon::External on_press=move || app().run(OpenLink { url: url.clone() })>
            {t("common.open")}
        </Button>
    }
}

/// For a message asking for help. Without the folder, which usually has the name of the person.
fn details(info: &AppInfo) -> String {
    let yes = |on: bool| if on { "yes" } else { "no" };
    [
        format!("{} {}", info.name, info.version),
        format!("system: {}", info.platform),
        format!("language: {}", crate::i18n::lang().as_str()),
        format!("keychain: {}", yes(info.keychain)),
        format!("updates: {}", yes(info.updates)),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_copied_to_ask_for_help_does_not_say_who_it_is() {
        let info = AppInfo {
            name: "Program".into(),
            version: "1.0.0".into(),
            platform: "windows".into(),
            data_dir: r"C:\Users\somebody\data".into(),
            system_language: library_core::Lang::En,
            keychain: true,
            community_online: false,
            sign_in_with_code: false,
            updates: false,
            quick_command: None,
        };
        let text = details(&info);
        assert!(text.contains("1.0.0") && text.contains("windows"));
        assert!(!text.contains("somebody"));
    }
}
