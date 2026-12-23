//! A library whose folder cannot be opened, or that the program had to repair: what happened and the way back.

use app_shared::*;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::super::libraries;
use super::super::libraries::door::door;
use super::super::libraries::problem::Problem;
use super::{Here, Sheet};
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::nav::{Route, Section};
use crate::state::{Load, app, ask};
use crate::transport::call;
use crate::ui::offline::{OfflineNote, is_offline};
use crate::ui::*;

/// Nothing of it can be read. The shared ones are brought again whole; of the rest there may be a copy.
#[component]
pub fn Closed(here: Here, sheet: RwSignal<Option<Sheet>>) -> impl IntoView {
    let detail = here.now(|l| match &l.sync {
        SyncState::Failed { error } => error.detail.clone(),
        _ => None,
    });
    // If the shared one does not open either, what is in that folder can be the only copy.
    let shared =
        here.follow(|l| l.kind == LibraryKind::Shared && l.remote.is_some() && door(l).is_open());
    let removable = here.now(|l| matches!(l.kind, LibraryKind::Shared | LibraryKind::Local));
    let bringing = RwSignal::new(false);
    view! {
        <Notice mood=Mood::Bad icon=Icon::Warning title=t("sharing.closed_title")>
            <p>{t("errors.folder")}</p>
            <p>
                {move || {
                    t(if shared.get() { "sharing.closed_shared" } else { "sharing.closed_here" })
                }}
            </p>
            {detail.map(|detail| view! { <TechnicalDetails>{detail}</TechnicalDetails> })}
            <div class="notice-actions">
                {move || {
                    if shared.get() {
                        view! {
                            <Button
                                tone=Tone::Primary
                                icon=Icon::Sync
                                on_press=move || bringing.set(true)
                            >
                                {t("sharing.closed_bring")}
                            </Button>
                        }
                            .into_any()
                    } else {
                        view! {
                            <Go to=Route::Settings(Section::Backup) class="btn btn-primary">
                                {t("sharing.closed_backup")}
                            </Go>
                        }
                            .into_any()
                    }
                }}
                {removable
                    .then(|| {
                        view! {
                            <Button on_press=move || sheet.set(Some(Sheet::Remove))>
                                {t("sharing.closed_remove")}
                            </Button>
                        }
                    })}
            </div>
        </Notice>
        <Show when=move || bringing.get()>
            <BringAgain here on_close=move || bringing.set(false) />
        </Show>
    }
}

/// The copy that cannot be opened goes to the bin, and the same library is opened again with its address.
#[component]
fn BringAgain(here: Here, #[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let name = here.now(i18n::library_name);
    let url = here.now(|l| l.remote.as_ref().map(|r| r.url.clone()).unwrap_or_default());
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<ApiError>);
    let bring = move || {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        let (library, url) = (here.id(), url.clone());
        spawn_local(async move {
            let page = Route::Library(library.clone());
            // The page closes by itself when the library goes away, maybe before this answer.
            match call(RemoveLibrary { library }).await {
                Ok(()) => {
                    libraries::open_link(url);
                    let nav = app().nav;
                    if nav.route_untracked() == page {
                        nav.replace(Route::Libraries);
                    } else {
                        // From another place it is a step like any other, that asks about what is not saved.
                        nav.go(Route::Libraries);
                    }
                }
                Err(e) => {
                    if busy.try_set(false).is_some() {
                        app().toasts.error(&e);
                    } else {
                        error.set(Some(e));
                    }
                }
            }
        });
    };
    view! {
        <Dialog title=tf("sharing.bring_again_title", &[("name", &name)]) on_close>
            <DialogBody>
                <p>{t("sharing.bring_again_text")}</p>
                <OfflineNote text=t("sharing.offline_bring") />
                {move || error.get().map(|error| view! { <Problem error /> })}
            </DialogBody>
            <DialogActions>
                <Button on_press=on_close>{t("common.cancel")}</Button>
                <Button tone=Tone::Primary busy disabled=move || is_offline() on_press=bring>
                    {t("sharing.closed_bring")}
                </Button>
            </DialogActions>
        </Dialog>
    }
}

/// Its versions were damaged and it began again from its texts. It is said until the notice is dismissed.
#[component]
pub fn Repaired(here: Here) -> impl IntoView {
    let notices = ask(|| Some(ListNotices {}));
    let shared = here.follow(|l| l.kind == LibraryKind::Shared);
    let name = here.follow(|l| l.name.clone());
    move || {
        let Load::Ready(all) = notices.get() else {
            return None;
        };
        // One of an earlier version of the program only has its name.
        let this = |n: &app_shared::Notice| {
            let of_this = match &n.library {
                Some(id) => *id == here.id(),
                None => n.values.first() == Some(&name.get()),
            };
            n.what == NoticeKind::LibraryRepaired && of_this
        };
        let shared = shared.get();
        all.iter().any(this).then(|| {
            view! {
                <crate::ui::Notice icon=Icon::Versions title=t("sharing.repaired_title")>
                    <p>
                        {t(
                            if shared {
                                "sharing.repaired_shared"
                            } else {
                                "sharing.repaired_here"
                            },
                        )}
                    </p>
                    {(!shared)
                        .then(|| {
                            view! {
                                <Go to=Route::Settings(Section::Backup) class="btn">
                                    {t("sharing.closed_backup")}
                                </Go>
                            }
                        })}
                </crate::ui::Notice>
            }
        })
    }
}
