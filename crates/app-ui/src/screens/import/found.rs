//! What was found, before saving anything: a list to tick, with what has to be known about each one.

use app_shared::{ErrorCode, ImportChoice, ImportConfirm, ImportEntry, ImportPreview, SkippedFile};
use leptos::prelude::*;
use leptos::task::spawn_local;
use library_core::safety::for_a_list;

use super::choice::{self, Chosen};
use super::look::Look;
use super::{Bringing, Step};
use crate::i18n::{self, t, tf, tn};
use crate::icons::Icon;
use crate::parts::{FindingList, Fold, Page, Problem};
use crate::state::app;
use crate::transport::call;
use crate::ui::{
    Badge, Button, Checkbox, EmptyState, ErrorNotice, Group, IconButton, Mood, Notice, TextField,
    Tone,
};

/// How many lines are drawn at first and each time more are asked for.
const PAGE: usize = 200;
/// From here on, looking for one in the list with the eyes is slow.
const MANY: usize = 20;
/// What is said of each one in the list. The rest is said when its text is opened.
const FINDINGS: usize = 2;

#[component]
pub fn Found(bringing: Bringing, preview: ImportPreview) -> impl IntoView {
    let app = app();
    let ImportPreview {
        id,
        from,
        license,
        entries,
        more,
        skipped,
    } = preview;
    let amount = entries.len();
    let dangerous = entries.iter().filter(|e| choice::is_dangerous(e)).count() as u32;
    let any_danger = dangerous > 0;
    let collections = choice::collections_in(&skipped);
    let from_internet = from.starts_with("https://");
    let chosen = RwSignal::new(choice::first_choice(&entries));
    let entries = StoredValue::new(entries);
    let open = RwSignal::new(None::<ImportEntry>);
    let saving = RwSignal::new(false);
    let failure = RwSignal::new(None);
    let again = move || bringing.go(Step::Ask);

    let bring = move || {
        saving.set(true);
        failure.set(None);
        let order = ImportConfirm {
            choice: ImportChoice {
                preview: id.clone(),
                entries: chosen.get_untracked().into_iter().collect(),
                library: bringing.library.get_untracked(),
            },
        };
        spawn_local(async move {
            let answer = call(order).await;
            if saving.try_set(false).is_some() {
                // They went to another screen: a notice says it.
                return match answer {
                    Ok(items) => app.toasts.done(tn("import.done", items.len() as u32)),
                    Err(error) => app.toasts.error(&error),
                };
            }
            match answer {
                Ok(items) => bringing.go(Step::Done(items)),
                // The program only keeps the last ones it looked at.
                Err(error) if error.code == ErrorCode::NotFound => {
                    bringing.expired.set(true);
                    again();
                }
                Err(error) => failure.set(Some(error)),
            }
        });
    };

    if amount == 0 {
        return view! {
            <Page title=t("import.title") text=tf("import.nothing_from", &[("from", &from)])>
                <EmptyState icon=Icon::Import title=t("import.nothing") text=t("import.understood")>
                    <Button tone=Tone::Primary on_press=again>{t("import.again")}</Button>
                </EmptyState>
                <WithoutCollections amount=collections />
                <LeftOut skipped />
            </Page>
        }
        .into_any();
    }

    view! {
        <Page title=tn("import.found", amount as u32) text=tf("import.found_from", &[("from", &from)])>
            {any_danger
                .then(|| {
                    view! {
                        <Notice mood=Mood::Bad title=tn("import.dangerous", dangerous)>
                            <p>{t("import.dangerous_text")}</p>
                        </Notice>
                    }
                })}
            {(more > 0)
                .then(|| {
                    let what_to_do = if from_internet { "import.more_text" } else { "import.more_text_chosen" };
                    view! { <Notice title=tn("import.more", more)><p>{t(what_to_do)}</p></Notice> }
                })}
            <WithoutCollections amount=collections />
            <Entries entries chosen open dangerous=any_danger note=origin(from_internet, license) />
            <LeftOut skipped />
            {move || {
                failure
                    .get()
                    .map(|error: app_shared::ApiError| {
                        if error.code == ErrorCode::Invalid {
                            view! { <Problem text=t("import.one_wrong") error /> }.into_any()
                        } else {
                            view! { <ErrorNotice error /> }.into_any()
                        }
                    })
            }}
            <div class="import-bar">
                <p role="status">
                    {move || {
                        let amount = chosen.with(Chosen::len) as u32;
                        if amount == 0 {
                            return t("import.none_chosen");
                        }
                        let library = app.library_name(&bringing.library.get());
                        i18n::tnf("import.chosen", amount, &[("library", &library)])
                    }}
                </p>
                <Button on_press=again>{t("import.again")}</Button>
                <Button
                    tone=Tone::Primary
                    busy=saving
                    disabled=Signal::derive(move || chosen.with(Chosen::is_empty))
                    on_press=bring
                >
                    {move || match chosen.with(Chosen::len) {
                        0 => t("import.bring_none"),
                        n => tn("import.bring", n as u32),
                    }}
                </Button>
            </div>
        </Page>
        {move || {
            open.get()
                .map(|entry| {
                    let index = entry.index;
                    view! {
                        <Look
                            entry
                            chosen=Signal::derive(move || chosen.with(|c| c.contains(&index)))
                            on_choose=move |on| choose(chosen, index, on)
                            on_close=move || open.set(None)
                        />
                    }
                })
        }}
    }
    .into_any()
}

