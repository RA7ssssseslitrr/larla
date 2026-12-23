//! Open a library with the link that somebody sent.

use app_shared::*;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::door::can_be_invited;
use super::form::arrive;
use super::link::{self, Link, Place};
use super::problem::Problem;
use super::site::{self, Doubt};
use super::words::while_updating;
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon};
use crate::nav::Route;
use crate::parts::SignIn;
use crate::state::{app, ask};
use crate::transport::call;
use crate::ui::offline::{OfflineNote, is_offline};
use crate::ui::*;

/// Why the library did not come.
#[derive(Clone, Debug, PartialEq)]
enum Stopped {
    /// Only who is invited can see it, and nobody is signed in.
    NeedsAccount,
    /// There is an invitation for it that waits for an answer.
    Invited(InvitationForMe),
    /// There is something there, but not a library.
    NotALibrary,
    /// The program does not know who runs the site, and the person has to say that they do.
    UnknownSite,
    Failed(ApiError),
}

fn is_not_there(why: &Stopped) -> bool {
    matches!(why, Stopped::Failed(error) if error.code == ErrorCode::NotFound)
}

#[component]
pub fn WithLink(
    /// An address to begin with: it is brought without asking for anything else, unless there can be an invitation to it.
    begin: Option<String>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let at_once = begin.is_some();
    let text = RwSignal::new(begin.unwrap_or_default());
    let link = Memo::new(move |_| text.with(|t| link::read(t)));
    let here = Memo::new(move |_| match link.get() {
        Link::Library(place) => app()
            .libraries
            .with(|all| link::already_here(&place, all).cloned()),
        _ => None,
    });
    // They can have it from before they were taken out, or only to read it: the invitation goes first.
    let state = app();
    let again = RwSignal::new(0u32);
    let waiting = ask(move || {
        again.track();
        let reaches = |a: &Account| a.reaches(SignInFor::Teams);
        let can = state.account.with(|a| a.as_ref().is_some_and(reaches));
        let here = here.with(|l| l.as_ref().is_some_and(can_be_invited));
        (here && can && !is_offline()).then_some(MyInvitations {})
    });
    let invited = Memo::new(move |_| {
        let url = here.with(|l| Some(l.as_ref()?.remote.as_ref()?.url.clone()))?;
        waiting.with(|w| to(&url, w.ready()?))
    });
    // Nobody is told that it is wrong while still writing.
    let tried = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let stopped = RwSignal::new(None::<Stopped>);
    let wrong = Signal::derive(move || match link.get() {
        Link::Person(name) => Some(tf("sharing.link_person", &[("name", &name)])),
        Link::Nothing if tried.get() => Some(t("sharing.link_wrong")),
        Link::Empty if tried.get() => Some(t("sharing.link_empty")),
        _ => None,
    });
    // The program does not know everybody who keeps libraries: about the rest, it is the person who knows.
    let refused = RwSignal::new(false);
    let unknown = Memo::new(move |_| match link.get() {
        Link::Library(place) if here.with(Option::is_none) => {
            (refused.get() || !site::is_known(&place.site)).then_some(place.site)
        }
        _ => None,
    });
    Effect::new(move |_| {
        link.track();
        stopped.set(None);
        tried.set(false);
        refused.set(false);
    });

    // What to do then is in the notice, not in the button of the dialog.
    let elsewhere = Memo::new(move |_| {
        stopped.with(|s| matches!(s, Some(Stopped::NeedsAccount | Stopped::NotALibrary)))
    });

    let bring = move || {
        tried.set(true);
        let Link::Library(place) = link.get_untracked() else {
            return;
        };
        if busy.get_untracked() {
            return;
        }
        let invitation = invited
            .get_untracked()
            .or(match stopped.get_untracked() {
                Some(Stopped::Invited(invitation)) => Some(invitation),
                _ => None,
            })
            .map(|i| i.id);
        if let Some(library) = here.get_untracked().filter(|_| invitation.is_none()) {
            return app().nav.go(Route::Library(library.id));
        }
        if untrack(is_offline) {
            return;
        }
        busy.set(true);
        // The button said «I know who runs it» if the site was not one of the known ones.
        let site_is_known = unknown.with_untracked(Option::is_some);
        stopped.set(None);
        spawn_local(async move {
            let answer = match invitation {
                Some(id) => call(AnswerInvitation { id, accept: true })
                    .await
                    .and_then(|l| l.ok_or_else(|| ErrorCode::NotFound.into()))
                    .map_err(Stopped::Failed),
                None => join(&place, site_is_known).await,
            };
            if busy.try_set(false).is_some() {
                // The dialog closed meanwhile; the library is in the list if it came.
                if let Err(Stopped::Failed(error)) = answer {
                    app().toasts.error(&error);
                }
                return;
            }
            match answer {
                Ok(library) => arrive(library),
                Err(Stopped::UnknownSite) => refused.set(true),
                Err(why) => {
                    // It said that somebody invited them, and that is not so any more.
                    if invitation.is_some() && is_not_there(&why) {
                        again.update(|n| *n += 1);
                    }
                    stopped.set(Some(why));
                }
            }
        });
    };
    if at_once {
        // The effect that forgets the last try runs first.
        dom::next_frame(move || {
            let may_be_invited = || here.with_untracked(|l| l.as_ref().is_some_and(can_be_invited));
            if unknown.try_get_untracked() == Some(None) && !may_be_invited() {
                bring();
            }
        });
    }

    view! {
        <Dialog title=t("sharing.link_title") on_close>
            <DialogBody>
                <TextField
                    label=t("sharing.link_label")
                    value=text
                    hint=t("sharing.link_hint")
                    error=wrong
                    icon=Icon::Link
                    literal=true
                    // Enter does not say «I know who runs it»: that is read first.
                    on_enter=move || {
                        if unknown.with_untracked(Option::is_none) {
                            bring();
                        }
                    }
                />
                <div class="link-found" role="status">
                    {move || match (link.get(), here.get()) {
                        (Link::Library(_), Some(_)) if invited.with(Option::is_some) => {
                            invited.get().map(|invitation| view! { <Invited invitation /> }).into_any()
                        }
                        (Link::Library(_), Some(library)) => {
                            view! {
                                <Notice title=tf("sharing.link_have", &[("name", &i18n::library_name(&library))])>
                                    {None::<String>}
                                </Notice>
                            }
                                .into_any()
                        }
                        (Link::Library(place), None) => view! { <Found place /> }.into_any(),
                        _ => ().into_any(),
                    }} {move || unknown.get().map(|site| view! { <Unknown site /> })}
                </div>
                <OfflineNote text=t("sharing.offline_link") />
                {move || {
                    stopped
                        .get()
                        .map(|stopped| match stopped {
                            Stopped::NeedsAccount => {
                                view! {
                                    <Notice title=t("sharing.link_private")>
                                        <SignIn purpose=SignInFor::Teams short=true on_done=bring />
                                    </Notice>
                                }
                                    .into_any()
                            }
                            Stopped::Invited(invitation) => view! { <Invited invitation /> }.into_any(),
                            Stopped::NotALibrary => {
                                view! {
                                    <Notice mood=Mood::Warn title=t("sharing.link_not_library")>
                                        <p>{t("sharing.link_not_library_text")}</p>
                                        <Go to=Route::Import { library: None } class="btn">
                                            {t("sharing.link_import")}
                                        </Go>
                                    </Notice>
                                }
                                    .into_any()
                            }
                            Stopped::Failed(error) => view! { <Problem error retry=bring /> }.into_any(),
                            Stopped::UnknownSite => ().into_any(),
                        })
                }}
                {move || busy.get().then(|| view! { <Progress label=t("sharing.link_bringing") /> })}
            </DialogBody>
            <DialogActions>
                <Button on_press=on_close>{t("common.cancel")}</Button>
                {move || {
                    if elsewhere.get() {
                        return ().into_any();
                    }
                    if unknown.with(Option::is_some) {
                        return view! {
                            <Button class="btn-long" busy disabled=move || is_offline() on_press=bring>
                                {t("sharing.site_open")}
                            </Button>
                        }
                            .into_any();
                    }
                    let away = move || is_offline() && here.with(Option::is_none);
                    view! {
                        <Button tone=Tone::Primary busy disabled=away on_press=bring>
                            {move || {
                                t(
                                    if invited.with(Option::is_some)
                                        || stopped.with(|s| matches!(s, Some(Stopped::Invited(_))))
                                    {
                                        "sharing.link_accept"
                                    } else if here.with(Option::is_some) {
                                        "sharing.link_go"
                                    } else {
                                        "sharing.link_bring"
                                    },
                                )
                            }}
                        </Button>
                    }
                        .into_any()
                }}
            </DialogActions>
        </Dialog>
    }
}

