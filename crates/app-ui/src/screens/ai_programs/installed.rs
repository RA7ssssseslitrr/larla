//! The skills and assistants that were put in each program: what has a newer text, what was changed by hand and taking
//! them away.

use app_shared::{
    AiTool, ApiError, ErrorCode, GetItem, InstallItem, InstalledItem, ItemRef, UninstallItem,
};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::ItemKind;

use super::words::{self, Condition};
use crate::dom;
use crate::i18n::{t, tf};
use crate::icons::{Glyph, Icon, of_kind};
use crate::nav::{Filter, Route};
use crate::parts::Problem;
use crate::state::{Load, app};
use crate::transport::call;
use crate::ui::{
    Button, Confirm, ErrorNotice, Go, Group, IconButton, Mood, Notice, Tone, when_ready,
};

/// What tells one from the others: the same skill can be in several programs.
type Id = (ItemRef, String);

fn id_of(item: &InstalledItem) -> Id {
    (item.item.clone(), item.tool.clone())
}

#[derive(Clone)]
enum Question {
    Replace(InstalledItem),
    /// With the name of the program.
    Remove(InstalledItem, String),
}

/// What the rows share.
#[derive(Clone, Copy)]
struct Doing {
    busy: RwSignal<Vec<Id>>,
    failures: RwSignal<Vec<(Id, ApiError)>>,
    /// Waits for the person to say whether what was changed by hand can be lost.
    asking: RwSignal<Option<Question>>,
    look_again: Callback<()>,
}

impl Doing {
    /// An answer can arrive when they have already gone to another screen.
    fn looks_again(self) {
        let _ = self.look_again.try_run(());
    }

    fn is_busy(self, id: &Id) -> bool {
        self.busy.with(|b| b.contains(id))
    }

    fn starts(self, id: &Id) {
        let _ = self.busy.try_update(|b| b.push(id.clone()));
        let _ = self.failures.try_update(|f| f.retain(|(of, _)| of != id));
    }

    fn ends(self, id: Id, answer: Result<(), ApiError>) {
        let _ = self.busy.try_update(|b| b.retain(|i| *i != id));
        if let Err(error) = answer {
            let failed = self
                .failures
                .try_update(|f| f.push((id.clone(), error.clone())));
            // They went to another screen.
            if failed.is_none() {
                super::tell_failure(&error);
            }
        }
    }

    /// Puts the text of the library.
    fn update(self, item: InstalledItem, replace: bool) {
        spawn_local(async move {
            let id = id_of(&item);
            self.starts(&id);
            let answer = match put(&item, replace).await {
                // Something was done there that the list does not say (a file beside, a change of just now): nothing
                // was touched, and it is asked like any other change.
                Err(error) if !replace && error.code == ErrorCode::ChangedMeanwhile => {
                    let asked = self.asking.try_set(Some(Question::Replace(item)));
                    asked.map_or(Ok(()), |_| Err(error))
                }
                answer => answer,
            };
            self.ends(id, answer);
            self.looks_again();
        });
    }

    /// Nothing is asked here: what cannot be updated without losing something says it in its line.
    fn update_all(self, items: Vec<InstalledItem>) {
        spawn_local(async move {
            for item in &items {
                let id = id_of(item);
                self.starts(&id);
                self.ends(id, put(item, false).await);
            }
            self.looks_again();
        });
    }

    /// `stays`: another program looks in the same folder and has it too, so the files are not touched.
    fn remove(self, item: InstalledItem, program: String, stays: bool) {
        let id = id_of(&item);
        self.starts(&id);
        spawn_local(async move {
            let order = UninstallItem {
                item: item.item.clone(),
                tool: item.tool.clone(),
            };
            let answer = call(order).await;
            let failed = answer.is_err();
            self.ends(id, answer);
            if failed {
                return;
            }
            self.looks_again();
            let args: [(&str, &dyn std::fmt::Display); 2] =
                [("title", &item.title), ("name", &program)];
            if stays {
                return app().toasts.done(tf("ai.removed_stays", &args));
            }
            // It is undone by putting it again from the library. What was changed by hand would not come back like
            // that: it is in the trash of the computer.
            let still = call(GetItem {
                item: item.item.clone(),
                lang: Some(item.lang),
            })
            .await;
            if item.changed_outside || still.is_err() {
                return app().toasts.done(tf("ai.removed_to_trash", &args));
            }
            app()
                .toasts
                .done_with(tf("ai.removed", &args), t("common.undo"), move || {
                    let item = item.clone();
                    spawn_local(async move {
                        match put(&item, false).await {
                            Ok(()) => self.looks_again(),
                            Err(error) => super::tell_failure(&error),
                        }
                    });
                });
        });
    }
}

