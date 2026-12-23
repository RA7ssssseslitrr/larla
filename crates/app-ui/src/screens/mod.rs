//! One file per screen. To add one: a place in `nav::Route`, a line in [`Outlet`] and its file here.

pub mod account;
pub mod ai_programs;
pub mod browse;
pub mod collections;
pub mod conflicts;
pub mod detail;
pub mod editor;
#[cfg(feature = "demo")]
pub mod gallery;
pub mod home;
pub mod import;
pub mod item_sheets;
pub mod libraries;
pub mod library_page;
pub mod palette;
pub mod proposals;
pub mod quick;
pub mod settings;
pub mod shell;
pub mod versions;
pub mod welcome;

use leptos::prelude::*;

use crate::nav::Route;
use crate::state::app;

/// The screen of the place where the person is.
#[component]
pub fn Outlet() -> impl IntoView {
    // Choosing another item, filter or section stays in the same screen: it reads the rest of the route by itself.
    let screen = Memo::new(move |_| app().nav.route().screen());
    move || match screen.get() {
        Route::Home => view! { <home::Home /> }.into_any(),
        Route::Browse(_) => view! { <browse::BrowseScreen /> }.into_any(),
        Route::NewItem { kind, library } => view! { <editor::NewItem kind library /> }.into_any(),
        Route::EditItem { item, lang, field } => {
            view! { <editor::EditItem item lang field /> }.into_any()
        }
        Route::Versions { item, lang } => view! { <versions::Versions item lang /> }.into_any(),
        Route::Import { library } => view! { <import::Import library /> }.into_any(),
        Route::Collections => view! { <collections::Collections /> }.into_any(),
        Route::Collection(id) => view! { <collections::CollectionScreen id /> }.into_any(),
        Route::Libraries | Route::NewLibrary => view! { <libraries::Libraries /> }.into_any(),
        Route::Library(id) => view! { <library_page::LibraryPage id /> }.into_any(),
        Route::Proposals(library) => view! { <proposals::Proposals library /> }.into_any(),
        Route::Proposal(library, number) => {
            view! { <proposals::ProposalScreen library number /> }.into_any()
        }
        Route::Conflicts(library) => view! { <conflicts::Conflicts library /> }.into_any(),
        Route::AiPrograms => view! { <ai_programs::AiPrograms /> }.into_any(),
        Route::Account => view! { <account::AccountScreen /> }.into_any(),
        Route::Settings(_) => view! { <settings::SettingsScreen /> }.into_any(),
        Route::Welcome => view! { <welcome::Welcome /> }.into_any(),
        #[cfg(feature = "demo")]
        Route::Gallery => view! { <gallery::Gallery /> }.into_any(),
        #[cfg(not(feature = "demo"))]
        Route::Gallery => view! { <home::Home /> }.into_any(),
    }
}
