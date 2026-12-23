use leptos::prelude::*;
use library_core::{Permission, PermissionId};

use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon, of_permission};
use crate::ui::{Badge, Group, Mood};

/// «What it can do», in plain words, for what acts on behalf of a person. It is what the author says: the program can
/// neither check it nor prevent it, and it says so.
#[component]
pub fn PermissionList(
    permissions: Option<Vec<Permission>>,
    /// The ones that the version of today does not ask for: they are marked.
    #[prop(optional)]
    fresh: Vec<PermissionId>,
    /// When they are not all the ones of an item, what they are.
    #[prop(optional, into)]
    title: Option<String>,
) -> impl IntoView {
    let title = title.unwrap_or_else(|| t("item.permissions_title"));
    // About what it says, so not when it says nothing.
    let note = permissions.is_some().then(|| t("item.permissions_note"));
    let content = match permissions {
        None => view! { <PermissionLine icon=Icon::Warning title=t("item.permissions_unknown") /> }.into_any(),
        Some(list) if list.is_empty() => {
            view! { <PermissionLine icon=Icon::Check title=t("item.permissions_none") /> }.into_any()
        }
        Some(list) => list
            .into_iter()
            .map(|p| {
                let sites = i18n::list(&p.sites);
                let sites = (!sites.is_empty()).then(|| tf("item.permission_sites", &[("sites", &sites)]));
                let text = [Some(p.purpose).filter(|t| !t.trim().is_empty()), sites];
                let text = text.into_iter().flatten().collect();
                let fresh = fresh.contains(&p.id);
                view! { <PermissionLine icon=of_permission(p.id) title=i18n::permission(p.id) text fresh /> }
            })
            .collect_view()
            .into_any(),
    };
    view! {
        <Group title nostrip:note=note>
            <ul class="permissions">{content}</ul>
        </Group>
    }
}

#[component]
fn PermissionLine(
    icon: Icon,
    #[prop(into)] title: String,
    #[prop(optional)] text: Vec<String>,
    #[prop(optional)] fresh: bool,
) -> impl IntoView {
    view! {
        <li class="row">
            <span class="row-icon">
                <Glyph icon />
            </span>
            <span class="row-text">
                <span class="row-title">{title}</span>
                {text.into_iter().map(|line| view! { <span class="row-sub">{line}</span> }).collect_view()}
            </span>
            {fresh.then(|| view! { <Badge label=t("proposals.permission_new") mood=Mood::Warn /> })}
        </li>
    }
}