/// In the language in which it was already there.
async fn put(item: &InstalledItem, replace_changes: bool) -> Result<(), ApiError> {
    let order = InstallItem {
        item: item.item.clone(),
        lang: Some(item.lang),
        tool: item.tool.clone(),
        replace_changes,
        // From the list nobody reads it: it is the same item, as its library has it now.
        expected: None,
    };
    call(order).await.map(|_| ())
}

#[component]
pub fn Installed(
    installed: RwSignal<Load<Vec<InstalledItem>>>,
    tools: RwSignal<Load<Vec<AiTool>>>,
    look_again: Callback<()>,
) -> impl IntoView {
    let doing = Doing {
        busy: RwSignal::new(Vec::new()),
        failures: RwSignal::new(Vec::new()),
        asking: RwSignal::new(None),
        look_again,
    };
    // What was pressed goes away with its line: the keyboard goes back to the start of the list, not of the window.
    let section = NodeRef::<html::Section>::new();
    Effect::new(move |before: Option<()>| {
        installed.track();
        if before.is_some() {
            dom::next_frame(move || {
                let lost = document()
                    .active_element()
                    .is_none_or(|e| e.tag_name() == "BODY");
                if lost && let Some(section) = section.try_get_untracked().flatten() {
                    let _ = section.focus();
                }
            });
        }
    });
    view! {
        <section class="installed" node_ref=section tabindex="-1" aria-label=t("ai.installed")>
            <header class="installed-head">
                <h2>{t("ai.installed")}</h2>
                <p>{t("ai.installed_text")}</p>
            </header>
            {when_ready(
                installed,
                move |all| {
                    if all.is_empty() {
                        return view! { <NothingInstalled /> }.into_any();
                    }
                    // In the order of the list of programs.
                    let programs = tools.with(|t| t.ready().cloned().unwrap_or_default());
                    let mut ids: Vec<String> = programs.iter().map(|t| t.id.clone()).collect();
                    for item in &all {
                        if !ids.contains(&item.tool) {
                            ids.push(item.tool.clone());
                        }
                    }
                    let groups = ids
                        .into_iter()
                        .filter_map(|id| {
                            let of_others = |i: &InstalledItem| all.iter().any(|o| o.path == i.path && o.tool != i.tool);
                            let items: Vec<_> = all
                                .iter()
                                .filter(|i| i.tool == id)
                                .map(|i| (i.clone(), of_others(i)))
                                .collect();
                            let name = programs.iter().find(|t| t.id == id).map_or(id, |t| t.name.clone());
                            (!items.is_empty()).then(|| view! { <InProgram name items doing /> })
                        })
                        .collect_view();
                    view! {
                        <UpdateAll items=all.clone() doing />
                        {groups}
                    }
                        .into_any()
                },
            )}
        </section>
        {move || {
            doing
                .asking
                .get()
                .map(|question| {
                    let (title, text, confirm) = match &question {
                        Question::Replace(item) => {
                            let lost = tools
                                .with_untracked(|t| {
                                    words::what_is_lost(Some(item), t.ready().map_or(&[], Vec::as_slice))
                                });
                            (tf("ai.replace_title", &[("title", &item.title)]), lost, "ai.replace")
                        }
                        Question::Remove(item, program) => {
                            let names = [("title", &item.title as &dyn std::fmt::Display), ("name", program)];
                            (tf("ai.remove_title", &names), "ai.remove_text", "ai.remove_confirm")
                        }
                    };
                    let close = move || doing.asking.set(None);
                    let go_on = move || {
                        close();
                        match question.clone() {
                            Question::Replace(item) => doing.update(item, true),
                            Question::Remove(item, program) => doing.remove(item, program, false),
                        }
                    };
                    view! {
                        <Confirm title text=t(text) confirm=t(confirm) tone=Tone::Danger on_confirm=go_on on_close=close />
                    }
                })
        }}
    }
}

#[component]
fn NothingInstalled() -> impl IntoView {
    view! {
        <div class="group-box nothing-installed">
            <p>{t("ai.installed_none")}</p>
            <Go to=Route::browse(Filter::kind(ItemKind::Skill)) class="link-btn">
                {t("ai.see_skills")}
            </Go>
        </div>
    }
}

