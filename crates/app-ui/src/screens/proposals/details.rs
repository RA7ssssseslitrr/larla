//! What two versions of an item say about it, apart from its text: the comparison of the texts does not show it, and
//! nobody should accept a change that they have not seen.

use leptos::prelude::*;
use library_core::{Meta, Permission, PermissionId};
use serde_json::Value;

use crate::i18n::{self, t, tf};
use crate::ui::{Group, TechnicalDetails};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    Author,
    Category,
    Level,
    Country,
    Tags,
    License,
    Searches,
    Score,
    Reviewed,
    AiGenerated,
    Origin,
    Link,
    BasedOn,
    /// What a skill says that it needs. Only the file of somebody else has it: the editor does not.
    Compatibility,
}

impl Detail {
    pub const ALL: [Detail; 14] = [
        Detail::Author,
        Detail::Category,
        Detail::Level,
        Detail::Country,
        Detail::Tags,
        Detail::License,
        Detail::Searches,
        Detail::Score,
        Detail::Reviewed,
        Detail::AiGenerated,
        Detail::Origin,
        Detail::Link,
        Detail::BasedOn,
        Detail::Compatibility,
    ];

    /// The fields of [`Meta`] that it covers, as they are written in the file.
    fn fields(self) -> &'static [&'static str] {
        match self {
            Detail::Author => &["author"],
            Detail::Category => &["category"],
            Detail::Level => &["level"],
            Detail::Country => &["country"],
            Detail::Tags => &["tags"],
            Detail::License => &["license", "other_license"],
            Detail::Searches => &["searches"],
            Detail::Score => &["score", "tested_with", "tested_on"],
            Detail::Reviewed => &["reviewed"],
            Detail::AiGenerated => &["ai_generated"],
            Detail::Origin => &["origin"],
            Detail::Link => &["link"],
            Detail::BasedOn => &["based_on"],
            Detail::Compatibility => &["compatibility"],
        }
    }

    fn name(self) -> String {
        t(match self {
            Detail::Author => "item.author",
            Detail::Category => "item.category",
            Detail::Level => "item.level",
            Detail::Country => "item.country",
            Detail::Tags => "common.tags",
            Detail::License => "item.license",
            Detail::Searches => "proposals.detail_searches",
            Detail::Score => "item.score",
            Detail::Reviewed => "item.reviewed",
            Detail::AiGenerated => "item.ai_generated",
            Detail::Origin => "item.origin",
            Detail::Link => "item.link",
            Detail::BasedOn => "item.based_on",
            Detail::Compatibility => "item.compatibility",
        })
    }

    /// `None`: it does not say it.
    fn value(self, meta: &Meta) -> Option<String> {
        let text = |value: &Option<String>| value.clone().filter(|v| !v.trim().is_empty());
        let several = |list: &[String]| (!list.is_empty()).then(|| i18n::list(list));
        let yes = |on: bool| on.then(|| t("proposals.detail_yes"));
        match self {
            Detail::Author => text(&meta.author),
            Detail::Category => text(&meta.category).map(|c| i18n::category(&c)),
            Detail::Level => meta.level.map(i18n::level),
            Detail::Country => text(&meta.country).map(|c| i18n::country(&c)),
            Detail::Tags => several(&meta.tags),
            Detail::License => meta.said_license(),
            Detail::Searches => several(&meta.searches),
            Detail::Score => meta.score.map(|score| {
                let score = i18n::score(score);
                let with = i18n::list(&meta.tested_with);
                if with.is_empty() {
                    score
                } else {
                    tf("item.score_value", &[("score", &score), ("with", &with)])
                }
            }),
            Detail::Reviewed => yes(meta.reviewed),
            Detail::AiGenerated => yes(meta.ai_generated),
            Detail::Origin => text(&meta.origin),
            Detail::Link => text(&meta.link),
            Detail::BasedOn => meta.based_on.as_ref().map(|b| {
                tf(
                    "item.based_on_value",
                    &[("title", &b.title), ("author", &b.author)],
                )
            }),
            Detail::Compatibility => meta.extra.get("compatibility").map(|said| match said {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            }),
        }
    }
}

/// What the comparison of the texts already shows, or is only for the program.
const SHOWN: &[&str] = &[
    "title",
    "description",
    "trigger",
    "permissions",
    "link",
    "type",
    "lang",
    "tested_hash",
    "reviewed_hash",
];

/// The fields of the file whose value is not the same.
fn fields_that_differ(before: &Meta, after: &Meta) -> Vec<String> {
    let read = |meta: &Meta| match serde_json::to_value(meta) {
        Ok(Value::Object(fields)) => fields,
        _ => Default::default(),
    };
    let (before, after) = (read(before), read(after));
    let mut names: Vec<String> = before.keys().chain(after.keys()).cloned().collect();
    names.sort();
    names.dedup();
    names.retain(|name| before.get(name) != after.get(name) && !SHOWN.contains(&name.as_str()));
    names
}

