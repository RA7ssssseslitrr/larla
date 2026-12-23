//! From where: files, a folder or an address, and in which library they will be saved.

use app_shared::{ApiError, ApiResult, ErrorCode, ImportFrom, ImportFromUrl, ImportPreviewOrder};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::{Bringing, Step};
use crate::i18n::{self, t};
use crate::icons::Icon;
use crate::nav::{Route, Section};
use crate::parts::{Page, Problem};
use crate::state::app;
use crate::transport::call;
use crate::ui::{Button, ErrorNotice, Go, Group, Mood, Notice, RowButton, Select, TextField, Tone};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Files,
    Folder,
    Address,
}

#[component]
pub fn Ask(bringing: Bringing) -> impl IntoView {
    let app = app();
    let looking = RwSignal::new(None::<Way>);
    let failure = RwSignal::new(None::<(Way, ApiError)>);
    // Looking at an address can take long: whoever gets tired of waiting is not taken anywhere afterwards.
    let turn = StoredValue::new(0u32);
    let offline = Memo::new(move |_| app.settings.with(|s| s.privacy.offline));

    let look = Callback::new(move |(way,): (Way,)| {
        if looking.get_untracked().is_some() {
            return;
        }
        let address = bringing.address.get_untracked().trim().to_owned();
        if way == Way::Address && address.is_empty() {
            let error = ApiError::new(ErrorCode::Invalid).field("url");
            return failure.set(Some((way, error)));
        }
        let library = bringing.library.get_untracked();
        failure.set(None);
        bringing.expired.set(false);
        looking.set(Some(way));
        turn.update_value(|n| *n += 1);
        let mine = turn.get_value();
        spawn_local(async move {
            let from = |from| ImportPreviewOrder {
                from,
                library: library.clone(),
            };
            let answer: ApiResult<_> = match way {
                Way::Files => call(from(ImportFrom::Files)).await,
                Way::Folder => call(from(ImportFrom::Folder)).await,
                Way::Address => {
                    let order = ImportFromUrl {
                        url: address,
                        library: library.clone(),
                    };
                    call(order).await.map(Some)
                }
            };
            if turn.try_get_value() != Some(mine) {
                return;
            }
            looking.set(None);
            match answer {
                Ok(Some(preview)) => bringing.go(Step::Found(preview)),
                // They closed the window of the system: nothing to say.
                Ok(None) => {}
                Err(error) => failure.set(Some((way, error))),
            }
        });
    });
    let field = NodeRef::<html::Input>::new();
    let stop = move || {
        turn.update_value(|n| *n += 1);
        looking.set(None);
        // The button that was pressed is no longer there.
        if let Some(field) = field.get_untracked() {
            let _ = field.focus();
        }
    };
    let busy = move |way| Signal::derive(move || looking.get() == Some(way));
    let waiting = Signal::derive(move || looking.with(Option::is_some));
    let elsewhere =
        Signal::derive(move || looking.with(|l| l.is_some_and(|way| way != Way::Address)));
    let in_address = Signal::derive(move || {
        failure.with(|f| {
            f.as_ref()
                .and_then(|(way, error)| address_error(*way, error))
        })
    });

    view! {
        <Page title=t("import.title") text=t("import.text")>
            {move || bringing.expired.get().then(|| view! { <Notice mood=Mood::Warn><p>{t("import.expired")}</p></Notice> })}
            <Group title=t("import.computer") note=t("import.understood")>
                <RowButton
                    icon=Icon::File
                    title=t("import.files")
                    text=t("import.files_text")
                    busy=busy(Way::Files)
                    disabled=waiting
                    on_press=move || look.run((Way::Files,))
                />
                <RowButton
                    icon=Icon::Folder
                    title=t("import.folder")
                    text=t("import.folder_text")
                    busy=busy(Way::Folder)
                    disabled=waiting
                    on_press=move || look.run((Way::Folder,))
                />
            </Group>
            <Failed failure look at_address=false />
            <Group title=t("import.internet")>
                <div class="row-form import-address">
                    {move || {
                        if offline.get() {
                            return view! {
                                <p>{t("import.offline")}</p>
                                <Go to=Route::Settings(Section::Privacy) class="link-btn">
                                    {t("import.offline_change")}
                                </Go>
                            }
                                .into_any();
                        }
                        view! {
                            <TextField
                                label=t("import.address")
                                value=bringing.address
                                hint=t("import.address_help")
                                placeholder="https://github.com/…"
                                kind="url"
                                literal=true
                                error=in_address
                                node=field
                                on_enter=move || look.run((Way::Address,))
                            />
                            <Failed failure look at_address=true />
                            <div class="import-looking">
                                <Button busy=busy(Way::Address) disabled=elsewhere on_press=move || look.run((Way::Address,))>
                                    {t("import.look")}
                                </Button>
                                {move || {
                                    (looking.get() == Some(Way::Address))
                                        .then(|| view! { <Button tone=Tone::Quiet on_press=stop>{t("common.cancel")}</Button> })
                                }}
                                <span class="muted" role="status">
                                    {move || (looking.get() == Some(Way::Address)).then(|| t("import.looking"))}
                                </span>
                            </div>
                        }
                            .into_any()
                    }}
                </div>
            </Group>
            <Where bringing />
        </Page>
    }
}

