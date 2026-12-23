use app_shared::{ListProposals, Proposal, ProposalState};
use leptos::prelude::*;

use super::trouble::{NoLibrary, TroubleView};
use super::{Aim, StateBadge, title_of};
use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon};
use crate::nav::{Filter, Route};
use crate::parts::Page;
use crate::state::{Load, app, ask};
use crate::ui::{
    Badge, Button, EmptyState, Go, Group, Mood, Notice, Segment, Segmented, Skeleton, Tone,
};

/// From this many on, whoever proposed something wants to find theirs without reading them all.
const MANY: usize = 8;

/// The ones that wait for an answer and the ones that have it, each group as the program sent it: the newest first.
fn apart(all: Vec<Proposal>, only_mine: bool) -> (Vec<Proposal>, Vec<Proposal>) {
    all.into_iter()
        .filter(|p| p.mine || !only_mine)
        .partition(|p| p.state == ProposalState::InReview)
}

/// The filter is only worth its room when there are many and some are of somebody else.
fn worth_filtering(all: &[Proposal]) -> bool {
    let mine = all.iter().filter(|p| p.mine).count();
    all.len() >= MANY && mine > 0 && mine < all.len()
}

#[component]
pub fn Proposals(library: String) -> impl IntoView {
    let app = app();
    let id = StoredValue::new(library);
    let again = RwSignal::new(0u32);
    let offline = Memo::new(move |_| app.settings.with(|s| s.privacy.offline));
    let list = ask(move || {
        again.track();
        // Signing in says which ones are mine.
        app.account.track();
        // Read, and not only tracked: a memo that nobody has read follows nothing yet.
        offline.get();
        Some(ListProposals {
            library: id.get_value(),
        })
    });
    let info = Memo::new(move |_| id.with_value(|id| app.library(id)));
    let only_mine = RwSignal::new(false);
    move || {
        let Some(library) = info.get() else {
            return view! { <NoLibrary /> }.into_any();
        };
        let text = tf(
            "proposals.list_text",
            &[("library", &i18n::library_name(&library))],
        );
        view! {
            <Page title=t("proposals.title") text>
                {move || match list.get() {
                    Load::Waiting => view! { <Skeleton /> }.into_any(),
                    Load::Failed(error) => {
                        view! {
                            <TroubleView
                                error
                                library=id.get_value()
                                on_retry=move || again.update(|n| *n += 1)
                            />
                        }
                            .into_any()
                    }
                    Load::Ready(all) if all.is_empty() => {
                        view! { <Nothing can_edit=library.can_edit /> }.into_any()
                    }
                    Load::Ready(all) => view! { <All all only_mine /> }.into_any(),
                }}
            </Page>
        }
        .into_any()
    }
}

#[component]
fn Nothing(can_edit: bool) -> impl IntoView {
    if can_edit {
        return view! {
            <EmptyState
                icon=Icon::Proposals
                title=t("proposals.empty_title")
                text=t("proposals.empty_text_editor")
            />
        }
        .into_any();
    }
    let see_mine = || {
        let mine = app().personal().map(|l| l.id).unwrap_or_default();
        app().nav.go(Route::browse(Filter::library(&mine)));
    };
    view! {
        <EmptyState icon=Icon::Proposals title=t("proposals.empty_title") text=t("proposals.empty_text_reader")>
            <Button on_press=see_mine>{t("proposals.see_my_texts")}</Button>
        </EmptyState>
    }
    .into_any()
}

