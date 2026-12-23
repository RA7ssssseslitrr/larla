//! Removing a library from this computer, saying plainly whether something would be lost.

use app_shared::*;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::super::libraries::door::{self, Loss, loss, stops_sending};
use super::super::libraries::problem::Problem;
use super::super::libraries::words::{self, while_updating};
use super::more::save_as_file;
use super::{Here, Sheet};
use crate::failure::Remedy;
use crate::i18n::{self, t, tf, tn};
use crate::icons::Icon;
use crate::nav::Route;
use crate::state::app;
use crate::transport::call;
use crate::ui::offline::GoOnline;
use crate::ui::*;

/// Written by hand, capitals and spaces are not what matters.
fn same_name(written: &str, name: &str) -> bool {
    let plain = |s: &str| {
        s.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    plain(written) == plain(name)
}

#[component]
pub fn Remove(
    here: Here,
    sheet: RwSignal<Option<Sheet>>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let name = StoredValue::new(here.now(i18n::library_name));
    // While it is open the changes can be sent: then there is nothing to lose any more.
    let lost = here.follow(|l| Some(loss(l)));
    let lost = move || lost.get().unwrap_or(Loss::Nothing);
    let online = move || !app().settings.with(|s| s.privacy.offline);
    let written = RwSignal::new(String::new());
    // Saved in a file, without this many files of its folder.
    let saved = RwSignal::new(None::<u32>);
    let is_safe = move || saved.get() == Some(0);
    let apart = here.follow(|l| l.apart);
    let saving = RwSignal::new(false);
    let sending = RwSignal::new(false);
    // There is a key in what was going to be sent: that is solved in the page.
    let keys = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<ApiError>);
    let ready = Memo::new(move |_| {
        lost() == Loss::Nothing
            || is_safe()
            || written.with(|w| name.with_value(|n| same_name(w, n)))
    });

    let remove = move || {
        if busy.get_untracked() || !ready.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        let library = here.id();
        spawn_local(async move {
            let page = Route::Library(library.clone());
            let answer = call(RemoveLibrary { library }).await;
            // The page closes by itself when the library goes away, maybe before this answer.
            let open = busy.try_set(false).is_none();
            match answer {
                Ok(()) => {
                    app().toasts.done(t("sharing.removed"));
                    if app().nav.route_untracked() == page {
                        app().nav.replace(Route::Libraries);
                    }
                }
                Err(e) if open => error.set(Some(e)),
                Err(e) => app().toasts.error(&e),
            }
        });
    };
    let send = move || {
        if sending.get_untracked() {
            return;
        }
        sending.set(true);
        error.set(None);
        let order = SyncLibrary {
            library: here.id(),
            decisions: Vec::new(),
            allow: Vec::new(),
            accept: None,
        };
        spawn_local(async move {
            let answer = call(order).await;
            if sending.try_set(false).is_some() {
                return;
            }
            match answer {
                // A question, or texts to choose: the state of the library says it, and this dialog with it.
                Ok(report) => keys.set(!report.blocked.is_empty()),
                Err(e) => error.set(Some(while_updating(e))),
            }
        });
    };

    let closed = here.now(words::closed);
    let no_folder = here.follow(words::no_folder);
    let only_copy = here.follow(only_copy);
    let stops = here.follow(stops_sending);
    // With everything in a file there is nothing to lose any more.
    let save = move || {
        let done = move |left_out| {
            let _ = saved.try_set(Some(left_out));
        };
        view! {
            <Button busy=saving icon=Icon::File on_press=move || save_as_file(here, saving, done)>
                {t("sharing.lose_save")}
            </Button>
        }
    };

    view! {
        <Dialog title=tf("sharing.remove_ask", &[("name", &name.get_value())]) on_close>
            <DialogBody>
                {move || match lost() {
                    Loss::Nothing => view! { <p>{nothing_lost(here)}</p> }.into_any(),
                    Loss::Unsent(changes) => {
                        let title = match changes {
                            0 => t("sharing.lose_maybe"),
                            n => tn("sharing.lose_unsent", n),
                        };
                        view! {
                            <Notice mood=Mood::Warn title>
                                {move || {
                                    let text = match stops.get() {
                                        None | Some(Remedy::SignIn) if apart.get() == 0 => {
                                            "sharing.lose_unsent_text"
                                        }
                                        // Nothing that is done here sends them, or not everything.
                                        _ => "sharing.lose_here_text",
                                    };
                                    view! { <p>{t(text)}</p> }
                                }}
                                {move || {
                                    if keys.get() {
                                        view! {
                                            <p>{t("sharing.lose_keys")}</p>
                                            <Button on_press=on_close>{t("sharing.lose_keys_see")}</Button>
                                        }
                                            .into_any()
                                    } else if online() {
                                        let first = match stops.get() {
                                            None => {
                                                view! {
                                                    <Button busy=sending icon=Icon::Sync on_press=send>
                                                        {t("sharing.lose_send")}
                                                    </Button>
                                                }
                                                    .into_any()
                                            }
                                            Some(Remedy::SignIn) => {
                                                view! {
                                                    <Go to=Route::Account class="btn">
                                                        {t("errors.go_sign_in")}
                                                    </Go>
                                                }
                                                    .into_any()
                                            }
                                            Some(_) => ().into_any(),
                                        };
                                        view! { <div class="notice-actions">{first} {save()}</div> }.into_any()
                                    } else {
                                        view! {
                                            <p>{t("sharing.offline_send")}</p>
                                            <div class="notice-actions"><GoOnline /> {save()}</div>
                                        }
                                            .into_any()
                                    }
                                }}
                            </Notice>
                        }
                            .into_any()
                    }
                    Loss::Stuck(changes) => {
                        let title = tn("sharing.lose_unsent", changes);
                        view! {
                            <Notice mood=Mood::Warn title>
                                <p>{t("sharing.lose_stuck_text")}</p>
                                {save()}
                            </Notice>
                        }
                            .into_any()
                    }
                    Loss::MaybeOnly => {
                        view! {
                            <Notice mood=Mood::Warn title=t(only_copy.get())>
                                <p>{t("sharing.lose_here_text")}</p>
                                {save()}
                            </Notice>
                        }
                            .into_any()
                    }
                    Loss::Undecided(items) => {
                        view! {
                            <Notice mood=Mood::Warn icon=Icon::Decide title=tn("sharing.lose_undecided", items)>
                                {move || (apart.get() == 0).then(|| view! { <p>{t("sharing.lose_undecided_text")}</p> })}
                                <Go to=Route::Conflicts(here.id()) class="btn btn-primary">
                                    {t("sharing.choose_first")}
                                </Go>
                            </Notice>
                        }
                            .into_any()
                    }
                    Loss::Asked => {
                        view! {
                            <Notice mood=Mood::Warn icon=Icon::Decide title=t("library.sync_asks")>
                                <p>{t("sharing.lose_asked_text")}</p>
                                <div class="notice-actions">
                                    <Button tone=Tone::Primary on_press=move || {
                                    sheet.set(None);
                                    here.show_question();
                                }>{t("sharing.ask_see")}</Button>
                                    {save()}
                                </div>
                            </Notice>
                        }
                            .into_any()
                    }
                    Loss::Unknown => {
                        view! {
                            <Notice mood=Mood::Warn title=t("sharing.lose_maybe")>
                                <p>{t("sharing.lose_unknown_text")}</p>
                            </Notice>
                        }
                            .into_any()
                    }
                    Loss::Apart(files) => {
                        view! {
                            <Notice mood=Mood::Warn title=tn("sharing.lose_apart", files)>
                                <p>{t("sharing.lose_apart_text")}</p>
                                {save()}
                            </Notice>
                        }
                            .into_any()
                    }
                    Loss::Halfway => {
                        let page = here.now(words::cut).unwrap_or_default();
                        view! {
                            <Notice mood=Mood::Warn title=t("sharing.state_cut")>
                                <p>{t("sharing.lose_halfway_text")}</p>
                                <div class="notice-actions">
                                    {save()}
                                    <Button icon=Icon::External on_press=move || app().ask_to_open(page.clone())>
                                        {t("sharing.address_open")}
                                    </Button>
                                </div>
                            </Notice>
                        }
                            .into_any()
                    }
                    Loss::OnlyHere(items) => {
                        let title = match items {
                            0 => t("sharing.lose_here"),
                            n => tn("sharing.lose_items", n),
                        };
                        view! {
                            <Notice mood=Mood::Warn title>
                                {(!closed).then(|| view! { <p>{t("sharing.lose_here_text")}</p> })} {(!closed).then(save)}
                            </Notice>
                        }
                            .into_any()
                    }
                }}
                // Said above when it is all that there is.
                {move || {
                    let more = apart.get();
                    (more > 0 && !matches!(lost(), Loss::Apart(_)))
                        .then(|| view! { <p>{tn("sharing.lose_apart", more)}</p> })
                }}
                {move || {
                    let left_out = saved.get().filter(|n| *n > 0);
                    left_out.map(|n| view! { <p>{tn("sharing.lose_not_in_file", n)}</p> })
                }}
                {move || {
                    (lost() != Loss::Nothing && !no_folder.get()).then(|| view! { <p>{t("sharing.lose_bin")}</p> })
                }}
                {move || {
                    (lost() != Loss::Nothing && !is_safe())
                        .then(|| {
                            view! {
                                <TextField
                                    label=tf("sharing.remove_write", &[("name", &name.get_value())])
                                    value=written
                                    literal=true
                                    on_enter=remove
                                />
                            }
                        })
                }}
                {move || (lost() != Loss::Nothing && is_safe()).then(|| view! { <p>{t("sharing.lose_saved")}</p> })}
                {move || error.get().map(|error| view! { <Problem error /> })}
            </DialogBody>
            <DialogActions>
                <Button on_press=on_close>{t("common.cancel")}</Button>
                <Button tone=Tone::Danger busy disabled=move || !ready.get() on_press=remove>
                    {t("sharing.remove")}
                </Button>
            </DialogActions>
        </Dialog>
    }
}

