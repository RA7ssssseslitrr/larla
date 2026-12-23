//! What the sheet does in each program, given what that program already has, and the list to choose one.

use app_shared::{AiTool, InstalledItem};
use leptos::prelude::*;
use library_core::Lang;

use crate::dom::uid;
use crate::i18n::t;
use crate::screens::ai_programs::words::{self, Condition};
use crate::ui::Group;

/// What the main button does, given what is already there. In the order in which a program is offered: first where
/// there is something to do and nothing is lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    Install,
    Update,
    /// The same skill, in another language.
    ChangeLang,
    Nothing,
    /// What somebody changed by hand will be lost: the sheet says it over the button.
    Replace,
}

/// `there`: what this program has. `in_folder`: what another program that looks in the same folder has.
pub fn action(
    there: Option<&InstalledItem>,
    in_folder: Option<&InstalledItem>,
    lang: Lang,
) -> Action {
    match there {
        None if in_folder.is_some_and(|i| i.changed_outside) => Action::Replace,
        None => Action::Install,
        Some(i) if i.changed_outside => Action::Replace,
        Some(i) if i.lang != lang => Action::ChangeLang,
        Some(i) if i.outdated => Action::Update,
        Some(_) => Action::Nothing,
    }
}

/// In which program. With only one there is nothing to choose.
#[component]
pub fn Programs(
    choice: Vec<AiTool>,
    there: Callback<(String,), Option<InstalledItem>>,
    chosen: RwSignal<String>,
) -> impl IntoView {
    let group = uid("programs");
    let only = choice.len() == 1;
    view! {
        <Group title=t("ai.install_where")>
            <div role=(!only).then_some("radiogroup") aria-label=t("ai.install_where")>
                {choice
                    .into_iter()
                    .map(|tool| {
                        let state = there.run((tool.id.clone(),)).map(|i| match words::condition(&i) {
                            Condition::Fine | Condition::Gone => "ai.install_has",
                            Condition::Newer => "ai.is_newer",
                            Condition::Changed => "ai.is_changed",
                            Condition::NewerAndChanged => "ai.is_newer_and_changed",
                        });
                        let (id, same) = (tool.id.clone(), tool.id);
                        view! {
                            <label class="row radio">
                                {(!only)
                                    .then(|| {
                                        view! {
                                            <input
                                                type="radio"
                                                name=group.clone()
                                                prop:checked=move || chosen.with(|c| *c == same)
                                                on:change=move |_| chosen.set(id.clone())
                                            />
                                            <span class="radio-mark" aria-hidden="true"></span>
                                        }
                                    })}
                                <span class="row-text">
                                    <span class="row-title">{tool.name}</span>
                                    {state.map(|key| view! { <span class="row-sub">{t(key)}</span> })}
                                </span>
                            </label>
                        }
                    })
                    .collect_view()}
            </div>
        </Group>
    }
}

#[cfg(test)]
mod tests {
    use app_shared::ItemRef;
    use library_core::{ItemKind, ItemPath};

    use super::*;

    #[test]
    fn the_button_says_what_will_happen() {
        let there = |outdated, changed_outside| InstalledItem {
            item: ItemRef {
                library: "personal".into(),
                path: ItemPath {
                    kind: ItemKind::Skill,
                    slug: "voz".into(),
                },
            },
            lang: Lang::Es,
            title: "Voz".into(),
            tool: "claude_code".into(),
            path: "/x/voz".into(),
            outdated,
            changed_outside,
            gone: false,
            same_name: false,
        };
        assert_eq!(action(None, None, Lang::Es), Action::Install);
        assert_eq!(
            action(Some(&there(false, false)), None, Lang::Es),
            Action::Nothing
        );
        assert_eq!(
            action(Some(&there(true, false)), None, Lang::Es),
            Action::Update
        );
        assert_eq!(
            action(Some(&there(false, false)), None, Lang::En),
            Action::ChangeLang
        );
        // Losing what somebody wrote is said whatever else happens.
        for (outdated, lang) in [(false, Lang::Es), (true, Lang::Es), (true, Lang::En)] {
            assert_eq!(
                action(Some(&there(outdated, true)), None, lang),
                Action::Replace
            );
        }
        // The same file, put there by another program: from this one it would be lost too.
        let other = there(false, true);
        assert_eq!(action(None, Some(&other), Lang::Es), Action::Replace);
        assert_eq!(
            action(None, Some(&there(true, false)), Lang::Es),
            Action::Install
        );
    }
}
