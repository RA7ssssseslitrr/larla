//! The libraries to which somebody invites the person, until they answer.

use app_shared::*;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::form::arrive;
use super::problem::Problem;
use super::words::you_can;
use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon};
use crate::nav::Route;
use crate::state::{Load, app, ask};
use crate::transport::call;
use crate::ui::*;

#[component]
pub fn Invitations() -> impl IntoView {
    let state = app();
    let offline = Memo::new(move |_| state.settings.with(|s| s.privacy.offline));
    // Only an account that is also for teams can receive them.
    let can = Memo::new(move |_| {
        state
            .account
            .with(|a| a.as_ref().is_some_and(|a| a.reaches(SignInFor::Teams)))
    });
    let again = RwSignal::new(0u32);
    let waiting = ask(move || {
        again.track();
        (can.get() && !offline.get()).then_some(MyInvitations {})
    });
    let answered = RwSignal::new(Vec::<u64>::new());
    move || {
        if offline.get() {
            return ().into_any();
        }
        if !can.get() {
            return view! {
                <p class="muted">
                    {t("sharing.invited_ask")} {i18n::gap()}
                    <Go to=Route::Account class="text-link">
                        {t("errors.go_sign_in")}
                    </Go>
                </p>
            }
            .into_any();
        }
        match waiting.get() {
            Load::Waiting => ().into_any(),
            Load::Failed(error) => {
                view! { <Problem error retry=move || again.update(|n| *n += 1) /> }.into_any()
            }
            Load::Ready(all) => {
                let left: Vec<_> = all
                    .into_iter()
                    .filter(|i| answered.with(|a| !a.contains(&i.id)))
                    .collect();
                (!left.is_empty())
                    .then(|| {
                        view! {
                            <Group title=t("sharing.invited_title")>
                                {left.into_iter().map(|one| view! { <Invited one answered /> }).collect_view()}
                            </Group>
                        }
                    })
                    .into_any()
            }
        }
    }
}

#[component]
fn Invited(one: InvitationForMe, answered: RwSignal<Vec<u64>>) -> impl IntoView {
    let id = one.id;
    let busy = RwSignal::new(false);
    let sure = RwSignal::new(false);
    let error = RwSignal::new(None::<ApiError>);
    let answer = move |accept: bool| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        spawn_local(async move {
            let answer = call(AnswerInvitation { id, accept }).await;
            if busy.try_set(false).is_some() {
                return app().toasts.if_failed(&answer);
            }
            match answer {
                Ok(Some(library)) => arrive(library),
                Ok(None) => {
                    app().toasts.done(t("sharing.invited_declined"));
                    answered.update(|a| a.push(id));
                }
                Err(why) => {
                    sure.set(false);
                    error.set(Some(why));
                }
            }
        });
    };
    let title = tf(
        "sharing.invited_by",
        &[("person", &one.from), ("name", &one.library_name)],
    );
    let seen = i18n::visibility(if one.private {
        Visibility::Private
    } else {
        Visibility::Public
    });
    let place = one.url.trim_start_matches("https://").to_owned();
    let question = tf("sharing.decline_title", &[("name", &one.library_name)]);
    view! {
        <div class="row invited">
            <span class="row-icon">
                <Glyph icon=Icon::People />
            </span>
            <span class="row-text">
                <span class="row-title">{title}</span>
                <span class="row-sub">{you_can(one.role)}</span>
                <span class="row-sub">
                    <span translate="no">{place}</span>
                    " · "
                    {seen}
                </span>
            </span>
            <span class="row-end">
                <Button tone=Tone::Quiet disabled=busy on_press=move || sure.set(true)>
                    {t("sharing.decline")}
                </Button>
                <Button tone=Tone::Primary busy on_press=move || answer(true)>
                    {t("sharing.accept")}
                </Button>
            </span>
            {move || {
                error
                    .get()
                    .map(|error| {
                        view! {
                            <div class="row-below">
                                <Problem error />
                            </div>
                        }
                    })
            }}
            <Show when=move || sure.get()>
                <Confirm
                    title=question.clone()
                    text=t("sharing.decline_text")
                    confirm=t("sharing.decline")
                    tone=Tone::Danger
                    busy
                    on_confirm=move || answer(false)
                    on_close=move || sure.set(false)
                />
            </Show>
        </div>
    }
}
