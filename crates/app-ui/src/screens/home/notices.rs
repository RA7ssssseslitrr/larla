//! What happened while nobody looked, at the top of home.

use app_shared::ShowInFolder;
use leptos::prelude::*;

use super::told::{Next, Told, say, together};
use crate::dom;
use crate::i18n::{t, tf, tn};
use crate::icons::Glyph;
use crate::parts::{Fold, take_back_page};
use crate::state::app;
use crate::ui::{Button, Go, Tone};

/// More than these at once would be a wall before what the person came for.
const AT_ONCE: usize = 3;

/// With none it does not take room.
#[component]
pub fn Notices() -> impl IntoView {
    let app = app();
    let all = Memo::new(move |_| app.notices.with(|n| together(n)));
    let whole = RwSignal::new(false);
    let hidden = Memo::new(move |_| {
        let more = all.with(Vec::len).saturating_sub(AT_ONCE);
        // One line that says «1 more» takes the same room as that one.
        if whole.get() || more == 1 { 0 } else { more }
    });
    let shown = move || {
        let mut shown = all.get();
        shown.truncate(shown.len() - hidden.get().min(shown.len()));
        shown
    };
    // The button that was pressed goes away with its notice.
    let done = move |ids: Vec<String>| {
        app.dismiss(ids);
        dom::next_frame(|| {
            if let Some(root) = dom::root() {
                let _ = dom::focus_first(&root, ".happened button.got-it")
                    || dom::focus_first(&root, ".home input")
                    || dom::focus_first(&root, "#content");
            }
        });
    };
    view! {
        <Show when=move || !all.with(Vec::is_empty)>
            <section class="happened" aria-label=t("common.notices")>
                <header class="group-head">
                    <h2>{t("common.notices")}</h2>
                    <Show when=move || { all.with(Vec::len) > 1 }>
                        <Button
                            tone=Tone::Quiet
                            on_press=move || done(all.with_untracked(|a| a.iter().flat_map(|t| t.ids.clone()).collect()))
                        >
                            {t("home.got_it_all")}
                        </Button>
                    </Show>
                </header>
                <ul class="group-box">
                    <For each=shown key=|told| (told.ids.clone(), told.what) let:told>
                        <Line told on_done=done />
                    </For>
                </ul>
                <Show when=move || { hidden.get() > 0 }>
                    <button
                        type="button"
                        class="link-btn home-more"
                        on:click=move |_| {
                            whole.set(true);
                            dom::go_on_at(".happened-line", AT_ONCE);
                        }
                    >
                        {move || tn("home.notices_more", hidden.get() as u32)}
                    </button>
                </Show>
            </section>
        </Show>
    }
}

#[component]
fn Line(told: Told, #[prop(into)] on_done: Callback<(Vec<String>,)>) -> impl IntoView {
    let app = app();
    let files = told.files.clone();
    let ids = StoredValue::new(told.ids.clone());
    let told = StoredValue::new(told);
    move || {
        let offline = app.settings.with(|s| s.privacy.offline);
        let said = app
            .libraries
            .with(|all| told.with_value(|t| say(t, all, offline, app.is_mac())));
        let next = match said.next {
            Next::Nothing => ().into_any(),
            Next::See(to, text) => view! { <Go to class="text-link">{text}</Go> }.into_any(),
            Next::Folder(library) => view! {
                <button
                    type="button"
                    class="link-btn"
                    on:click=move |_| app.run(ShowInFolder { library: library.clone(), item: None })
                >
                    {t("home.notice.folder_go")}
                </button>
            }
            .into_any(),
            Next::Page(address) => view! {
                <button type="button" class="link-btn" on:click=move |_| app.ask_to_open(address.clone())>
                    {t("home.notice.page_go")}
                </button>
            }
            .into_any(),
            Next::Permission => {
                let (page, text) = take_back_page();
                view! {
                    <button type="button" class="link-btn" on:click=move |_| app.ask_to_open(page.to_owned())>
                        {text}
                    </button>
                }
                .into_any()
            }
        };
        let got_it = tf("home.got_it_named", &[("title", &said.title)]);
        let files = files.clone();
        view! {
            <li class="happened-line">
                <Glyph icon=said.icon />
                <div class="happened-text">
                    <h3>{said.title}</h3>
                    <p>{said.text}</p>
                    {(!files.is_empty())
                        .then(|| {
                            view! {
                                <Fold title=tn("home.notice.beside_files", files.len() as u32)>
                                    <ul class="happened-files" translate="no">
                                        {files.into_iter().map(|file| view! { <li>{file}</li> }).collect_view()}
                                    </ul>
                                </Fold>
                            }
                        })}
                    {next}
                </div>
                <button
                    type="button"
                    class="btn btn-quiet got-it"
                    aria-label=got_it
                    on:click=move |_| on_done.run((ids.get_value(),))
                >
                    <span class="btn-text">{t("home.got_it")}</span>
                </button>
            </li>
        }
    }
}
