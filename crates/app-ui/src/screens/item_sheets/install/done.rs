//! The end of installing: what was put, where, and what to do now.

use app_shared::{AiTool, InstalledItem, UninstallItem};
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::focus;
use crate::i18n::{t, tf};
use crate::nav::Route;
use crate::state::app;
use crate::transport::call;
use crate::ui::{Button, DialogActions, DialogBody, Go, Mood, Notice, Tone};

/// What was done, where, and how to go back.
#[component]
pub fn Done(
    item: InstalledItem,
    /// It was not there before. Only then can it be undone: what an older one said is not kept.
    new: bool,
    tools: Vec<AiTool>,
    done: RwSignal<Option<(InstalledItem, bool)>>,
    on_close: Callback<()>,
) -> impl IntoView {
    let app = app();
    let name = tools
        .into_iter()
        .find(|t| t.id == item.tool)
        .map(|t| t.name)
        .unwrap_or_default();
    let undoing = RwSignal::new(false);
    Effect::new(|_| focus(super::MAIN_BUTTON));
    let order = UninstallItem {
        item: item.item.clone(),
        tool: item.tool.clone(),
    };
    let title = item.title.clone();
    let undo = {
        let name = name.clone();
        move || {
            undoing.set(true);
            let (order, title, name) = (order.clone(), title.clone(), name.clone());
            spawn_local(async move {
                let answer = call(order).await;
                let is_closed = undoing.try_set(false).is_some();
                match answer {
                    Ok(()) => {
                        app.toasts
                            .done(tf("ai.removed", &[("title", &title), ("name", &name)]));
                        if !is_closed {
                            done.set(None);
                            on_close.run(());
                        }
                    }
                    Err(error) => app.toasts.error(&error),
                }
            });
        }
    };
    let same_name = (item.same_name).then(|| tf("ai.same_name", &[("name", &name)]));
    view! {
        <DialogBody>
            <div role="status">
                <Notice mood=Mood::Good title=tf("ai.install_done", &[("title", &item.title), ("name", &name)])>
                    <p>{tf("ai.install_done_text", &[("name", &name)])}</p>
                    <p class="path">{item.path}</p>
                </Notice>
            </div>
            {same_name
                .map(|title| {
                    view! {
                        <Notice mood=Mood::Warn title>
                            <p>{t("ai.same_name_do")}</p>
                        </Notice>
                    }
                })}
            <Go to=Route::AiPrograms class="link-btn">
                {t("ai.see_installed")}
            </Go>
        </DialogBody>
        <DialogActions>
            {new
                .then(|| {
                    view! {
                        <Button tone=Tone::Quiet busy=undoing on_press=undo>
                            {t("common.undo")}
                        </Button>
                    }
                })}
            <Button tone=Tone::Primary on_press=on_close>
                {t("common.done")}
            </Button>
        </DialogActions>
    }
}
