use app_shared::{APP_NAME, ApiError, CopyText};
use leptos::prelude::*;

use super::button::{Button, Go, Tone};
use super::offline::GoOnline;
use crate::failure::{Remedy, remedy};
use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon};
use crate::keys::Shortcut;
use crate::nav::{Route, Section};
use crate::state::{Load, app};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mood {
    #[default]
    Info,
    Good,
    Warn,
    Bad,
}

impl Mood {
    pub fn class(self) -> &'static str {
        match self {
            Mood::Info => "mood-info",
            Mood::Good => "mood-good",
            Mood::Warn => "mood-warn",
            Mood::Bad => "mood-bad",
        }
    }
    pub fn icon(self) -> Icon {
        match self {
            Mood::Info => Icon::Info,
            Mood::Good => Icon::Check,
            Mood::Warn => Icon::Warning,
            Mood::Bad => Icon::ShieldAlert,
        }
    }
}

/// Something worth reading before going on, in its place in the page.
#[component]
pub fn Notice(
    #[prop(optional)] mood: Mood,
    #[prop(optional, into)] icon: Option<Icon>,
    #[prop(optional, into)] title: Option<String>,
    /// It appears because of what the person has just done: a screen reader says it at once. What is bad always is.
    #[prop(optional)]
    urgent: bool,
    children: Children,
) -> impl IntoView {
    let role = if urgent || mood == Mood::Bad {
        "alert"
    } else {
        "note"
    };
    view! {
        <div class=format!("notice {}", mood.class()) role=role>
            <Glyph icon=icon.unwrap_or_else(|| mood.icon()) />
            <div class="notice-text">
                {title.map(|title| view! { <strong class="notice-title">{title}</strong> })} {children()}
            </div>
        </div>
    }
}

/// A failure of the program: what happened, what to do, the way there and, if somebody wants them, the technical details.
/// It goes near what was pressed. `retry` is only offered when trying again can help.
#[component]
pub fn ErrorNotice(
    #[prop(into)] error: ApiError,
    #[prop(optional, into)] retry: Option<Callback<()>>,
) -> impl IntoView {
    failure_notice(error, None, None, retry)
}

/// The only place where a failure is drawn. `text`: words of the place where it happens, more precise than the general
/// ones. `help`: buttons of that place, instead of the usual way out.
pub(crate) fn failure_notice(
    error: ApiError,
    text: Option<String>,
    help: Option<Children>,
    retry: Option<Callback<()>>,
) -> impl IntoView {
    let text = text.unwrap_or_else(|| i18n::error(&error));
    let remedy = remedy(&error);
    // Working offline is what they asked for: nothing is wrong.
    let (mood, icon) = match remedy {
        Remedy::GoOnline => (Mood::Info, Icon::Offline),
        _ => (Mood::Bad, Icon::Warning),
    };
    // An address is something to use, not a detail for programmers.
    let is_address = matches!(remedy, Remedy::Open(_) | Remedy::See(_));
    let detail = error.detail.filter(|_| !is_address);
    let help = match help {
        Some(help) => help(),
        None => way_out(remedy, retry),
    };
    view! {
        <Notice mood icon urgent=true>
            <p>{text}</p>
            {help}
            {detail.map(|detail| view! { <TechnicalDetails>{detail}</TechnicalDetails> })}
        </Notice>
    }
}

fn way_out(remedy: Remedy, retry: Option<Callback<()>>) -> AnyView {
    // The small window has no pages to go to.
    let quick = app().quick;
    let again =
        move || retry.map(|retry| view! { <Button on_press=retry>{t("common.retry")}</Button> });
    match remedy {
        Remedy::Retry => again().into_any(),
        Remedy::SignIn if !quick => view! {
            <Go to=Route::Account class="btn">
                {t("errors.go_sign_in")}
            </Go>
        }
        .into_any(),
        Remedy::GoOnline if !quick => (move || {
            if app().settings.with(|s| s.privacy.offline) {
                view! { <GoOnline /> }.into_any()
            } else {
                again().into_any()
            }
        })
        .into_any(),
        Remedy::Update if !quick => view! {
            <Go to=Route::Settings(Section::About) class="btn">
                {tf("errors.go_update", &[("app", &APP_NAME)])}
            </Go>
        }
        .into_any(),
        Remedy::Open(page) => left_behind(page).into_any(),
        Remedy::See(page) => view! {
            <Button icon=Icon::External on_press=move || app().ask_to_open(page.clone())>
                {t("sharing.address_open")}
            </Button>
        }
        .into_any(),
        Remedy::SignIn | Remedy::GoOnline | Remedy::Update | Remedy::Nothing => ().into_any(),
    }
}

