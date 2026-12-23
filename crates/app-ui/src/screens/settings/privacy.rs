//! What the program sends and when, what it remembers and where everything is kept.

use app_shared::{ForgetActivity, LibraryInfo, LibraryKind, ShowInFolder};
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::SectionHead;
use crate::dom;
use crate::i18n::{self, t, tf, tn, tnf};
use crate::icons::{Glyph, Icon};
use crate::state::app;
use crate::transport::call;
use crate::ui::{
    Button, Checkbox, Dialog, DialogActions, DialogBody, Group, Row, Select, Switch, Tone,
};

/// Every so many minutes the program brings and sends the changes of shared libraries; 0, only by hand.
const EVERY: &[u16] = &[0, 5, 15, 30, 60];

/// The usual ones and, if somebody wrote another in the file of the settings, that one too.
fn every(now: u16) -> Vec<u16> {
    let mut all = EVERY.to_vec();
    if !all.contains(&now) {
        all.push(now);
        all.sort_unstable();
    }
    all
}

#[component]
pub fn PrivacySection() -> impl IntoView {
    let app = app();
    let privacy = Memo::new(move |_| app.settings.with(|s| s.privacy.clone()));
    let offline = Memo::new(move |_| privacy.with(|p| p.offline));
    let updates = app
        .info
        .with_untracked(|i| i.as_ref().is_some_and(|i| i.updates));
    let minutes = Memo::new(move |_| privacy.with(|p| p.sync_every_minutes));
    let options = move || {
        every(minutes.get())
            .into_iter()
            .map(|n| match n {
                0 => (0, t("settings.sync_by_hand")),
                n => (n, tn("settings.sync_minutes", u32::from(n))),
            })
            .collect::<Vec<_>>()
    };
    view! {
        <SectionHead title=t("settings.section_privacy") />
        <Leaves />
        <Group title=t("settings.connection")>
            <div class="row" data-setting="offline">
                <Switch
                    label=t("settings.offline")
                    hint=t("settings.offline_hint")
                    on=offline
                    on_change=move |on| app.change_settings(|s| s.privacy.offline = on)
                />
            </div>
            <div class="row row-select" data-setting="sync">
                <Select
                    label=t("settings.sync")
                    hint=t("settings.sync_hint")
                    value=minutes
                    options=Signal::derive(options)
                    disabled=offline
                    on_change=move |n| app.change_settings(|s| s.privacy.sync_every_minutes = n)
                />
            </div>
            {updates
                .then(|| {
                    view! {
                        <div class="row" data-setting="check_updates">
                            <Switch
                                label=t("settings.check_updates")
                                hint=t("settings.check_updates_hint")
                                on=move || privacy.with(|p| p.check_updates)
                                disabled=offline
                                on_change=move |on| app.change_settings(|s| s.privacy.check_updates = on)
                            />
                        </div>
                    }
                })}
        </Group>
        <Remembered />
        <Folder />
    }
}

/// The sites where the libraries of a kind live, each one once and with the name that people know.
fn places(all: &[LibraryInfo], kind: LibraryKind) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for remote in all
        .iter()
        .filter(|l| l.kind == kind)
        .filter_map(|l| l.remote.as_ref())
    {
        let place = match remote.host.as_str() {
            "github.com" => "GitHub",
            other => other,
        };
        if !out.iter().any(|p| p == place) {
            out.push(place.to_owned());
        }
    }
    out
}

/// In plain words, what leaves this computer with the settings and the libraries of now.
#[component]
fn Leaves() -> impl IntoView {
    let app = app();
    let sent = move || {
        let privacy = app.settings.with(|s| s.privacy.clone());
        if privacy.offline {
            return vec![(Icon::Offline, t("settings.leaves_nothing"))];
        }
        let by_itself = privacy.sync_every_minutes > 0;
        let updates = app.info.with(|i| i.as_ref().is_some_and(|i| i.updates));
        let mut out = Vec::new();
        app.libraries.with(|all| {
            let shared = all.iter().filter(|l| l.kind == LibraryKind::Shared).count() as u32;
            if shared > 0 {
                let places = i18n::list(&places(all, LibraryKind::Shared));
                let mut text = tnf("settings.leaves_shared", shared, &[("places", &places)]);
                if !by_itself {
                    text = i18n::both(&text, &t("settings.leaves_by_hand"));
                }
                out.push((Icon::People, text));
            }
            let community = places(all, LibraryKind::Community);
            if by_itself && !community.is_empty() {
                let places = i18n::list(&community);
                let text = tf("settings.leaves_community", &[("places", &places)]);
                out.push((Icon::Globe, text));
            }
        });
        if updates && privacy.check_updates {
            out.push((Icon::Clock, t("settings.leaves_updates")));
        }
        out.push((Icon::Send, t("settings.leaves_asked")));
        out
    };
    let ai = move || app.settings.with(|s| s.ai.enabled);
    view! {
        <Group title=t("settings.leaves") attr:data-setting="leaves">
            <ul class="leaves" aria-live="polite">
                <li class="leaves-never">
                    <Glyph icon=Icon::Lock />
                    <span>
                        <strong>{t("settings.leaves_never")}</strong>
                        <span class="hint">{t("settings.leaves_never_text")}</span>
                    </span>
                </li>
                {move || {
                    sent()
                        .into_iter()
                        .map(|(icon, text)| view! { <li><Glyph icon /><span>{text}</span></li> })
                        .collect_view()
                }}
                {move || ai().then(|| view! { <li><Glyph icon=Icon::Ai /><span>{t("settings.leaves_ai")}</span></li> })}
            </ul>
        </Group>
    }
}

