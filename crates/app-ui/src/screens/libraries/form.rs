//! The name, the description and the colour of a library: to make one and to change it.

use app_shared::{ApiError, CreateLibrary, ErrorCode, LibraryDraft, LibraryInfo};
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::problem::Problem;
use super::words::{COLORS, color_names, free_color, why};
use crate::i18n::t;
use crate::nav::Route;
use crate::state::app;
use crate::transport::call;
use crate::ui::*;

/// Up to where the format of a library lets them grow.
const NAME: u32 = library_core::manifest::MAX_NAME as u32;
const DESCRIPTION: u32 = library_core::manifest::MAX_DESCRIPTION as u32;

/// What is being written, and what is wrong with it.
#[derive(Clone, Copy)]
pub struct Form {
    pub name: RwSignal<String>,
    pub description: RwSignal<String>,
    pub color: RwSignal<String>,
    pub error: RwSignal<Option<ApiError>>,
}

impl Form {
    pub fn new(draft: LibraryDraft) -> Form {
        Form {
            name: RwSignal::new(draft.name),
            description: RwSignal::new(draft.description),
            color: RwSignal::new(draft.color),
            error: RwSignal::new(None),
        }
    }

    pub fn draft(self) -> LibraryDraft {
        LibraryDraft {
            name: self.name.with_untracked(|n| n.trim().to_owned()),
            description: self.description.with_untracked(|d| d.trim().to_owned()),
            color: self.color.get_untracked(),
        }
    }

    /// What it is called, or what it is for, is not what it was.
    pub fn says_another(self, before: &LibraryDraft) -> bool {
        let other = |now: RwSignal<String>, was: &str| now.with(|now| now.trim() != was);
        other(self.name, &before.name) || other(self.description, &before.description)
    }
}

fn of_field(error: &ApiError, field: &str) -> bool {
    error.code == ErrorCode::Invalid && error.field.as_deref() == Some(field)
}

#[component]
pub fn Fields(
    form: Form,
    #[prop(into)] on_enter: Callback<()>,
    /// «My library» is called as the language says.
    #[prop(optional)]
    only_color: bool,
) -> impl IntoView {
    let wrong_name = Signal::derive(move || {
        form.error
            .with(|e| e.as_ref().filter(|e| of_field(e, "name")).map(why))
    });
    view! {
        {(!only_color)
            .then(|| {
                view! {
                    <TextField label=t("sharing.name") value=form.name error=wrong_name max=NAME on_enter />
                    <TextField
                        label=t("sharing.description")
                        value=form.description
                        hint=t("sharing.description_hint")
                        max=DESCRIPTION
                        on_enter
                    />
                }
            })}
        <ColorField
            label=t("sharing.color")
            value=form.color
            on_change=move |color: String| form.color.set(color)
            swatches=COLORS.map(String::from).to_vec()
            names=color_names()
            code=false
        />
        {move || form.error.get().filter(|e| !of_field(e, "name")).map(|error| view! { <Problem error /> })}
    }
}

/// Makes a library and opens its page, where the next steps are.
#[component]
pub fn NewLibrary(#[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let form = Form::new(LibraryDraft {
        name: String::new(),
        description: String::new(),
        color: app().libraries.with_untracked(|all| free_color(all)),
    });
    let busy = RwSignal::new(false);
    let make = move || {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        form.error.set(None);
        spawn_local(async move {
            let answer = call(CreateLibrary {
                draft: form.draft(),
            })
            .await;
            if busy.try_set(false).is_some() {
                return app().toasts.if_failed(&answer); // The dialog closed meanwhile.
            }
            match answer {
                Ok(library) => arrive(library),
                Err(error) => form.error.set(Some(error)),
            }
        });
    };
    view! {
        <Dialog title=t("sharing.new_title") on_close>
            <DialogBody>
                <p class="muted">{t("sharing.new_text")}</p>
                <Fields form on_enter=make />
            </DialogBody>
            <DialogActions>
                <Button on_press=on_close>{t("common.cancel")}</Button>
                <SaveButton busy on_press=make>
                    {t("sharing.new_make")}
                </SaveButton>
            </DialogActions>
        </Dialog>
    }
}

/// Goes to the page of a library that has just arrived, without waiting for the list to be asked for again.
pub fn arrive(library: LibraryInfo) {
    let id = library.id.clone();
    app().libraries.update(|all| {
        match all.iter_mut().find(|l| l.id == library.id) {
            // It was already here, and what this person can do in it may be another thing now.
            Some(here) => *here = library,
            None => all.push(library),
        }
    });
    app().nav.go(Route::Library(id));
}
