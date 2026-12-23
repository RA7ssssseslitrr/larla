//! What is rarely done with a library: what was deleted, a file with everything, its folder, and leaving it.

use app_shared::*;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::super::libraries::door::door;
use super::super::libraries::words;
use super::deleted::Deleted;
use super::{Here, Sheet};
use crate::i18n::{t, tf, tn};
use crate::icons::Icon;
use crate::parts::Fold;
use crate::state::app;
use crate::transport::call;
use crate::ui::*;

#[component]
pub fn More(here: Here, sheet: RwSignal<Option<Sheet>>) -> impl IntoView {
    let kind = here.follow(|l| Some(l.kind));
    let can_edit = here.follow(|l| l.can_edit);
    // It is leaving for the first time: what would be lost is not known until it ends.
    let leaving = here.follow(words::first_time);
    let door = here.follow(door);
    let saving = RwSignal::new(false);
    view! {
        <Fold title=t("sharing.more_title")>
            <Group>
                {move || can_edit.get().then(|| view! { <Deleted here /> })}
                <Row title=t("sharing.file_title") text=t("sharing.file_text") icon=Icon::File>
                    <Button busy=saving on_press=move || save_as_file(here, saving, not_everything)>
                        {t("sharing.file_save")}
                    </Button>
                </Row>
                <Row title=t("sharing.folder_title") text=t("sharing.folder_text") icon=Icon::Folder>
                    <Button on_press=move || {
                        app().run(ShowInFolder { library: here.id(), item: None })
                    }>{t("sharing.folder_show")}</Button>
                </Row>
            </Group>
            {move || {
                let shared = kind.get() == Some(LibraryKind::Shared);
                let stop_text = if door.get().is_open() { "sharing.stop_text" } else { "sharing.stop_text_shut" };
                (shared || kind.get() == Some(LibraryKind::Local) && !leaving.get())
                    .then(|| {
                        view! {
                            <Group>
                                {shared
                                    .then(|| {
                                        view! {
                                            <Row title=t("sharing.stop_title") text=t(stop_text)>
                                                <Button on_press=move || sheet.set(Some(Sheet::Stop))>
                                                    {t("sharing.stop")}
                                                </Button>
                                            </Row>
                                        }
                                    })}
                                <Row title=t("sharing.remove_title") text=t("sharing.remove_text")>
                                    <Button tone=Tone::Danger on_press=move || sheet.set(Some(Sheet::Remove))>
                                        {t("sharing.remove")}
                                    </Button>
                                </Row>
                            </Group>
                        }
                    })
            }}
        </Fold>
    }
}

fn not_everything(left_out: u32) {
    if left_out > 0 {
        let text = tn("sharing.lose_not_in_file", left_out);
        app().toasts.careful(text, None);
    }
}

/// Asks where and writes the whole library in one file. `then` runs if it was saved, with how many files of its folder
/// could not go in it.
pub fn save_as_file(here: Here, saving: RwSignal<bool>, then: impl FnOnce(u32) + 'static) {
    if saving.get_untracked() {
        return;
    }
    saving.set(true);
    let order = ExportLibrary { library: here.id() };
    spawn_local(async move {
        let answer = call(order).await;
        let _ = saving.try_set(false);
        match answer {
            Ok(Some(file)) => {
                app()
                    .toasts
                    .done(tf("sharing.file_saved", &[("path", &file.path)]));
                then(file.left_out);
            }
            Ok(None) => {}
            Err(error) => app().toasts.error(&error),
        }
    });
}