/// Why this copy can be the only one. It may have been another account that could not open the shared one.
fn only_copy(library: &LibraryInfo) -> &'static str {
    if door::door(library).is_open() {
        "sharing.lose_not_known"
    } else {
        "sharing.lose_only"
    }
}

fn nothing_lost(here: Here) -> String {
    let empty = |l: &LibraryInfo| l.kind == LibraryKind::Local || !door::door(l).is_open();
    t(if here.now(empty) {
        "sharing.lose_empty"
    } else {
        "sharing.lose_nothing"
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_is_compared_as_people_write_it() {
        assert!(same_name(
            " ventas ·  Panadería Sol",
            "Ventas · Panadería Sol"
        ));
        assert!(!same_name("ventas", "Ventas · Panadería Sol"));
        assert!(!same_name("", "Ventas"));
    }

    #[test]
    fn what_happened_with_another_account_is_not_said_of_this_one() {
        let shut = |sync| LibraryInfo {
            id: "x".into(),
            name: "X".into(),
            description: String::new(),
            kind: LibraryKind::Shared,
            color: String::new(),
            items: 3,
            can_edit: true,
            remote: None,
            sync,
            trusted: true,
            unsent: 0,
            shut: true,
            apart: 0,
        };
        let error = ApiError::new(ErrorCode::NoAccess).field("shut");
        for (library, title) in [
            (shut(SyncState::Failed { error }), "sharing.lose_only"),
            (
                shut(SyncState::UpToDate { at: Some(1) }),
                "sharing.lose_not_known",
            ),
        ] {
            assert_eq!(loss(&library), Loss::MaybeOnly);
            assert_eq!(only_copy(&library), title);
        }
    }
}
