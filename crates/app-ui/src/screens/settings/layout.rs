//! What appears in the sidebar, at home and in lists, and in which order.

use app_shared::{HomeBlock, Layout, ListView, Placed, SidebarBlock};
use leptos::prelude::*;
use library_core::ItemKind;

use super::{SectionHead, focus_title};
use crate::i18n::{self, t};
use crate::icons::{Glyph, Icon, of_kind};
use crate::state::app;
use crate::ui::{Button, Group, SortableList, Switch, Tone};

/// A block of the sidebar or of the home: how it is told apart, called and drawn.
trait Block: Copy + PartialEq + Send + Sync + std::fmt::Debug + 'static {
    fn name(self) -> String;
    fn icon(self) -> Icon;
}

impl Block for SidebarBlock {
    fn name(self) -> String {
        t(match self {
            SidebarBlock::Home => "common.home",
            SidebarBlock::Favorites => "common.favorites",
            SidebarBlock::Libraries => "common.libraries",
            SidebarBlock::Kinds => "common.kinds_title",
            SidebarBlock::Collections => "common.collections",
            SidebarBlock::Categories => "common.categories",
            SidebarBlock::Tags => "common.tags",
        })
    }
    fn icon(self) -> Icon {
        match self {
            SidebarBlock::Home => Icon::Home,
            SidebarBlock::Favorites => Icon::Star,
            SidebarBlock::Libraries => Icon::Library,
            SidebarBlock::Kinds => Icon::Prompt,
            SidebarBlock::Collections => Icon::Collection,
            SidebarBlock::Categories => Icon::Work,
            SidebarBlock::Tags => Icon::Tag,
        }
    }
}

impl Block for HomeBlock {
    fn name(self) -> String {
        t(match self {
            HomeBlock::Search => "settings.home_question",
            HomeBlock::Favorites => "common.favorites",
            HomeBlock::Recent => "home.recent",
            HomeBlock::Categories => "home.categories",
            HomeBlock::Collections => "common.collections",
            HomeBlock::NewInLibraries => "home.new_items",
            HomeBlock::Tips => "settings.home_tips",
        })
    }
    fn icon(self) -> Icon {
        match self {
            HomeBlock::Search => Icon::Search,
            HomeBlock::Favorites => Icon::Star,
            HomeBlock::Recent => Icon::Clock,
            HomeBlock::Categories => Icon::Work,
            HomeBlock::Collections => Icon::Collection,
            HomeBlock::NewInLibraries => Icon::Sync,
            HomeBlock::Tips => Icon::Info,
        }
    }
}

/// Every block once: one that a file of settings does not know yet, or has lost, goes at the end and hidden.
fn complete<T: Block>(now: &[Placed<T>], all: &[Placed<T>]) -> Vec<Placed<T>> {
    let mut out: Vec<Placed<T>> = Vec::with_capacity(all.len());
    for block in now {
        if out.iter().all(|b| b.what != block.what) {
            out.push(*block);
        }
    }
    for block in all {
        if out.iter().all(|b| b.what != block.what) {
            out.push(Placed {
                shown: false,
                ..*block
            });
        }
    }
    out
}

fn show<T: Block>(list: &mut [Placed<T>], what: T, shown: bool) {
    if let Some(block) = list.iter_mut().find(|b| b.what == what) {
        block.shown = shown;
    }
}

/// The question goes always at the top of the home: wherever it is in the list, nothing is seen to change.
fn with_question(
    home: &[Placed<HomeBlock>],
    rest: Vec<Placed<HomeBlock>>,
) -> Vec<Placed<HomeBlock>> {
    let question = home.iter().filter(|b| b.what == HomeBlock::Search);
    question.copied().chain(rest).collect()
}

/// As the program came, with the widths that the person has given by hand.
fn original(now: &Layout) -> Layout {
    Layout {
        sidebar_width: now.sidebar_width,
        list_width: now.list_width,
        ..Layout::default()
    }
}

/// One kind at least is always seen: with none the program would be empty and nobody would know why.
fn is_last(hidden: &[ItemKind], kind: ItemKind) -> bool {
    ItemKind::ALL
        .iter()
        .all(|k| *k == kind || hidden.contains(k))
}

fn change_layout(change: impl FnOnce(&mut Layout)) {
    app().change_settings(|s| change(&mut s.layout));
}

