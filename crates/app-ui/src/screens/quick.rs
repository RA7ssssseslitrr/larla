//! The small window that the global shortcut opens over any program: search, copy and go back to what one was doing.
//!
//! Enter copies; Tab opens the gaps of the chosen item, to fill them in first; Esc closes. If the main window would say
//! something over the text, the first Enter says it here and the second one copies.

mod copying;
mod foot;

use app_shared::{
    CloseQuick, GetItem, ItemCard, ItemDetail, ItemRef, ItemsQuery, ListItems, RecentItems,
    ShowMain,
};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::dom::{self, uid};
use crate::i18n::{self, t, tn};
use crate::icons::{Glyph, Icon, of_kind};
use crate::keys::Shortcut;
use crate::nav::Filter;
use crate::parts::{GapsForm, LibraryDot, about, gaps_of, marks};
use crate::state::{Load, app, ask};
use crate::transport::call;
use crate::ui::{Button, Tone};
use copying::Copying;
use foot::QuickFoot;

const LINES: u32 = 12;

#[component]
pub fn Quick() -> impl IntoView {
    let app = app();
    let text = RwSignal::new(String::new());
    let at = RwSignal::new(0usize);
    // The item whose gaps are being filled in.
    let filling = RwSignal::new(None::<ItemDetail>);
    let copying = Copying::new();
    let field = NodeRef::<html::Input>::new();

    let found = ask(move || {
        let query = Filter::search(&text.get())
            .query(app.lang(), !app.settings.with(|s| s.layout.other_languages));
        Some(ListItems {
            query: ItemsQuery {
                limit: LINES,
                ..query
            },
        })
    });
    let recent = ask(move || Some(RecentItems { limit: LINES }));
    // Before writing anything, what was used last is what is most likely wanted.
    let items = Memo::new(move |_| {
        let last = recent.with(|r| r.ready().cloned().unwrap_or_default());
        if text.with(|t| t.trim().is_empty()) && !last.is_empty() {
            last
        } else {
            found.with(|f| f.ready().map(|p| p.items.clone()).unwrap_or_default())
        }
    });
    Effect::new(move |_| {
        text.track();
        at.set(0);
    });
    Effect::new(move |_| {
        at.track();
        items.track();
        filling.track();
        copying.forget();
    });

    // The window is hidden, not closed: when it comes back it starts again.
    let back = window_event_listener(leptos::ev::focus, move |event| {
        if event.target().is_some_and(|t| t == window().into()) {
            filling.set(None);
            copying.start_again();
            text.set(String::new());
            recent.update(|_| {});
            if let Some(field) = field.get_untracked() {
                let _ = field.focus();
            }
        }
    });
    on_cleanup(move || back.remove());

    let chosen = move || items.with_untracked(|i| i.get(at.get_untracked()).cloned());
    let copy_now = move |card: ItemCard| copying.copy(detail_of(card), Vec::new());
    let fill_in = move |card: ItemCard| {
        spawn_local(async move {
            match detail_of(card).await {
                Ok(detail) => filling.set(Some(detail)),
                Err(error) => app.toasts.error(&error),
            }
        });
    };

    let keys = move |event: web_sys::KeyboardEvent| {
        if dom::composing(&event) {
            return;
        }
        let amount = items.with_untracked(Vec::len);
        let step = |by: isize| {
            if amount > 0 {
                at.update(|n| *n = (*n as isize + by).rem_euclid(amount as isize) as usize);
            }
        };
        match (event.key().as_str(), chosen()) {
            ("ArrowDown", _) => step(1),
            ("ArrowUp", _) => step(-1),
            // Held down, it would answer to what nobody has had time to read.
            ("Enter", _) if event.repeat() => {}
            ("Enter", Some(card)) if event.ctrl_key() || event.meta_key() => open_main(card.item),
            ("Enter", Some(card)) => copy_now(card),
            // Without gaps there is nothing to open: Tab does what it always does.
            ("Tab", Some(card)) if card.variables > 0 && !event.shift_key() => fill_in(card),
            _ => return,
        }
        event.prevent_default();
    };
    // Wherever the keyboard is, also when what had it has just gone away.
    let escape = window_event_listener(leptos::ev::keydown, move |event| {
        // Once it is copied, Ctrl is the beginning of Ctrl+V: the V has to reach the program where the person was. The
        // Enter that copied may still be down, and that is not going on.
        if copying.is_done() {
            event.prevent_default();
            if !event.repeat() {
                copying.leave();
            }
            return;
        }
        let dialog = super::shell::dialog_open();
        if event.key() != "Escape" || dom::composing(&event) || dialog {
            return;
        }
        event.prevent_default();
        if filling.with_untracked(Option::is_some) {
            filling.set(None);
            dom::next_frame(move || {
                if let Some(field) = field.try_get_untracked().flatten() {
                    let _ = field.focus();
                }
            });
        } else {
            app.run(CloseQuick {});
        }
    });
    on_cleanup(move || escape.remove());

    let here = Signal::derive(move || {
        let in_form = filling.with(|f| f.as_ref().map(|detail| detail.card.clone()));
        in_form.or_else(|| items.with(|i| i.get(at.get()).cloned()))
    });
    let waiting = Signal::derive(move || found.with(|f| matches!(f, Load::Waiting)));
    view! {
        <main class="quick">
            <Show
                when=move || filling.with(Option::is_none)
                fallback=move || {
                    filling.get().map(|detail| view! { <FillIn detail copying on_back=move || filling.set(None) /> })
                }
            >
                <QuickSearch text at items field on_keys=keys on_choose=copy_now />
            </Show>
            <QuickFoot
                card=here
                filling
                copying
                waiting
                on_copy=copy_now
                on_open=|card: ItemCard| open_main(card.item)
            />
        </main>
    }
}