/// Beside what was pressed: at the top of the page nobody would see it.
#[component]
fn Failed(
    failure: RwSignal<Option<(Way, ApiError)>>,
    look: Callback<(Way,)>,
    at_address: bool,
) -> impl IntoView {
    move || {
        let (way, error) = failure.get()?;
        if (way == Way::Address) != at_address || address_error(way, &error).is_some() {
            return None;
        }
        Some(match own_words(&error) {
            Some(key) => view! { <Problem text=t(key) error /> }.into_any(),
            None => view! { <ErrorNotice error retry=move || look.run((way,)) /> }.into_any(),
        })
    }
}

/// In which library. It is asked before looking because what is already there is said for that one.
#[component]
fn Where(bringing: Bringing) -> impl IntoView {
    let app = app();
    let places = Memo::new(move |_| {
        app.editable()
            .iter()
            .map(|l| (l.id.clone(), i18n::library_name(l)))
            .collect::<Vec<_>>()
    });
    let shared = move || {
        app.library(&bringing.library.get())
            .is_some_and(|l| l.remote.is_some())
    };
    move || {
        (places.with(Vec::len) > 1).then(|| {
            view! {
                <div class="import-where">
                    <Select
                        label=t("import.library")
                        value=bringing.library
                        options=places
                        on_change=move |id| bringing.library.set(id)
                    />
                    {move || shared().then(|| view! { <p class="hint">{t("import.library_shared")}</p> })}
                </div>
            }
        })
    }
}

/// What is said under the address, because it is there where it is put right.
fn address_error(way: Way, error: &ApiError) -> Option<String> {
    let wrong = matches!(error.code, ErrorCode::BadAddress | ErrorCode::Invalid);
    (way == Way::Address && wrong).then(|| {
        if error.code == ErrorCode::BadAddress {
            t("import.bad_address")
        } else {
            i18n::error(error)
        }
    })
}

/// Failures that have a more precise sentence here than in the rest of the program.
fn own_words(error: &ApiError) -> Option<&'static str> {
    match error.code {
        ErrorCode::NotFound => Some("import.not_there"),
        ErrorCode::NoAccess => Some("import.private"),
        ErrorCode::TooBig => Some("import.too_big"),
        ErrorCode::BadLibrary => Some("import.not_understood"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_that_is_wrong_is_said_beside_it() {
        let bad = ApiError::new(ErrorCode::BadAddress);
        assert!(address_error(Way::Address, &bad).is_some());
        assert!(address_error(Way::Files, &bad).is_none());
        let slow = ApiError::new(ErrorCode::NoConnection);
        assert!(address_error(Way::Address, &slow).is_none());
    }
}