#[component]
fn All(all: Vec<Proposal>, only_mine: RwSignal<bool>) -> impl IntoView {
    let app = app();
    let filter = worth_filtering(&all);
    let groups = move || {
        let (waiting, decided) = apart(all.clone(), filter && only_mine.get());
        view! {
            <Group title=t("proposals.in_review_title")>
                {if waiting.is_empty() {
                    view! { <p class="row muted">{t("proposals.none_waiting")}</p> }.into_any()
                } else {
                    waiting.into_iter().map(|p| view! { <Line proposal=p /> }).collect_view().into_any()
                }}
            </Group>
            {(!decided.is_empty())
                .then(|| {
                    view! {
                        <Group title=t("proposals.decided_title")>
                            {decided.into_iter().map(|p| view! { <Line proposal=p /> }).collect_view()}
                        </Group>
                    }
                })}
        }
    };
    view! {
        {filter
            .then(|| {
                view! {
                    <div class="proposals-filter">
                        <Segmented
                            label=t("proposals.filter")
                            value=only_mine
                            options=vec![
                                Segment::text(false, t("proposals.filter_all")),
                                Segment::text(true, t("proposals.filter_mine")),
                            ]
                            on_change=move |mine| only_mine.set(mine)
                        />
                    </div>
                }
            })}
        {groups}
        {move || {
            app.account
                .with(Option::is_none)
                .then(|| {
                    view! {
                        <Notice icon=Icon::Person>
                            <p>{t("proposals.account_text")}</p>
                            <Button tone=Tone::Normal on_press=move || app.nav.go(Route::Account)>
                                {t("proposals.account_open")}
                            </Button>
                        </Notice>
                    }
                })
        }}
    }
}

#[component]
fn Line(proposal: Proposal) -> impl IntoView {
    let (aim, title) = title_of(&proposal.title);
    let title = title.to_owned();
    let icon = match aim {
        Aim::Add => Icon::Plus,
        Aim::Improve => Icon::Edit,
        Aim::Unknown => Icon::Proposals,
    };
    let said = match aim {
        Aim::Add => Some(t("proposals.aim_add")),
        Aim::Improve => Some(t("proposals.aim_improve")),
        Aim::Unknown => None,
    };
    let when = i18n::ago(proposal.at);
    let by = tf(
        "proposals.by",
        &[("author", &proposal.author), ("when", &when)],
    );
    let text = [said, Some(by)].into_iter().flatten().collect::<Vec<_>>();
    let decided = proposal.state != ProposalState::InReview;
    view! {
        <Go to=Route::Proposal(proposal.library.clone(), proposal.number) class="row row-link">
            <span class="row-icon">
                <Glyph icon />
            </span>
            <span class="row-text">
                <span class="row-title">{title}</span>
                <span class="row-sub">{text.join(" · ")}</span>
            </span>
            <span class="row-end">
                {proposal.mine.then(|| view! { <Badge label=t("proposals.mine") mood=Mood::Info /> })}
                {decided.then(|| view! { <StateBadge state=proposal.state /> })} <Glyph icon=Icon::ChevronRight />
            </span>
        </Go>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proposal(number: u64, state: ProposalState, mine: bool) -> Proposal {
        Proposal {
            library: "team".into(),
            number,
            title: String::new(),
            author: String::new(),
            state,
            at: 0,
            url: String::new(),
            mine,
            words_lost: false,
        }
    }

    #[test]
    fn what_waits_goes_first_and_the_order_stays() {
        use ProposalState::*;
        let all = vec![
            proposal(9, Accepted, true),
            proposal(12, InReview, false),
            proposal(11, InReview, true),
            proposal(7, Declined, false),
        ];
        let numbers = |list: &[Proposal]| list.iter().map(|p| p.number).collect::<Vec<_>>();
        let (waiting, decided) = apart(all.clone(), false);
        assert_eq!(
            (numbers(&waiting), numbers(&decided)),
            (vec![12, 11], vec![9, 7])
        );
        let (waiting, decided) = apart(all.clone(), true);
        assert_eq!((numbers(&waiting), numbers(&decided)), (vec![11], vec![9]));
        assert!(!worth_filtering(&all), "four are seen at a glance");
        let many: Vec<_> = (0..MANY as u64)
            .map(|n| proposal(n, InReview, n == 3))
            .collect();
        assert!(worth_filtering(&many));
        assert!(!worth_filtering(
            &many
                .into_iter()
                .map(|p| Proposal { mine: true, ..p })
                .collect::<Vec<_>>()
        ));
    }
}
