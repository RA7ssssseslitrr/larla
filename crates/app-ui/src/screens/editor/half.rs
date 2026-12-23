//! What is half written, out of the editor: its page says that there is something else, and throwing it away asks first.

use app_shared::ItemDetail;
use leptos::prelude::*;

use super::kept::{self, Half, Of};
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::state::app;
use crate::ui::{Button, Confirm, Notice, Tone};

pub fn title_of(half: &Half) -> String {
    match half.kept.form.title.trim() {
        "" => t("editor.no_title"),
        title => title.to_owned(),
    }
}

/// In the page of a text, that shows what is saved: what the person wrote after that is not lost, and it is here.
#[component]
pub fn HalfHere(detail: ItemDetail) -> impl IntoView {
    let half = RwSignal::new(kept::of_detail(&detail));
    let shown = detail.card.lang;
    let asking = RwSignal::new(false);
    move || {
        half.get().map(|half_written| {
            let route = half_written.route();
            let when = i18n::ago(half_written.kept.at);
            let title = match &half_written.of {
                Of::Item(_, lang) if *lang != shown => {
                    tf("editor.waiting_in", &[("lang", &i18n::lang_name(*lang))])
                }
                _ => t("editor.waiting"),
            };
            view! {
                <Notice icon=Icon::Edit title>
                    <p>{tf("editor.waiting_text", &[("when", &when)])}</p>
                    <div class="notice-actions">
                        <Button on_press=move || app().nav.go(route.clone())>{t("editor.leave_stay")}</Button>
                        <Button tone=Tone::Quiet on_press=move || asking.set(true)>{t("editor.throw")}</Button>
                    </div>
                </Notice>
                <Show when=move || asking.get()>
                    <Throw
                        half=half_written.clone()
                        on_close=move || asking.set(false)
                        on_done=move || half.set(None)
                    />
                </Show>
            }
        })
    }
}

/// There is no copy of it anywhere else, so it is asked.
#[component]
pub fn Throw(
    half: Half,
    #[prop(into)] on_close: Callback<()>,
    #[prop(into)] on_done: Callback<()>,
) -> impl IntoView {
    let text = match half.of {
        Of::New(_) => "editor.throw_new",
        Of::Item(..) => "editor.throw_changes",
    };
    let text = tf(text, &[("title", &title_of(&half))]);
    let throw = move || {
        kept::forget(&half.key);
        on_close.run(());
        on_done.run(());
    };
    view! {
        <Confirm
            title=t("editor.throw_title")
            text
            confirm=t("editor.throw")
            tone=Tone::Danger
            on_confirm=throw
            on_close
        />
    }
}
