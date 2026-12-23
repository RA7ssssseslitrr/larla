//! Turning a shared library into one of this computer only. What the others have is not touched.

use app_shared::*;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::super::libraries::door::{Door, OnItsWay, door, on_its_way};
use super::super::libraries::problem::Problem;
use super::{Here, Sheet};
use crate::i18n::{self, t, tf, tn};
use crate::icons::Icon;
use crate::nav::Route;
use crate::state::app;
use crate::transport::call;
use crate::ui::*;

#[component]
pub fn Stop(
    here: Here,
    sheet: RwSignal<Option<Sheet>>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let name = here.now(i18n::library_name);
    let title = tf("sharing.stop_ask", &[("name", &name)]);
    // Who looks after it may also want it to disappear for everybody: that is done there.
    let page = here.now(|l| {
        l.remote
            .as_ref()
            .filter(|r| r.role == Some(Role::Admin) && r.host == "github.com" && door(l).is_open())
            .map(|r| format!("{}/settings", r.url))
    });
    let managed = here.now(|l| {
        l.remote
            .as_ref()
            .is_some_and(|r| r.role == Some(Role::Admin))
    });
    let door = here.follow(door);
    let halfway = here.follow(on_its_way);
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<ApiError>);
    let stop = move || {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        let (library, name) = (here.id(), name.clone());
        spawn_local(async move {
            let answer = call(StopSharing { library }).await;
            let open = busy.try_set(false).is_none();
            match answer {
                Ok(_) => {
                    app().toasts.done(tf("sharing.stopped", &[("name", &name)]));
                    if open {
                        on_close.run(());
                    }
                }
                Err(e) if open => error.set(Some(e)),
                Err(e) => app().toasts.error(&e),
            }
        });
    };
    view! {
        <Dialog title on_close>
            <DialogBody>
                {move || match halfway.get() {
                    OnItsWay::Nothing => ().into_any(),
                    OnItsWay::Undecided(n) => {
                        view! {
                            <Notice mood=Mood::Warn icon=Icon::Decide title=tn("sharing.stop_undecided", n)>
                                <p>{t("sharing.stop_undecided_text")}</p>
                                <Go to=Route::Conflicts(here.id()) class="btn btn-primary">
                                    {t("sharing.choose_first")}
                                </Go>
                            </Notice>
                        }
                            .into_any()
                    }
                    OnItsWay::Asked => {
                        view! {
                            <Notice mood=Mood::Warn icon=Icon::Decide title=t("sharing.stop_asked")>
                                <p>{t("sharing.stop_asked_text")}</p>
                                <Button tone=Tone::Primary on_press=move || {
                                    sheet.set(None);
                                    here.show_question();
                                }>{t("sharing.ask_see")}</Button>
                            </Notice>
                        }
                            .into_any()
                    }
                    OnItsWay::Unsent(n) => {
                        view! {
                            <Notice title=tn("sharing.lose_unsent", n)>
                                <p>{t("sharing.stop_unsent_text")}</p>
                            </Notice>
                        }
                            .into_any()
                    }
                }}
                <ul class="points">
                    <li>{t("sharing.stop_does")}</li>
                    {move || match door.get() {
                        Door::Open => Some(view! { <li>{t("sharing.stop_does_not")}</li> }),
                        Door::Deleted => Some(view! { <li>{t("sharing.stop_then_share")}</li> }),
                        // Who manages it for an organization can have deleted it too.
                        Door::Shut => managed.then(|| view! { <li>{t("sharing.stop_then_share")}</li> }),
                    }}
                </ul>
                {page
                    .map(|page| {
                        view! {
                            <p>
                                {t("sharing.stop_everywhere")} {i18n::gap()}
                                <button type="button" class="link-btn" on:click=move |_| app().ask_to_open(page.clone())>
                                    {t("sharing.stop_everywhere_open")}
                                </button>
                            </p>
                        }
                    })}
                {move || error.get().map(|error| view! { <Problem error /> })}
            </DialogBody>
            <DialogActions>
                <Button on_press=on_close>{t("common.cancel")}</Button>
                {move || {
                    // With something better to do first, that is what stands out.
                    let first = matches!(halfway.get(), OnItsWay::Undecided(_) | OnItsWay::Asked);
                    let tone = if first { Tone::Normal } else { Tone::Primary };
                    view! {
                        <Button tone busy on_press=stop.clone()>
                            {t("sharing.stop")}
                        </Button>
                    }
                }}
            </DialogActions>
        </Dialog>
    }
}
