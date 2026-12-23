use app_shared::{DiffKind, DiffLine, DiffPiece};
use leptos::html;
use leptos::prelude::*;
use library_core::PermissionId;
use wasm_bindgen::JsCast;

use crate::dom;
use crate::i18n::{self, t, tn};
use crate::ui::{Button, Tone};

/// Equal lines that stay in sight on each side of a change.
const AROUND: usize = 3;

/// Two texts compared: what is gone in one colour and what is new in another, also said with a sign and with words for
/// whoever does not see the colours. Long stretches without changes are folded.
#[component]
pub fn Diff(
    lines: Vec<DiffLine>,
    /// What the red lines are («Only in the version of that day»). With both names, a line over the text explains it.
    #[prop(optional, into)]
    before: Option<String>,
    /// What the green ones are.
    #[prop(optional, into)]
    after: Option<String>,
    /// What a screen reader says of a removed and of an added line, when they are the texts of two people and not a
    /// before and an after.
    #[prop(optional)]
    said: Option<(String, String)>,
    /// They are the lines of a file, not of an item: all of them are said as they are.
    #[prop(optional)]
    of_a_file: bool,
) -> impl IntoView {
    let mut lines = lines;
    if !of_a_file {
        say_permissions(&mut lines);
    }
    if lines.iter().all(|l| l.kind == DiffKind::Same) {
        return view! { <p class="muted">{t("common.diff_same")}</p> }.into_any();
    }
    let said = said.unwrap_or_else(|| (t("common.diff_removed"), t("common.diff_added")));
    let blocks = fold(lines)
        .into_iter()
        .map(|block| match block {
            Block::Seen(lines) => lines
                .into_iter()
                .map(|l| view! { <Line line=l said=said.clone() /> })
                .collect_view()
                .into_any(),
            Block::Folded(lines) => view! { <Folded lines said=said.clone() /> }.into_any(),
        })
        .collect_view();
    let names = before.zip(after).map(|(before, after)| {
        view! {
            <ul class="diff-names">
                <li class="diff-removed">
                    <span class="diff-sign" aria-hidden="true">"−"</span>
                    {before}
                </li>
                <li class="diff-added">
                    <span class="diff-sign" aria-hidden="true">"+"</span>
                    {after}
                </li>
            </ul>
        }
    });
    view! {
        {names}
        <div class="diff">{blocks}</div>
    }
    .into_any()
}

#[component]
fn Folded(lines: Vec<DiffLine>, said: (String, String)) -> impl IntoView {
    let open = RwSignal::new(false);
    let count = lines.len() as u32;
    let node = NodeRef::<html::Div>::new();
    let unfold = move || {
        let Some(button) = node.get_untracked() else {
            return;
        };
        let (diff, line) = (button.parent_element(), button.previous_element_sibling());
        open.set(true);
        // The keyboard goes on in the first line that was folded.
        dom::next_frame(move || {
            let first = match line {
                Some(line) => line.next_element_sibling(),
                None => diff.and_then(|d| d.first_element_child()),
            };
            dom::go_on(first.and_then(|e| e.dyn_into().ok()).as_ref());
        });
    };
    move || {
        if open.get() {
            lines
                .clone()
                .into_iter()
                .map(|l| view! { <Line line=l said=said.clone() /> })
                .collect_view()
                .into_any()
        } else {
            view! {
                <div class="diff-folded" node_ref=node>
                    <Button tone=Tone::Quiet on_press=unfold>
                        {tn("common.diff_folded", count)}
                    </Button>
                </div>
            }
            .into_any()
        }
    }
}

#[component]
fn Line(line: DiffLine, said: (String, String)) -> impl IntoView {
    let (class, sign, said) = match line.kind {
        DiffKind::Same => ("diff-line", "", None),
        DiffKind::Added => ("diff-line diff-added", "+", Some(said.1)),
        DiffKind::Removed => ("diff-line diff-removed", "−", Some(said.0)),
    };
    view! {
        <div class=class>
            <span class="diff-sign" aria-hidden="true">{sign}</span>
            <span class="diff-text">
                {said.map(|said| view! { <span class="only-read">{said} " "</span> })}
                {line
                    .pieces
                    .into_iter()
                    .map(|p| if p.changed { view! { <mark>{p.text}</mark> }.into_any() } else { p.text.into_any() })
                    .collect_view()}
            </span>
        </div>
    }
}

