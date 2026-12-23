//! «More details»: what helps to find it and to share it. Nothing of this is needed to save, so it is folded and says in
//! one line what it holds.

use app_shared::{ItemsQuery, ListItems};
use leptos::prelude::*;
use library_core::categories::{CATEGORIES, countries};
use library_core::safety::for_a_list;
use library_core::{Lang, Level, License};

use super::form::asks_country;
use super::model::Writing;
use super::start::change_lang;
use crate::dom::uid;
use crate::i18n::{self, t, tf};
use crate::icons::{Glyph, Icon};
use crate::state::{app, ask};
use crate::ui::{Select, TagField, TextField};

#[component]
pub fn Details(writing: Writing) -> impl IntoView {
    let open = writing.details;
    let id = uid("details");
    let controls = id.clone();
    view! {
        <section class="more-details" class:open=move || open.get()>
            <h2>
                <button
                    type="button"
                    class="more-details-head"
                    aria-expanded=move || open.get().to_string()
                    aria-controls=controls
                    on:click=move |_| open.update(|o| *o = !*o)
                >
                    <Glyph icon=Signal::derive(move || if open.get() { Icon::ChevronDown } else { Icon::ChevronRight }) />
                    <span class="more-details-title">{t("editor.details")}</span>
                    <span class="more-details-said" class:muted=move || !open.get()>
                        {move || (!open.get()).then(|| said(writing))}
                    </span>
                </button>
            </h2>
            <div id=id>{move || open.get().then(|| view! { <Fields writing /> })}</div>
        </section>
    }
}

/// What it holds, in one line; if it is empty, what goes there.
fn said(writing: Writing) -> String {
    let f = writing.fields;
    let mut all: Vec<String> = Vec::new();
    all.extend(f.category.get().map(|c| i18n::category(&c)));
    all.extend(f.level.get().map(i18n::level));
    all.extend(f.country.get().map(|c| i18n::country(&c)));
    all.extend(f.tags.get());
    all.extend(Some(f.author.get()).filter(|a| !a.trim().is_empty()));
    if all.is_empty() {
        t("editor.details_help")
    } else {
        all.join(" · ")
    }
}

/// The first option is «nothing»: whatever is chosen can be taken back.
fn or_nothing<T>(options: impl Iterator<Item = (T, String)>) -> Vec<(Option<T>, String)> {
    std::iter::once((None, t("editor.not_said")))
        .chain(options.map(|(value, name)| (Some(value), name)))
        .collect()
}

fn license_name(license: License) -> String {
    t(match license {
        License::CcBy4 => "editor.license_cc_by",
        License::Cc0 => "editor.license_cc0",
        License::Mit => "editor.license_mit",
        License::Apache2 => "editor.license_apache",
    })
}

/// Every country with its name, in the order of the alphabet of the person.
fn country_names() -> Vec<(String, String)> {
    let mut all: Vec<(String, String)> = countries()
        .map(|code| (code.to_owned(), i18n::country(code)))
        .collect();
    let compare = js_sys::Intl::Collator::new(
        &js_sys::Array::of1(&i18n::lang().as_str().into()),
        &js_sys::Object::new(),
    )
    .compare();
    all.sort_by(|(_, a), (_, b)| {
        let order = compare
            .call2(&wasm_bindgen::JsValue::NULL, &a.into(), &b.into())
            .ok()
            .and_then(|n| n.as_f64())
            .unwrap_or_default();
        order.total_cmp(&0.0)
    });
    all
}

