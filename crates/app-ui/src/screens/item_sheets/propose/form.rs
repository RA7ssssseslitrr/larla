//! What is sent with the item and what is asked before sending it.

use app_shared::{ApiError, ErrorCode, ItemDetail, LibraryInfo, Proposal, ProposeItem};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::before::{
    Asks, Files, Keys, Origins, PersonalData, SentBefore, Unread, Warnings, correct,
};
use super::found::Found;
use super::logic::{Checked, leaves_a_team, many_readers, missing};
use super::{Written, remember};
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon};
use crate::nav::{Filter, ItemSheet, Route};
use crate::parts::{Problem, SignIn};
use crate::screens::proposals::name_of;
use crate::screens::proposals::trouble::{Synchronize, Trouble, is_another_now, purpose, trouble};
use crate::state::app;
use crate::transport::call;
use crate::ui::*;

const MAX_MESSAGE: u32 = 4_000;

#[component]
pub fn Form(
    detail: ItemDetail,
    library: LibraryInfo,
    texts: RwSignal<Vec<Checked>>,
    found: Found,
    written: RwSignal<Written>,
    #[prop(into)] on_sent: Callback<(Proposal,)>,
    #[prop(into)] on_close: Callback<()>,
    /// The choice of the library.
    children: Children,
) -> impl IntoView {
    let app = app();
    let item = detail.card.item.clone();
    let name = i18n::library_name(&library);
    let community = library.kind == app_shared::LibraryKind::Community;
    let version_of = detail
        .original
        .as_ref()
        .is_some_and(|o| o.library == library.id);

    let message = RwSignal::new(written.with_untracked(|w| w.message.clone()));
    // What is wrong in the message is said below it, until it is corrected.
    let wrong_message = RwSignal::new(None::<String>);
    // The keys in it, which can be only an example.
    let keys_in_message = RwSignal::new(Vec::<String>::new());
    let message_box = NodeRef::<html::Textarea>::new();
    Effect::new(move |_| {
        let text = message.get();
        wrong_message.set(None);
        keys_in_message.set(vec![]);
        written.update(|w| w.message = text);
    });
    let allowed = RwSignal::new(Vec::<String>::new());
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<ApiError>);
    // The session is there but it is not enough, or it ended.
    let again = RwSignal::new(false);

    let to = StoredValue::new(library.id.clone());
    let need = purpose(Some(&library));
    let signed = Memo::new(move |_| {
        app.account
            .with(|a| a.as_ref().is_some_and(|a| a.reaches(need)))
    });
    let offline = Memo::new(move |_| app.settings.with(|s| s.privacy.offline));
    let improves = move || version_of && !written.with(|w| w.apart);
    let lacks = Memo::new(move |_| texts.with(|t| missing(t, improves())));
    // The community does not accept a text with something missing: better to know it now than after waiting.
    let incomplete = Memo::new(move |_| community && lacks.with(|l| !l.is_empty()));
    let key_inside = Memo::new(move |_| found.has_a_key(allowed));
    let unread = Memo::new(move |_| !found.unread().is_empty());

    let send = {
        let item = item.clone();
        move || {
            busy.set(true);
            error.set(None);
            wrong_message.set(None);
            keys_in_message.set(vec![]);
            let words = message.get_untracked().trim().to_owned();
            let order = app_shared::Propose {
                proposal: ProposeItem {
                    item: item.clone(),
                    to_library: to.get_value(),
                    message: words.clone(),
                    improve_original: untrack(improves),
                    allow: allowed.get_untracked(),
                },
            };
            let item = item.clone();
            spawn_local(async move {
                let answer = call(order).await;
                let refused = answer.as_ref().err();
                // What it says of the texts or of the message is said in its place, as before sending.
                let keys = match refused.map(|e| (e.code, e.field.as_deref())) {
                    Some((ErrorCode::SecretFound, Some("message"))) => {
                        found.keys_in(words).await.unwrap_or_default()
                    }
                    Some((ErrorCode::SecretFound, _) | (_, Some("by_ai"))) => {
                        found.read_again().await;
                        vec![]
                    }
                    _ => vec![],
                };
                if busy.try_set(false).is_some() {
                    // The sheet was closed meanwhile.
                    return match answer {
                        Ok(proposal) => {
                            remember(&item, None);
                            told_later(proposal);
                        }
                        Err(failure) => app.toasts.error(&failure),
                    };
                }
                match answer {
                    Ok(proposal) => on_sent.run((proposal,)),
                    Err(failure) if failure.field.as_deref() == Some("message") => {
                        wrong_message.set(Some(i18n::error(&failure)));
                        keys_in_message.set(keys);
                        dom::next_frame(move || {
                            if let Some(area) = message_box.try_get_untracked().flatten() {
                                let _ = area.focus();
                            }
                        });
                    }
                    // The list of keys says which ones they are, and the text to read is there.
                    Err(failure)
                        if (failure.code == ErrorCode::SecretFound
                            && key_inside.get_untracked())
                            || (failure.field.as_deref() == Some("by_ai")
                                && unread.get_untracked()) => {}
                    Err(failure) => {
                        let _ = again.try_set(trouble(&failure, true) == Trouble::SignIn);
                        let _ = error.try_set(Some(failure));
                    }
                }
            });
        }
    };
    let account = move || {
        if signed.get() && !again.get() {
            return None;
        }
        Some(view! {
            <SignIn
                purpose=need
                on_done=move || {
                    again.set(false);
                    error.set(None);
                }
            />
        })
    };
    let note = {
        let readers = many_readers(&library, "proposals.will_public")
            .unwrap_or_else(|| tf("proposals.will_team", &[("library", &name)]));
        let from_team = {
            let from = untrack(|| app.library(&item.library));
            leaves_a_team(from.as_ref(), &library)
                .then(|| from.as_ref().map(i18n::library_name))
                .flatten()
        };
        move || {
            let login = app
                .account
                .with(|a| a.as_ref().map(|a| a.login.clone()))
                .unwrap_or_default();
            let signed = tf("proposals.will_sign", &[("name", &login)]);
            let from_team = from_team.clone();
            view! {
                <div class="propose-note">
                    <Glyph icon=Icon::Person />
                    <div>
                        <p>{i18n::both(&readers, &signed)}</p>
                        {from_team
                            .map(|from| view! { <p>{tf("proposals.from_team", &[("library", &from)])}</p> })}
                    </div>
                </div>
            }
        }
    };
    let ways = version_of.then(|| {
        view! {
            <OptionCards
                label=t("proposals.how")
                value=Signal::derive(move || Some(written.with(|w| w.apart)))
                options=vec![
                    OptionCard::new(false, t("proposals.improve"), t("proposals.improve_text")),
                    OptionCard::new(true, t("proposals.apart"), t("proposals.apart_text")),
                ]
                on_change=move |apart| written.update(|w| w.apart = apart)
            />
        }
    });
    let complete = {
        let item = item.clone();
        let can_edit = detail.can_edit;
        move || {
            lacks.with_untracked(|l| correct(&item, l.first(), can_edit));
        }
    };
    let can_edit = detail.can_edit;
    let ready = Signal::derive(move || signed.get() && !again.get() && !offline.get());
    // Until the library is synchronized the answer would be the same.
    let refused = Memo::new(move |_| error.with(|e| e.as_ref().is_some_and(is_another_now)));
    // Why it cannot be sent yet: a button that does nothing has to say what it waits for.
    let waits = Memo::new(move |_| {
        if !ready.get() {
            None
        } else if unread.get() {
            Some("proposals.waits_read")
        } else if key_inside.get() {
            Some("proposals.waits_keys")
        } else {
            None
        }
    });
    let asks = {
        let item = item.clone();
        move || {
            lacks.with(|l| {
                (!l.is_empty()).then(|| {
                    view! { <Asks lacks=l.clone() item=item.clone() library=name.clone() community can_edit /> }
                })
            })
        }
    };
    view! {
        <DialogBody>
            <p class="muted">{t("proposals.send_text")}</p>
            // Who will read it depends on the library, and it has to be seen before sending also in a small window.
            <div class="propose-who">
                {children()} {move || ready.get().then(|| note.clone())}
            </div>
            {move || {
                offline
                    .get()
                    .then(|| {
                        view! {
                            <Notice icon=Icon::Offline title=t("errors.offline_title")>
                                <p>{t("proposals.offline_send")}</p>
                                <GoOnline />
                            </Notice>
                        }
                    })
            }}
            {move || ready.get().then(|| view! { <SentBefore library=to.get_value() texts /> })}
            {ways}
            // Completing it already means reading it.
            {
                let item = item.clone();
                move || (!incomplete.get()).then(|| view! { <Unread found item=item.clone() /> })
            }
            {asks}
            <Keys found allowed />
            <PersonalData found library=library.clone() item=item.clone() can_edit />
            <Origins found />
            <Warnings texts />
            <Files detail=detail.clone() />
            {move || {
                if offline.get() {
                    return ().into_any();
                }
                if !ready.get() {
                    return account().into_any();
                }
                view! {
                    <TextArea
                        label=t("proposals.message")
                        hint=t("proposals.message_hint")
                        value=message
                        error=wrong_message
                        rows=3
                        max=MAX_MESSAGE
                        node=message_box
                    />
                    {move || {
                        let keys = keys_in_message.get();
                        (!keys.is_empty()).then(|| view! { <OnlyAnExample keys allowed wrong_message /> })
                    }}
                }
                    .into_any()
            }}
            {move || {
                error
                    .get()
                    .or_else(|| found.failure())
                    .filter(|_| !again.get())
                    .map(|failure| view! { <Failure failure library=to.get_value() written error /> })
            }}
            {move || busy.get().then(|| view! { <Progress label=t("proposals.sending") /> })}
        </DialogBody>
        <DialogActions>
            {move || {
                waits
                    .get()
                    .filter(|_| !incomplete.get())
                    .map(|key| view! { <p class="propose-waits">{t(key)}</p> })
            }}
            <Button on_press=on_close>{t("common.cancel")}</Button>
            {move || {
                if incomplete.get() {
                    let complete = complete.clone();
                    let key = if can_edit { "proposals.complete" } else { "proposals.make_mine" };
                    view! {
                        <Button tone=Tone::Primary on_press=complete>
                            {t(key)}
                        </Button>
                    }
                        .into_any()
                } else {
                    let send = send.clone();
                    view! {
                        <Button
                            tone=Tone::Primary
                            icon=Icon::Send
                            busy
                            disabled=Signal::derive(move || !ready.get() || refused.get() || waits.get().is_some())
                            on_press=send
                        >
                            {t("proposals.send")}
                        </Button>
                    }
                        .into_any()
                }
            }}
        </DialogActions>
    }
}

