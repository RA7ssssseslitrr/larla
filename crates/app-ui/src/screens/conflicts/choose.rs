//! One text at a time, and at the end what will happen with all of them.

use app_shared::{Choice, Conflict, ItemDraft};
use leptos::html;
use leptos::prelude::*;

use super::logic::{Case, News, One, case, choices, goes_along, nothing_lost, outcome, same_text};
use super::{Phase, Work};
use crate::dom;
use crate::i18n::{self, t, tf, tn};
use crate::parts::Diff;
use crate::screens::libraries::problem::Problem;
use crate::screens::proposals::details::Details;
use crate::screens::proposals::{LibraryName, Reading, name_of};
use crate::ui::offline::{OfflineNote, is_offline};
use crate::ui::*;

fn named(conflict: &Conflict, nobody: &str) -> String {
    conflict
        .their_author
        .clone()
        .filter(|name| !name.trim().is_empty())
        .map_or_else(
            || t(nobody),
            |name| tf("proposals.person", &[("name", &name)]),
        )
}

/// The other person, inside a sentence.
fn them(conflict: &Conflict) -> String {
    named(conflict, "proposals.somebody_inside")
}

/// Who did what and when, in one sentence.
fn what_happened(conflict: &Conflict) -> String {
    let author = them(conflict);
    let when = conflict.their_at.map(i18n::ago).unwrap_or_default();
    let key = match (case(conflict), conflict.their_at.is_some()) {
        (Case::BothChanged, true) => "proposals.both_changed_when",
        (Case::BothChanged, false) => "proposals.both_changed",
        (Case::TheyDeleted, true) => "proposals.they_deleted_when",
        (Case::TheyDeleted, false) => "proposals.they_deleted",
        (Case::IDeleted, true) => "proposals.you_deleted_when",
        (Case::IDeleted, false) => "proposals.you_deleted",
    };
    tf(key, &[("author", &author), ("when", &when)])
}

fn options(conflict: &Conflict) -> Vec<OptionCard<Choice>> {
    let author = them(conflict);
    let case = case(conflict);
    choices(case)
        .iter()
        .map(|choice| {
            let (title, text) = match (choice, case) {
                (Choice::Mine, Case::IDeleted) => {
                    ("proposals.keep_deleted", "proposals.keep_deleted_text")
                }
                (Choice::Theirs, Case::TheyDeleted) => {
                    ("proposals.let_delete", "proposals.keep_deleted_text")
                }
                (Choice::Mine, Case::TheyDeleted) => {
                    ("proposals.keep_alive", "proposals.keep_alive_text")
                }
                (Choice::Theirs, Case::IDeleted) => {
                    ("proposals.bring_back", "proposals.bring_back_text")
                }
                (Choice::Mine, _) => ("proposals.keep_mine", "proposals.keep_mine_text"),
                (Choice::Theirs, _) => ("proposals.keep_theirs", "proposals.keep_theirs_text"),
                (Choice::Both, _) => ("proposals.keep_both", "proposals.keep_both_text"),
            };
            let say = |key: &str| tf(key, &[("author", &author)]);
            OptionCard::new(*choice, say(title), say(text))
        })
        .collect()
}

