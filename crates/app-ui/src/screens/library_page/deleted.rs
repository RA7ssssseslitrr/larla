//! What was deleted from the library, to bring it back.

use app_shared::*;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::Here;
use crate::dom;
use crate::i18n::{self, t, tf, tn};
use crate::nav::Route;
use crate::state::{Load, app, ask};
use crate::transport::call;
use crate::ui::*;

/// How many are seen before asking for the rest.
const FIRST: usize = 5;

#[component]
pub fn Deleted(here: Here) -> impl IntoView {
    let can_edit = here.follow(|l| l.can_edit);
    let found = ask(move || {
        app().follow_content();
        can_edit.get().then(|| ListDeleted { library: here.id() })
    });
    let all = RwSignal::new(false);
    move || {
        let mut items = match found.get() {
            Load::Ready(items) => items,
            Load::Waiting => return ().into_any(),
            Load::Failed(error) => {
                return view! {
                    <div class="row">
                        <ErrorNotice error />
                    </div>
                }
                .into_any();
            }
        };
        let total = items.len();
        let text = match total {
            0 => t("sharing.deleted_none"),
            _ => t("sharing.deleted_text"),
        };
        if !all.get() {
            items.truncate(FIRST);
        }
        let hidden = total - items.len();
        view! {
            <div class="row deleted-head" tabindex="-1">
                <span class="row-text">
                    <span class="row-title">{t("sharing.deleted_title")}</span>
                    <span class="row-sub">{text}</span>
                </span>
            </div>
            {items.into_iter().map(|one| view! { <Line one /> }).collect_view()}
            {(hidden > 0)
                .then(|| {
                    view! {
                        <div class="row">
                            <Button
                                tone=Tone::Quiet
                                class="row-more"
                                on_press=move || {
                                    all.set(true);
                                    dom::go_on_at(".row-inside", FIRST);
                                }
                            >
                                {tn("sharing.deleted_more", hidden as u32)}
                            </Button>
                        </div>
                    }
                })}
        }
        .into_any()
    }
}

#[component]
fn Line(one: DeletedItem) -> impl IntoView {
    let busy = RwSignal::new(false);
    let item = one.item.clone();
    let title = one.title.clone();
    let restore = move || {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        let (item, title) = (item.clone(), title.clone());
        spawn_local(async move {
            let answer = call(RestoreDeleted { item: item.clone() }).await;
            let _ = busy.try_set(false);
            match answer {
                Ok(_) => app().toasts.done_with(
                    tf("sharing.deleted_back", &[("title", &title)]),
                    t("common.open"),
                    move || app().nav.go(Route::item(item.clone())),
                ),
                Err(error) => app().toasts.error(&error),
            }
        });
    };
    let name = one.title.clone();
    view! {
        <div class="row row-inside">
            <span class="row-text">
                <span class="row-title">{one.title}</span>
                <span class="row-sub">{tf("sharing.deleted_when", &[("when", &i18n::ago(one.deleted_at))])}</span>
            </span>
            <span class="row-end">
                <Button busy on_press=restore>
                    {t("sharing.deleted_restore")} <span class="only-read">{name}</span>
                </Button>
            </span>
        </div>
    }
}
