//! What has to be known before installing, in the language that will be installed, and the button that does it.

use app_shared::{
    AiTool, ApiError, ErrorCode, GetItem, InstallItem, InstalledItem, ItemDetail, Severity,
    TrustLibrary,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::{Lang, safety, text};

use super::programs::{Action, Programs, action};
use super::{MAIN_BUTTON, bring_into_view, focus};
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::parts::{AlwaysRead, PermissionList, Problem, SafetyFindings};
use crate::screens::ai_programs::{tell_failure, words};
use crate::state::{Load, app, ask};
use crate::transport::call;
use crate::ui::{
    Button, DialogActions, DialogBody, ErrorNotice, Mood, Notice, Select, Skeleton, Tone, few_lines,
};

fn is_dangerous(detail: &ItemDetail) -> bool {
    (detail.checks.safety.iter()).any(|f| f.severity == Severity::Serious)
}

/// The text that would be installed. Each language is a text of its own: what one says that it does, and what the checks
/// found in it, is not true of the others. The order asks for it again.
fn text_to_install(
    of_page: ItemDetail,
    lang: RwSignal<Lang>,
) -> (Memo<Load<ItemDetail>>, Callback<()>) {
    let (item, page_lang) = (of_page.card.item.clone(), of_page.card.lang);
    let again = Trigger::new();
    let other = ask(move || {
        again.track();
        let lang = lang.get();
        (lang != page_lang).then(|| GetItem {
            item: item.clone(),
            lang: Some(lang),
        })
    });
    let of_page = StoredValue::new(of_page);
    let text = Memo::new(move |_| {
        let lang = lang.get();
        if lang == page_lang {
            return Load::Ready(of_page.get_value());
        }
        match other.get() {
            // The one of the language that was chosen before, or somebody has taken this language out.
            Load::Ready(detail) if detail.card.lang != lang => Load::Waiting,
            answer => answer,
        }
    });
    (text, Callback::from(move || again.notify()))
}

#[component]
pub fn Form(
    detail: ItemDetail,
    tools: Vec<AiTool>,
    installed: Vec<InstalledItem>,
    done: RwSignal<Option<(InstalledItem, bool)>>,
    on_look: Callback<(Lang,)>,
    on_close: Callback<()>,
) -> impl IntoView {
    let app = app();
    let card = detail.card.clone();
    let item = card.item.clone();
    let kind = item.path.kind;
    let slug = item.path.slug.clone();

    let library_id = StoredValue::new(item.library.clone());
    let library = Memo::new(move |_| app.library(&library_id.get_value()));
    let trusted = Memo::new(move |_| library.with(|l| l.as_ref().is_some_and(|l| l.trusted)));

    let ours: Vec<_> = installed.into_iter().filter(|i| i.item == item).collect();
    let in_folder = ours.clone();
    let there = move |tool: &str| ours.iter().find(|i| i.tool == tool).cloned();
    let there = StoredValue::new(there);
    let programs: Vec<_> = tools
        .iter()
        .filter(|t| t.found && words::folder_of(t, kind).is_some())
        .cloned()
        .collect();
    let path_of = move |tool: &AiTool| {
        words::folder_of(tool, kind).map(|folder| words::place_of(folder, kind, &slug))
    };
    let path_of = StoredValue::new(path_of);
    let to_do_in = move |tool: &AiTool, lang: Lang| {
        let path = path_of.with_value(|path_of| path_of(tool));
        let in_folder = in_folder.iter().find(|i| Some(&i.path) == path.as_ref());
        action(
            there.with_value(|there| there(&tool.id)).as_ref(),
            in_folder,
            lang,
        )
    };
    let first = programs
        .iter()
        .min_by_key(|t| to_do_in(t, card.lang))
        .map(|t| t.id.clone())
        .unwrap_or_default();
    let chosen = RwSignal::new(first);
    // What is there stays in its language unless the person changes it.
    let its_lang = there.with_value(|there| there(&chosen.get_untracked()).map(|i| i.lang));
    let lang = RwSignal::new(
        its_lang
            .filter(|l| card.langs.contains(l))
            .unwrap_or(card.lang),
    );
    let langs: Vec<_> = card
        .langs
        .iter()
        .map(|l| (*l, i18n::lang_name(*l).to_owned()))
        .collect();
    let several = langs.len() > 1;
    let (text, ask_again) = text_to_install(detail, lang);
    let dangerous = Memo::new(move |_| text.with(|t| t.ready().is_some_and(is_dangerous)));
    let title = Memo::new(move |before: Option<&(String, Lang)>| {
        let now = text.with(|t| t.ready().map(|d| (d.card.title.clone(), d.card.lang)));
        now.or_else(|| before.cloned())
            .unwrap_or_else(|| (card.title.clone(), card.lang))
    });

    let tool = {
        let programs = programs.clone();
        Memo::new(move |_| programs.iter().find(|t| t.id == chosen.get()).cloned())
    };
    let name = Memo::new(move |_| tool.with(|t| t.as_ref().map(|t| t.name.clone())));
    let name = move || name.get().unwrap_or_default();
    let tools = StoredValue::new(tools);
    let place = move || {
        let tool = tool.get()?;
        let others = tools.with_value(|tools| words::also_seen_by(tools, &tool, kind));
        Some((
            path_of.with_value(|path_of| path_of(&tool))?,
            i18n::list(&others),
        ))
    };
    // The program found something of the person there that the list did not say: a file beside, or a change of just now.
    let found_changes = RwSignal::new(false);
    let to_do = Memo::new(move |_| {
        let to_do = tool.with(|t| {
            t.as_ref()
                .map_or(Action::Nothing, |t| to_do_in(t, lang.get()))
        });
        if found_changes.get() {
            Action::Replace
        } else {
            to_do
        }
    });
    let lost = move || {
        let there = there.with_value(|there| there(&chosen.get()));
        tools.with_value(|tools| words::what_is_lost(there.as_ref(), tools))
    };

    // The language whose text was written by an AI while the sheet was open: the program is the one that knows.
    let unseen = RwSignal::new(None::<Lang>);
    let by_ai = move || {
        unseen.get() == Some(lang.get())
            || text.with(|t| t.ready().is_some_and(|d| d.written_by_ai))
    };
    let waits = Memo::new(move |_| trusted.get() && by_ai());
    let look = move || {
        on_close.run(());
        on_look.run((lang.get_untracked(),));
    };

    let busy = RwSignal::new(false);
    let failure = RwSignal::new(None::<ApiError>);
    Effect::new(move |_| {
        chosen.track();
        lang.track();
        failure.set(None);
        found_changes.set(false);
    });
    let install = move || {
        busy.set(true);
        failure.set(None);
        let to_do = to_do.get_untracked();
        let order = InstallItem {
            item: item.clone(),
            lang: Some(lang.get_untracked()),
            tool: chosen.get_untracked(),
            // Only when the sheet said what is lost.
            replace_changes: to_do == Action::Replace,
            expected: text.with_untracked(|t| t.ready().map(|d| d.fingerprint.clone())),
        };
        let (asked, name) = (order.lang, name());
        spawn_local(async move {
            let answer = call(order).await;
            if busy.try_set(false).is_some() {
                // They closed the sheet while it was being put there.
                return match answer {
                    Ok(item) => {
                        let names = [
                            ("title", &item.title as &dyn std::fmt::Display),
                            ("name", &name),
                        ];
                        app.toasts.done(tf("ai.install_done", &names));
                    }
                    Err(error) => tell_failure(&error),
                };
            }
            match answer {
                Ok(item) => {
                    let _ = done.try_set(Some((item, to_do == Action::Install)));
                }
                Err(error) if error.field.as_deref() == Some("by_ai") => {
                    let _ = unseen.try_set(asked);
                    focus(MAIN_BUTTON);
                }
                Err(error)
                    if error.code == ErrorCode::ChangedMeanwhile
                        && error.field.as_deref() == Some("text") =>
                {
                    // What is on the page now is not what they read.
                    app.toasts.info(t("item.by_ai_changed"));
                    look();
                }
                Err(error)
                    if error.code == ErrorCode::ChangedMeanwhile && to_do != Action::Replace =>
                {
                    let _ = found_changes.try_set(true);
                    // The button now loses something: it is not pressed by accident.
                    focus(".dialog-actions button");
                    bring_into_view(".install-choices .notice");
                }
                Err(error) => {
                    let _ = failure.try_set(Some(error));
                    bring_into_view(".dialog-body > .notice:last-child");
                }
            }
        });
    };
    let trust = move || {
        let order = TrustLibrary {
            library: library_id.get_value(),
            trusted: true,
        };
        // The button that was pressed gives way to the one that installs: that one is not pressed by accident.
        app.run_then(order, |_| focus(".dialog-actions button"));
    };
    // Once, when it is known what there is to read.
    Effect::new(move |placed: Option<bool>| {
        if placed == Some(true) {
            return true;
        }
        let nothing_to_read = text.with(|t| {
            let detail = t.ready()?;
            Some(detail.checks.safety.is_empty() && !detail.written_by_ai)
        });
        if waits.get_untracked() {
            focus(MAIN_BUTTON);
        } else if nothing_to_read == Some(true) && trusted.get_untracked() {
            focus(".dialog-body :is(input:checked, select)");
        }
        nothing_to_read.is_some()
    });
    view! {
        <DialogBody>
            <p class="muted" lang=move || title.with(|t| t.1.as_str()) use:few_lines>
                {move || title.with(|t| t.0.clone())}
            </p>
            {move || {
                (!trusted.get())
                    .then(|| {
                        let name = library.with(|l| l.as_ref().map(i18n::library_name).unwrap_or_default());
                        view! {
                            <Notice mood=Mood::Warn icon=Icon::Shield title=tf("ai.install_trust", &[("library", &name)])>
                                <p>{t("ai.install_trust_text")}</p>
                            </Notice>
                        }
                    })
            }}
            {move || {
                waits
                    .get()
                    .then(|| {
                        view! {
                            <Notice icon=Icon::Ai title=t("item.by_ai_title")>
                                <p>{t("ai.install_by_ai")}</p>
                            </Notice>
                        }
                    })
            }}
            {move || {
                let findings = text.with(|t| t.ready().map(|d| d.checks.safety.clone()));
                view! { <SafetyFindings findings=findings.unwrap_or_default() /> }
            }}
            // While it waits, the only thing to do is to read it.
            <div class="install-choices" hidden=move || waits.get()>
                <Programs
                    choice=programs
                    there=Callback::new(move |(id,): (String,)| there.with_value(|there| there(&id)))
                    chosen
                />
                {move || {
                    (to_do.get() == Action::Replace)
                        .then(|| {
                            let (lost, urgent) = (t(lost()), found_changes.get());
                            view! {
                                <Notice mood=Mood::Warn urgent>
                                    <p>{lost}</p>
                                </Notice>
                            }
                        })
                }}
            </div>
            {several
                .then(|| {
                    view! {
                        <Select
                            label=t("import.export.lang")
                            value=lang
                            options=langs
                            on_change=move |to| lang.set(to)
                        />
                    }
                })}
            <div class="install-choices" hidden=move || waits.get()>
                {move || match text.get() {
                    Load::Waiting => view! { <Skeleton rows=3 /> }.into_any(),
                    Load::Failed(error) => view! { <ErrorNotice error retry=ask_again /> }.into_any(),
                    Load::Ready(detail) => {
                        let lang = detail.card.lang;
                        let left_out = text::help_heading(&detail.body)
                            .map(safety::for_ai)
                            .map(|heading| tf("ai.install_not_help", &[("heading", &heading)]));
                        view! {
                            <PermissionList permissions=detail.meta.permissions />
                            {detail.for_ais.map(|for_ais| view! { <AlwaysRead for_ais lang /> })}
                            {left_out.map(|said| view! { <p class="muted" use:few_lines>{said}</p> })}
                        }
                            .into_any()
                    }
                }}
                <section class="install-place">
                    {move || {
                        place()
                            .map(|(path, others)| {
                                let there = to_do.get() == Action::Nothing;
                                view! {
                                    <p class="muted">{t(if there { "ai.install_is_here" } else { "ai.install_place" })}</p>
                                    <p class="path">{path}</p>
                                    {(!others.is_empty())
                                        .then(|| view! { <p class="muted">{tf("ai.install_also", &[("names", &others)])}</p> })}
                                }
                            })
                    }}
                </section>
            </div>
            {move || {
                failure
                    .get()
                    .map(|error| match words::install_words(&error) {
                        Some(key) => view! { <Problem text=t(key) error /> }.into_any(),
                        None => view! { <ErrorNotice error /> }.into_any(),
                    })
            }}
        </DialogBody>
        <DialogActions>
            {
                let install = StoredValue::new(install);
                move || {
                    if !trusted.get() {
                        return view! {
                            <Button on_press=on_close>{t("common.cancel")}</Button>
                            <Button tone=Tone::Primary icon=Icon::Shield on_press=trust>
                                {t("item.untrusted_trust")}
                            </Button>
                        }
                            .into_any();
                    }
                    if waits.get() {
                        return view! {
                            <Button on_press=on_close>{t("common.cancel")}</Button>
                            <Button tone=Tone::Primary on_press=look>{t("ai.go_read")}</Button>
                        }
                            .into_any();
                    }
                    let to_do = to_do.get();
                    let press = move || install.with_value(|install| install());
                    let key = match to_do {
                        Action::Nothing => {
                            return view! {
                                <p class="install-there muted">{tf("ai.install_there", &[("name", &name())])}</p>
                                <Button tone=Tone::Primary on_press=on_close>{t("common.done")}</Button>
                            }
                                .into_any();
                        }
                        Action::Install if dangerous.get() => "ai.install_anyway",
                        Action::Install => "ai.install_in",
                        Action::Update => "ai.install_update",
                        Action::ChangeLang => "ai.install_lang",
                        Action::Replace => "ai.replace",
                    };
                    let loses = to_do == Action::Replace;
                    let tone = if dangerous.get() || loses { Tone::Danger } else { Tone::Primary };
                    // Nothing is installed before what it does is on the screen.
                    let known = move || text.with(|t| t.ready().is_some());
                    let lang = i18n::lang_name(lang.get());
                    let label = tf(key, &[("name", &name()), ("lang", &lang)]);
                    view! {
                        <Button on_press=on_close>{t("common.cancel")}</Button>
                        <Button
                            tone
                            busy
                            disabled=Signal::derive(move || !known())
                            on_press=press
                        >
                            {label}
                        </Button>
                    }
                        .into_any()
                }
            }
        </DialogActions>
    }
}