#[component]
pub fn Choose(work: Work, at: usize, heading: NodeRef<html::H1>) -> impl IntoView {
    let found = work
        .round
        .with_untracked(|r| r.all.get(at).map(|one| (one.clone(), r.len())));
    let Some((One { conflict, news, .. }, total)) = found else {
        return ().into_any();
    };
    let news = news_text(work, news, &conflict);
    let nothing_lost = nothing_lost([&conflict]);
    let only_one = total == 1;
    let rest = (total - at - 1) as u32;
    let same = RwSignal::new(false);
    let choice = Signal::derive(move || work.round.with(|r| r.choice(at)));
    let next = move || {
        if same.get_untracked() {
            work.round.update(|r| r.same_for_the_rest(at));
            return work.phase.set(Phase::Review);
        }
        if only_one {
            return work.apply();
        }
        // Coming back from the last step to change one goes straight there again.
        let left = work.round.with_untracked(|r| r.open().is_some());
        work.phase.set(if left && at + 1 < total {
            Phase::Choosing(at + 1)
        } else {
            Phase::Review
        });
    };
    let step = tf(
        "proposals.step",
        &[
            ("number", &(at + 1).to_string()),
            ("total", &total.to_string()),
        ],
    );
    let options = options(&conflict);
    view! {
        <div class="choosing"><div class="proposal">
            <div class="proposal-scroll">
                <div class="page-column page-wide">
                    <header class="proposal-head">
                        <p class="proposal-by">
                            <span class="proposal-library">
                                <LibraryName id=work.library.get_value() />
                            </span>
                            {(!only_one).then(|| view! { <span>{step}</span> })}
                        </p>
                        <h1 tabindex="-1" node_ref=heading>
                            {conflict.title.clone()}
                        </h1>
                        <p>{what_happened(&conflict)}</p>
                    </header>
                    {news
                        .map(|text| {
                            view! {
                                <Notice>
                                    <p>{text}</p>
                                </Notice>
                            }
                        })}
                    <GoesAlong conflict=conflict.clone() />
                    <Compared conflict />
                </div>
            </div>
            <footer class="decision-bar">
                <Failed work />
                <div class="choices">
                    <header>
                        <h2>{t("proposals.which")}</h2>
                        <p>{t(nothing_lost)}</p>
                    </header>
                    <OptionCards
                        label=t("proposals.which")
                        value=choice
                        options
                        on_change=move |choice| work.round.update(|r| r.choose(at, choice))
                    />
                </div>
                <div class="decision-words">
                    {(rest > 1)
                        .then(|| {
                            view! {
                                <Checkbox
                                    label=tn("proposals.same_rest", rest)
                                    on=same
                                    on_change=move |on| same.set(on)
                                />
                            }
                        })}
                </div>
                {(at > 0)
                    .then(|| {
                        view! {
                            <Button on_press=move || work.phase.set(Phase::Choosing(at - 1))>{t("common.back")}</Button>
                        }
                    })}
                <Button
                    tone=Tone::Primary
                    busy=work.busy
                    disabled=move || choice.get().is_none() || (only_one && is_offline())
                    on_press=next
                >
                    {t(if only_one { "proposals.apply_one" } else { "common.next" })}
                </Button>
            </footer>
        </div></div>
    }
    .into_any()
}

/// Why this text is here now, if something changed since the person saw the list.
fn news_text(work: Work, news: News, conflict: &Conflict) -> Option<String> {
    let applied = work.applied.get_untracked();
    let said = match news {
        News::Again if applied => {
            let mut said = tf("proposals.changed_again", &[("author", &them(conflict))]);
            if work.some_done.get_untracked() {
                said = i18n::both(&said, &t("proposals.rest_done"));
            }
            said
        }
        News::Again => tf("proposals.changed_since", &[("author", &them(conflict))]),
        News::Added if applied => tn(
            "proposals.more",
            work.round.with_untracked(|r| r.added()) as u32,
        ),
        _ => return None,
    };
    // A sentence begins with a capital also when its first word is «another person».
    let mut letters = said.chars();
    let first = letters.next()?;
    Some(first.to_uppercase().chain(letters).collect())
}

/// It could not be applied. It is said beside the button, where the eyes are.
#[component]
fn Failed(work: Work) -> impl IntoView {
    view! {
        <div class="decision-failed">
            <OfflineNote text=t("sharing.offline_apply") />
            {move || work.error.get().filter(|_| !is_offline()).map(|error| view! { <Problem error /> })}
        </div>
    }
}

/// How many files are named before asking for the rest.
const FIRST: usize = 6;

/// The other languages and the files that are different too: what is chosen is chosen for them.
#[component]
fn GoesAlong(conflict: Conflict) -> impl IntoView {
    let (languages, files) = goes_along(&conflict);
    if languages.is_empty() && files.is_empty() {
        return ().into_any();
    }
    let both = case(&conflict) == Case::BothChanged;
    let hidden = files.len().saturating_sub(FIRST);
    // One more name is not worth a button.
    let whole = RwSignal::new(hidden <= 1);
    let files = StoredValue::new(files);
    let list = NodeRef::<html::Ul>::new();
    let before = languages.len();
    view! {
        <section class="goes-along" aria-labelledby="goes-along">
            <h2 id="goes-along">{t("proposals.along_title")}</h2>
            <ul node_ref=list>
                {languages
                    .into_iter()
                    .map(|lang| {
                        let text = match lang {
                            Some(lang) => tf("proposals.along_lang", &[("lang", &i18n::lang_name(lang))]),
                            None => t("proposals.along_main"),
                        };
                        view! { <li>{text}</li> }
                    })
                    .collect_view()}
                {move || {
                    let shown = if whole.get() { usize::MAX } else { FIRST };
                    files
                        .get_value()
                        .into_iter()
                        .take(shown)
                        .map(|file| view! { <li translate="no">{file}</li> })
                        .collect_view()
                }}
            </ul>
            {move || {
                (!whole.get())
                    .then(|| {
                        view! {
                            <button
                                type="button"
                                class="link-btn"
                                on:click=move |_| {
                                    whole.set(true);
                                    dom::go_on_in(list, before + FIRST);
                                }
                            >
                                {tn("sharing.deleted_more", hidden as u32)}
                            </button>
                        }
                    })
            }}
            <p class="muted">{t(if both { "proposals.along_both" } else { "proposals.along_text" })}</p>
        </section>
    }
    .into_any()
}

