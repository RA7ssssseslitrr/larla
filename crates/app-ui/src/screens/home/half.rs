//! What was being written when the program closed: nobody would look for it in «New».

use leptos::prelude::*;

use super::Block;
use crate::dom;
use crate::i18n::{self, t, tf, tn};
use crate::icons::{Icon, of_kind};
use crate::screens::editor::half::{Throw, title_of};
use crate::screens::editor::kept::{self, Half, Of};
use crate::state::app;
use crate::ui::{Button, Group, IconButton, Row};

/// More lines than these would be a wall before what the person came for.
const AT_ONCE: usize = 3;

#[component]
pub fn HalfWritten() -> impl IntoView {
    let all = RwSignal::new(kept::all());
    let whole = RwSignal::new(false);
    let throwing = RwSignal::new(None::<Half>);
    let at_once = move || if whole.get() { usize::MAX } else { AT_ONCE };
    let hidden = Memo::new(move |_| all.with(Vec::len).saturating_sub(at_once()));
    let shown = move || {
        let mut shown = all.get();
        shown.truncate(at_once());
        shown
    };
    view! {
        <Show when=move || !all.with(Vec::is_empty)>
            <Block title=t("home.half")>
                <Group>
                    <For each=shown key=|half| half.key.clone() let:half>
                        <Line half on_throw=move |half: Half| throwing.set(Some(half)) />
                    </For>
                </Group>
                <Show when=move || { hidden.get() > 0 }>
                    <button
                        type="button"
                        class="link-btn home-more"
                        on:click=move |_| {
                            whole.set(true);
                            dom::go_on_at(".home-block .row", AT_ONCE);
                        }
                    >
                        {move || tn("home.notices_more", hidden.get() as u32)}
                    </button>
                </Show>
            </Block>
        </Show>
        {move || {
            throwing
                .get()
                .map(|half| {
                    view! { <Throw half on_close=move || throwing.set(None) on_done=move || all.set(kept::all()) /> }
                })
        }}
    }
}

#[component]
fn Line(half: Half, #[prop(into)] on_throw: Callback<(Half,)>) -> impl IntoView {
    let title = title_of(&half);
    let when = i18n::ago(half.kept.at);
    let what = match &half.of {
        Of::New(kind) => t(crate::screens::editor::new_title(*kind)),
        Of::Item(item, _) => {
            let library = untrack(|| app().library_name(&item.library));
            let parts = [t("editor.unsaved"), library].into_iter();
            parts
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
                .join(" · ")
        }
    };
    let throw = tf("home.half_throw", &[("title", &title)]);
    let icon = of_kind(half.of.kind());
    let route = half.route();
    let half = StoredValue::new(half);
    view! {
        <Row title text=format!("{what} · {when}") icon=icon>
            <Button on_press=move || app().nav.go(route.clone())>{t("editor.leave_stay")}</Button>
            <IconButton icon=Icon::Trash label=throw on_press=move || on_throw.run((half.get_value(),)) />
        </Row>
    }
}
