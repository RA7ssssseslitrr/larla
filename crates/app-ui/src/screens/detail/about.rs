//! Everything else about an item: who, what for, where it comes from.

use app_shared::ItemDetail;
use leptos::prelude::*;
use library_core::BasedOn;
use library_core::markdown::openable;
use library_core::safety::for_a_list;

use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::nav::{Filter, Route};
use crate::parts::SupportFiles;
use crate::state::app;
use crate::ui::{Badge, Go, Group, TechnicalDetails};

/// The files that go with a skill. An AI reads them like its text, so they are in sight and one press away.
#[component]
pub fn Files(detail: ItemDetail, #[prop(into)] on_read: Callback<(String,)>) -> impl IntoView {
    (!detail.files.is_empty()).then(|| {
        view! {
            <Group title=t("item.files") note=t("item.files_note")>
                <SupportFiles files=detail.files findings=detail.checks.safety on_read />
            </Group>
        }
    })
}

/// The title of the text it was made from, and who wrote it if somebody said so: it is often left empty.
fn where_it_comes_from(from: &BasedOn) -> String {
    let (title, author) = (for_a_list(&from.title), for_a_list(&from.author));
    if author.trim().is_empty() {
        tf("item.based_on_title", &[("title", &title)])
    } else {
        tf(
            "item.based_on_value",
            &[("title", &title), ("author", &author)],
        )
    }
}

#[component]
pub fn About(
    detail: ItemDetail,
    /// Whether the person trusts its library.
    trusted: bool,
) -> impl IntoView {
    let old_score = (detail.checks.community.iter()).any(|f| f.code == "score_outdated");
    let ItemDetail {
        card,
        meta,
        original,
        reviewed,
        folder,
        fingerprint,
        version,
        ..
    } = detail;
    let (generated, tags) = (meta.ai_generated, meta.tags.clone());
    // Anybody can write that too.
    let is_reviewed = reviewed && trusted;
    let lines: Vec<(String, AnyView)> = [
        card.author.clone().filter(|a| !a.is_empty()).map(|a| (t("item.author"), a.into_any())),
        card.category.clone().map(|id| {
            let link = view! { <Go to=Route::browse(Filter::category(&id)) class="text-link">{i18n::category(&id)}</Go> };
            (t("item.category"), link.into_any())
        }),
        card.level.map(|l| (t("item.level"), i18n::level(l).into_any())),
        card.country.clone().map(|c| (t("item.country"), i18n::country(&c).into_any())),
        Some((t("item.updated"), i18n::ago(card.updated_at).into_any())),
        meta.said_license().map(|l| (t("item.license"), for_a_list(&l).into_any())),
        // Anybody can write a ten in their own text.
        meta.score.filter(|_| trusted).map(|score| {
            let (score, with) = (i18n::score(score), i18n::list(&meta.tested_with));
            let said = if old_score { "item.score_old" } else { "item.score_value" };
            (t("item.score"), tf(said, &[("score", &score), ("with", &with)]).into_any())
        }),
        meta.based_on.clone().map(|b| {
            let said = where_it_comes_from(&b);
            // Without it, the original is in a library that is not here, or it was deleted.
            let said = match original {
                Some(original) => view! { <Go to=Route::item(original) class="text-link">{said}</Go> }.into_any(),
                None => said.into_any(),
            };
            (t("item.based_on"), said)
        }),
        meta.origin.clone().map(|url| (t("item.origin"), external(url))),
        meta.link.clone().map(|url| (t("item.link"), external(url))),
    ]
    .into_iter()
    .flatten()
    .collect();

    view! {
        <Group title=t("item.about")>
            <dl class="facts">
                {lines
                    .into_iter()
                    .map(|(name, value)| {
                        view! {
                            <div class="fact">
                                <dt>{name}</dt>
                                <dd>{value}</dd>
                            </div>
                        }
                    })
                    .collect_view()}
            </dl>
            {(generated || is_reviewed)
                .then(|| {
                    view! {
                        <div class="fact-badges">
                            {generated.then(|| view! { <Badge icon=Icon::Ai label=t("item.ai_generated") /> })}
                            {is_reviewed.then(|| view! { <Badge icon=Icon::Person label=t("item.reviewed") /> })}
                        </div>
                    }
                })}
            {(!tags.is_empty())
                .then(|| {
                    view! {
                        <div class="chips fact-tags" role="group" aria-label=t("common.tags")>
                            {tags
                                .into_iter()
                                .map(|tag| {
                                    view! {
                                        <Go to=Route::browse(Filter::tag(&tag)) class="chip chip-link">
                                            <span class="chip-text">{tag}</span>
                                        </Go>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                })}
            <TechnicalDetails>
                <dl class="facts">
                    <div class="fact">
                        <dt>{t("item.technical_version")}</dt>
                        <dd>{version}</dd>
                    </div>
                    <div class="fact">
                        <dt>{t("item.technical_fingerprint")}</dt>
                        <dd class="about-code" translate="no">{fingerprint}</dd>
                    </div>
                    <div class="fact">
                        <dt>{t("item.technical_folder")}</dt>
                        <dd class="about-code" translate="no">{folder}</dd>
                    </div>
                </dl>
            </TechnicalDetails>
        </Group>
    }
}

/// An address written by whoever made the item, as the browser will get it: it shows where it goes before opening.
fn external(url: String) -> AnyView {
    let shown = openable(&url).unwrap_or_else(|| for_a_list(&url));
    let shown = shown.trim_start_matches("https://").to_owned();
    view! {
        <button type="button" class="link-btn" on:click=move |_| app().ask_to_open(url.clone())>
            {shown}
        </button>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_an_author_the_sentence_does_not_stop_half_way() {
        let from = |author: &str| BasedOn {
            title: "Offers".into(),
            author: author.into(),
            library: "team".into(),
            path: "prompts/offers".into(),
            fingerprint: String::new(),
            license: None,
        };
        i18n::use_lang(library_core::Lang::En);
        assert_eq!(where_it_comes_from(&from("Ana")), "“Offers”, by Ana");
        assert_eq!(where_it_comes_from(&from("  ")), "“Offers”");
        i18n::use_lang(library_core::Lang::Es);
        assert_eq!(where_it_comes_from(&from("")), "«Offers»");
    }
}
