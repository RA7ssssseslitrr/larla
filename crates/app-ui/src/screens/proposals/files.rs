//! The files that go with a proposed skill. An AI obeys them as much as its text, so they are read here too: letter by
//! letter, folded until somebody opens them.

use std::collections::BTreeSet;

use app_shared::{DiffLine, FileText, ProposalDetail, ProposedFile, Severity};
use leptos::html;
use leptos::prelude::*;
use library_core::{ItemKind, ItemPath};
use wasm_bindgen::JsCast;

use super::change::{What, can_compare, go_to_the_place};
use super::exact::{draw, hides_something, pieces, say_the_marks, seen_letters};
use super::risks::At;
use crate::dom;
use crate::i18n::{self, t};
use crate::icons::{Glyph, Icon, of_kind};
use crate::parts::Diff;
use crate::ui::{Badge, Mood, Segment, Segmented, few_lines};

/// Each file with its place in the list of the proposal.
pub type Placed = (usize, ProposedFile);

/// The files of each skill, in the order in which they arrive.
pub fn by_skill(files: Vec<ProposedFile>) -> Vec<(ItemPath, Vec<Placed>)> {
    let mut all: Vec<(ItemPath, Vec<Placed>)> = Vec::new();
    for (at, file) in files.into_iter().enumerate() {
        match all.last_mut().filter(|(path, _)| *path == file.path) {
            Some((_, of_it)) => of_it.push((at, file)),
            None => all.push((file.path.clone(), vec![(at, file)])),
        }
    }
    all
}

fn what(file: &ProposedFile) -> What {
    match (&file.before, &file.after) {
        (None, Some(_)) => What::New,
        (_, None) => What::Deleted,
        _ => What::Changed,
    }
}

/// All that it brings is of the same item, and the title of the page already says which.
pub fn is_of_one_item(detail: &ProposalDetail) -> bool {
    let texts = detail.changes.iter().map(|c| &c.path);
    let mut paths = texts.chain(detail.files.iter().map(|f| &f.path));
    let first = paths.next();
    paths.all(|path| Some(path) == first)
}

/// Every file with what it is called, which says its skill when there are several items.
pub fn names(detail: &ProposalDetail) -> Vec<String> {
    let alone = is_of_one_item(detail);
    let name = |f: &ProposedFile| match alone {
        true => f.file.clone(),
        false => format!("{} · {}", f.title, f.file),
    };
    detail.files.iter().map(name).collect()
}

/// The ones that an AI would obey, by their place in the list and with their name.
pub fn to_read(detail: &ProposalDetail) -> Vec<(usize, String)> {
    let mut all: Vec<_> = names(detail).into_iter().enumerate().collect();
    all.retain(|(at, _)| detail.files[*at].after.is_some());
    all
}

/// As much as it takes, for people: a file of a skill never gets to two megabytes.
fn size(bytes: u32) -> String {
    format!("{}\u{a0}KB", i18n::number(bytes.div_ceil(1_000)))
}

#[component]
pub fn Files(
    files: Vec<Placed>,
    /// The one that somebody asked to see from a warning.
    #[prop(into)]
    look: Signal<Option<At>>,
    opened: RwSignal<BTreeSet<usize>>,
    /// The text of the skill does not change, so nothing above says which one it is.
    alone: bool,
    /// Say its title too.
    titled: bool,
    /// See [`super::change::joined`].
    joined: &'static str,
) -> impl IntoView {
    let title = (files.first())
        .filter(|_| titled)
        .map(|(_, file)| file.title.clone());
    let can_be_read = |f: &ProposedFile| f.after.as_ref().is_some_and(|a| a.text.is_some());
    let what_to_do = (files.iter()).any(|(_, file)| can_be_read(file)).then(|| {
        t(if alone {
            "proposals.files_alone"
        } else {
            "proposals.files_text"
        })
    });
    view! {
        <section class="change change-files">
            {title
                .map(|title| {
                    view! {
                        <header class="change-head">
                            <span class="change-icon" data-tip=i18n::kind(ItemKind::Skill)>
                                <Glyph icon=of_kind(ItemKind::Skill) />
                            </span>
                            <div>
                                <h2 use:few_lines>{title}</h2>
                            </div>
                        </header>
                    }
                })}
            <div class="change-files-title">
                <h2>{t("proposals.files_title")}</h2>
                {what_to_do.map(|text| view! { <p class="muted">{text}</p> })}
            </div>
            <ul class="proposed-files">
                {files.into_iter().map(|(at, file)| view! { <File at file look opened joined /> }).collect_view()}
            </ul>
        </section>
    }
}

