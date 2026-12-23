use app_shared::*;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::state::app;
use crate::transport::call;
use crate::ui::*;

/// Shows its content only with an account that is enough for it; without one, it explains why it is needed and lets the
/// person sign in right there.
#[component]
pub fn WithAccount(
    /// What it is needed for.
    purpose: SignInFor,
    children: ChildrenFn,
) -> impl IntoView {
    let enough = Memo::new(move |_| {
        app()
            .account
            .with(|a| a.as_ref().is_some_and(|a| a.reaches(purpose)))
    });
    move || {
        if enough.get() {
            children().into_any()
        } else {
            view! { <SignIn purpose /> }.into_any()
        }
    }
}

/// The page of GitHub where people take back what they gave to the program, which cannot do it by itself: the
/// permission or, where one only signs in with a key made by hand, that key.
pub fn take_back_page() -> (&'static str, String) {
    let with_code = app()
        .info
        .with_untracked(|i| i.as_ref().is_some_and(|i| i.sign_in_with_code));
    if with_code {
        (GITHUB_APPS_PAGE, t("settings.permission_go"))
    } else {
        (GITHUB_TOKENS_PAGE, t("settings.key_go"))
    }
}

#[component]
pub fn TakeBack() -> impl IntoView {
    let (page, text) = take_back_page();
    view! {
        <Button icon=Icon::External on_press=move || app().ask_to_open(page.to_owned())>
            {text}
        </Button>
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Start,
    Code(SignInCode),
    Token,
}

/// Signing in to GitHub: with a code that is written in its page, or with a key made by hand. When it is done,
/// `app().account` changes and `on_done` runs.
#[component]
pub fn SignIn(
    purpose: SignInFor,
    /// Without title nor reasons, for a place that already gives them.
    #[prop(optional)]
    short: bool,
    #[prop(optional, into)] on_done: Option<Callback<()>>,
) -> impl IntoView {
    let app = app();
    let node = NodeRef::<html::Section>::new();
    let expired = (app.account).with_untracked(|a| a.as_ref().is_some_and(|a| a.expired));
    // There is an account, but it was opened only to propose.
    let widen = app
        .account
        .with_untracked(|a| a.as_ref().is_some_and(|a| a.can < purpose));
    let keychain = app
        .info
        .with_untracked(|i| i.as_ref().is_none_or(|i| i.keychain));
    let with_code = app
        .info
        .with_untracked(|i| i.as_ref().is_some_and(|i| i.sign_in_with_code));
    let first = if with_code { Step::Start } else { Step::Token };
    let step = RwSignal::new(first);
    let error = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);
    let done = Callback::new(move |account: Account| {
        app.toasts
            .done(tf("sharing.signed_in", &[("name", &account.login)]));
        app.account.set(Some(account));
        if let Some(on_done) = on_done {
            on_done.run(());
        }
    });
    let begin = move || {
        busy.set(true);
        error.set(None);
        spawn_local(async move {
            let answer = call(SignInStart { purpose }).await;
            if busy.try_set(false).is_some() {
                return; // The screen closed meanwhile.
            }
            match answer {
                Ok(code) => {
                    step.set(Step::Code(code.clone()));
                    wait(code, step, error, done);
                }
                Err(e) => error.set(Some(i18n::error(&e))),
            }
        });
    };
    let (title, what_for) = match purpose {
        _ if widen => ("sharing.sign_in_widen", "sharing.sign_in_widen_text"),
        _ if expired => ("errors.sign_in_again", "sharing.session_ended"),
        SignInFor::Community => ("sharing.sign_in_title", "sharing.sign_in_community"),
        SignInFor::Teams => ("sharing.sign_in_title", "sharing.sign_in_teams"),
    };
    // The button that was pressed goes away with its step: the keyboard goes on in the next one.
    Effect::new(move |before: Option<()>| {
        step.track();
        if before.is_some() {
            dom::next_frame(move || {
                if let Some(node) = node.try_get_untracked().flatten() {
                    dom::focus_first(&node, "button, input");
                }
            });
        }
    });
    let offline = Memo::new(move |_| app.settings.with(|s| s.privacy.offline));
    view! {
        <section class="sign-in" node_ref=node>
            {(!short).then(|| view! { <h2>{t(title)}</h2> <p>{t(what_for)}</p> })}
            {move || {
                offline
                    .get()
                    .then(|| {
                        view! {
                            <Notice icon=Icon::Offline title=t("sharing.sign_in_offline")>
                                <GoOnline />
                            </Notice>
                        }
                    })
            }}
            <div role="alert">
                {move || error.get().map(|text| view! { <Notice mood=Mood::Warn title=text>{None::<String>}</Notice> })}
            </div>
            {move || match step.get() {
                _ if offline.get() => ().into_any(),
                Step::Start => {
                    view! {
                        <div class="sign-in-actions">
                            <Button tone=Tone::Primary icon=Icon::Person busy on_press=begin>
                                {t("sharing.sign_in")}
                            </Button>
                            <Button tone=Tone::Quiet on_press=move || step.set(Step::Token)>
                                {t("sharing.use_token")}
                            </Button>
                        </div>
                    }
                        .into_any()
                }
                Step::Code(code) => view! { <Code code on_cancel=move || step.set(Step::Start) /> }.into_any(),
                Step::Token => {
                    view! {
                        <ByHand purpose on_done=done />
                        {with_code
                            .then(|| {
                                view! {
                                    <Button tone=Tone::Quiet on_press=move || step.set(Step::Start)>
                                        {t("sharing.use_code")}
                                    </Button>
                                }
                            })}
                    }
                        .into_any()
                }
            }}
            <p class="muted">
                {t(if keychain { "sharing.sign_in_kept" } else { "sharing.sign_in_not_kept" })}
            </p>
        </section>
    }
}

