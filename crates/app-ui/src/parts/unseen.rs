//! What the page of any other program leaves out of a text (the title of a link, the language of a piece of code, a
//! definition that nothing uses) and an AI reads all the same. The program writes it in its place, with the class
//! `unseen`; here it is said what it is.

use leptos::html;
use leptos::prelude::*;

use crate::dom;
use crate::i18n::t;

/// Each piece says what it is: with the mouse over it, and to a screen reader before reading it.
pub fn explain_unseen(node: NodeRef<html::Div>) {
    Effect::new(move |_| {
        let Some(root) = node.get() else { return };
        for piece in dom::all(&root, ".unseen") {
            let Ok(said) = document().create_element("span") else {
                return;
            };
            said.set_class_name("only-read");
            said.set_text_content(Some(&format!("{} ", t("item.unseen_said"))));
            let _ = piece.set_attribute("data-tip", &t("item.unseen"));
            let _ = piece.prepend_with_node_1(&said);
        }
    });
}

/// What the mark means, over a text that has it. A screen reader hears it in each piece.
#[component]
pub fn UnseenNote<'a>(html: &'a str) -> impl IntoView + use<> {
    // Between quotes it can only be the class: the marks of a text are written as `&gt;`.
    html.contains("class=\"unseen\">").then(|| {
        view! {
            <p class="unseen-note" aria-hidden="true">
                <span class="unseen">"Aa"</span>
                {t("item.unseen")}
            </p>
        }
    })
}
