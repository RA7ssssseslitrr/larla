//! Delete an item. It can be brought back: the notice says it and offers it.

use app_shared::{
    DeleteItem, InstalledItem, ItemDetail, ListAiTools, ListInstalled, RestoreDeleted,
};
use leptos::prelude::*;

use crate::i18n::{list, t, tf};
use crate::nav::Route;
use crate::state::{app, ask};
use crate::ui::{Confirm, Tone};

#[component]
pub fn Delete(detail: ItemDetail, #[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let title = tf("item.delete_title", &[("title", &detail.card.title)]);
    // The others lose it too. If the shared one does not open now, when it opens again.
    let library = untrack(|| app().library(&detail.card.item.library));
    let for_all = library.is_some_and(|l| l.remote.is_some());
    let (text, confirm) = if for_all {
        ("item.delete_text_shared", "item.delete_all")
    } else {
        ("item.delete_text", "common.delete")
    };
    let item = StoredValue::new(detail.card.item);
    let (tools, installed) = (ask(|| Some(ListAiTools {})), ask(|| Some(ListInstalled {})));
    // The AI programs that go on using it: deleting it here does not take it out of there.
    let stays_in = move || {
        let (tools, installed) = (tools.get(), installed.get());
        let names: Vec<_> = tools
            .ready()?
            .iter()
            .filter(|t| {
                let here =
                    |i: &InstalledItem| i.tool == t.id && item.with_value(|item| i.item == *item);
                installed.ready().is_some_and(|all| all.iter().any(here))
            })
            .map(|t| t.name.clone())
            .collect();
        (!names.is_empty()).then(|| tf("item.delete_installed", &[("names", &list(&names))]))
    };
    let delete = move || {
        let item = item.get_value();
        app().run_then(DeleteItem { item: item.clone() }, move |()| {
            // The list stays; the item that no longer exists does not. They may be reading another one by now.
            if let Route::Browse(browse) = app().nav.route_untracked()
                && browse.item.as_ref() == Some(&item)
            {
                app().nav.replace(Route::browse(browse.filter));
            }
            app()
                .toasts
                .done_with(t("item.deleted"), t("common.undo"), move || {
                    let place = item.clone();
                    app().run_then(RestoreDeleted { item: item.clone() }, move |_| {
                        app().nav.open(place)
                    });
                });
        });
    };
    view! {
        <Confirm title text=t(text) confirm=t(confirm) tone=Tone::Danger on_confirm=delete on_close>
            {move || stays_in().map(|text| view! { <p>{text}</p> })}
        </Confirm>
    }
}