/// Who invites this person, and what they will be able to do.
#[component]
fn Invited(invitation: InvitationForMe) -> impl IntoView {
    view! {
        <Notice icon=Icon::People title=tf("sharing.link_invited", &[("name", &invitation.from)])>
            <p>{super::words::you_can(invitation.role)}</p>
        </Notice>
    }
}

/// The invitation to the library of that address.
fn to(url: &str, all: &[InvitationForMe]) -> Option<InvitationForMe> {
    all.iter()
        .find(|i| i.url.eq_ignore_ascii_case(url))
        .cloned()
}

/// What will come, before it comes. The site has a line of its own, and is always seen whole: the rest of an address can
/// say anything.
#[component]
fn Found(place: Place) -> impl IntoView {
    view! {
        <div class="found">
            <Glyph icon=Icon::Library />
            <div class="row-text">
                <strong>{tf("sharing.link_found", &[("name", &place.name), ("owner", &place.owner)])}</strong>
                <span class="row-sub">
                    {t("sharing.link_kept_at")} {i18n::gap()} <strong class="site" translate="no" dir="ltr">
                        {place.site}
                    </strong>
                </span>
            </div>
        </div>
        <p class="muted">{t("sharing.link_will")}</p>
    }
}

/// The site is not one of those that everybody knows: what that means, before going there.
#[component]
fn Unknown(site: String) -> impl IntoView {
    let doubt = site::doubt(&site).map(|doubt| match doubt {
        Doubt::Like(known) => tf("sharing.site_like", &[("site", &known)]),
        Doubt::OtherLetters => t("sharing.site_letters"),
    });
    view! {
        <Notice mood=Mood::Warn icon=Icon::Globe title=t("sharing.site_title")>
            <p class="site-alone" translate="no" dir="ltr">
                {site}
            </p>
            {doubt
                .map(|doubt| {
                    view! {
                        <p>
                            <strong>{doubt}</strong>
                        </p>
                    }
                })}
            <p>{t("sharing.site_text")}</p>
        </Notice>
    }
}

