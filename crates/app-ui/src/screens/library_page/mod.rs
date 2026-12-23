//! The page of a library: what it is, how it is with respect to the shared one, who is in it and what can be done.

mod closed;
mod deleted;
mod first;
mod folder;
mod head;
mod invite;
mod look;
mod more;
mod not_done;
mod people;
mod question;
mod remove;
mod share;
mod state;
mod stop;

use app_shared::*;
use leptos::prelude::*;

use super::libraries::door::door;
use super::libraries::form::NewLibrary;
use super::libraries::words;
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon};
use crate::nav::Route;
use crate::state::{Load, app, ask};
use crate::ui::*;

/// The library of the page, as it is now. It changes while the page is open: each part reads only what it shows, so that
/// what somebody is writing in another is not lost.
#[derive(Clone, Copy)]
struct Here {
    library: Memo<Option<LibraryInfo>>,
    /// Goes up when somebody was invited from another part of the page.
    people: RwSignal<u32>,
    /// The question that got a «not now»: it is one line until somebody wants to see it.
    later: RwSignal<Option<SyncQuestion>>,
    /// Goes up when another part of the page asks to synchronize.
    update: RwSignal<u32>,
}

impl Here {
    fn get<T: Default>(self, read: impl Fn(&LibraryInfo) -> T) -> T {
        self.library
            .with(|l| l.as_ref().map(read).unwrap_or_default())
    }
    fn now<T: Default>(self, read: impl Fn(&LibraryInfo) -> T) -> T {
        self.library
            .with_untracked(|l| l.as_ref().map(read).unwrap_or_default())
    }
    fn follow<T>(self, read: impl Fn(&LibraryInfo) -> T + Send + Sync + 'static) -> Memo<T>
    where
        T: Default + PartialEq + Send + Sync + 'static,
    {
        Memo::new(move |_| self.get(&read))
    }
    fn id(self) -> String {
        self.now(|l| l.id.clone())
    }
    /// Takes the person to what was deleted, wherever it is folded.
    fn show_deleted(self) {
        go_to(".deleted-head");
    }
    fn show_question(self) {
        self.later.set(None);
        go_to("#library-question");
    }
}

/// Opens what keeps it folded, and leaves the eyes and the keyboard there.
fn go_to(place: &'static str) {
    let go = move || {
        let found = dom::root().and_then(|r| dom::all(&r, place).into_iter().next());
        let Some(found) = found else { return };
        if let Ok(Some(fold)) = found.closest("details") {
            let _ = fold.set_attribute("open", "");
        }
        found.scroll_into_view_with_bool(true);
        let _ = found.focus();
    };
    // A dialog that closes gives the keyboard back in the first frame: this goes after.
    dom::next_frame(move || dom::next_frame(go));
}

/// The same for whoever is on the way to the page: it has to ask for what was deleted, so it is not there at once. In
/// the first moment there can still be the page of another library.
pub fn show_deleted() {
    dom::next_frame(|| show_when_there(30));
}

fn show_when_there(tries: u32) {
    const PLACE: &str = ".deleted-head";
    if dom::root().is_some_and(|r| !dom::all(&r, PLACE).is_empty()) {
        go_to(PLACE);
    } else if tries > 0 {
        dom::after(100, move || show_when_there(tries - 1));
    }
}

/// What is open over the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sheet {
    Share,
    /// The first try was cut and nothing had arrived: it goes on where it was.
    ShareAgain,
    /// What was being shared has just arrived: whom to tell.
    Shared,
    /// Another library, from «My library», which is never shared.
    New,
    Stop,
    Remove,
}

#[component]
pub fn LibraryPage(id: String) -> impl IntoView {
    let here = Here {
        library: Memo::new(move |_| app().library(&id)),
        people: RwSignal::new(0),
        later: RwSignal::new(None),
        update: RwSignal::new(0),
    };
    let there = Memo::new(move |_| here.library.with(Option::is_some));
    move || {
        if there.get() {
            return view! { <Open here /> }.into_any();
        }
        view! {
            <div class="page">
                <EmptyState icon=Icon::Library title=t("sharing.gone_title") text=t("sharing.gone_text")>
                    <Button on_press=|| app().nav.go(Route::Libraries)>{t("sharing.gone_see")}</Button>
                </EmptyState>
            </div>
        }
        .into_any()
    }
}

