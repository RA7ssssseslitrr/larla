//! What the AIs of this computer can do with the libraries. It starts closed.

use app_shared::LibraryInfo;
use leptos::prelude::*;

use super::words;
use crate::i18n::{self, t, tf};
use crate::parts::LibraryDot;
use crate::state::app;
use crate::ui::{Group, Mood, Notice, Select, Switch};

#[component]
pub fn Access() -> impl IntoView {
    let app = app();
    let on = Memo::new(move |_| app.settings.with(|s| s.ai.enabled));
    let change = move |to: bool| {
        let libraries = app.libraries.get_untracked();
        app.change_settings(|s| {
            if to {
                words::turn_on(&mut s.ai, &libraries);
            } else {
                s.ai.enabled = false;
            }
        });
    };
    view! {
        <Group title=t("ai.access")>
            <div class="ai-line">
                <Switch label=t("ai.enable") hint=t("ai.enable_help") on=on on_change=change />
            </div>
        </Group>
        {move || on.get().then(|| view! { <Libraries /> <Writing /> })}
    }
}

#[component]
fn Libraries() -> impl IntoView {
    let app = app();
    let none = Memo::new(move |_| {
        let ai = app.settings.with(|s| s.ai.libraries.clone());
        app.libraries
            .with(|all| !all.iter().any(|l| ai.contains(&l.id)))
    });
    let key = |l: &LibraryInfo| (l.id.clone(), l.name.clone(), l.color.clone(), l.trusted);
    view! {
        <Group title=t("ai.read") note=t("ai.read_note")>
            <For each=move || app.libraries.get() key=key let:library>
                <LibrarySwitch library />
            </For>
        </Group>
        {move || none.get().then(|| view! { <Notice mood=Mood::Warn><p>{t("ai.read_none")}</p></Notice> })}
    }
}

#[component]
fn LibrarySwitch(library: LibraryInfo) -> impl IntoView {
    let app = app();
    let id = StoredValue::new(library.id.clone());
    let on = Memo::new(move |_| {
        app.settings
            .with(|s| id.with_value(|id| s.ai.libraries.contains(id)))
    });
    // Whoever writes in it could give orders to the AI.
    let others = library.is_of_strangers();
    view! {
        <div class="ai-line ai-library">
            <LibraryDot color=library.color.clone() />
            <Switch
                label=i18n::library_name(&library)
                hint=if others { t("ai.read_untrusted") } else { String::new() }
                on=on
                on_change=move |on: bool| app.change_settings(|s| words::let_read(&mut s.ai, &id.get_value(), on))
            />
        </div>
    }
}

#[component]
fn Writing() -> impl IntoView {
    let app = app();
    let value = Memo::new(move |_| {
        let ai = app.settings.with(|s| s.ai.clone());
        app.libraries.with(|all| words::writes_to(&ai, all))
    });
    let options = Memo::new(move |_| {
        let ai = app.settings.with(|s| s.ai.clone());
        let mut options = vec![(None, t("ai.write_nowhere"))];
        app.libraries.with(|all| {
            let places = words::can_write(&ai, all);
            options.extend(
                places
                    .iter()
                    .map(|l| (Some(l.id.clone()), i18n::library_name(l))),
            );
        });
        options
    });
    let shared = Memo::new(move |_| {
        let ai = app.settings.with(|s| s.ai.clone());
        app.libraries
            .with(|all| words::shared_since(&ai, all).map(i18n::library_name))
    });
    view! {
        {move || {
            shared
                .get()
                .map(|name| {
                    view! {
                        <Notice title=tf("ai.write_shared", &[("library", &name)])>
                            <p>{t("ai.write_shared_text")}</p>
                        </Notice>
                    }
                })
        }}
        <Group title=t("ai.write") note=t("ai.write_note")>
            <div class="row-form">
                <Select
                    label=t("ai.write")
                    hide_label=true
                    value=value
                    options=options
                    hint=t("ai.write_why")
                    on_change=move |to| app.change_settings(|s| s.ai.write_to = to)
                />
            </div>
        </Group>
    }
}