/// Where a text that should not be there can still be, and how to delete it.
fn left_behind(page: String) -> impl IntoView {
    let address = page.clone();
    let copy = move || {
        app().run_then(
            CopyText {
                text: address.clone(),
            },
            |()| app().toasts.done(t("sharing.address_copied")),
        );
    };
    view! {
        <p>{t("errors.left_how")}</p>
        <div class="notice-actions">
            <Button icon=Icon::External on_press=move || app().ask_to_open(page.clone())>
                {t("errors.left_open")}
            </Button>
            <Button tone=Tone::Quiet icon=Icon::Copy on_press=copy>
                {t("errors.left_copy")}
            </Button>
        </div>
    }
}

/// Closed until somebody opens it: the only place for words of programmers.
#[component]
pub fn TechnicalDetails(children: Children) -> impl IntoView {
    view! {
        <details class="technical">
            <summary>{t("common.technical_details")}</summary>
            <div class="technical-text">{children()}</div>
        </details>
    }
}

/// A list with nothing: what goes there and how to put the first one.
#[component]
pub fn EmptyState(
    icon: Icon,
    #[prop(into)] title: String,
    #[prop(optional, into)] text: Option<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="empty">
            <Glyph icon />
            <h2>{title}</h2>
            {text.map(|text| view! { <p>{text}</p> })}
            {children.map(|children| view! { <div class="empty-actions">{children()}</div> })}
        </div>
    }
}

/// The shape of what is about to arrive.
#[component]
pub fn Skeleton(#[prop(default = 4)] rows: u32) -> impl IntoView {
    view! {
        <div class="skeleton" role="status">
            <span class="only-read">{t("common.loading")}</span>
            {(0..rows).map(|_| view! { <span class="skeleton-row" aria-hidden="true"></span> }).collect_view()}
        </div>
    }
}

/// Without `value` it only says that something is going on.
#[component]
pub fn Progress(
    #[prop(into)] label: String,
    #[prop(optional, into)] value: Signal<Option<u32>>,
) -> impl IntoView {
    view! {
        <div class="progress">
            <span>{label.clone()}</span>
            <progress max="100" aria-label=label value=move || value.get().map(|v| v.to_string())></progress>
        </div>
    }
}

/// One or two words about the state of something.
#[component]
pub fn Badge(
    #[prop(into)] label: String,
    #[prop(optional)] mood: Option<Mood>,
    #[prop(optional, into)] icon: Option<Icon>,
) -> impl IntoView {
    view! {
        <span class=format!("badge {}", mood.map(Mood::class).unwrap_or_default())>
            {icon.map(|icon| view! { <Glyph icon /> })} <span>{label}</span>
        </span>
    }
}

/// The keys of a shortcut of the settings, drawn as keys. Nothing if it is turned off.
#[component]
pub fn Keys(#[prop(into)] shortcut: Signal<String>) -> impl IntoView {
    move || {
        Shortcut::parse(&shortcut.get()).map(|shortcut| {
            let caps = shortcut.caps(app().is_mac());
            view! { <span class="keys">{caps.into_iter().map(|cap| view! { <kbd>{cap}</kbd> }).collect_view()}</span> }
        })
    }
}

/// What `ask` brings: grey shapes while it arrives, the failure if there is one, and then `ready`.
pub fn when_ready<T, V>(
    load: RwSignal<Load<T>>,
    ready: impl Fn(T) -> V + Send + Sync + 'static,
) -> impl IntoView
where
    T: Clone + Send + Sync + 'static,
    V: IntoView + 'static,
{
    move || match load.get() {
        Load::Waiting => view! { <Skeleton /> }.into_any(),
        Load::Ready(value) => ready(value).into_any(),
        Load::Failed(error) => view! { <ErrorNotice error /> }.into_any(),
    }
}

/// A main button that gives an order and waits for it.
#[component]
pub fn SaveButton(
    #[prop(into)] busy: Signal<bool>,
    #[prop(into)] on_press: Callback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        <Button tone=Tone::Primary busy on_press>
            {children()}
        </Button>
    }
}
