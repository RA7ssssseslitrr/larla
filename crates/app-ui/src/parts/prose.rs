use leptos::html;
use leptos::prelude::*;
use library_core::Lang;
use wasm_bindgen::JsCast;
use web_sys::Element;

use super::unseen::{UnseenNote, explain_unseen};
use crate::i18n::t;
use crate::state::app;
use crate::ui::{Button, Dialog, DialogActions, DialogBody, Tone};

/// The HTML that the program already cleaned (`text_html`, `help_html`, `preview`). It is the only HTML that enters the
/// page: everything else goes as text.
#[component]
pub fn Prose(
    #[prop(into)] html: String,
    #[prop(optional, into)] lang: Option<Lang>,
) -> impl IntoView {
    let node = NodeRef::<html::Div>::new();
    explain_unseen(node);
    view! {
        <UnseenNote html=&html />
        <div class="prose" lang=lang.map(Lang::as_str) node_ref=node inner_html=html></div>
    }
}

/// No link of a text navigates by itself: it shows where it goes, and the program opens it in the browser.
/// There is one, in `lib.rs`, and it works for every link of the page.
#[component]
pub fn LinkGuard() -> impl IntoView {
    let stop = |event: &web_sys::MouseEvent| {
        let link = event
            .target()
            .and_then(|t| t.dyn_into::<Element>().ok())
            .and_then(|e| e.closest("a[href]").ok().flatten());
        let Some(address) = link.and_then(|l| l.get_attribute("href")) else {
            return;
        };
        if address.starts_with("#/") {
            return;
        }
        event.prevent_default();
        // `#section` inside a text leads nowhere: there are no anchors in what the program cleans.
        if !address.starts_with('#') {
            app().ask_to_open(address);
        }
    };
    let click = window_event_listener(leptos::ev::click, move |event| stop(&event));
    // The middle button would open another window.
    let middle = window_event_listener(leptos::ev::auxclick, move |event| stop(&event));
    on_cleanup(move || {
        click.remove();
        middle.remove();
    });

    let close = move || app().link.set(None);
    move || {
        app().link.get().map(|address| {
            let (before, host, after) = cut(&address);
            let (before, host, after) = (before.to_owned(), host.to_owned(), after.to_owned());
            let open = address.clone();
            view! {
                <Dialog title=t("common.link_title") on_close=close>
                    <DialogBody>
                        <p>{t("common.link_text")}</p>
                        <p class="address" translate="no">
                            {before} <strong>{host}</strong> {after}
                        </p>
                    </DialogBody>
                    <DialogActions>
                        <Button on_press=close>{t("common.cancel")}</Button>
                        <Button
                            tone=Tone::Primary
                            on_press=move || {
                                close();
                                app().run(app_shared::OpenLink { url: open.clone() });
                            }
                        >
                            {t("common.link_open")}
                        </Button>
                    </DialogActions>
                </Dialog>
            }
        })
    }
}

/// The site apart from the rest: it is what tells a real address from one that only looks like it.
fn cut(address: &str) -> (&str, &str, &str) {
    let start = address.find("://").map_or(0, |at| at + 3);
    let end = address[start..]
        .find(['/', '?', '#'])
        .map_or(address.len(), |at| start + at);
    // `https://bank.example@evil.example`: what is before the @ is not the site.
    let host = address[start..end]
        .rfind('@')
        .map_or(start, |at| start + at + 1);
    (&address[..host], &address[host..end], &address[end..])
}

#[cfg(test)]
mod tests {
    use super::cut;

    #[test]
    fn the_real_site_stands_out() {
        assert_eq!(
            cut("https://example.com/a?b"),
            ("https://", "example.com", "/a?b")
        );
        assert_eq!(
            cut("https://bank.com@evil.example/x"),
            ("https://bank.com@", "evil.example", "/x")
        );
        assert_eq!(
            cut("https://a.example?x=http://b"),
            ("https://", "a.example", "?x=http://b")
        );
        assert_eq!(
            cut("mailto:ana@example.com"),
            ("mailto:ana@", "example.com", "")
        );
        assert_eq!(cut(""), ("", "", ""));
        assert_eq!(
            cut("https://日本.example"),
            ("https://", "日本.example", "")
        );
    }
}
