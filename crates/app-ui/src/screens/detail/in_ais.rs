//! A skill or an assistant that was put in an AI program and has changed here since then: the AI goes on with the old one.

use app_shared::{ItemRef, ListAiTools, ListInstalled};
use leptos::prelude::*;
use library_core::{ItemKind, Lang};

use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::nav::ItemSheet;
use crate::state::{app, ask};
use crate::ui::{Button, Notice};

#[component]
pub fn OlderInAis(
    item: ItemRef,
    /// The one that is on the page: the sheet puts that one, so of the others it would not be updating.
    lang: Lang,
    #[prop(into)] sheet: Signal<Option<ItemSheet>>,
) -> impl IntoView {
    let can_be_there = matches!(item.path.kind, ItemKind::Skill | ItemKind::Agent);
    let installing = Memo::new(move |_| sheet.get() == Some(ItemSheet::Install));
    let tools = ask(move || can_be_there.then_some(ListAiTools {}));
    let installed = ask(move || {
        // Again when the sheet closes: it may have put the new one there.
        let _ = installing.get();
        can_be_there.then_some(ListInstalled {})
    });
    let older_in = Memo::new(move |_| -> Vec<String> {
        let there: Vec<String> = installed.with(|all| {
            let all = all.ready().map(Vec::as_slice).unwrap_or_default();
            let older = (all.iter()).filter(|i| i.item == item && i.lang == lang && i.outdated);
            older.map(|i| i.tool.clone()).collect()
        });
        tools.with(|all| {
            let all = all.ready().map(Vec::as_slice).unwrap_or_default();
            let with_it = all.iter().filter(|t| t.found && there.contains(&t.id));
            with_it.map(|t| t.name.clone()).collect()
        })
    });
    move || {
        let names = older_in.get();
        (!names.is_empty()).then(|| {
            view! {
                <Notice icon=Icon::Ai title=tf("ai.is_older_there", &[("names", &i18n::list(&names))])>
                    <div class="notice-actions">
                        <Button on_press=|| app().nav.sheet(Some(ItemSheet::Install))>{t("ai.update")}</Button>
                    </div>
                </Notice>
            }
        })
    }
}
