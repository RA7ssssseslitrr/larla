//! The first step of sharing: who will see it and where it is kept.

use app_shared::*;
use leptos::prelude::*;

use super::super::super::libraries::cards::{Card, Cards};
use super::super::super::libraries::problem::Problem;
use super::{Failed, Fields, Sending, Step, Work, last_button, my_login, short, tidy_name};
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::parts::BlockedList;
use crate::state::{Load, ask};
use crate::ui::offline::{OfflineNote, is_offline};
use crate::ui::*;

#[component]
pub fn Choose(work: Work, again: bool) -> impl IntoView {
    let Work {
        here,
        seen,
        organization,
        short_name,
        wrong_name,
        allowed,
        check,
        busy,
        ..
    } = work;
    let name = here.now(i18n::library_name);
    let me = my_login();
    // Coming back with a name that did not work, it is there to be changed.
    let writing_name = RwSignal::new(wrong_name.with_untracked(Option::is_some));
    let organizations = ask(|| (!is_offline()).then_some(ListOrganizations {}));

    Effect::new(move |before: Option<()>| {
        short_name.track();
        organization.track();
        if before.is_some() {
            wrong_name.set(None);
        }
    });
    Effect::new(move |_| {
        if wrong_name.with(Option::is_some) {
            writing_name.set(true);
        }
    });
    let choose_place = move |place: Option<String>| organization.set(place);
    let places = move || {
        let mut all = vec![(None, tf("sharing.where_mine", &[("name", &me)]))];
        if let Load::Ready(found) = organizations.get() {
            all.extend(found.into_iter().map(|o| (Some(o.login.clone()), o.login)));
        } else if let Some(chosen) = organization.get() {
            // It was chosen before going to look at a text.
            all.push((Some(chosen.clone()), chosen));
        }
        all
    };
    let looks = Memo::new(move |_| !work.to_look_at().is_empty());
    let checking = Memo::new(move |_| check.with(|c| *c == Load::Waiting));
    let next = move || {
        if work.short_name.with_untracked(|n| tidy_name(n)).is_empty() {
            return work.to_name(t("errors.field.repo_name"));
        }
        if looks.get_untracked() {
            work.error.set(None);
            return work.step.set(Step::Look);
        }
        work.share();
    };
    let ready = move || !work.stopped() && !is_offline();

    view! {
        <DialogBody>
            <OfflineNote text=t("sharing.offline_share") />
            {again.then(|| view! { <Notice urgent=true><p>{t("sharing.cut_nothing")}</p></Notice> })}
            <Fields work>
                {move || match check.get() {
                    Load::Waiting => ().into_any(),
                    Load::Failed(error) => {
                        view! { <Problem error retry=move || work.checks.update(|n| *n += 1) /> }.into_any()
                    }
                    Load::Ready(found) => view! { <BlockedList blocked=found.blocked allowed /> }.into_any(),
                }}
                <Cards
                    label=t("sharing.who_title")
                    value=seen
                    options=vec![
                        Card {
                            value: Visibility::Private,
                            icon: Icon::Lock,
                            title: t("sharing.who_private"),
                            text: t("sharing.who_private_text"),
                        },
                        Card {
                            value: Visibility::Public,
                            icon: Icon::Globe,
                            title: t("sharing.who_public"),
                            text: t("sharing.who_public_text"),
                        },
                    ]
                    on_change=move |v: Visibility| seen.set(v)
                />
                {move || {
                    (seen.get() == Visibility::Public)
                        .then(|| {
                            view! {
                                <Notice mood=Mood::Warn icon=Icon::Globe title=t("sharing.public_title")>
                                    <p>{t("sharing.public_text")}</p>
                                </Notice>
                            }
                        })
                }}
                <Select
                    label=t("sharing.where")
                    value=organization
                    options=places
                    on_change=choose_place
                />
                <p class="muted under-field">
                    {move || {
                        let team = organization.with(Option::is_some);
                        t(match (team, seen.get()) {
                            (false, _) => "sharing.where_mine_text",
                            (true, Visibility::Private) => "sharing.where_team_text",
                            (true, Visibility::Public) => "sharing.where_team_public_text",
                        })
                    }}
                </p>
                {move || {
                    matches!(organizations.get(), Load::Failed(_))
                        .then(|| view! { <p class="muted under-field">{t("sharing.where_unknown")}</p> })
                }}
                {move || {
                    if writing_name.get() {
                        view! {
                            <TextField
                                label=t("sharing.short_name")
                                value=short_name
                                hint=t("sharing.short_name_hint")
                                error=wrong_name
                                literal=true
                                max=100
                                on_enter=next
                            />
                        }
                            .into_any()
                    } else {
                        ().into_any()
                    }
                }}
                <p class="its-address">
                    <span class="muted">{t("sharing.its_address")}</span>
                    {i18n::gap()}
                    <strong translate="no">{move || work.address()}</strong>
                    {move || {
                        (!writing_name.get())
                            .then(|| {
                                view! {
                                    " "
                                    <button type="button" class="link-btn" on:click=move |_| writing_name.set(true)>
                                        {t("sharing.short_name_change")}
                                    </button>
                                }
                            })
                    }}
                </p>
            </Fields>
            <Failed work />
            {move || checking.get().then(|| view! { <Progress label=t("sharing.checking") /> })}
            {move || busy.get().then(|| view! { <Sending /> })}
        </DialogBody>
        <DialogActions>
            // Once it is being sent, closing the window does not stop it.
            <Button on_press=work.on_close>
                {move || t(if busy.get() { "common.close" } else { "common.cancel" })}
            </Button>
            <Button tone=Tone::Primary class="btn-long" busy disabled=move || !ready() on_press=next>
                {move || {
                    if looks.get() { t("common.next") } else { last_button(&short(&name), seen.get()) }
                }}
            </Button>
        </DialogActions>
    }
}
