//! It is shared: where it is, who can see it and whom to tell. It is what the library says, and not what was chosen: it
//! can be an earlier try that had arrived.

use app_shared::*;
use leptos::prelude::*;

use super::super::super::libraries::words;
use super::super::Here;
use super::super::first::address;
use super::super::invite::{Invite, copy_message};
use super::my_login;
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon};
use crate::state::app;
use crate::ui::*;

#[component]
pub fn Done(
    here: Here,
    shared: LibraryInfo,
    as_chosen: bool,
    on_close: Callback<()>,
) -> impl IntoView {
    let title = tf(
        "sharing.shared_title",
        &[("name", &i18n::library_name(&shared))],
    );
    let remote = shared.remote.clone();
    let public = (remote.as_ref()).is_some_and(|r| r.visibility == Some(Visibility::Public));
    let url = remote.as_ref().map(|r| r.url.clone()).unwrap_or_default();
    // Only an organization lets somebody in who only reads.
    let roles = remote.is_some_and(|r| r.owner != my_login());
    // It can change while this is open: what is said is always what the library says.
    let library = Memo::new(move |_| {
        let now = here.library.get();
        now.filter(|l| l.kind == LibraryKind::Shared)
            .unwrap_or_else(|| shared.clone())
    });
    let who = Memo::new(move |_| library.with(words::who_sees));
    let copied = url.clone();
    // Inviting is what comes next: the keyboard waits there, and not in the button that copies the address.
    Effect::new(|_| {
        dom::after(60, || {
            if let Some(root) = dom::root() {
                dom::focus_first(&root, "dialog[open] .invite input");
            }
        });
    });
    view! {
        <DialogBody>
            <Notice mood=Mood::Good title>
                <p>{t(if public { "sharing.shared_public" } else { "sharing.shared_private" })}</p>
                {public
                    .then(|| {
                        view! {
                            <Button icon=Icon::Copy on_press=move || copy_message(here)>
                                {t("sharing.message_copy")}
                            </Button>
                        }
                    })}
            </Notice>
            {(!as_chosen)
                .then(|| {
                    view! {
                        <Notice title=t("sharing.earlier_title")>
                            <p>{t("sharing.earlier_text")}</p>
                        </Notice>
                    }
                })}
            <Group>
                {move || {
                    view! { <Row icon=if public { Icon::Globe } else { Icon::Lock } title=who.get() /> }
                }}
                <div class="row">
                    <span class="row-icon">
                        <Glyph icon=Icon::Link />
                    </span>
                    <span class="row-text">
                        <span class="row-title">{t("sharing.address")}</span>
                        <span class="row-sub" translate="no">
                            {address(&url)}
                        </span>
                    </span>
                    <span class="row-end">
                        <IconButton
                            icon=Icon::Copy
                            label=t("sharing.address_copy")
                            on_press=move || {
                                app()
                                    .run_then(
                                        CopyText { text: copied.clone() },
                                        |()| app().toasts.done(t("sharing.address_copied")),
                                    )
                            }
                        />
                    </span>
                </div>
            </Group>
            {(!public)
                .then(|| {
                    view! {
                        <Invite
                            here
                            roles=Signal::stored(roles)
                            on_change=move |_: People| here.people.update(|n| *n += 1)
                            on_update=on_close
                        />
                    }
                })}
        </DialogBody>
        <DialogActions>
            <Button tone=Tone::Primary on_press=on_close>
                {t("common.done")}
            </Button>
        </DialogActions>
    }
}