#[component]
fn File(
    at: usize,
    file: ProposedFile,
    look: Signal<Option<At>>,
    opened: RwSignal<BTreeSet<usize>>,
    joined: &'static str,
) -> impl IntoView {
    let (label, mood) = match what(&file) {
        What::New => ("proposals.change_new", Mood::Good),
        What::Changed => ("proposals.change_edited", Mood::Info),
        What::Deleted => ("proposals.change_deleted", Mood::Bad),
    };
    let ProposedFile {
        file: name,
        before,
        after,
        diff,
        findings,
        changed_since,
        ..
    } = file;
    let is_deleted = after.is_none();
    let bytes = after.as_ref().or(before.as_ref()).map_or(0, |f| f.size);
    let serious = findings.iter().any(|f| f.severity == Severity::Serious);
    let warned = !findings.is_empty();
    let compared = !is_deleted && before.as_ref().is_some_and(|b| b.text.is_some());
    let exact = RwSignal::new(!compared || !can_compare(&diff) || hides_something(&findings));
    let open = RwSignal::new(false);
    let unfold = move || {
        open.set(true);
        opened.update(|all| {
            all.insert(at);
        });
    };
    let row = NodeRef::<html::Li>::new();
    Effect::new(move |_| {
        if look.get() == Some(At::File(at)) {
            exact.set(true);
            unfold();
            // When its text is drawn.
            dom::after(60, move || {
                if let Some(row) = row.try_get_untracked().flatten() {
                    go_to_the_place(&row);
                }
            });
        }
    });
    let line = view! {
        <span class="proposed-file-name" translate="no">
            {name}
        </span>
        <Badge label=t(label) mood />
        {warned
            .then(|| {
                view! {
                    <span class="proposed-file-warning" class:serious=serious>
                        <Glyph icon=Icon::ShieldAlert />
                        <span class="only-read">{t("library.has_warnings")}</span>
                    </span>
                }
            })}
        <span class="proposed-file-size">{size(bytes)}</span>
    };
    // In sight also when it is folded: what comes out is not only what is read here.
    let since = changed_since.then(|| view! { <p class="proposed-file-body">{t(joined)}</p> });
    let text = after.or(before).and_then(|FileText { text, .. }| text);
    let Some(text) = text else {
        return view! {
            <li class="proposed-file" tabindex="-1" node_ref=row>
                <div class="proposed-file-line">
                    <Glyph icon=Icon::File />
                    {line}
                </div>
                <p class="proposed-file-body">{t("proposals.file_not_text")}</p>
                {since}
            </li>
        }
        .into_any();
    };
    let quotes: Vec<String> = findings.into_iter().filter_map(|f| f.excerpt).collect();
    // Once opened it stays drawn: folding it does not lose the place.
    let drawn = Memo::new(move |_| opened.with(|all| all.contains(&at)));
    let on_toggle = move |event: leptos::ev::Event| {
        let details = (event.target()).and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        if details.is_some_and(|d| d.has_attribute("open")) {
            unfold();
        } else {
            open.set(false);
        }
    };
    view! {
        <li class="proposed-file" tabindex="-1" node_ref=row>
            <details prop:open=move || open.get() on:toggle=on_toggle>
                <summary class="proposed-file-line" data-unfolds="">
                    <Glyph icon=Icon::ChevronRight />
                    {line}
                </summary>
                <div class="proposed-file-body">
                    {move || {
                        drawn
                            .get()
                            .then(|| {
                                let (text, quotes) = (text.clone(), quotes.clone());
                                let diff = compared.then(|| diff.clone());
                                view! { <Text diff text quotes is_deleted exact /> }
                            })
                    }}
                </div>
            </details>
            {since}
        </li>
    }
    .into_any()
}