/// After the community library is updated there can be many: one press is enough for those that lose nothing.
#[component]
fn UpdateAll(items: Vec<InstalledItem>, doing: Doing) -> impl IntoView {
    let newer: Vec<_> = items
        .into_iter()
        .filter(|i| words::condition(i) == Condition::Newer)
        .collect();
    let amount = newer.len() as u32;
    let busy = Signal::derive(move || !doing.busy.with(Vec::is_empty));
    (amount > 1).then(|| {
        let update = move || doing.update_all(newer.clone());
        view! {
            <Notice mood=Mood::Info icon=Icon::Sync>
                <p>{crate::i18n::tn("ai.newer", amount)}</p>
                <Button busy on_press=update>{t("ai.update_all")}</Button>
            </Notice>
        }
    })
}

#[component]
fn InProgram(name: String, items: Vec<(InstalledItem, bool)>, doing: Doing) -> impl IntoView {
    let program = name.clone();
    view! {
        <Group title=name>
            {items
                .into_iter()
                .map(|(item, stays)| {
                    view! { <Line item stays program=program.clone() doing /> }
                })
                .collect_view()}
        </Group>
    }
}

#[component]
fn Line(item: InstalledItem, stays: bool, program: String, doing: Doing) -> impl IntoView {
    let id = StoredValue::new(id_of(&item));
    let busy = Signal::derive(move || id.with_value(|id| doing.is_busy(id)));
    let now = words::condition(&item);
    let state = match now {
        Condition::Fine => "ai.fine",
        Condition::Newer => "ai.is_newer",
        Condition::Changed => "ai.is_changed",
        Condition::NewerAndChanged => "ai.is_newer_and_changed",
        Condition::Gone => "ai.is_gone",
    };
    let (update, remove) = (item.clone(), item.clone());
    let update = move || {
        if update.changed_outside {
            doing.asking.set(Some(Question::Replace(update.clone())));
        } else {
            doing.update(update.clone(), false);
        }
    };
    let remove = {
        let program = program.clone();
        move || {
            if remove.changed_outside && !stays {
                doing
                    .asking
                    .set(Some(Question::Remove(remove.clone(), program.clone())));
            } else {
                doing.remove(remove.clone(), program.clone(), stays);
            }
        }
    };
    let remove_label = tf("ai.remove", &[("title", &item.title), ("name", &program)]);
    let known = app()
        .libraries
        .with_untracked(|all| all.iter().any(|l| l.id == item.item.library));
    let title = item.title.clone();
    view! {
        <div class="installed-item">
            <div class="row">
                <span class="row-icon">
                    <Glyph icon=of_kind(item.item.path.kind) />
                </span>
                <span class="row-text">
                    {if known && now != Condition::Gone {
                        view! { <Go to=Route::item(item.item.clone()) class="text-link">{title}</Go> }.into_any()
                    } else {
                        view! { <span class="row-title">{title}</span> }.into_any()
                    }}
                    <span class="row-sub" class:is-newer=now != Condition::Fine>{t(state)}</span>
                    {item
                        .same_name
                        .then(|| view! { <span class="row-sub is-newer">{tf("ai.same_name", &[("name", &program)])}</span> })}
                    // Where to look at what somebody changed. For the rest it says nothing.
                    {item.changed_outside.then(|| view! { <span class="row-sub path">{item.path.clone()}</span> })}
                </span>
                <span class="row-end">
                    {if now == Condition::Gone {
                        view! {
                            <Button busy on_press=remove>
                                {t("ai.remove_confirm")}
                            </Button>
                        }
                            .into_any()
                    } else {
                        view! {
                            {(now != Condition::Fine)
                                .then(|| {
                                    view! {
                                        <Button busy on_press=update>
                                            {t(if now == Condition::Changed { "ai.put_back" } else { "ai.update" })}
                                        </Button>
                                    }
                                })}
                            <IconButton icon=Icon::Trash label=remove_label disabled=busy on_press=remove />
                        }
                            .into_any()
                    }}
                </span>
            </div>
            {move || {
                let error = doing
                    .failures
                    .with(|all| all.iter().find(|(of, _)| id.with_value(|id| id == of)).map(|(_, error)| error.clone()))?;
                let look = words::needs_a_look(&error);
                let item = id.with_value(|(item, _)| item.clone());
                Some(
                    match words::install_words(&error) {
                        Some(key) => {
                            view! {
                                <Problem text=t(key) error>
                                    {look
                                        .then(|| {
                                            view! {
                                                <Go to=Route::item(item) class="link-btn">
                                                    {t("ai.open_it")}
                                                </Go>
                                            }
                                        })}
                                </Problem>
                            }
                                .into_any()
                        }
                        None => view! { <ErrorNotice error /> }.into_any(),
                    },
                )
            }}
        </div>
    }
}