fn told_later(proposal: Proposal) {
    let app = app();
    let name = name_of(&proposal.library);
    let to = Route::Proposal(proposal.library, proposal.number);
    app.toasts.done_with(
        tf("proposals.sent_to", &[("library", &name)]),
        t("proposals.sent_open"),
        move || app.nav.go(to.clone()),
    );
}

/// The keys of the message can be there on purpose, like the ones of the texts.
#[component]
fn OnlyAnExample(
    keys: Vec<String>,
    allowed: RwSignal<Vec<String>>,
    wrong_message: RwSignal<Option<String>>,
) -> impl IntoView {
    let said = wrong_message.get_untracked();
    let same = keys.clone();
    view! {
        <Checkbox
            label=t("sharing.blocked_allow")
            on=move || allowed.with(|a| same.iter().all(|key| a.contains(key)))
            on_change=move |yes: bool| {
                allowed
                    .update(|a| {
                        a.retain(|other| !keys.contains(other));
                        if yes {
                            a.extend(keys.iter().cloned());
                        }
                    });
                wrong_message.set(said.clone().filter(|_| !yes));
            }
        />
    }
}

/// Why it was not sent, with what can be done instead. What was written is still there.
#[component]
fn Failure(
    failure: ApiError,
    library: String,
    written: RwSignal<Written>,
    error: RwSignal<Option<ApiError>>,
) -> impl IntoView {
    let nav = app().nav;
    let see = library.clone();
    match (failure.code, failure.field.as_deref()) {
        // The program looked whether it had arrived before saying so.
        (ErrorCode::NoConnection, None) => {
            view! { <Problem text=t("proposals.cut") error=failure /> }.into_any()
        }
        (ErrorCode::NotAllowed, Some("no_proposals")) => view! {
            <Problem text=i18n::error(&failure) error=failure>
                <Button icon=Icon::Export on_press=move || nav.sheet(Some(ItemSheet::Export))>
                    {t("item.export")}
                </Button>
            </Problem>
        }
        .into_any(),
        _ if is_another_now(&failure) => {
            view! { <Synchronize error=failure library=see /> }.into_any()
        }
        (ErrorCode::AlreadyExists, _) => view! {
            <Problem text=t("errors.why.already_exists.proposal") error=failure>
                <Go to=Route::browse(Filter::library(&see)) class="btn">
                    {t("proposals.see_library")}
                </Go>
            </Problem>
        }
        .into_any(),
        (ErrorCode::NotFound, Some("original")) => {
            let apart = move || {
                written.update(|w| w.apart = true);
                error.set(None);
            };
            view! {
                <Problem text=i18n::error(&failure) error=failure>
                    <Button on_press=apart>{t("proposals.apart")}</Button>
                </Problem>
            }
            .into_any()
        }
        _ => view! { <ErrorNotice error=failure /> }.into_any(),
    }
}