#[component]
fn Fields(writing: Writing) -> impl IntoView {
    let f = writing.fields;
    let is_new = writing.base.with_untracked(|b| b.item.is_none());
    // A topic that this version does not know stays as an option: opening it does not change it.
    let topics = {
        let known = CATEGORIES.iter().map(|c| c.to_string());
        let now = f.category.get_untracked();
        let other = now.filter(|c| !CATEGORIES.contains(&c.as_str()));
        or_nothing(known.chain(other).map(|c| (c.clone(), i18n::category(&c))))
    };
    let levels = or_nothing(Level::ALL.iter().map(|l| (*l, i18n::level(*l))));
    // The same with a license that is not one of these: its author chose it.
    let known = License::ALL
        .iter()
        .map(|l| (l.to_string(), license_name(*l)));
    let other = (f.license.get_untracked()).filter(|l| known.clone().all(|(id, _)| id != *l));
    let license_help = if other.is_some() {
        "editor.license_other_help"
    } else {
        "editor.license_help"
    };
    let licenses = or_nothing(known.chain(other.map(|l| {
        let name = tf("editor.license_other", &[("license", &for_a_list(&l))]);
        (l, name)
    })));
    let langs: Vec<(Lang, String)> = Lang::ALL
        .iter()
        .map(|l| (*l, i18n::lang_name(*l).to_owned()))
        .collect();
    let before = writing
        .base
        .with_untracked(|b| b.draft.meta.country.clone());
    let country = Memo::new(move |_| {
        f.category
            .with(|c| asks_country(c.as_deref(), before.as_deref()))
    });
    // The labels that are already used: the same thing with the same name.
    let used = ask(|| {
        Some(ListItems {
            query: ItemsQuery {
                limit: 1,
                ..ItemsQuery::default()
            },
        })
    });
    let known = Memo::new(move |_| {
        used.with(|u| {
            u.ready()
                .map(|p| {
                    p.facets
                        .tags
                        .iter()
                        .map(|t| t.value.clone())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    });
    let signature = app()
        .settings
        .with_untracked(|s| s.author_name.trim().to_owned());
    let kind = writing.kind;
    view! {
        <div class="details-fields">
            <div data-field="category">
                <Select label=t("item.category") value=f.category options=topics on_change=move |c| f.category.set(c) />
            </div>
            <div data-field="level">
                <Select label=t("item.level") value=f.level options=levels on_change=move |l| f.level.set(l) />
            </div>
            {move || {
                country
                    .get()
                    .then(|| {
                        view! {
                            <div data-field="country" class="whole">
                                <Select
                                    label=t("item.country")
                                    value=f.country
                                    options=or_nothing(country_names().into_iter())
                                    hint=t("editor.country_help")
                                    error=writing.error_of("country")
                                    on_change=move |c| f.country.set(c)
                                />
                            </div>
                        }
                    })
            }}
            <div data-field="tags" class="whole">
                <TagField
                    label=t("common.tags")
                    values=f.tags
                    suggestions=known
                    hint=t("editor.tags_help")
                    on_change=move |all| f.tags.set(all)
                />
            </div>
            <div data-field="searches" class="whole">
                <TagField
                    label=t("editor.searches")
                    values=f.searches
                    sentences=true
                    hint=t("editor.searches_help")
                    on_change=move |all| f.searches.set(all)
                />
            </div>
            {is_new
                .then(|| {
                    view! {
                        <div data-field="lang">
                            <Select
                                label=t("editor.lang")
                                value=f.lang
                                options=langs
                                on_change=move |lang| {
                                    let mut form = untrack(|| f.form());
                                    change_lang(&mut form, kind, lang);
                                    f.write(form);
                                }
                            />
                        </div>
                    }
                })}
            <div data-field="author">
                <TextField label=t("item.author") value=f.author placeholder=signature literal=true />
            </div>
            <div data-field="license" class="whole">
                <Select
                    label=t("item.license")
                    value=f.license
                    options=licenses
                    hint=t(license_help)
                    on_change=move |l| f.license.set(l)
                />
            </div>
            <div data-field="origin" class="whole">
                <TextField
                    label=t("editor.origin")
                    value=f.origin
                    kind="url"
                    placeholder="https://"
                    hint=t("editor.origin_help")
                />
            </div>
        </div>
    }
}