#[component]
pub fn LayoutSection() -> impl IntoView {
    let app = app();
    let layout = Memo::new(move |_| app.settings.with(|s| s.layout.clone()));
    let sidebar =
        Memo::new(move |_| layout.with(|l| complete(&l.sidebar, &Layout::default().sidebar)));
    let home = Memo::new(move |_| layout.with(|l| complete(&l.home, &Layout::default().home)));
    let changed = Memo::new(move |_| layout.with(|l| original(l) != *l));
    let back = move || {
        let before = layout.get_untracked();
        change_layout(|l| *l = original(l));
        app.toasts.done_with(
            t("settings.layout_reset_done"),
            t("common.undo"),
            move || {
                let before = before.clone();
                change_layout(|l| *l = before);
            },
        );
        focus_title();
    };
    view! {
        <SectionHead
            title=t("settings.section_layout")
            aside=move || {
                view! {
                    <Show when=move || changed.get()>
                        <Button tone=Tone::Quiet icon=Icon::Undo on_press=back>
                            {t("settings.layout_reset")}
                        </Button>
                    </Show>
                }
            }
        />
        <Group title=t("settings.home") note=t("settings.order_note") attr:data-setting="home">
            <HomeBlocks home />
        </Group>
        <Group title=t("settings.sidebar") note=t("settings.sidebar_note") attr:data-setting="sidebar">
            <Blocks
                label=t("settings.sidebar")
                blocks=sidebar
                on_change=|list| change_layout(|l| l.sidebar = list)
            />
        </Group>
        <Views />
        <Kinds />
    }
}

fn key_of<T: Block>(block: &Placed<T>) -> String {
    format!("{:?}", block.what)
}

fn name_of<T: Block>(block: &Placed<T>) -> String {
    block.what.name()
}

/// Blocks to show, hide and put in order.
#[component]
fn Blocks<T: Block>(
    #[prop(into)] label: String,
    #[prop(into)] blocks: Signal<Vec<Placed<T>>>,
    #[prop(into)] on_change: Callback<(Vec<Placed<T>>,)>,
) -> impl IntoView {
    let row = move |block: Placed<T>| {
        let what = block.what;
        // Each row is drawn once: whether it is shown is read from the settings of now.
        let shown = move || blocks.with(|all| all.iter().any(|b| b.what == what && b.shown));
        view! {
            <span class="block-row">
                <Glyph icon=what.icon() />
                <Switch
                    label=what.name()
                    on=shown
                    on_change=move |on| {
                        let mut all = blocks.get_untracked();
                        show(&mut all, what, on);
                        on_change.run((all,));
                    }
                />
            </span>
        }
        .into_any()
    };
    view! {
        <SortableList
            label
            items=blocks
            on_change
            key=key_of
            name=name_of
            row
        />
    }
}

/// The home is not in sight from here, so a small drawing of it goes beside the list.
#[component]
fn HomeBlocks(home: Memo<Vec<Placed<HomeBlock>>>) -> impl IntoView {
    let asks = Memo::new(move |_| {
        home.with(|all| all.iter().any(|b| b.what == HomeBlock::Search && b.shown))
    });
    let rest = Memo::new(move |_| {
        let mut all = home.get();
        all.retain(|b| b.what != HomeBlock::Search);
        all
    });
    view! {
        <div class="home-blocks">
            <div class="home-list">
                <div class="block-row block-first">
                    <Glyph icon=HomeBlock::Search.icon() />
                    <Switch
                        label=HomeBlock::Search.name()
                        on=asks
                        on_change=move |on| {
                            let mut all = home.get_untracked();
                            show(&mut all, HomeBlock::Search, on);
                            change_layout(|l| l.home = all);
                        }
                    />
                </div>
                <Blocks
                    label=t("settings.home")
                    blocks=rest
                    on_change=move |list| {
                        let all = home.with_untracked(|home| with_question(home, list));
                        change_layout(|l| l.home = all);
                    }
                />
            </div>
            <div class="home-sample" aria-hidden="true">
                {move || {
                    let drawn = home.get().into_iter().filter(|b| b.shown && b.what != HomeBlock::Search);
                    view! {
                        <span class=if asks.get() { "drawn-question" } else { "drawn-title" }></span>
                        {drawn.map(|b| draw(b.what)).collect_view()}
                    }
                }}
            </div>
        </div>
    }
}

/// The shape that a block has at home.
fn draw(block: HomeBlock) -> impl IntoView {
    let (shape, pieces) = match block {
        HomeBlock::Categories => ("drawn-tiles", 6),
        HomeBlock::Collections => ("drawn-tiles", 3),
        HomeBlock::Tips => ("drawn-tip", 1),
        _ => ("drawn-lines", 2),
    };
    view! {
        <span class="drawn">
            <span class="drawn-name">{block.name()}</span>
            <span class=shape>{(0..pieces).map(|_| view! { <i></i> }).collect_view()}</span>
        </span>
    }
}

