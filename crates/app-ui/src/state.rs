//! What every screen shares: the settings, the libraries, the account, the place in the program and the notices.
//!
//! `app()` gives it from anywhere, also from an event or after an `await`. It is a handful of signals: copy it freely.

use std::cell::Cell;
use std::collections::HashMap;

use app_shared::*;
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::{ItemKind, Lang};

use crate::dom;
use crate::i18n::{self, t, tf};
use crate::look::System;
use crate::nav::{Nav, Route, Section};
use crate::saving::{self, Refusal, Refused, Saved};
use crate::screens::editor::kept;
use crate::screens::libraries::words::closed;
use crate::transport::{self, call};
use crate::ui::toast::Toasts;

#[derive(Clone, Copy)]
pub struct App {
    pub nav: Nav,
    pub toasts: Toasts,
    pub system: System,
    /// This is the small window that opens with the global shortcut.
    pub quick: bool,
    pub info: RwSignal<Option<AppInfo>>,
    /// Read it here; change it with [`App::change_settings`].
    pub settings: RwSignal<Settings>,
    pub libraries: RwSignal<Vec<LibraryInfo>>,
    pub collections: RwSignal<Vec<Collection>>,
    /// How bringing the collections went: having none is another thing.
    pub collections_load: RwSignal<Load<()>>,
    /// What happened while nobody looked, until the person dismisses it.
    pub notices: RwSignal<Vec<Notice>>,
    pub account: RwSignal<Option<Account>>,
    /// The search over everything (Ctrl+K) is open.
    pub palette: RwSignal<bool>,
    /// The address of a link that waits for the person to say whether to open it.
    pub link: RwSignal<Option<String>>,
    /// The newer version that the program found when it asked by itself.
    pub update: RwSignal<Option<UpdateInfo>>,
    /// What was written in the blanks of each item since the program opened.
    pub written: RwSignal<HashMap<ItemRef, HashMap<String, String>>>,
    /// The person prefers to fill the blanks in a form instead of inside the text.
    pub blanks_in_form: RwSignal<bool>,
    /// The keys that were wanted for the quick window and the system refused.
    pub keys_refused: RwSignal<Option<Refused>>,
    /// The keys of the quick window that did not work when the program started. A notice says it, and they still do not
    /// work once that is read.
    pub idle_keys: RwSignal<Option<String>>,
    pub(crate) picture_version: RwSignal<u32>,
    /// Goes up when something inside a library changes.
    content: RwSignal<u32>,
    start: RwSignal<Start>,
    saving: StoredValue<Saving>,
}

/// How the first load goes.
#[derive(Clone, Debug, PartialEq)]
pub enum Start {
    Loading,
    Ready,
    Failed(ApiError),
}

#[derive(Clone, Copy, Default)]
struct Saving {
    turn: u32,
    waiting: bool,
}

thread_local! {
    static APP: Cell<Option<App>> = const { Cell::new(None) };
}

/// The state of the program. It exists since before the first screen and until the window closes.
#[expect(
    clippy::expect_used,
    reason = "`start` puts it before drawing anything"
)]
pub fn app() -> App {
    APP.get()
        .expect("`start` puts the state before drawing anything")
}

impl App {
    pub(crate) fn new(quick: bool) -> App {
        let app = App {
            nav: Nav::new(),
            toasts: Toasts::new(),
            system: System::follow(),
            quick,
            info: RwSignal::new(None),
            settings: RwSignal::new(Settings::default()),
            libraries: RwSignal::new(Vec::new()),
            collections: RwSignal::new(Vec::new()),
            collections_load: RwSignal::new(Load::Waiting),
            notices: RwSignal::new(Vec::new()),
            account: RwSignal::new(None),
            palette: RwSignal::new(false),
            link: RwSignal::new(None),
            update: RwSignal::new(None),
            written: RwSignal::new(HashMap::new()),
            blanks_in_form: RwSignal::new(false),
            keys_refused: RwSignal::new(None),
            idle_keys: RwSignal::new(None),
            picture_version: RwSignal::new(0),
            content: RwSignal::new(0),
            start: RwSignal::new(Start::Loading),
            saving: StoredValue::new(Saving::default()),
        };
        APP.set(Some(app));
        app
    }

