//! Short notices at the bottom of the window: what was done, or what could not be done.

use std::sync::Arc;

use app_shared::ApiError;
use leptos::html;
use leptos::prelude::*;

use super::feedback::{Mood, TechnicalDetails};
use super::offline::go_online;
use crate::dom;
use crate::failure::{self, Remedy};
use crate::i18n::{self, t};
use crate::icons::{Glyph, Icon};
use crate::nav::Route;
use crate::state::app;

/// Not a `Callback`: that one is gone with the screen that made it, and the notice outlives it.
type Action = Arc<dyn Fn() + Send + Sync>;

#[derive(Clone)]
struct Toast {
    id: u32,
    mood: Mood,
    text: String,
    detail: Option<String>,
    action: Option<(String, Action)>,
}

#[derive(Clone, Copy)]
pub struct Toasts {
    all: RwSignal<Vec<Toast>>,
    next: StoredValue<u32>,
}

impl Toasts {
    pub(crate) fn new() -> Toasts {
        Toasts {
            all: RwSignal::new(Vec::new()),
            next: StoredValue::new(0),
        }
    }

    fn add(
        self,
        mood: Mood,
        text: String,
        detail: Option<String>,
        action: Option<(String, Action)>,
        stay: u64,
    ) {
        let id = self.next.get_value();
        self.next.set_value(id + 1);
        self.all.update(|all| {
            all.retain(|t| t.text != text);
            // More than three at once is a wall, not a notice.
            if all.len() >= 3 {
                all.remove(0);
            }
            all.push(Toast {
                id,
                mood,
                text,
                detail,
                action,
            });
        });
        self.close_later(id, stay);
    }

    /// Whoever is reading it, or about to press it, is not hurried.
    fn close_later(self, id: u32, stay: u64) {
        dom::after(stay, move || {
            let read =
                document().query_selector(&format!("#toast-{id}:hover, #toast-{id}:focus-within"));
            if read.is_ok_and(|found| found.is_some()) {
                self.close_later(id, 2_000)
            } else {
                self.close(id)
            }
        });
    }

    fn close(self, id: u32) {
        self.all.update(|all| all.retain(|t| t.id != id));
    }

    /// Something was done: «Copied».
    pub fn done(self, text: impl Into<String>) {
        self.add(Mood::Good, text.into(), None, None, 4_000);
    }

    pub fn info(self, text: impl Into<String>) {
        self.add(Mood::Info, text.into(), None, None, 6_000);
    }

    /// Worth knowing, with something to do about it.
    pub fn info_with(
        self,
        text: impl Into<String>,
        action: impl Into<String>,
        run: impl Fn() + Send + Sync + 'static,
    ) {
        self.add(
            Mood::Info,
            text.into(),
            None,
            Some((action.into(), Arc::new(run))),
            12_000,
        );
    }

    /// Something was done in part, or in another way.
    pub fn careful(self, text: impl Into<String>, detail: Option<String>) {
        self.add(Mood::Warn, text.into(), detail, None, 12_000);
    }

    /// Something was done and can be undone or followed: «Deleted» with «Undo».
    pub fn done_with(
        self,
        text: impl Into<String>,
        action: impl Into<String>,
        run: impl Fn() + Send + Sync + 'static,
    ) {
        self.add(
            Mood::Good,
            text.into(),
            None,
            Some((action.into(), Arc::new(run))),
            9_000,
        );
    }

    /// What could not be done, with its way out. For what fails after the place where it was asked for is gone: if that
    /// place is still there, it is said in it, with [`super::ErrorNotice`].
    pub fn error(self, error: &ApiError) {
        self.error_saying(i18n::error(error), error);
    }

    /// For an order whose screen was left before it ended: what went well is seen by itself, what did not is said.
    pub fn if_failed<T>(self, answer: &Result<T, ApiError>) {
        if let Err(error) = answer {
            self.error(error);
        }
    }

    /// The same as [`Self::error`], with words that say of what: the person may be in another place.
    pub fn error_saying(self, text: String, error: &ApiError) {
        let detail = error.detail.clone();
        match failure::remedy(error) {
            // They chose to work offline: nothing is wrong.
            Remedy::GoOnline => {
                let action: Action = Arc::new(|| go_online(|| {}));
                let action = Some((t("errors.go_online"), action));
                self.add(Mood::Info, text, detail, action, 12_000)
            }
            Remedy::SignIn => {
                let action: Action = Arc::new(|| app().nav.go(Route::Account));
                let action = Some((t("errors.go_sign_in"), action));
                self.add(Mood::Bad, text, detail, action, 12_000)
            }
            // Others can be reading their text there: this does not go away while nobody looks.
            Remedy::Open(page) => {
                let action: Action = Arc::new(move || app().ask_to_open(page.clone()));
                let action = Some((t("errors.left_open"), action));
                self.add(Mood::Bad, text, None, action, 60 * 60_000)
            }
            Remedy::See(page) => {
                let action: Action = Arc::new(move || app().ask_to_open(page.clone()));
                let action = Some((t("sharing.address_open"), action));
                self.add(Mood::Warn, text, None, action, 12_000)
            }
            Remedy::Retry | Remedy::Update | Remedy::Nothing => {
                self.add(Mood::Bad, text, detail, None, 12_000)
            }
        }
    }
}

/// Where the notices appear. There is one, in `lib.rs`.
#[component]
pub fn ToastLayer(toasts: Toasts) -> impl IntoView {
    let node = NodeRef::<html::Div>::new();
    // Opening it again puts it over a dialog that was opened later.
    Effect::new(move |_| {
        let some = toasts.all.with(|all| !all.is_empty());
        let Some(layer) = node.get() else { return };
        let _ = layer.hide_popover();
        if some {
            let _ = layer.show_popover();
        }
    });
    view! {
        <div class="toasts" node_ref=node popover="manual" role="status" aria-live="polite" aria-label=t("common.notices")>
            <For each=move || toasts.all.get() key=|toast| toast.id let:toast>
                <div class=format!("toast {}", toast.mood.class()) id=format!("toast-{}", toast.id)>
                    <Glyph icon=if toast.mood == Mood::Bad { Icon::Warning } else { toast.mood.icon() } />
                    <div class="toast-text">
                        <p>{toast.text}</p>
                        {toast.detail.map(|detail| view! { <TechnicalDetails>{detail}</TechnicalDetails> })}
                    </div>
                    {toast
                        .action
                        .map(|(label, run)| {
                            view! {
                                <button
                                    type="button"
                                    class="btn"
                                    on:click=move |_| {
                                        toasts.close(toast.id);
                                        run();
                                    }
                                >
                                    <span class="btn-text">{label}</span>
                                </button>
                            }
                        })}
                    <button
                        type="button"
                        class="icon-btn"
                        aria-label=t("common.close")
                        on:click=move |_| toasts.close(toast.id)
                    >
                        <Glyph icon=Icon::Close />
                    </button>
                </div>
            </For>
        </div>
    }
}
