//! The name and the description of a collection, to make one or to change them.

use app_shared::{ApiError, Collection, CollectionDraft, ErrorCode, SaveCollection};
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::saving::{NotSaved, save as save_over};
use crate::i18n::{self, t, tf};
use crate::state::app;
use crate::transport::call;
use crate::ui::{
    Button, Dialog, DialogActions, DialogBody, ErrorNotice, Mood, Notice, Select, TextArea,
    TextField, Tone,
};

/// The limits of the program: the fields do not let more be written.
const NAME: u32 = library_core::manifest::MAX_NAME as u32;
const DESCRIPTION: u32 = library_core::manifest::MAX_DESCRIPTION as u32;

#[component]
pub fn CollectionForm(
    /// The one that is changed; without it, a new one is made.
    #[prop(optional)]
    of: Option<Collection>,
    #[prop(into)] on_saved: Callback<(Collection,)>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let app = app();
    let places: Vec<_> = untrack(|| app.editable())
        .iter()
        .map(|l| (l.id.clone(), i18n::library_name(l)))
        .collect();
    let new = of.is_none();
    let (library, name, description) = match &of {
        Some(c) => (c.library.clone(), c.name.clone(), c.description.clone()),
        None => {
            let first = places.first().map(|(id, _)| id.clone()).unwrap_or_default();
            (first, String::new(), String::new())
        }
    };
    // How the program has it. It is another one if somebody changed it meanwhile.
    let base = StoredValue::new(of);
    let theirs = RwSignal::new(None::<Collection>);
    let library = RwSignal::new(library);
    let name = RwSignal::new(name);
    let description = RwSignal::new(description);
    let busy = RwSignal::new(false);
    let failure = RwSignal::new(None::<ApiError>);
    let shared = move || {
        app.library(&library.get())
            .is_some_and(|l| l.remote.is_some())
    };

    let save = Callback::from(move || {
        if busy.get_untracked() {
            return;
        }
        let (name, description) = (
            name.get_untracked().trim().to_owned(),
            description.get_untracked().trim().to_owned(),
        );
        if name.is_empty() {
            return failure.set(Some(ApiError::new(ErrorCode::Invalid).field("name")));
        }
        let library = library.get_untracked();
        busy.set(true);
        failure.set(None);
        spawn_local(async move {
            let answer = match base.get_value() {
                Some(base) => {
                    let mine = Collection {
                        name,
                        description,
                        ..base.clone()
                    };
                    save_over(base, mine).await.map(|saved| saved.collection)
                }
                None => {
                    let draft = CollectionDraft {
                        id: None,
                        library,
                        name,
                        description,
                        items: Vec::new(),
                        expected: None,
                    };
                    let made = call(SaveCollection { draft }).await;
                    made.map_err(NotSaved::Failed)
                }
            };
            if busy.try_set(false).is_some() {
                // The dialog closed meanwhile.
                return app.toasts.if_failed(&answer.map_err(NotSaved::error));
            }
            match answer {
                Ok(saved) => {
                    on_close.run(());
                    on_saved.run((saved,));
                }
                Err(NotSaved::Failed(error)) => failure.set(Some(error)),
                Err(NotSaved::BothNamed(now)) => {
                    // What the person wrote stays in the fields, and saving again leaves it.
                    base.set_value(Some((*now).clone()));
                    theirs.set(Some(*now));
                }
            }
        });
    });
    let use_theirs = move || {
        if let Some(now) = theirs.get_untracked() {
            name.set(now.name);
            description.set(now.description);
            theirs.set(None);
        }
    };
    let about_name = |e: &ApiError| e.field.as_deref() == Some("name");
    view! {
        <Dialog title=t(if new { "collections.new" } else { "collections.change" }) on_close>
            <DialogBody>
                {move || {
                    theirs
                        .get()
                        .map(|now| {
                            let its_description = (!now.description.is_empty())
                                .then(|| view! { <p>{tf("collections.their_description", &[("text", &now.description)])}</p> });
                            view! {
                                <Notice mood=Mood::Warn title=t("collections.both_named")>
                                    <p>{tf("collections.their_name", &[("name", &now.name)])}</p>
                                    {its_description}
                                    <p class="muted">{t("collections.both_named_text")}</p>
                                    <Button on_press=use_theirs>{t("collections.use_theirs")}</Button>
                                </Notice>
                            }
                        })
                }}
                <TextField
                    label=t("collections.name")
                    value=name
                    max=NAME
                    placeholder=t("collections.name_example")
                    error=Signal::derive(move || failure.get().filter(about_name).map(|e| i18n::error(&e)))
                    on_enter=save
                />
                <TextArea label=t("collections.description") value=description max=DESCRIPTION max_rows=5 />
                {(new && places.len() > 1)
                    .then(|| {
                        view! {
                            <Select
                                label=t("collections.library")
                                hint=t("collections.library_help")
                                value=library
                                options=places
                                on_change=move |to| library.set(to)
                            />
                        }
                    })}
                {move || (new && shared()).then(|| view! { <p class="hint">{t("collections.shared")}</p> })}
                {move || failure.get().filter(|e| !about_name(e)).map(|error| view! { <ErrorNotice error /> })}
            </DialogBody>
            <DialogActions>
                <Button on_press=on_close>{t("common.cancel")}</Button>
                <Button tone=Tone::Primary busy on_press=save>
                    {t(if new { "collections.make" } else { "common.save" })}
                </Button>
            </DialogActions>
        </Dialog>
    }
}