#[component]
fn Text(
    /// `None`: there is not another one to compare it with.
    #[prop(optional_no_strip)]
    diff: Option<Vec<DiffLine>>,
    text: String,
    quotes: Vec<String>,
    is_deleted: bool,
    exact: RwSignal<bool>,
) -> impl IntoView {
    let too_long = diff.as_ref().is_some_and(|d| !can_compare(d));
    let compared = diff.is_some() && !too_long;
    let lines = seen_letters(diff.unwrap_or_default());
    view! {
        {is_deleted.then(|| view! { <p>{t("proposals.deleted_file")}</p> })}
        {too_long.then(|| view! { <p class="muted">{t("proposals.too_long")}</p> })}
        {compared
            .then(|| {
                view! {
                    <Segmented
                        label=t("proposals.view")
                        value=exact
                        options=vec![
                            Segment::text(false, t("proposals.view_diff")),
                            Segment::text(true, t("proposals.view_exact")),
                        ]
                        on_change=move |to| exact.set(to)
                    />
                }
            })}
        {move || {
            if compared && !exact.get() {
                return view! { <Diff lines=lines.clone() of_a_file=true /> }.into_any();
            }
            if text.trim().is_empty() {
                return view! { <p class="muted">{t("item.file_empty")}</p> }.into_any();
            }
            let pieces = pieces(&text, &quotes);
            view! {
                {say_the_marks(pieces.iter())}
                <div class="exact">
                    <p class="exact-text">{pieces.into_iter().map(draw).collect_view()}</p>
                </div>
            }
                .into_any()
        }}
    }
}

#[cfg(test)]
pub(super) mod tests {
    use library_core::checks::support_file;
    use library_core::{ItemText, Lang, Meta};

    use super::super::one::tests::detail;
    use super::*;

    /// A new file, with what the checks say of it.
    pub fn file(name: &str, text: &str) -> ProposedFile {
        let skill = ItemText {
            lang: Lang::En,
            meta: Meta::new(ItemKind::Skill, "Skill"),
            body: String::new(),
        };
        ProposedFile {
            path: ItemPath {
                kind: ItemKind::Skill,
                slug: "a".into(),
            },
            title: "Skill".into(),
            file: name.into(),
            before: None,
            after: Some(FileText {
                text: Some(text.into()),
                size: text.len() as u32,
            }),
            diff: vec![],
            findings: support_file(&skill, name, Some(text)),
            changed_since: false,
        }
    }

    #[test]
    fn each_skill_keeps_its_files_together() {
        let other = |name: &str| {
            let mut other = file(name, "");
            other.path.slug = "b".into();
            other
        };
        let all = by_skill(vec![file("1.md", ""), file("2.md", ""), other("1.md")]);
        let places: Vec<(&str, Vec<usize>)> = all
            .iter()
            .map(|(path, files)| (path.slug.as_str(), files.iter().map(|f| f.0).collect()))
            .collect();
        assert_eq!(places, [("a", vec![0, 1]), ("b", vec![2])]);
    }

    #[test]
    fn the_ones_to_read_are_known_and_the_ones_that_go_away_do_not_matter() {
        let gone = ProposedFile {
            before: file("gone.md", "").after,
            after: None,
            ..file("gone.md", "")
        };
        let mut detail = detail(vec![]);
        detail.files = vec![file("1.md", ""), gone, file("2.md", "")];
        let said = |detail: &ProposalDetail| -> Vec<(usize, String)> { to_read(detail) };
        assert_eq!(said(&detail), [(0, "1.md".into()), (2, "2.md".into())]);
        // The same name in two skills would be the same file for whoever reads it.
        detail.files[2].path.slug = "b".into();
        detail.files[2].title = "Other".into();
        let names = ["Skill · 1.md", "Other · 2.md"].map(String::from);
        assert_eq!(
            said(&detail).into_iter().map(|f| f.1).collect::<Vec<_>>(),
            names
        );
    }

    #[test]
    fn the_size_is_never_nothing() {
        assert_eq!(size(1), "1\u{a0}KB");
        assert_eq!(size(12_400), "13\u{a0}KB");
    }
}