/// What is different, and the fields that have no name in the interface: they are said too.
pub fn different(before: &Meta, after: &Meta) -> (Vec<Detail>, Vec<String>) {
    let mut fields = fields_that_differ(before, after);
    let known = Detail::ALL
        .into_iter()
        .filter(|d| d.fields().iter().any(|f| fields.iter().any(|x| x == f)))
        .collect();
    fields.retain(|f| !has_name(f));
    (known, fields)
}

fn has_name(field: &str) -> bool {
    Detail::ALL.iter().any(|d| d.fields().contains(&field))
}

/// The fields without a name in the interface, with what they say: an AI may read them, so nothing of them is hidden.
fn as_written(meta: &Meta, fields: Vec<String>) -> Vec<String> {
    let written = serde_json::to_value(meta).unwrap_or_default();
    fields
        .into_iter()
        .map(|name| match written.get(&name) {
            Some(Value::String(text)) => format!("{name}: {text}"),
            Some(value) => format!("{name}: {value}"),
            None => format!("{name}: —"),
        })
        .collect()
}

/// Without a list of sites it can be any of them: that is only within what had none either.
fn within(sites: &[String], before: &[String]) -> bool {
    before.is_empty() || (!sites.is_empty() && sites.iter().all(|site| before.contains(site)))
}

/// The permissions that the new version asks for and the old one did not, also when it goes to other sites.
pub fn new_permissions(before: &Meta, after: &Meta) -> Vec<PermissionId> {
    let had = |p: &Permission| {
        before
            .permissions
            .iter()
            .flatten()
            .any(|b| b.id == p.id && within(&p.sites, &b.sites))
    };
    after
        .permissions
        .iter()
        .flatten()
        .filter(|p| !had(p))
        .map(|p| p.id)
        .collect()
}

/// It says that its text was tested or reviewed, and it is not what was said before. Only the library that receives it can
/// say that. A review of today's text is said with its hash, so a new hash is also a new claim.
pub fn claims_a_review(before: Option<&Meta>, after: &Meta) -> bool {
    let reviewed = after.reviewed
        && before.is_none_or(|b| !b.reviewed || b.reviewed_hash != after.reviewed_hash);
    let tested = after.score.is_some()
        && before.is_none_or(|b| b.score != after.score || b.tested_hash != after.tested_hash);
    reviewed || tested
}