    /// Brings what every screen needs, and keeps it fresh from then on.
    pub(crate) fn start(self) {
        transport::listen(move |what| self.changed(what));
        self.nav.follow_names();
        self.load();
    }

    pub(crate) fn load(self) {
        self.start.set(Start::Loading);
        spawn_local(async move {
            let first = async {
                self.info.set(Some(call(AppInfoOrder {}).await?));
                self.settings.set(call(GetSettings {}).await?);
                self.libraries.set(call(ListLibraries {}).await?);
                if !self.quick {
                    // Many screens say something else to whoever is not signed in, and home begins with the notices.
                    self.load_account().await;
                    self.load_notices().await;
                }
                ApiResult::Ok(())
            };
            match first.await {
                Ok(()) => self.start.set(Start::Ready),
                Err(error) => return self.start.set(Start::Failed(error)),
            }
            self.load_collections().await;
        });
    }

    pub fn started(self) -> Signal<Start> {
        self.start.into()
    }

    /// The program says by itself that they changed. This is for whoever needs to know how they are right now.
    pub(crate) async fn load_libraries(self) {
        if let Ok(libraries) = call(ListLibraries {}).await {
            self.libraries.set(libraries);
        }
    }

    async fn load_collections(self) {
        match call(ListCollections {}).await {
            Ok(collections) => {
                self.collections.set(collections);
                self.collections_load.set(Load::Ready(()));
            }
            Err(error) => self.collections_load.set(Load::Failed(error)),
        }
    }

    pub fn retry_collections(self) {
        spawn_local(self.load_collections());
    }

    async fn load_notices(self) {
        if let Ok(notices) = call(ListNotices {}).await {
            let idle = notices
                .iter()
                .find(|n| n.what == NoticeKind::QuickKeysDoNotWork);
            if let Some(keys) = idle.and_then(|n| n.values.first()) {
                self.idle_keys.set(Some(keys.clone()));
            }
            self.notices.set(notices);
        }
    }

    /// The command that opens the quick window, where its keys do not work by themselves.
    pub fn quick_command(self) -> Option<String> {
        self.info
            .with(|i| i.as_ref().and_then(|i| i.quick_command.clone()))
    }

    /// Whether the keys of the settings open the quick window.
    pub fn quick_keys_work(self) -> bool {
        self.idle_keys.with(|idle| {
            self.settings
                .with(|s| idle.as_ref() != Some(&s.shortcuts.quick_window))
        })
    }

    /// The person has read them. If one cannot be taken away, it comes back.
    pub fn dismiss(self, ids: Vec<String>) {
        self.notices
            .update(|all| all.retain(|n| !ids.contains(&n.id)));
        spawn_local(async move {
            for id in ids {
                if let Err(error) = call(DismissNotice { id }).await {
                    self.toasts.error(&error);
                    return self.load_notices().await;
                }
            }
        });
    }

    async fn load_account(self) {
        if let Ok(account) = call(GetAccount {}).await {
            self.account.set(account);
        }
    }

    fn changed(self, what: Changed) {
        spawn_local(async move {
            match what {
                Changed::Settings => {
                    // What the person is changing right now wins over what the program just said.
                    if !self.saving.get_value().waiting
                        && let Ok(settings) = call(GetSettings {}).await
                    {
                        self.settings.set(settings);
                    }
                }
                Changed::Library { .. } => {
                    self.content.update(|n| *n += 1);
                    self.load_libraries().await;
                    self.load_collections().await;
                }
                Changed::Libraries => {
                    self.load_libraries().await;
                    if !self.quick {
                        self.load_notices().await;
                    }
                }
                Changed::Account => self.load_account().await,
            }
        });
    }

    /// Call it inside whatever brings items: it runs again when a library changes.
    pub fn follow_content(self) {
        self.content.track();
    }

