//! Things to do with an item, in a sheet over it. The route says which one is open (`nav::ItemSheet`), so «back» closes
//! it.

pub mod add_to_collection;
pub mod delete;
pub mod export;
pub mod install;
pub mod my_version;
pub mod propose;

use app_shared::ItemDetail;
use leptos::prelude::*;
use library_core::Lang;

use crate::nav::ItemSheet;
use crate::state::app;

#[component]
pub fn ItemSheets(
    #[prop(into)] sheet: Signal<Option<ItemSheet>>,
    detail: ItemDetail,
    /// The text in a language has to be looked at in the page before going on.
    #[prop(into)]
    on_look: Callback<(Lang,)>,
) -> impl IntoView {
    let close = Callback::from(|| app().nav.sheet(None));
    move || {
        let detail = detail.clone();
        sheet.get().map(|sheet| match sheet {
            ItemSheet::MyVersion => {
                view! { <my_version::MyVersion detail on_look on_close=close /> }.into_any()
            }
            ItemSheet::Export => view! { <export::Export detail on_close=close /> }.into_any(),
            ItemSheet::Install => {
                view! { <install::Install detail on_look on_close=close /> }.into_any()
            }
            ItemSheet::Propose => view! { <propose::Propose detail on_close=close /> }.into_any(),
            ItemSheet::AddToCollection => {
                view! { <add_to_collection::AddToCollection detail on_close=close /> }.into_any()
            }
            ItemSheet::Delete => view! { <delete::Delete detail on_close=close /> }.into_any(),
        })
    }
}