/// Asks every few seconds whether the person has already said yes in the page of GitHub. It stops when the person
/// cancels, when the code expires or when the screen closes.
fn wait(
    code: SignInCode,
    step: RwSignal<Step>,
    error: RwSignal<Option<String>>,
    done: Callback<Account>,
) {
    spawn_local(async move {
        let mut every = code.poll_every.clamp(1, 60);
        let mut failures = 0;
        let mut left = i64::from(code.expires_in);
        loop {
            dom::sleep((every * 1000) as i32).await;
            left -= i64::from(every);
            if step.try_with_untracked(|s| *s == Step::Code(code.clone())) != Some(true) {
                return;
            }
            let answer = call(SignInPoll {}).await;
            if step.try_with_untracked(|s| *s == Step::Code(code.clone())) != Some(true) {
                return;
            }
            let why = match answer {
                Ok(SignInProgress::Done { account }) => return done.run(account),
                Ok(SignInProgress::Waiting) if left > 0 => {
                    failures = 0;
                    continue;
                }
                Ok(SignInProgress::SlowDown { poll_every }) if left > 0 => {
                    every = poll_every.clamp(every, 120);
                    continue;
                }
                Ok(SignInProgress::Denied) => t("sharing.sign_in_denied"),
                Ok(_) => t("sharing.sign_in_expired"),
                // A cut of a moment does not spoil a code that is still good.
                Err(e) if e.code == ErrorCode::NoConnection && failures < 5 && left > 0 => {
                    failures += 1;
                    continue;
                }
                // It was cancelled, or somebody signed out, from another place: that is what was wanted.
                Err(e) if e.code == ErrorCode::BadRequest => return step.set(Step::Start),
                Err(e) => i18n::error(&e),
            };
            error.set(Some(why));
            return step.set(Step::Start);
        }
    });
}

#[component]
fn Code(code: SignInCode, #[prop(into)] on_cancel: Callback<()>) -> impl IntoView {
    let page = code.page.clone();
    let text = code.code.clone();
    let copy = move || {
        app().run_then(CopyText { text: text.clone() }, |()| {
            app().toasts.done(t("sharing.code_copied"))
        })
    };
    view! {
        <ol class="sign-in-steps">
            <li>
                <p>{t("sharing.code_copy")}</p>
                <p class="sign-in-code" translate="no">
                    <output>{code.code}</output>
                    <Button icon=Icon::Copy on_press=copy>
                        {t("sharing.code_copy_button")}
                    </Button>
                </p>
            </li>
            <li>
                <p>{t("sharing.code_write")}</p>
                <Button tone=Tone::Primary icon=Icon::External on_press=move || app().run(OpenLink { url: page.clone() })>
                    {t("sharing.code_open")}
                </Button>
            </li>
        </ol>
        <div class="sign-in-waiting" role="status">
            <Progress label=t("sharing.code_waiting") />
        </div>
        <Button on_press=on_cancel>{t("common.cancel")}</Button>
    }
}

/// Of a key that has just been pasted, «your session has expired» would say nothing.
fn refused(error: &ApiError) -> String {
    match (error.code, error.field.as_deref()) {
        (ErrorCode::SignInAgain, _) => t("errors.field.token"),
        (ErrorCode::NoAccess, Some("token")) => t("sharing.token_weak"),
        _ => i18n::error(error),
    }
}

/// With a key («token») that the person makes in the settings of GitHub. The link opens the form with the right boxes.
#[component]
fn ByHand(purpose: SignInFor, on_done: Callback<Account>) -> impl IntoView {
    let token = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);
    let scopes = match purpose {
        SignInFor::Community => "public_repo",
        SignInFor::Teams => "repo,read:org",
    };
    let form = format!("{GITHUB_TOKENS_PAGE}/new?description={APP_NAME}&scopes={scopes}");
    let enter = move || {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        spawn_local(async move {
            let answer = call(SignInWithToken {
                token: token.get_untracked().trim().to_owned(),
            })
            .await;
            if busy.try_set(false).is_some() {
                // The screen closed meanwhile. The account, if there is one now, comes by itself.
                if let Err(e) = answer
                    && e.code != ErrorCode::BadRequest
                {
                    app().toasts.error_saying(refused(&e), &e);
                }
                return;
            }
            match answer {
                Ok(account) => {
                    token.set(String::new());
                    on_done.run(account);
                }
                Err(e) if e.code == ErrorCode::BadRequest => {}
                Err(e) => error.set(Some(refused(&e))),
            }
        });
    };
    view! {
        <ol class="sign-in-steps">
            <li>
                <p>{t("sharing.token_make")}</p>
                <Button icon=Icon::External on_press=move || app().ask_to_open(form.clone())>
                    {t("sharing.token_open")}
                </Button>
            </li>
            <li>
                <TextField label=t("sharing.token_paste") value=token kind="password" error on_enter=enter />
                <Button tone=Tone::Primary busy disabled=move || token.with(|t| t.trim().is_empty()) on_press=enter>
                    {t("sharing.token_enter")}
                </Button>
            </li>
        </ol>
    }
}