async fn join(place: &Place, site_is_known: bool) -> Result<LibraryInfo, Stopped> {
    let error = match call(JoinLibrary {
        url: place.url.clone(),
        site_is_known,
    })
    .await
    {
        Ok(library) => return Ok(library),
        Err(error) => error,
    };
    let at_github = place.site == "github.com";
    match (error.code, error.field.as_deref()) {
        (ErrorCode::NotAllowed, Some("site")) => Err(Stopped::UnknownSite),
        // The account of the program is of GitHub: at another site it opens nothing.
        (ErrorCode::NotSignedIn | ErrorCode::SignInAgain | ErrorCode::NoAccess, _)
            if !at_github =>
        {
            Err(Stopped::Failed(
                ApiError::new(ErrorCode::NoAccess).field("elsewhere"),
            ))
        }
        (ErrorCode::NotSignedIn | ErrorCode::SignInAgain, _) => Err(Stopped::NeedsAccount),
        (ErrorCode::BadLibrary, None) => Err(Stopped::NotALibrary),
        // The link and the invitation arrive on their own: whoever pastes the link may not have answered yet.
        (ErrorCode::NoAccess, None) => {
            let waiting = call(MyInvitations {}).await.unwrap_or_default();
            Err(match to(&place.url, &waiting) {
                Some(invitation) => Stopped::Invited(invitation),
                None => Stopped::Failed(error.field("library")),
            })
        }
        _ => Err(Stopped::Failed(while_updating(error))),
    }
}