    // ── Settings ──

    /// Changes something of the settings: it is seen at once and saved a moment later. If it cannot be saved, it goes
    /// back to how it was and a notice says why; if the system refuses only a part, the rest is kept.
    pub fn change_settings(self, change: impl FnOnce(&mut Settings)) {
        self.settings.update(change);
        let turn = self.saving.with_value(|s| s.turn) + 1;
        self.saving.set_value(Saving {
            turn,
            waiting: true,
        });
        // Moving a slider is one change, not fifty.
        dom::after(250, move || {
            if self.saving.with_value(|s| s.turn) != turn {
                return;
            }
            spawn_local(async move {
                let saved = saving::save(self.settings.get_untracked()).await;
                if self.saving.with_value(|s| s.turn) != turn {
                    return;
                }
                self.saving.update_value(|s| s.waiting = false);
                match saved {
                    Ok(saved) => {
                        self.say_refused(&saved);
                        if saved.settings != self.settings.get_untracked() {
                            self.settings.set(saved.settings);
                        }
                    }
                    Err(error) => {
                        self.say_not_saved(&error);
                        if let Ok(settings) = call(GetSettings {}).await {
                            self.settings.set(settings);
                        }
                    }
                }
            });
        });
    }

    /// Says which part of the settings the system did not accept.
    pub(crate) fn say_refused(self, saved: &Saved) {
        let refused = &saved.refused;
        for one in refused {
            let detail = one.error.detail.clone();
            match one.what {
                // Of two, the first ones are those that the person wanted.
                Refusal::QuickKeys => {
                    if refused.iter().find(|r| r.what == one.what) != Some(one) {
                        continue;
                    }
                    self.keys_refused.set(Some(one.clone()));
                    // In its place it is said beside the shortcut.
                    let shortcuts = Route::Settings(Section::Shortcuts);
                    if self.nav.route_untracked() != shortcuts {
                        self.toasts.info_with(
                            tf(one.why_not(), &[("keys", &self.keys_said(&one.keys))]),
                            t("settings.quick_keys_choose"),
                            move || self.nav.go(shortcuts.clone()),
                        );
                    }
                }
                Refusal::AtLogin => self.toasts.careful(t("settings.at_login_refused"), detail),
                Refusal::Background => self
                    .toasts
                    .careful(t("settings.in_background_refused"), detail),
            }
        }
    }

    pub fn keys_said(self, keys: &str) -> String {
        crate::keys::said(keys, self.is_mac())
    }

    pub(crate) fn say_not_saved(self, error: &ApiError) {
        // The connection is already cut, which is what was asked for: only the next time is in doubt.
        if error.field.as_deref() == Some("offline") {
            self.toasts
                .careful(t("settings.offline_not_kept"), error.detail.clone());
        } else {
            self.toasts.error(error);
        }
    }

    /// The language of the interface: the one chosen, or the one of the system.
    pub fn lang(self) -> Lang {
        let system = self.info.with(|i| i.as_ref().map(|i| i.system_language));
        // Without an answer of the program —it could not start— the webview says the one of the system.
        let said = || Lang::parse_loose(&window().navigator().language()?);
        (self.settings.with(|s| s.language))
            .or(system)
            .or_else(said)
            .unwrap_or(Lang::En)
    }

    pub fn is_dark(self) -> bool {
        self.settings
            .with(|s| crate::look::is_dark(&s.look, self.system))
    }

    pub fn is_mac(self) -> bool {
        self.info
            .with_untracked(|i| i.as_ref().is_some_and(|i| i.platform == "macos"))
    }

    /// The new picture is in place: the page asks for it again.
    pub fn picture_changed(self) {
        self.picture_version.update(|n| *n += 1);
    }

    pub fn kinds(self) -> Vec<ItemKind> {
        self.settings.with(visible_kinds)
    }

    // ── Libraries ──

    pub fn library(self, id: &str) -> Option<LibraryInfo> {
        self.libraries
            .with(|all| all.iter().find(|l| l.id == id).cloned())
    }