/// The program compares what an item can do with the names of its format (`internet: …`). Here they are called as
/// everywhere else. They go after the title and before the first empty line: from there on, the text is of its author.
fn say_permissions(lines: &mut [DiffLine]) {
    let text =
        |line: &DiffLine| -> String { line.pieces.iter().map(|p| p.text.as_str()).collect() };
    let (mut old_title, mut new_title) = (true, true);
    for line in lines {
        let is_title = match line.kind {
            DiffKind::Same => old_title || new_title,
            DiffKind::Removed => old_title,
            DiffKind::Added => new_title,
        };
        old_title &= line.kind == DiffKind::Added;
        new_title &= line.kind == DiffKind::Removed;
        if is_title {
            continue;
        }
        let said = text(line);
        if said.is_empty() {
            return;
        }
        let known = PermissionId::ALL.iter().find_map(|id| {
            let after = said.strip_prefix(id.as_str())?;
            after
                .starts_with(": ")
                .then_some((*id, after.trim() == ":"))
        });
        if let Some((id, alone)) = known {
            rename(line, id, alone);
        }
    }
}

/// Changes the name at the start of a line. `alone`: it says nothing else about it.
fn rename(line: &mut DiffLine, id: PermissionId, alone: bool) {
    let mut left = id.as_str().len();
    let mut changed = false;
    for piece in &mut line.pieces {
        if left == 0 {
            break;
        }
        let taken = left.min(piece.text.len());
        changed |= piece.changed;
        piece.text = piece.text.get(taken..).unwrap_or_default().to_owned();
        left -= taken;
    }
    line.pieces.retain(|p| !alone && !p.text.is_empty());
    let text = i18n::permission(id);
    line.pieces.insert(0, DiffPiece { text, changed });
}

#[derive(Debug, PartialEq)]
enum Block {
    Seen(Vec<DiffLine>),
    Folded(Vec<DiffLine>),
}

fn fold(lines: Vec<DiffLine>) -> Vec<Block> {
    let changes: Vec<usize> = (0..lines.len())
        .filter(|i| lines[*i].kind != DiffKind::Same)
        .collect();
    let near = |i: usize| {
        let next = changes.partition_point(|c| *c < i);
        let after = changes.get(next).is_some_and(|c| c - i <= AROUND);
        let before = next
            .checked_sub(1)
            .is_some_and(|n| i - changes[n] <= AROUND);
        after || before
    };
    let seen: Vec<bool> = (0..lines.len()).map(near).collect();
    let mut blocks: Vec<Block> = Vec::new();
    let mut rest = lines.into_iter();
    for run in seen.chunk_by(|a, b| a == b) {
        let part: Vec<DiffLine> = rest.by_ref().take(run.len()).collect();
        // Folding one or two lines takes as much room as showing them.
        if run[0] || part.len() < 3 {
            match blocks.last_mut() {
                Some(Block::Seen(before)) => before.extend(part),
                _ => blocks.push(Block::Seen(part)),
            }
        } else {
            blocks.push(Block::Folded(part));
        }
    }
    blocks
}

#[cfg(test)]
mod tests {
    use library_core::diff::compare;

    use super::*;

    #[test]
    fn permissions_are_called_as_everywhere_else() {
        i18n::use_lang(library_core::Lang::Es);
        let read = |lines: &[DiffLine]| -> Vec<String> {
            let text = |l: &DiffLine| l.pieces.iter().map(|p| p.text.as_str()).collect();
            lines.iter().map(text).collect()
        };
        let before = "internet: a guide\nWhat for\nread_files: Read the file \n\ninternet: b";
        let after = "Other\nWhat for\nread_files: Read them \nrun_programs:  \n\ninternet: b";
        let mut lines = compare(before, after);
        say_permissions(&mut lines);
        let said = read(&lines);
        assert!(
            said.contains(&"Lee tus archivos: Read the file ".to_owned()),
            "{said:?}"
        );
        assert!(said.contains(&"Lee tus archivos: Read them ".to_owned()));
        assert!(said.contains(&"Ejecuta programas en tu ordenador".to_owned()));
        // The title and the text are of its author.
        assert!(said.contains(&"internet: a guide".to_owned()));
        assert_eq!(said.last().map(String::as_str), Some("internet: b"));
    }

    #[test]
    fn long_equal_stretches_are_folded_and_nothing_is_lost() {
        let before: String = (0..30).map(|i| format!("line {i}\n")).collect();
        let after = before
            .replace("line 10\n", "line ten\n")
            .replace("line 17\n", "");
        let lines = compare(&before, &after);
        let blocks = fold(lines.clone());
        let sizes: Vec<(bool, usize)> = blocks
            .iter()
            .map(|b| match b {
                Block::Seen(l) => (true, l.len()),
                Block::Folded(l) => (false, l.len()),
            })
            .collect();
        // Between the two changes there are six equal lines: three belong to each.
        assert_eq!(sizes, [(false, 7), (true, 15), (false, 9)]);
        let all: Vec<DiffLine> = blocks
            .into_iter()
            .flat_map(|b| match b {
                Block::Seen(l) | Block::Folded(l) => l,
            })
            .collect();
        assert_eq!(all, lines);
    }
}