#[component]
fn Open(here: Here) -> impl IntoView {
    let sheet = RwSignal::new(None::<Sheet>);
    let kind = here.follow(|l| Some(l.kind));
    let remote = here.follow(|l| l.remote.is_some());
    let broken = here.follow(words::closed);
    let retrying = RwSignal::new(false);
    let first = Memo::new(move |_| here.get(|l| first::Stage::of(l, retrying.get())));
    // However it came to be shared: what was chosen for it is of no use any more.
    Effect::new(move |_| {
        if kind.get() == Some(LibraryKind::Shared) {
            share::plan::forget(&here.id());
        }
    });
    let close = Callback::new(move |()| {
        sheet.set(None);
        // The button that opened it may have gone away with what was done: then, to the start of the page.
        dom::next_frame(|| {
            let lost = document()
                .active_element()
                .is_none_or(|e| e.tag_name() == "BODY");
            if lost && let Some(root) = dom::root() {
                dom::focus_first(&root, ".library-head h1");
            }
        });
    });
    view! {
        <div class="page">
            <div class="page-column">
                <head::Head here />
                <closed::Repaired here />
                {move || {
                    if broken.get() {
                        return view! { <closed::Closed here sheet /> }.into_any();
                    }
                    match kind.get() {
                        Some(LibraryKind::Personal) => view! { <Mine sheet /> }.into_any(),
                        Some(LibraryKind::Local) => {
                            match first.get() {
                                first::Stage::Alone => view! { <Alone sheet /> }.into_any(),
                                first::Stage::Going => view! { <first::Going /> }.into_any(),
                                first::Stage::Cut => view! { <first::Cut here sheet retrying /> }.into_any(),
                            }
                        }
                        Some(LibraryKind::Community) => {
                            view! {
                                <Community remote />
                                {move || {
                                    remote
                                        .get()
                                        .then(|| {
                                            view! {
                                                <state::State here sheet />
                                                <Proposals here />
                                            }
                                        })
                                }}
                            }
                                .into_any()
                        }
                        Some(LibraryKind::Shared) => {
                            view! {
                                <state::State here sheet />
                                <people::People here />
                                <Proposals here />
                                <Trust here />
                            }
                                .into_any()
                        }
                        None => ().into_any(),
                    }
                }}
                {move || {
                    (!broken.get())
                        .then(|| {
                            view! {
                                <folder::Problems here />
                                <more::More here sheet />
                            }
                        })
                }}
            </div>
        </div>
        {move || match sheet.get() {
            None => ().into_any(),
            Some(Sheet::Share) => view! { <share::Share here again=false on_close=close /> }.into_any(),
            Some(Sheet::ShareAgain) => view! { <share::Share here again=true on_close=close /> }.into_any(),
            Some(Sheet::Shared) => view! { <share::Arrived here on_close=close /> }.into_any(),
            Some(Sheet::New) => view! { <NewLibrary on_close=close /> }.into_any(),
            Some(Sheet::Stop) => view! { <stop::Stop here sheet on_close=close /> }.into_any(),
            Some(Sheet::Remove) => view! { <remove::Remove here sheet on_close=close /> }.into_any(),
        }}
    }
}

/// Something about the library, with what can be done about it.
#[component]
fn About(
    icon: Icon,
    #[prop(into)] title: String,
    #[prop(into)] text: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <Group>
            <div class="row about-library">
                <span class="row-icon">
                    <Glyph icon />
                </span>
                <span class="row-text">
                    <span class="row-title">{title}</span>
                    <span class="row-sub">{text}</span>
                </span>
                {children.map(|children| view! { <span class="row-end">{children()}</span> })}
            </div>
        </Group>
    }
}

#[component]
fn Mine(sheet: RwSignal<Option<Sheet>>) -> impl IntoView {
    view! {
        <About icon=Icon::Lock title=t("sharing.mine_title") text=t("sharing.mine_text")>
            <Button on_press=move || sheet.set(Some(Sheet::New))>{t("sharing.mine_new")}</Button>
        </About>
    }
}

#[component]
fn Alone(sheet: RwSignal<Option<Sheet>>) -> impl IntoView {
    view! {
        <About icon=Icon::Share title=t("sharing.alone_title") text=t("sharing.alone_text")>
            <Button icon=Icon::Share class="share-it" on_press=move || sheet.set(Some(Sheet::Share))>
                {t("sharing.share")}
            </Button>
        </About>
    }
}

#[component]
fn Community(remote: Memo<bool>) -> impl IntoView {
    let text = crate::i18n::both(
        &tf("sharing.community_text", &[("app", &APP_NAME)]),
        &t(if remote.get_untracked() {
            "sharing.community_online"
        } else {
            "sharing.community_inside"
        }),
    );
    view! { <About icon=Icon::Globe title=t("sharing.community_title") text /> }
}

/// Whether what the library brings can go further than being read.
#[component]
fn Trust(here: Here) -> impl IntoView {
    let trusted = here.follow(|l| l.trusted);
    let change = move |trusted: bool| {
        let order = TrustLibrary {
            library: here.id(),
            trusted,
        };
        app().run_then(order, move |library| {
            app().toasts.done(tf(
                if library.trusted {
                    "sharing.trust_yes"
                } else {
                    "sharing.trust_no"
                },
                &[("name", &i18n::library_name(&library))],
            ))
        });
    };
    view! {
        <Group>
            <div class="row row-switch">
                <span class="row-icon">
                    <Glyph icon=Icon::Shield />
                </span>
                <Switch label=t("sharing.trust") hint=t("sharing.trust_text") on=trusted on_change=change />
            </div>
        </Group>
    }
}

/// How many proposals wait for an answer. Without connection it leads there all the same.
#[component]
fn Proposals(here: Here) -> impl IntoView {
    let id = here.id();
    let at_github = here.follow(|l| l.remote.as_ref().is_some_and(|r| r.host == "github.com"));
    let opens = here.follow(|l| door(l).is_open());
    let list = ask(move || {
        let offline = app().settings.with(|s| s.privacy.offline);
        (at_github.get() && opens.get() && !offline).then(|| ListProposals { library: here.id() })
    });
    let waiting = move || match list.get() {
        Load::Ready(all) => {
            let n = all
                .iter()
                .filter(|p| p.state == ProposalState::InReview)
                .count();
            Some(match n {
                0 => t("sharing.proposals_none"),
                n => crate::i18n::tn("sharing.proposals_waiting", n as u32),
            })
        }
        _ => None,
    };
    move || {
        let to = Route::Proposals(id.clone());
        at_github.get().then(|| {
            view! {
                <Group>
                    <Go to class="row row-link">
                        <span class="row-icon">
                            <Glyph icon=Icon::Proposals />
                        </span>
                        <span class="row-text">
                            <span class="row-title">{t("proposals.title")}</span>
                            <span class="row-sub">{t("sharing.proposals_text")}</span>
                        </span>
                        <span class="row-end">{waiting} <Glyph icon=Icon::ChevronRight /></span>
                    </Go>
                </Group>
            }
        })
    }
}
