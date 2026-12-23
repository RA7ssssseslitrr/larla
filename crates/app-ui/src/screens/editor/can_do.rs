//! «What it can do»: what a skill or an assistant needs, in plain words, and what for.

use leptos::prelude::*;
use library_core::permissions::{MAX_PURPOSE, tidy_site};
use library_core::{ItemKind, PermissionId};

use super::model::Writing;
use super::needs::Need;
use crate::dom::uid;
use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon, of_permission};
use crate::ui::{Checkbox, Field, Group, TagField};

#[component]
pub fn CanDo(writing: Writing) -> impl IntoView {
    let needs = writing.fields.needs;
    let nothing = Signal::derive(move || needs.with(|n| n.nothing));
    let help = t(match writing.kind {
        ItemKind::Plugin | ItemKind::Flow => "editor.can_do_help_link",
        _ => "editor.can_do_help",
    });
    view! {
        <div class="can-do" data-field="permissions">
            <Group title=t("editor.can_do") note=help>
                <div class="can-do-row">
                    <Checkbox
                        label=t("editor.can_do_nothing")
                        hint=t("editor.can_do_nothing_help")
                        on=nothing
                        on_change=move |on: bool| needs.update(|n| n.set_nothing(on))
                    />
                </div>
                {PermissionId::ALL.iter().map(|id| view! { <One writing id=*id /> }).collect_view()}
            </Group>
            <p class="field-help has-error-text" aria-live="polite">{writing.error_of("permissions")}</p>
        </div>
    }
}

#[component]
fn One(writing: Writing, id: PermissionId) -> impl IntoView {
    let needs = writing.fields.needs;
    let part = move |read: fn(&Need) -> String| {
        Memo::new(move |_| {
            needs.with(|n| {
                n.all
                    .iter()
                    .find(|n| n.id == id)
                    .map(read)
                    .unwrap_or_default()
            })
        })
    };
    let on = Memo::new(move |_| needs.with(|n| n.all.iter().any(|n| n.id == id && n.on)));
    let purpose = part(|n| n.purpose.clone());
    let sites = Memo::new(move |_| {
        needs.with(|n| {
            n.all
                .iter()
                .find(|n| n.id == id)
                .map(|n| n.sites.clone())
                .unwrap_or_default()
        })
    });
    // The text seems to need it and nobody has said so.
    let clue = Memo::new(move |_| {
        if on.get() {
            return None;
        }
        writing.checks.with(|c| {
            c.ready()?
                .safety
                .iter()
                .find(|f| {
                    f.code == "undeclared_permission"
                        && f.values.first().map(String::as_str) == Some(id.as_str())
                })
                .map(|f| f.excerpt.clone().unwrap_or_default())
        })
    });
    let set_on = move |on: bool| needs.update(|n| n.set(id, |one| one.on = on));
    view! {
        <div class="can-do-row" class:suggested=move || clue.with(Option::is_some)>
            <div class="can-do-what">
                <Checkbox label=i18n::permission(id) on on_change=set_on />
                <Glyph icon=of_permission(id) />
            </div>
            {move || {
                clue.get()
                    .map(|clue| {
                        view! {
                            <p class="can-do-clue">
                                <Glyph icon=Icon::Info />
                                <span>{tf("editor.can_do_clue", &[("clue", &clue)])}</span>
                            </p>
                        }
                    })
            }}
            {move || on.get().then(|| view! { <Reason writing id purpose sites /> })}
        </div>
    }
}

/// What for, and where if it goes on the internet.
#[component]
fn Reason(
    writing: Writing,
    id: PermissionId,
    purpose: Memo<String>,
    sites: Memo<Vec<String>>,
) -> impl IntoView {
    let needs = writing.fields.needs;
    let field = uid("purpose");
    let write = move |event| {
        let text = event_target_value(&event);
        needs.update(|n| n.set(id, |one| one.purpose = text));
    };
    let set_sites =
        move |all: Vec<String>| needs.update(|n| n.set(id, |one| one.sites = tidy(all)));
    view! {
        <div class="can-do-more">
            <Field label=t("editor.purpose") control=field.clone()>
                <input
                    class="input"
                    type="text"
                    id=field
                    autocomplete="off"
                    maxlength=MAX_PURPOSE as u32
                    placeholder=purpose_example(id)
                    prop:value=move || purpose.get()
                    on:input=write
                />
            </Field>
            {(id == PermissionId::Internet)
                .then(|| {
                    view! {
                        <TagField
                            label=t("editor.sites")
                            values=sites
                            hint=t("editor.sites_help")
                            on_change=set_sites
                        />
                    }
                })}
        </div>
    }
}

/// Pasting a whole address leaves its site, once.
fn tidy(sites: Vec<String>) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for site in sites.iter().map(|s| tidy_site(s)) {
        if !site.is_empty() && !all.contains(&site) {
            all.push(site);
        }
    }
    all
}

fn purpose_example(id: PermissionId) -> String {
    t(match id {
        PermissionId::ReadFiles => "editor.purpose_read_files",
        PermissionId::ChangeFiles => "editor.purpose_change_files",
        PermissionId::Internet => "editor.purpose_internet",
        PermissionId::RunPrograms => "editor.purpose_run_programs",
        PermissionId::ReadAccounts => "editor.purpose_read_accounts",
        PermissionId::ActForYou => "editor.purpose_act_for_you",
    })
}
