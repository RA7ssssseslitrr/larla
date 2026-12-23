use app_shared::Blocked;
use leptos::prelude::*;
use library_core::place::{Place, understand};

use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::nav::Route;
use crate::ui::{Checkbox, Go, Mood, Notice};

/// Where something was found when it is not in a text: the library itself, or one of its collections. Nobody has to know
/// how their files are called.
pub fn found_in(one: &Blocked) -> String {
    if one.item.is_some() {
        return one.title.clone();
    }
    match understand(&one.title) {
        Some(Place::Manifest) if one.finding.field.as_deref() == Some("description") => {
            t("sharing.in_description")
        }
        Some(Place::Manifest) => t("sharing.in_name"),
        Some(Place::Collection(name)) => tf("sharing.in_collection", &[("name", &name)]),
        _ => one.title.clone(),
    }
}

/// What must not leave the computer: keys and passwords that somebody left in a text. For each one, going to correct it or
/// saying that it is only an example. `allowed` gathers the ones that the person lets through (`allow`, in the orders).
#[component]
pub fn BlockedList(
    blocked: Vec<Blocked>,
    allowed: RwSignal<Vec<String>>,
    /// What to do about one that is in the name of a file, when it is not to change it in the folder of the library.
    #[prop(optional, into)]
    in_a_name: Option<String>,
) -> impl IntoView {
    let in_a_name = in_a_name.unwrap_or_else(|| t("sharing.blocked_file_name"));
    (!blocked.is_empty()).then(|| {
        view! {
            <Notice mood=Mood::Bad icon=Icon::ShieldAlert title=t("sharing.blocked_title")>
                <p>{t("sharing.blocked_text")}</p>
                <ul class="blocked">{blocked.into_iter().map(|one| view! { <Line one allowed in_a_name=in_a_name.clone() /> }).collect_view()}</ul>
            </Notice>
        }
    })
}

#[component]
fn Line(one: Blocked, allowed: RwSignal<Vec<String>>, in_a_name: String) -> impl IntoView {
    let place = found_in(&one);
    // Changing the text does not take it out of there.
    let in_a_name = (one.finding.field.as_deref() == Some("file_name")).then_some(in_a_name);
    let (id, same) = (one.allow_id.clone(), one.allow_id);
    let place = match one.item {
        Some(item) => view! {
            <Go to=Route::EditItem { item, lang: None, field: None } class="link-btn blocked-title">
                {place}
            </Go>
        }
        .into_any(),
        None => view! { <span class="blocked-title">{place}</span> }.into_any(),
    };
    view! {
        <li>
            {place}
            <span class="blocked-what">
                {i18n::finding(&one.finding)}
                {one.finding.excerpt.filter(|e| !e.is_empty()).map(|e| view! { <q class="excerpt">{e}</q> })}
            </span>
            {in_a_name.map(|what| view! { <span class="blocked-what">{what}</span> })}
            <Checkbox
                label=t("sharing.blocked_allow")
                on=move || allowed.with(|a| a.contains(&same))
                on_change=move |yes| {
                    allowed
                        .update(|a| {
                            a.retain(|other| *other != id);
                            if yes {
                                a.push(id.clone());
                            }
                        })
                }
            />
        </li>
    }
}

#[cfg(test)]
mod tests {
    use library_core::Lang;
    use library_core::checks::{Finding, Severity};

    use super::*;

    #[test]
    fn nobody_reads_the_name_of_a_file_of_the_program() {
        i18n::use_lang(Lang::Es);
        let at = |title: &str, field: &str| {
            found_in(&Blocked {
                item: None,
                title: title.into(),
                finding: Finding {
                    code: "secret".into(),
                    severity: Severity::Serious,
                    field: Some(field.into()),
                    excerpt: None,
                    values: Vec::new(),
                    blocks_sharing: true,
                    more: 0,
                },
                allow_id: String::new(),
            })
        };
        let manifest = Place::Manifest.file();
        assert_eq!(at(&manifest, "name"), t("sharing.in_name"));
        assert_eq!(at(&manifest, "description"), t("sharing.in_description"));
        let collection = at("collections/ventas.yaml", "description");
        assert!(collection.contains("ventas") && !collection.contains("yaml"));
        assert_eq!(at("notes.txt", "body"), "notes.txt");
    }
}
