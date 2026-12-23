//! The GitHub account of the person: what it is for, signing in, what it can do and leaving it.

use app_shared::{Account, GITHUB_APPS_PAGE, GITHUB_TOKENS_PAGE, SignInFor, SignOut};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::libraries::cards::{Card, Cards};
use crate::dom;
use crate::i18n::t;
use crate::icons::{Glyph, Icon};
use crate::parts::{Avatar, Page, SignIn, TakeBack, take_back_page};
use crate::state::app;
use crate::transport::call;
use crate::ui::*;

#[component]
pub fn AccountScreen() -> impl IntoView {
    let account = Memo::new(|_| app().account.get());
    // They have just signed out here: there is one thing left, which only they can do.
    let left = RwSignal::new(false);
    view! {
        <Page title=t("sharing.account_title") text=t("sharing.account_text")>
            {move || match account.get() {
                None => {
                    view! {
                        <Show when=move || left.get()>
                            <Left />
                        </Show>
                        <Without />
                    }
                        .into_any()
                }
                Some(account) => view! { <With account left /> }.into_any(),
            }}
        </Page>
    }
}

#[component]
fn Left() -> impl IntoView {
    let node = NodeRef::<html::Div>::new();
    // The button that was pressed is gone, and this is what there is to read now.
    Effect::new(move |_| {
        if let Some(node) = node.get() {
            dom::next_frame(move || {
                let _ = node.focus();
            });
        }
    });
    let (page, _) = take_back_page();
    let with_code = page == GITHUB_APPS_PAGE;
    view! {
        <div class="account-left" node_ref=node tabindex="-1">
            <Notice mood=Mood::Good title=t("settings.signed_out")>
                <p>{t(if with_code { "settings.signed_out_text" } else { "settings.signed_out_key" })}</p>
                <TakeBack />
                {with_code
                    .then(|| {
                        view! {
                            <button
                                type="button"
                                class="link-btn"
                                on:click=|_| app().ask_to_open(GITHUB_TOKENS_PAGE.to_owned())
                            >
                                {t("settings.key_too")}
                            </button>
                        }
                    })}
            </Notice>
        </div>
    }
}

/// Nobody is signed in: what for, and how.
#[component]
fn Without() -> impl IntoView {
    let purpose = RwSignal::new(SignInFor::Teams);
    view! {
        <Cards
            label=t("sharing.for_title")
            value=purpose
            options=vec![
                Card {
                    value: SignInFor::Teams,
                    icon: Icon::People,
                    title: t("sharing.for_teams"),
                    text: t("sharing.for_teams_text"),
                },
                Card {
                    value: SignInFor::Community,
                    icon: Icon::Send,
                    title: t("sharing.for_community"),
                    text: t("sharing.for_community_text"),
                },
            ]
            on_change=move |what: SignInFor| purpose.set(what)
        />
        <section class="account-enter">
            <p>{t("sharing.what_github_is")}</p>
            <p class="muted">
                {move || {
                    t(
                        match purpose.get() {
                            SignInFor::Teams => "sharing.for_teams_asks",
                            SignInFor::Community => "sharing.for_community_asks",
                        },
                    )
                }}
            </p>
            {move || view! { <SignIn purpose=purpose.get() short=true /> }}
        </section>
    }
}

/// What the account lets the person do, and what it does not.
fn abilities(can: SignInFor) -> [(bool, String); 3] {
    let teams = can >= SignInFor::Teams;
    [
        (true, t("sharing.can_propose")),
        (teams, t("sharing.can_share")),
        (teams, t("sharing.can_open")),
    ]
}

#[component]
fn With(account: Account, left: RwSignal<bool>) -> impl IntoView {
    let widening = RwSignal::new(false);
    let leaving = RwSignal::new(false);
    let name = account
        .name
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| account.login.clone());
    let place = format!("github.com/{}", account.login);
    let page = format!("https://{place}");
    let (permissions, _) = take_back_page();
    let leave = move || {
        if leaving.get_untracked() {
            return;
        }
        leaving.set(true);
        spawn_local(async move {
            let answer = call(SignOut {}).await;
            let _ = leaving.try_set(false);
            match answer {
                Ok(()) => {
                    let _ = left.try_set(true);
                    app().account.set(None);
                }
                Err(error) => app().toasts.error(&error),
            }
        });
    };
    let expired = account.expired;
    view! {
        {expired
            .then(|| {
                view! {
                    <Notice mood=Mood::Warn title=t("errors.sign_in_again")>
                        <p>{t("sharing.session_ended")}</p>
                        <SignIn purpose=account.can short=true />
                    </Notice>
                }
            })}
        <Group>
            <div class="row account">
                <Avatar name=name.clone() />
                <span class="row-text">
                    <strong class="account-name">{name}</strong>
                    <span class="row-sub" translate="no">
                        {place}
                    </span>
                </span>
                <span class="row-end">
                    <Button icon=Icon::External on_press=move || app().ask_to_open(page.clone())>
                        {t("sharing.account_see")}
                    </Button>
                </span>
            </div>
        </Group>
        <Group title=t("sharing.can_title")>
            {abilities(account.can)
                .into_iter()
                .map(|(yes, what)| {
                    // With a session that ended none of them can be done, and entering again brings them back.
                    let yes = yes && !expired;
                    let not = (!yes && !expired).then(|| t("sharing.can_not"));
                    view! {
                        <div class="row ability" class:off=!yes>
                            <span class="row-icon">
                                <Glyph icon=if yes { Icon::Check } else { Icon::Minus } />
                            </span>
                            <span class="row-text">{what}</span>
                            {not.map(|not| view! { <span class="row-end">{not}</span> })}
                        </div>
                    }
                })
                .collect_view()}
            {(account.can < SignInFor::Teams && !expired)
                .then(|| {
                    view! {
                        <div class="row row-form">
                            {move || {
                                if widening.get() {
                                    view! { <SignIn purpose=SignInFor::Teams short=true /> }.into_any()
                                } else {
                                    view! {
                                        <div class="widen">
                                            <p>{t("sharing.widen_text")}</p>
                                            <Button tone=Tone::Primary on_press=move || widening.set(true)>
                                                {t("sharing.widen")}
                                            </Button>
                                        </div>
                                    }
                                        .into_any()
                                }
                            }}
                        </div>
                    }
                })}
        </Group>
        <Group title=t("sharing.session_title")>
            {(!expired)
                .then(|| {
                    view! {
                        <Row
                            icon=if account.remembered { Icon::Lock } else { Icon::Clock }
                            title=t(if account.remembered { "sharing.remembered" } else { "sharing.not_remembered" })
                            text=t(
                                if account.remembered { "sharing.remembered_text" } else { "sharing.not_remembered_text" },
                            )
                        >
                            {None::<String>}
                        </Row>
                    }
                })}
            <Row icon=Icon::SignOut title=t("sharing.sign_out_title") text=t("sharing.sign_out_text")>
                <Button busy=leaving on_press=leave>
                    {t("sharing.sign_out")}
                </Button>
            </Row>
            <Row icon=Icon::Key title=t("sharing.account_revoke_title") text=t("sharing.account_revoke_text")>
                <Button on_press=move || app().ask_to_open(permissions.to_owned())>
                    {t("sharing.account_revoke")}
                </Button>
            </Row>
        </Group>
    }
}