/// How lists look: three drawings that say it better than their names.
#[component]
fn Views() -> impl IntoView {
    let view_now = Memo::new(|_| app().settings.with(|s| s.layout.view));
    let options = [
        (ListView::List, "view-list", "library.view_list", 4),
        (ListView::Cards, "view-cards", "library.view_cards", 4),
        (ListView::Table, "view-table", "library.view_table", 12),
    ];
    view! {
        <Group title=t("settings.view") attr:data-setting="view">
            <div class="theme-grid view-grid" role="group" aria-label=t("settings.view")>
                {options
                    .into_iter()
                    .map(|(option, class, name, pieces)| {
                        view! {
                            <button
                                type="button"
                                class="theme-card"
                                aria-pressed=move || (view_now.get() == option).to_string()
                                on:click=move |_| change_layout(|l| l.view = option)
                            >
                                <span class=format!("theme-sample view-sample {class}") aria-hidden="true">
                                    {(0..pieces).map(|_| view! { <i></i> }).collect_view()}
                                </span>
                                <span class="theme-name">{t(name)}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </Group>
    }
}

#[component]
fn Kinds() -> impl IntoView {
    let app = app();
    let hidden = Memo::new(move |_| app.settings.with(|s| s.layout.hidden_kinds.clone()));
    view! {
        <Group title=t("settings.kinds") note=t("settings.kinds_note") attr:data-setting="kinds">
            {ItemKind::ALL
                .iter()
                .map(|kind| {
                    let kind = *kind;
                    view! {
                        <div class="row block-row">
                            <Glyph icon=of_kind(kind) />
                            <Switch
                                label=i18n::kinds(kind)
                                hint=i18n::kind_help(kind)
                                on=move || hidden.with(|h| !h.contains(&kind))
                                disabled=move || hidden.with(|h| is_last(h, kind))
                                on_change=move |on: bool| {
                                    change_layout(|l| {
                                        l.hidden_kinds.retain(|k| *k != kind);
                                        if !on {
                                            l.hidden_kinds.push(kind);
                                        }
                                    })
                                }
                            />
                        </div>
                    }
                })
                .collect_view()}
        </Group>
        <Group>
            <div class="row" data-setting="other_languages">
                <Switch
                    label=t("settings.other_languages")
                    hint=t("settings.other_languages_hint")
                    on=move || app.settings.with(|s| s.layout.other_languages)
                    on_change=|on| change_layout(|l| l.other_languages = on)
                />
            </div>
        </Group>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placed<T>(what: T, shown: bool) -> Placed<T> {
        Placed { what, shown }
    }

    #[test]
    fn no_block_is_lost_or_twice() {
        let all = Layout::default().sidebar;
        let odd = [
            placed(SidebarBlock::Tags, true),
            placed(SidebarBlock::Home, false),
            placed(SidebarBlock::Tags, false),
        ];
        let whole = complete(&odd, &all);
        assert_eq!(whole.len(), all.len());
        assert_eq!(
            whole[..2],
            [odd[0], odd[1]],
            "the order of the person first"
        );
        assert!(
            whole[2..].iter().all(|b| !b.shown),
            "what is new does not appear alone"
        );
        assert_eq!(complete(&all, &all), all);
    }

    #[test]
    fn moving_the_blocks_keeps_the_question() {
        let home = Layout::default().home;
        let mut rest: Vec<_> = home
            .iter()
            .filter(|b| b.what != HomeBlock::Search)
            .copied()
            .collect();
        rest.reverse();
        let all = with_question(&home, rest);
        assert_eq!(all.len(), home.len());
        assert_eq!(
            (all[0].what, all[1].what),
            (HomeBlock::Search, HomeBlock::Tips)
        );
    }

    #[test]
    fn the_last_kind_stays() {
        let mut hidden: Vec<ItemKind> = ItemKind::ALL.to_vec();
        hidden.retain(|k| *k != ItemKind::Prompt);
        assert!(is_last(&hidden, ItemKind::Prompt));
        assert!(
            !is_last(&hidden, ItemKind::Skill),
            "one that is hidden can be shown"
        );
        assert!(!is_last(&[], ItemKind::Prompt));
    }

    #[test]
    fn going_back_does_not_touch_the_widths() {
        let mut layout = Layout::default();
        layout.sidebar_width += 40;
        assert_eq!(original(&layout), layout);
        layout.home.reverse();
        assert_ne!(original(&layout), layout);
        assert_eq!(original(&layout).sidebar_width, layout.sidebar_width);
    }
}