    pub fn library_name(self, id: &str) -> String {
        self.library(id)
            .as_ref()
            .map(i18n::library_name)
            .unwrap_or_default()
    }

    /// «My library».
    pub fn personal(self) -> Option<LibraryInfo> {
        self.libraries.with(|all| {
            all.iter()
                .find(|l| l.kind == LibraryKind::Personal)
                .cloned()
        })
    }

    /// Where the person can write, «My library» first. One that cannot be opened is only there if they have no other:
    /// saving in it says why.
    pub fn editable(self) -> Vec<LibraryInfo> {
        let mut all = self.libraries.get();
        all.retain(|l| l.can_edit);
        if !all.iter().all(closed) {
            all.retain(|l| !closed(l));
        }
        all.sort_by_key(|l| l.kind != LibraryKind::Personal);
        all
    }

    // ── Things done from many places ──

    /// Gives an order whose answer does not matter: if it fails, a notice says why.
    pub fn run<O: Order + 'static>(self, order: O) {
        self.run_then(order, |_| {});
    }

    /// Gives an order and does something with its answer. If it fails, a notice says why.
    pub fn run_then<O: Order + 'static>(self, order: O, then: impl FnOnce(O::Answer) + 'static) {
        spawn_local(async move {
            match call(order).await {
                Ok(answer) => then(answer),
                Err(error) => self.toasts.error(&error),
            }
        });
    }

    pub fn set_favorite(self, item: &ItemRef, favorite: bool) {
        self.run_then(
            SetFavorite {
                item: item.clone(),
                favorite,
            },
            move |()| self.content.update(|n| *n += 1),
        );
    }

    /// Saving an item gave it another name: what this window knew of it goes on with it.
    pub fn item_renamed(self, from: &ItemRef, to: &ItemRef) {
        self.nav.item_renamed(from, to);
        kept::item_renamed(from, to);
        self.written.update_untracked(|all| {
            if let Some(written) = all.remove(from) {
                all.insert(to.clone(), written);
            }
        });
    }

    /// Shows where a link goes before opening it: the address that the browser will get, letter by letter. As somebody
    /// else wrote it, one site can look like another.
    pub fn ask_to_open(self, url: String) {
        match library_core::markdown::openable(&url) {
            Some(address) => self.link.set(Some(address)),
            None => (self.toasts).error(&ApiError::new(ErrorCode::BadAddress).field("link")),
        }
    }
}

// ── Asking for data ─────────────────────────────────────────────────────────────────────────────────────

/// An answer that is being waited for. While a newer one arrives, the old one stays.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Load<T> {
    #[default]
    Waiting,
    Ready(T),
    Failed(ApiError),
}

impl<T> Load<T> {
    pub fn ready(&self) -> Option<&T> {
        match self {
            Load::Ready(value) => Some(value),
            _ => None,
        }
    }
}

/// Asks the program for something and asks again when what it depends on changes.
///
/// `order` runs like an effect: every signal it reads brings the answer again. `None` asks for nothing.
///
/// ```ignore
/// let versions = ask(move || Some(ListVersions { item: item.get(), lang: None }));
/// view! { {move || versions.with(|v| …)} }
/// ```
pub fn ask<O>(order: impl Fn() -> Option<O> + 'static) -> RwSignal<Load<O::Answer>>
where
    O: Order + 'static,
    O::Answer: Send + Sync + Clone + 'static,
{
    let state = RwSignal::new(Load::Waiting);
    let turn = StoredValue::new(0u32);
    Effect::new(move |_| {
        turn.update_value(|n| *n += 1);
        let mine = turn.get_value();
        let Some(order) = order() else {
            return state.set(Load::Waiting);
        };
        spawn_local(async move {
            let answer = call(order).await;
            // An answer that arrives late, or after its screen closed, is not shown.
            if turn.try_get_value() == Some(mine) {
                let _ = state.try_set(match answer {
                    Ok(value) => Load::Ready(value),
                    Err(error) => Load::Failed(error),
                });
            }
        });
    });
    state
}
