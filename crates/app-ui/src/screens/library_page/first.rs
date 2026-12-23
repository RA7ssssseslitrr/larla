//! A library that is being shared for the first time, or whose first sharing was cut before anybody could know whether it
//! arrived.

use app_shared::*;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::super::libraries::{problem::Problem, words};
use super::question::Other;
use super::share::plan;
use super::{Here, Sheet, go_to};
use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon};
use crate::nav::Route;
use crate::state::app;
use crate::transport::call;
use crate::ui::offline::{GoOnline, is_offline};
use crate::ui::*;

/// How far the first sharing of a library went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    /// Nobody has asked for it.
    #[default]
    Alone,
    Going,
    Cut,
}

impl Stage {
    /// `retrying`: it is this page that is trying again, and says it in the same place.
    pub fn of(library: &LibraryInfo, retrying: bool) -> Stage {
        if retrying || words::cut(library).is_some() {
            Stage::Cut
        } else if words::first_time(library) {
            Stage::Going
        } else {
            Stage::Alone
        }
    }
}

/// `github.com/ana-ruiz/recetas`.
pub fn address(url: &str) -> String {
    url.trim_start_matches("https://").to_owned()
}

#[component]
pub fn Going() -> impl IntoView {
    view! {
        <Group>
            <div class="row about-library" role="status">
                <span class="row-icon turning">
                    <Glyph icon=Icon::Sync />
                </span>
                <span class="row-text">
                    <span class="row-title">{t("sharing.state_first")}</span>
                    <span class="row-sub">{t("sharing.first_text")}</span>
                </span>
            </div>
        </Group>
    }
}

#[component]
pub fn Cut(
    here: Here,
    sheet: RwSignal<Option<Sheet>>,
    /// It outlives this card: when the library arrives, the page is already another.
    retrying: RwSignal<bool>,
) -> impl IntoView {
    let place = here.now(words::cut).unwrap_or_default();
    let failure = RwSignal::new(None::<ApiError>);
    let back = place.clone();
    let again = move || {
        if retrying.get_untracked() {
            return;
        }
        retrying.set(true);
        failure.set(None);
        let library = here.id();
        spawn_local(async move {
            let order = SyncLibrary {
                library: library.clone(),
                decisions: Vec::new(),
                allow: Vec::new(),
                accept: None,
            };
            let answer = call(order).await;
            // The answer says that it is over, and not how it ended.
            app().load_libraries().await;
            let shared = untrack(|| app().library(&library))
                .filter(|now| now.kind == LibraryKind::Shared)
                .map(|now| i18n::library_name(&now));
            // The person can be in another page, or have opened something over this one.
            let looking = retrying.try_set(false).is_none()
                && sheet.try_with_untracked(Option::is_none) == Some(true);
            match (answer, shared) {
                (Ok(_), Some(_)) if looking => sheet.set(Some(Sheet::Shared)),
                (Ok(_), None) if looking => sheet.set(Some(Sheet::ShareAgain)),
                (Ok(_), Some(name)) => {
                    app()
                        .toasts
                        .done(tf("sharing.shared_title", &[("name", &name)]));
                }
                (Ok(_), None) => app().toasts.info(t("sharing.cut_nothing")),
                (Err(error), _) => {
                    if failure.try_set(Some(error.clone())).is_some() {
                        app().toasts.error(&error);
                    }
                }
            }
        });
    };
    // With the library alone again, this card goes away before its answer: only the page can tell where the person is.
    let is_here = move || sheet.try_get_untracked().is_some();
    let busy = RwSignal::new(false);
    let forget = move || {
        if busy.get_untracked() || retrying.get_untracked() {
            return;
        }
        busy.set(true);
        failure.set(None);
        let library = here.id();
        let name = here.now(i18n::library_name);
        let (kept, back) = (tf("sharing.cut_kept", &[("name", &name)]), back.clone());
        spawn_local(async move {
            let answer = call(StopSharing {
                library: library.clone(),
            })
            .await;
            let _ = busy.try_set(false);
            match answer {
                Ok(_) => {
                    plan::forget(&library);
                    app().load_libraries().await;
                    app()
                        .toasts
                        .done_with(kept, t("sharing.address_open"), move || {
                            app().ask_to_open(back.clone())
                        });
                    if is_here() {
                        go_to(".share-it");
                    }
                }
                Err(error) => {
                    if failure.try_set(Some(error.clone())).is_some() {
                        app().toasts.error(&error);
                    }
                }
            }
        });
    };
    let page = place.clone();
    view! {
        <section class="card question" aria-labelledby="library-cut">
            <span class="question-icon">
                <Glyph icon=Icon::Warning />
            </span>
            <div class="question-body">
                <h2 id="library-cut" tabindex="-1">
                    {t("sharing.state_cut")}
                </h2>
                <p>{t("sharing.cut_text")}</p>
                {move || failure.get().map(|error| view! { <Failure error /> })}
                <div class="question-actions">
                    <Button
                        tone=Tone::Primary
                        busy=retrying
                        disabled=move || is_offline()
                        on_press=again
                    >
                        {t("common.retry")}
                    </Button>
                    {move || retrying.get().then(|| view! { <span class="muted" role="status">{t("sharing.cut_looking")}</span> })}
                </div>
                {move || {
                    is_offline()
                        .then(|| {
                            view! {
                                <div class="question-offline">
                                    <span class="muted">{t("sharing.offline_share")}</span>
                                    <GoOnline />
                                </div>
                            }
                        })
                }}
                <ul class="question-others" aria-label=t("sharing.ask_others")>
                    <Other text=address(&place) on_press=move || app().ask_to_open(page.clone())>
                        {t("sharing.address_open")}
                    </Other>
                    <Other text=t("sharing.cut_keep_text") disabled=retrying on_press=forget>
                        {t("sharing.cut_keep")}
                    </Other>
                </ul>
            </div>
        </section>
    }
}

/// The card already says that nobody knows whether it arrived: what is new is that this account could not tell.
#[component]
fn Failure(error: ApiError) -> impl IntoView {
    if error.field.as_deref() == Some("left_behind") {
        return view! {
            <Notice mood=Mood::Warn title=t("sharing.cut_unknown")>
                <p>{t("sharing.cut_unknown_text")}</p>
                <Go to=Route::Account class="btn">
                    {t("sharing.account_title")}
                </Go>
            </Notice>
        }
        .into_any();
    }
    view! { <Problem error /> }.into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_first_sharing_is_going_on_or_was_cut() {
        let library = |sync| LibraryInfo {
            id: "x".into(),
            name: "X".into(),
            description: String::new(),
            kind: LibraryKind::Local,
            color: String::new(),
            items: 3,
            can_edit: true,
            remote: None,
            sync,
            trusted: true,
            unsent: 0,
            shut: false,
            apart: 0,
        };
        let cut = SyncState::Failed {
            error: ApiError::new(ErrorCode::RemoteFailed).field("left_behind"),
        };
        let of = |sync, retrying| Stage::of(&library(sync), retrying);
        assert_eq!(of(SyncState::LocalOnly, false), Stage::Alone);
        assert_eq!(of(SyncState::Syncing, false), Stage::Going);
        assert_eq!(of(SyncState::Syncing, true), Stage::Cut);
        assert_eq!(of(cut, false), Stage::Cut);
    }
}