/// What is being written and not saved yet: see `screens/editor/kept.rs`.
fn is_draft(name: &str) -> bool {
    name.starts_with("draft ")
}

/// What this window remembers by itself: the texts that are not saved, the day of the last question about new versions…
fn forget_window(keep_drafts: bool) {
    dom::all_remembered()
        .iter()
        .filter(|name| !(keep_drafts && is_draft(name)))
        .for_each(|name| dom::forget(name));
}

/// What was used lately and what was written in the blanks: only in this computer, and it can be forgotten.
#[component]
fn Remembered() -> impl IntoView {
    let app = app();
    let asking = RwSignal::new(false);
    view! {
        <Group title=t("settings.memory")>
            <div class="row" data-setting="remember">
                <Switch
                    label=t("settings.remember")
                    hint=t("settings.remember_hint")
                    on=move || app.settings.with(|s| s.privacy.remember_recent)
                    on_change=move |on| app.change_settings(|s| s.privacy.remember_recent = on)
                />
            </div>
            <Row title=t("settings.forget") text=t("settings.forget_text") attr:data-setting="forget">
                <Button on_press=move || asking.set(true)>{t("settings.forget_do")}</Button>
            </Row>
        </Group>
        <Show when=move || asking.get()>
            <Forget on_close=move || asking.set(false) />
        </Show>
    }
}

#[component]
fn Forget(#[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let app = app();
    let busy = RwSignal::new(false);
    let drafts = dom::all_remembered()
        .iter()
        .filter(|name| is_draft(name))
        .count() as u32;
    // Losing what somebody wrote has to be their choice.
    let keep = RwSignal::new(true);
    let forget = move || {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        spawn_local(async move {
            let done = call(ForgetActivity {}).await;
            match done {
                Ok(()) => {
                    forget_window(keep.try_get_untracked().unwrap_or(true));
                    app.written.update(|w| w.clear());
                    app.toasts.done(t("settings.forgotten"));
                }
                Err(error) => app.toasts.error(&error),
            }
            let _ = busy.try_set(false);
            on_close.try_run(());
        });
    };
    view! {
        <Dialog title=t("settings.forget_title") on_close>
            <DialogBody>
                <p>{t("settings.forget_sure")}</p>
                {(drafts > 0)
                    .then(|| {
                        view! {
                            <Checkbox
                                label=tn("settings.forget_drafts", drafts)
                                hint=tn("settings.forget_drafts_hint", drafts)
                                on=keep
                                on_change=move |on: bool| keep.set(on)
                            />
                        }
                    })}
            </DialogBody>
            <DialogActions>
                <Button on_press=on_close>{t("common.cancel")}</Button>
                <Button tone=Tone::Danger busy on_press=forget>
                    {t("settings.forget_yes")}
                </Button>
            </DialogActions>
        </Dialog>
    }
}

#[component]
fn Folder() -> impl IntoView {
    let app = app();
    let folder = app
        .info
        .with_untracked(|i| i.as_ref().map(|i| i.data_dir.clone()))
        .unwrap_or_default();
    let personal = untrack(|| app.personal()).map(|l| l.id);
    view! {
        <Group title=t("settings.folder") note=t("settings.folder_note") attr:data-setting="folder">
            <div class="row">
                // The end of a long path says more than its beginning, and the whole of it can be selected.
                <span class="row-text folder-path">{folder}</span>
                {personal
                    .map(|library| {
                        view! {
                            <span class="row-end">
                                <Button
                                    icon=Icon::Folder
                                    on_press=move || app.run(ShowInFolder { library: library.clone(), item: None })
                                >
                                    {t("settings.folder_open")}
                                </Button>
                            </span>
                        }
                    })}
            </div>
        </Group>
    }
}

#[cfg(test)]
mod tests {
    use library_core::Lang;

    use super::*;

    #[test]
    fn what_is_being_written_is_told_apart_from_the_rest() {
        let item = app_shared::ItemRef {
            library: "personal".into(),
            path: library_core::ItemPath {
                kind: library_core::ItemKind::Prompt,
                slug: "a".into(),
            },
        };
        for of in [Some(&item), None] {
            let kind = library_core::ItemKind::Prompt;
            assert!(is_draft(&crate::screens::editor::kept::key(
                of,
                kind,
                Lang::Es
            )));
        }
        assert!(!is_draft("backup-last") && !is_draft("update-asked"));
    }

    #[test]
    fn a_number_of_minutes_written_by_hand_is_kept_among_the_usual_ones() {
        assert_eq!(every(15), EVERY);
        assert_eq!(every(0), EVERY);
        assert_eq!(every(20), [0, 5, 15, 20, 30, 60]);
    }
}