fn choose(chosen: RwSignal<Chosen>, index: u32, on: bool) {
    chosen.update(|c| {
        if on {
            c.insert(index);
        } else {
            c.remove(&index);
        }
    });
}

/// Whose texts they are, and what stays written.
fn origin(from_internet: bool, license: Option<String>) -> String {
    match (from_internet, license) {
        (_, Some(license)) => tf("import.license", &[("license", &license)]),
        (true, None) => t("import.license_unknown"),
        (false, None) => t("import.author_kept"),
    }
}

#[component]
fn Entries(
    entries: StoredValue<Vec<ImportEntry>>,
    chosen: RwSignal<Chosen>,
    open: RwSignal<Option<ImportEntry>>,
    dangerous: bool,
    note: String,
) -> impl IntoView {
    let wanted = RwSignal::new(String::new());
    let room = RwSignal::new(PAGE);
    // The places in `entries` of those that are in sight.
    let in_sight = Memo::new(move |_| {
        let wanted = wanted.get();
        entries.with_value(|all| {
            (0..all.len())
                .filter(|&n| choice::matches(&all[n], &wanted))
                .collect::<Vec<_>>()
        })
    });
    let change = move |how: fn(&mut Chosen, &mut dyn Iterator<Item = &ImportEntry>)| {
        entries.with_value(|all| {
            in_sight.with_untracked(|places| {
                chosen.update(|chosen| how(chosen, &mut places.iter().filter_map(|&n| all.get(n))));
            });
        });
    };
    let many = entries.with_value(Vec::len) > MANY;
    let ticks = move || {
        view! {
            <span class="import-ticks">
                <button type="button" class="link-btn" on:click=move |_| change(|chosen, all| choice::tick_all(chosen, all))>
                    {t(if dangerous { "import.all_safe" } else { "import.all" })}
                </button>
                <button type="button" class="link-btn" on:click=move |_| change(|chosen, all| choice::untick_all(chosen, all))>
                    {t("import.none")}
                </button>
            </span>
        }
    };
    view! {
        <Group title=t("import.choose") aside=ticks note>
            {many
                .then(|| {
                    view! {
                        <div class="import-search">
                            <TextField
                                label=t("import.search")
                                hide_label=true
                                placeholder=t("import.search")
                                icon=Icon::Search
                                value=wanted
                            />
                        </div>
                    }
                })}
            <ul class="found-list">
                <For
                    each=move || in_sight.with(|all| all.iter().copied().take(room.get()).collect::<Vec<_>>())
                    key=|n| *n
                    let:n
                >
                    {entries
                        .with_value(|all| all.get(n).cloned())
                        .map(|entry| view! { <Entry entry chosen open /> })}
                </For>
            </ul>
            {move || {
                let left = in_sight.with(Vec::len).saturating_sub(room.get()) as u32;
                if in_sight.with(Vec::is_empty) {
                    view! { <p class="import-end muted">{t("import.search_nothing")}</p> }.into_any()
                } else if left > 0 {
                    view! {
                        <p class="import-end">
                            <Button tone=Tone::Quiet on_press=move || room.update(|n| *n += PAGE)>
                                {tn("import.show_more", left)}
                            </Button>
                        </p>
                    }
                        .into_any()
                } else {
                    ().into_any()
                }
            }}
        </Group>
    }
}