/// What an item says about itself, or how it changes when there is a version before.
#[component]
pub fn Details(
    #[prop(optional_no_strip)] before: Option<Meta>,
    after: Meta,
    /// They are not a before and an after, but what two people say: their names.
    #[prop(optional)]
    people: Option<(String, String)>,
) -> impl IntoView {
    let (shown, others) = match &before {
        Some(before) => different(before, &after),
        None => {
            let said = |d: &Detail| d.value(&after).is_some();
            let unknown = after.extra.keys().filter(|f| !has_name(f)).cloned();
            (
                Detail::ALL.into_iter().filter(said).collect(),
                unknown.collect(),
            )
        }
    };
    let others = as_written(&after, others);
    if shown.is_empty() && others.is_empty() {
        return ().into_any();
    }
    let title = t(match (&before, &people) {
        (None, _) => "item.about",
        (_, None) => "proposals.details_changed",
        (_, Some(_)) => "proposals.details_differ",
    });
    let lines = shown
        .into_iter()
        .map(|detail| {
            let none = || {
                t(match detail {
                    Detail::Reviewed | Detail::AiGenerated => "proposals.detail_no",
                    _ => "proposals.detail_none",
                })
            };
            let now = detail.value(&after);
            let value = match &before {
                None => now.unwrap_or_default().into_any(),
                Some(before) => {
                    let old = detail.value(before).unwrap_or_else(none);
                    let new = now.unwrap_or_else(none);
                    match people.clone() {
                        Some((mine, theirs)) => view! {
                            <span class="detail-side">{i18n::pair(&mine, &old)}</span>
                            <span class="detail-side">{i18n::pair(&theirs, &new)}</span>
                        }
                        .into_any(),
                        None => view! {
                            <span class="only-read">{t("proposals.detail_before")} " "</span>
                            <s class="detail-old">{old}</s>
                            <span class="detail-arrow" aria-hidden="true">
                                " → "
                            </span>
                            <span class="only-read">{t("proposals.detail_after")} " "</span>
                            {new}
                        }
                        .into_any(),
                    }
                }
            };
            view! {
                <div class="fact">
                    <dt>{detail.name()}</dt>
                    <dd>{value}</dd>
                </div>
            }
        })
        .collect_view();
    view! {
        <Group title>
            <dl class="facts">{lines}</dl>
            {(!others.is_empty()).then(|| view! { <TechnicalDetails>{others.join("\n")}</TechnicalDetails> })}
        </Group>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use library_core::{ItemKind, Level};

    use super::*;

    fn meta() -> Meta {
        let mut meta = Meta::new(ItemKind::Skill, "Minutes");
        meta.category = Some("work".into());
        meta.permissions = Some(vec![Permission {
            id: PermissionId::Internet,
            purpose: "Look for the address".into(),
            sites: vec!["example.com".into()],
        }]);
        meta
    }

    #[test]
    fn nothing_that_changes_is_left_unsaid() {
        let before = meta();
        assert_eq!(different(&before, &before), (vec![], vec![]));
        let mut after = before.clone();
        // The comparison of the texts already shows these.
        after.title = "Notes".into();
        after.permissions = None;
        after.tested_hash = Some("sha256:1".into());
        assert_eq!(different(&before, &after), (vec![], vec![]));
        after.level = Some(Level::Beginner);
        after.reviewed = true;
        after.tested_with = vec!["Some AI".into()];
        after.name = Some("notes".into());
        after.extra.insert("future".into(), true.into());
        after
            .extra
            .insert("compatibility".into(), "Needs internet".into());
        assert_eq!(
            different(&before, &after),
            (
                vec![
                    Detail::Level,
                    Detail::Score,
                    Detail::Reviewed,
                    Detail::Compatibility
                ],
                vec!["future".to_owned(), "name".to_owned()]
            )
        );
    }

    #[test]
    fn what_has_no_name_here_is_said_as_it_is_written() {
        let mut meta = meta();
        meta.extra.insert("future".into(), true.into());
        meta.name = Some("notes".into());
        assert_eq!(
            as_written(&meta, ["future", "name", "gone"].map(String::from).to_vec()),
            ["future: true", "name: notes", "gone: —"]
        );
    }

    /// A new field of the format has to be put in one place or in the other.
    #[test]
    fn every_name_is_a_field_of_the_file() {
        let mut full = meta();
        full.name = Some("a".into());
        full.extra.insert("compatibility".into(), "a".into());
        full.lang = Some(library_core::Lang::En);
        full.description = "a".into();
        full.trigger = Some("a".into());
        full.tags = vec!["a".into()];
        full.level = Some(Level::Beginner);
        full.license = Some(library_core::License::Mit);
        full.other_license = Some("a".into());
        full.author = Some("a".into());
        full.ai_generated = true;
        full.country = Some("ES".into());
        full.origin = Some("a".into());
        full.link = Some("a".into());
        full.searches = vec!["a".into()];
        full.score = Some(9.0);
        full.tested_with = vec!["a".into()];
        full.tested_on = Some("a".into());
        full.tested_hash = Some("a".into());
        full.reviewed = true;
        full.reviewed_hash = Some("a".into());
        full.based_on = Some(library_core::BasedOn {
            title: "a".into(),
            author: "a".into(),
            library: "a".into(),
            path: "prompts/a".into(),
            fingerprint: "a".into(),
            license: None,
        });
        let written = serde_json::to_value(&full).unwrap();
        for name in SHOWN
            .iter()
            .chain(Detail::ALL.iter().flat_map(|d| d.fields()))
        {
            assert!(written.get(name).is_some(), "{name}");
        }
    }

    #[test]
    fn new_permissions_and_new_sites_stand_out() {
        let before = meta();
        assert!(new_permissions(&before, &before).is_empty());
        let mut after = before.clone();
        let ask = |id, sites: &[&str]| Permission {
            id,
            purpose: String::new(),
            sites: sites.iter().map(|s| (*s).to_owned()).collect(),
        };
        after.permissions = Some(vec![
            ask(PermissionId::Internet, &["example.com", "evil.example"]),
            ask(PermissionId::ReadFiles, &[]),
        ]);
        assert_eq!(
            new_permissions(&before, &after),
            [PermissionId::Internet, PermissionId::ReadFiles]
        );
        // Without a list, it goes anywhere.
        after.permissions = Some(vec![ask(PermissionId::Internet, &[])]);
        assert_eq!(new_permissions(&before, &after), [PermissionId::Internet]);
        // Asking for less is not a surprise.
        assert!(new_permissions(&after, &before).is_empty());
    }

    #[test]
    fn only_a_new_claim_is_a_claim() {
        let before = meta();
        let mut after = before.clone();
        assert!(!claims_a_review(Some(&before), &after));
        after.reviewed = true;
        assert!(claims_a_review(Some(&before), &after));
        assert!(claims_a_review(None, &after));
        assert!(!claims_a_review(Some(&after), &after));
        let reviewed = after.clone();
        after.reviewed_hash = Some("sha256:2".into());
        assert!(claims_a_review(Some(&reviewed), &after));
        let mut tested = reviewed.clone();
        tested.score = Some(9.5);
        assert!(claims_a_review(Some(&reviewed), &tested));
    }
}