async fn detail_of(card: ItemCard) -> app_shared::ApiResult<ItemDetail> {
    call(GetItem {
        item: card.item,
        lang: Some(card.lang),
    })
    .await
}

fn open_main(item: ItemRef) {
    app().run_then(ShowMain { item: Some(item) }, |()| app().run(CloseQuick {}));
}

#[component]
fn QuickSearch(
    text: RwSignal<String>,
    at: RwSignal<usize>,
    items: Memo<Vec<ItemCard>>,
    field: NodeRef<html::Input>,
    #[prop(into)] on_keys: Callback<(web_sys::KeyboardEvent,)>,
    #[prop(into)] on_choose: Callback<(ItemCard,)>,
) -> impl IntoView {
    let id = StoredValue::new(uid("quick"));
    let list = NodeRef::<html::Ul>::new();
    Effect::new(move |_| {
        let now = at.get();
        if let Some(row) = list
            .get()
            .and_then(|l| dom::all(&l, "[role=option]").into_iter().nth(now))
        {
            dom::scroll_to_see(&row);
        }
    });
    view! {
        <div class="palette-field">
            <Glyph icon=Icon::Search />
            <input
                type="text"
                role="combobox"
                autocomplete="off"
                autofocus
                node_ref=field
                aria-label=t("common.search")
                aria-expanded="true"
                aria-controls=id.get_value()
                aria-activedescendant=move || format!("{}-{}", id.get_value(), at.get())
                placeholder=t("quick.placeholder")
                prop:value=move || text.get()
                on:input=move |event| text.set(event_target_value(&event))
                on:keydown=move |event| on_keys.run((event,))
            />
        </div>
        <ul class="palette-list quick-list" id=id.get_value() role="listbox" node_ref=list aria-label=t("quick.results")>
            {move || {
                items
                    .get()
                    .into_iter()
                    .enumerate()
                    .map(|(n, card)| {
                        let choose = card.clone();
                        view! {
                            <li
                                class="palette-option quick-option"
                                id=format!("{}-{n}", id.get_value())
                                role="option"
                                aria-selected=move || (at.get() == n).to_string()
                                on:click=move |event| {
                                    // The second one of a double click is not another answer.
                                    if event.detail() < 2 {
                                        on_choose.run((choose.clone(),));
                                    }
                                }
                                on:pointermove=move |_| {
                                    if at.get_untracked() != n {
                                        at.set(n);
                                    }
                                }
                            >
                                <Glyph icon=of_kind(card.item.path.kind) />
                                <span class="quick-text" lang=card.lang.as_str()>
                                    <span class="palette-title">{card.title.clone()}</span>
                                    <span class="quick-description">{about(&card)}</span>
                                </span>
                                <span class="quick-side">
                                    <span class="quick-marks">
                                        {(card.variables > 0)
                                            .then(|| view! { <span class="palette-detail">{tn("quick.gaps", card.variables)}</span> })}
                                        {marks(&card, None)}
                                    </span>
                                    {library_of(&card)}
                                </span>
                            </li>
                        }
                    })
                    .collect_view()
            }}
        </ul>
    }
}

/// Two texts can have the same title: whose each one is goes always with it.
fn library_of(card: &ItemCard) -> impl IntoView + use<> {
    let id = card.item.library.clone();
    move || {
        app().library(&id).map(|library| {
            view! {
                <span class="palette-detail quick-library">
                    <LibraryDot color=library.color.clone() />
                    <span class="quick-library-name">{i18n::library_name(&library)}</span>
                </span>
            }
        })
    }
}

/// The gaps of an item before copying it.
#[component]
fn FillIn(
    detail: ItemDetail,
    copying: Copying,
    #[prop(into)] on_back: Callback<()>,
) -> impl IntoView {
    let gaps = gaps_of(&detail.card.item, &detail.blanks);
    let node = NodeRef::<html::Form>::new();
    Effect::new(move |_| {
        if let Some(form) = node.get() {
            dom::next_frame(move || {
                dom::focus_first(&form, "textarea");
            });
        }
    });
    let title = detail.card.title.clone();
    let lang = detail.card.lang;
    let send = {
        let gaps = gaps.clone();
        Callback::<()>::from(move || {
            let detail = detail.clone();
            copying.copy(async move { Ok(detail) }, gaps.clone());
        })
    };
    let copies = move |event: &web_sys::KeyboardEvent| {
        let shortcut = app().settings.with_untracked(|s| s.shortcuts.copy.clone());
        Shortcut::parse(&shortcut)
            .is_some_and(|s| s.pressed(&event.key(), dom::held(event), app().is_mac()))
    };
    view! {
        <form
            class="quick-fill"
            node_ref=node
            on:submit=move |event| {
                event.prevent_default();
                send.run(());
            }
            on:keydown=move |event| {
                if copies(&event) && !dom::composing(&event) {
                    event.prevent_default();
                    if !event.repeat() {
                        send.run(());
                    }
                }
            }
        >
            <header class="quick-head">
                <Button tone=Tone::Quiet icon=Icon::Back on_press=on_back>
                    {t("common.back")}
                </Button>
                <h1 lang=lang.as_str()>{title}</h1>
            </header>
            <div class="quick-gaps">
                <GapsForm gaps />
            </div>
            <Button tone=Tone::Primary icon=Icon::Copy large=true submit=true>
                {t("item.copy")}
            </Button>
        </form>
    }
}