/// The differences, or both texts one beside the other.
#[component]
fn Compared(conflict: Conflict) -> impl IntoView {
    let author = them(&conflict);
    let other = named(&conflict, "proposals.somebody");
    let same = same_text(&conflict);
    let Conflict {
        mine, theirs, diff, ..
    } = conflict;
    let (mine, theirs) = match (mine, theirs) {
        (Some(mine), Some(theirs)) => (mine, theirs),
        // Only one is left: there is nothing to compare it with.
        (Some(draft), None) | (None, Some(draft)) => {
            return view! { <Reading draft titled=false /> }.into_any();
        }
        (None, None) => return ().into_any(),
    };
    let people = (t("proposals.you"), other);
    let details =
        view! { <Details before=Some(mine.meta.clone()) after=theirs.meta.clone() people /> };
    if same {
        return view! {
            <p class="muted">{t("proposals.same_words")}</p>
            {details}
        }
        .into_any();
    }
    let whole = RwSignal::new(false);
    let only_theirs = tf("proposals.legend_theirs", &[("author", &author)]);
    let said = (t("proposals.legend_mine"), only_theirs.clone());
    let sides =
        move || view! { <Sides mine=mine.clone() theirs=theirs.clone() author=author.clone() /> };
    view! {
        <section class="comparing">
            <div class="change-view">
                <Segmented
                    label=t("proposals.view")
                    value=whole
                    options=vec![
                        Segment::text(false, t("proposals.view_diff")),
                        Segment::text(true, t("proposals.view_both")),
                    ]
                    on_change=move |on| whole.set(on)
                />
                <p class="legend" class:hidden=whole>
                    <span class="legend-mine">
                        <span aria-hidden="true">"−"</span>
                        {t("proposals.legend_mine")}
                    </span>
                    <span class="legend-theirs">
                        <span aria-hidden="true">"+"</span>
                        {only_theirs}
                    </span>
                </p>
            </div>
            {move || {
                if whole.get() {
                    sides().into_any()
                } else {
                    view! { <Diff lines=diff.clone() said=said.clone() /> }.into_any()
                }
            }}
            {details}
        </section>
    }
    .into_any()
}

#[component]
fn Sides(mine: ItemDraft, theirs: ItemDraft, author: String) -> impl IntoView {
    let theirs_title = tf("proposals.theirs", &[("author", &author)]);
    view! {
        <div class="sides">
            <section>
                <h2>{t("proposals.mine_text")}</h2>
                <Reading draft=mine />
            </section>
            <section>
                <h2>{theirs_title}</h2>
                <Reading draft=theirs />
            </section>
        </div>
    }
}

/// What will happen with each one. Until here nothing has changed.
#[component]
pub fn Review(work: Work, heading: NodeRef<html::H1>) -> impl IntoView {
    let round = work.round.get_untracked();
    let last = round.len().saturating_sub(1);
    let nothing_lost = nothing_lost(round.all.iter().map(|one| &one.conflict));
    let library = name_of(&work.library.get_value());
    let review = if work.sends() {
        "proposals.review_text"
    } else {
        "proposals.review_here"
    };
    let lines = round
        .all
        .into_iter()
        .enumerate()
        .filter_map(
            |(
                at,
                One {
                    conflict, choice, ..
                },
            )| {
                let what = tf(
                    outcome(choice?, case(&conflict)),
                    &[("author", &them(&conflict))],
                );
                let label = tf("proposals.change_choice_of", &[("title", &conflict.title)]);
                Some(view! {
                    <Row title=conflict.title.clone() text=what>
                        <button
                            type="button"
                            class="link-btn"
                            aria-label=label
                            on:click=move |_| work.phase.set(Phase::Choosing(at))
                        >
                            {t("proposals.change_choice")}
                        </button>
                    </Row>
                })
            },
        )
        .collect_view();
    view! {
        <div class="proposal">
            <div class="proposal-scroll">
                <div class="page-column">
                    <header class="proposal-head">
                        <h1 tabindex="-1" node_ref=heading>
                            {t("proposals.review_title")}
                        </h1>
                        <p>{tf(review, &[("library", &library)])}</p>
                    </header>
                    <Group>{lines}</Group>
                </div>
            </div>
            <footer class="decision-bar">
                <Failed work />
                <div class="decision-words">
                    <p>{t(nothing_lost)}</p>
                </div>
                <Button on_press=move || work.phase.set(Phase::Choosing(last))>{t("common.back")}</Button>
                <Button
                    tone=Tone::Primary
                    busy=work.busy
                    disabled=move || is_offline()
                    on_press=move || work.apply()
                >
                    {t("proposals.apply")}
                </Button>
            </footer>
        </div>
    }
}