pub fn its_license(license: &str) -> String {
    tf("import.its_license", &[("license", &for_a_list(license))])
}

/// What it is and where it was, in one line: «Prompt · prompts/letter.md».
pub fn origin_line(entry: &ImportEntry) -> String {
    let mut parts = vec![i18n::kind(entry.draft.meta.kind)];
    if entry.draft.lang != i18n::lang() {
        parts.push(i18n::lang_name(entry.draft.lang).to_owned());
    }
    parts.push(entry.source.clone());
    parts.join(" · ")
}

#[component]
fn Entry(
    entry: ImportEntry,
    chosen: RwSignal<Chosen>,
    open: RwSignal<Option<ImportEntry>>,
) -> impl IntoView {
    let index = entry.index;
    let title = choice::short_title(&entry);
    let refusals = choice::refusals(&entry);
    let blocked = !refusals.is_empty();
    let mut findings = if blocked {
        refusals
    } else {
        entry.checks.safety.clone()
    };
    findings.sort_by_key(|f| std::cmp::Reverse(f.severity));
    let left = findings.len().saturating_sub(FINDINGS) as u32;
    findings.truncate(FINDINGS);
    let danger = choice::is_dangerous(&entry);
    let read = tf("import.read", &[("title", &title)]);
    let mut hint = origin_line(&entry);
    // With one that is not known, it cannot be given to everybody.
    if let Some(other) = &entry.draft.meta.other_license {
        hint = format!("{hint} · {}", its_license(other));
    }
    let had = entry.already_have;
    view! {
        <li class="found-row" class:dangerous=danger>
            <div class="found-line">
                <Checkbox
                    label=title
                    hint=hint
                    disabled=blocked
                    on=Signal::derive(move || chosen.with(|c| c.contains(&index)))
                    on_change=move |on: bool| choose(chosen, index, on)
                />
                <span class="found-end">
                    {had.then(|| view! { <Badge label=t("import.have") /> })}
                    <IconButton icon=Icon::Eye label=read on_press=move || open.set(Some(entry.clone())) />
                </span>
            </div>
            {(!findings.is_empty())
                .then(|| {
                    view! {
                        <div class="found-findings">
                            {blocked.then(|| view! { <p>{t("import.cannot")}</p> })} <FindingList findings places=false />
                            {(left > 0).then(|| view! { <p class="muted">{tn("import.more_findings", left)}</p> })}
                        </div>
                    }
                })}
        </li>
    }
}

/// A library that was saved with this program looks like a whole library: what does not come with it is said before.
#[component]
fn WithoutCollections(amount: u32) -> impl IntoView {
    (amount > 0).then(|| {
        view! {
            <Notice title=tn("import.collections", amount)>
                <p>{t("import.collections_text")}</p>
            </Notice>
        }
    })
}

/// What was not brought and why, folded: nobody needs it unless something is missing.
#[component]
fn LeftOut(skipped: Vec<SkippedFile>) -> impl IntoView {
    let all = choice::not_brought(skipped);
    (all.total > 0).then(|| {
        view! {
            <Fold title=tn("import.skipped", all.total)>
                {all
                    .reasons
                    .into_iter()
                    .map(|(reason, files)| {
                        view! {
                            <div class="left-out">
                                <p>{i18n::skip_reason(&reason)}</p>
                                <ul>{files.into_iter().map(|f| view! { <li>{f}</li> }).collect_view()}</ul>
                            </div>
                        }
                    })
                    .collect_view()}
                {(all.more > 0).then(|| view! { <p class="muted">{tn("import.and_more", all.more)}</p> })}
            </Fold>
        }
    })
}
