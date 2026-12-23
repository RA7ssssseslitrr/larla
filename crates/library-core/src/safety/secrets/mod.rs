//! Secret keys, with the exact shape of each provider, as gitleaks and the push protection of GitHub do.
//!
//! There is one door, [`matches`]: it also finds the keys written in another way ([`views`]) and says where they are in
//! the text as it was given. So what finds one, what covers it and what stops it from leaving always agree.

mod cut;
mod examples;
mod in_file;
mod rules;
#[cfg(test)]
mod tests;
mod views;

use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;
use sha2::{Digest, Sha256};

use super::{Taken, entropy, matcher, pattern};
pub(crate) use examples::{looks_like_example, looks_like_example_from};
pub use in_file::{FileSecret, find_in_file};
use rules::RULES;
use views::View;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Secret {
    /// `Anthropic API key`, `GitHub token`…
    pub provider: &'static str,
    /// Covered: only the start can be seen.
    pub covered: String,
    /// Byte where it starts.
    pub at: usize,
    /// Identifies this exact key without giving it away, to allow it on purpose: the first 16 digits of its SHA-256. It
    /// is the same in all the ways of writing the key.
    pub id: String,
}

/// The secret keys of a text, in order and without those that are clearly an example.
pub fn find(text: &str) -> Vec<Secret> {
    matches(text)
        .into_iter()
        .map(|m| Secret {
            provider: m.provider,
            id: id_of(&m.key),
            at: m.whole.start,
            covered: m.covered,
        })
        .collect()
}

/// The text with every secret key covered, to show a piece of it in a report or to hand it to somebody else.
pub fn covered_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for m in matches(text) {
        out.push_str(&text[from..m.whole.start]);
        out.push_str(&m.covered);
        from = m.whole.end;
    }
    out.push_str(&text[from..]);
    out
}

/// Where the secret keys are.
pub(crate) fn ranges(text: &str) -> Vec<Range<usize>> {
    matches(text).into_iter().map(|m| m.whole).collect()
}

fn id_of(key: &str) -> String {
    Sha256::digest(key.as_bytes())
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The start of a key and nothing else: a report never repeats a key.
fn cover(key: &str) -> String {
    let shown = if key.chars().count() <= 10 { 2 } else { 8 };
    key.chars().take(shown).chain(['…']).collect()
}

struct Match {
    provider: &'static str,
    /// The place of its rule. When two find the same thing, the first one counts.
    rank: usize,
    /// What is covered and counted once: the key with the words that give it away.
    whole: Range<usize>,
    covered: String,
    /// As its owner would copy it, without the escapes of the text around it.
    key: String,
}

/// The keys of a text, in order. They never overlap.
fn matches(text: &str) -> Vec<Match> {
    // JSON inside JSON inside an address: nobody writes it deeper by accident.
    const DEEPEST: usize = 3;
    let mut found = search(text);
    let mut views: Vec<View> = Vec::new();
    while views.len() < DEEPEST {
        let Some(view) = View::decoded(last(text, &views)) else {
            break;
        };
        let more = search(&view.text);
        views.push(view);
        found = merge(found, back(more, &views), true);
    }
    if let Some(view) = View::joined(last(text, &views)) {
        let more = search(&view.text);
        views.push(view);
        found = merge(found, back(more, &views), false);
    }
    found
}

fn last<'a>(text: &'a str, views: &'a [View]) -> &'a str {
    views.last().map_or(text, |v| v.text.as_str())
}

/// From places in the last view to places in the text.
fn back(mut found: Vec<Match>, views: &[View]) -> Vec<Match> {
    for m in &mut found {
        m.whole = views
            .iter()
            .rev()
            .fold(m.whole.clone(), |place, view| view.original(place));
    }
    found
}

/// Adds what a view found. Of two that are the same key, the view has it as it really is, if it `knows_better`.
fn merge(found: Vec<Match>, more: Vec<Match>, knows_better: bool) -> Vec<Match> {
    if more.is_empty() {
        return found;
    }
    let mut old: Vec<Option<Match>> = found.into_iter().map(Some).collect();
    let mut added: Vec<Match> = Vec::new();
    let mut first = 0;
    for mut new in more {
        // Both lists are in order: those that end before this one were already looked at.
        while old
            .get(first)
            .is_some_and(|m| m.as_ref().is_none_or(|m| m.whole.end <= new.whole.start))
        {
            first += 1;
        }
        let same = old[first..]
            .iter()
            .take_while(|m| m.as_ref().is_none_or(|m| m.whole.start < new.whole.end))
            .count();
        let same = &mut old[first..first + same];
        let better = |m: &Match| {
            knows_better
                && (new.rank < m.rank || (new.rank == m.rank && new.whole.start <= m.whole.start))
        };
        if same.iter().flatten().all(better) {
            for m in same.iter_mut().filter_map(Option::take) {
                // What the text shows of the key is covered whole, also what the view does not count as part of it.
                new.whole.end = new.whole.end.max(m.whole.end);
            }
            // What was one key here can be two in the view: each one keeps its side.
            if let Some(before) = added.last_mut().filter(|m| m.whole.end > new.whole.start) {
                new.whole.end = new.whole.end.max(before.whole.end);
                before.whole.end = new.whole.start;
            }
            added.push(new);
        }
    }
    let mut all: Vec<Match> = old.into_iter().flatten().chain(added).collect();
    all.sort_by_key(|m| m.whole.start);
    all
}

/// The keys written as they are.
fn search(text: &str) -> Vec<Match> {
    let mut found = Vec::new();
    let mut taken = Taken::default();
    for block in private_keys(text).into_iter().chain(putty_keys(text)) {
        if !taken.is_free(&block) {
            continue;
        }
        taken.take(block.clone());
        found.push(Match {
            provider: "private key",
            rank: 0,
            covered: cover(&text[block.clone()]),
            // Each format cuts and indents its lines in its own way.
            key: TAG
                .replace_all(&text[block.clone()], "\n")
                .split_whitespace()
                .collect(),
            whole: block,
        });
    }
    for (i, rule) in RULES.iter().enumerate() {
        for m in rule.re.find_iter(text) {
            // The low line that may go before is not part of the key.
            let start = m.start() + usize::from(m.as_str().starts_with('_'));
            let (whole, key) = match rule.re.captures_len() {
                1 => (start..m.end(), start..m.end()),
                _ => match rule.re.captures_at(text, m.start()).and_then(|c| c.get(1)) {
                    Some(k) => (start..k.end(), k.range()),
                    None => continue,
                },
            };
            // The dot of the end of the sentence, or the bracket around it, are not part of the key.
            let spare = key.len()
                - text[key.clone()]
                    .trim_end_matches(['.', ',', ';', ')', ']', '}', '>', '`', '»'])
                    .len();
            let (whole, key) = (whole.start..whole.end - spare, key.start..key.end - spare);
            if taken.is_free(&whole) && !(rule.is_example)(&text[key.clone()]) {
                taken.take(whole.clone());
                found.push(Match {
                    provider: rule.provider,
                    rank: i + 1,
                    covered: cover(&text[whole.clone()]),
                    key: text[key].to_owned(),
                    whole,
                });
            }
        }
    }
    found.sort_by_key(|m| m.whole.start);
    found
}

/// The blocks between `-----BEGIN … PRIVATE KEY-----` and its end, also with `\n` written as two letters, as in JSON.
/// The heading alone is not a key: a guide about security names it.
fn private_keys(text: &str) -> Vec<Range<usize>> {
    static EDGES: LazyLock<Regex> = LazyLock::new(|| {
        // A form of the web writes `+` for each space.
        pattern(r"-----(BEGIN|END)[ +](?:[A-Z0-9]{1,12}[ +]){0,2}PRIVATE[ +]KEY(?:[ +]BLOCK)?-----")
    });
    let edges: Vec<_> = EDGES
        .captures_iter(text)
        .filter_map(|c| Some((c.get(0)?.range(), c.get(1)?.as_str() == "BEGIN")))
        .collect();
    let mut blocks = Vec::new();
    for (i, (begin, is_begin)) in edges.iter().enumerate() {
        if !is_begin {
            continue;
        }
        let next = edges.get(i + 1);
        let limit = next.map_or(text.len(), |(n, _)| n.start);
        let body = &text[begin.end..limit.min(matcher::floor(text, begin.end + MAX_BLOCK))];
        let Some(body_end) = key_material(body) else {
            continue;
        };
        let end = match next {
            Some((n, false)) => n.end,
            _ => begin.end + body_end,
        };
        blocks.push(begin.start..end);
    }
    blocks
}

/// The files of PuTTY, the usual way to have such a key in Windows: the secret part goes after `Private-Lines:`.
fn putty_keys(text: &str) -> Vec<Range<usize>> {
    static PARTS: LazyLock<Regex> = LazyLock::new(|| {
        pattern(r"PuTTY-User-Key-File-[0-9]{1,2}:|(Private-Lines:)|Private-MAC:[ \t]*[0-9a-fA-F]*")
    });
    let parts: Vec<_> = PARTS
        .captures_iter(text)
        .filter_map(|c| Some((c.get(0)?.range(), c.get(1).is_some())))
        .collect();
    let mut blocks = Vec::new();
    for (i, (private, _)) in parts
        .iter()
        .enumerate()
        .filter(|(_, (_, private))| *private)
    {
        let next = parts.get(i + 1);
        let limit = next.map_or(text.len(), |(n, _)| n.start);
        let body = &text[private.end..limit.min(matcher::floor(text, private.end + MAX_BLOCK))];
        let Some(body_end) = key_material(body) else {
            continue;
        };
        let start = match i.checked_sub(1).and_then(|i| parts.get(i)) {
            Some((head, false)) if text[head.clone()].starts_with("PuTTY") => head.start,
            _ => private.start,
        };
        let end = match next {
            Some((mac, false)) if text[mac.clone()].starts_with("Private-MAC") => mac.end,
            _ => private.end + body_end,
        };
        blocks.push(start..end);
    }
    blocks
}

/// Longer than any real key.
const MAX_BLOCK: usize = 32 * 1024;

/// What ends or paints a line in a page, or in a cell of a table. `<your key>` is not one of these.
static TAG: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"(?i)</?(?:w?br|p|div|span|td|th|tr|li|pre|code|samp|kbd|tt|textarea|font|b|i|u|em|strong)(?:[ \t][^<>\n]{0,300})?/?>",
    )
});

/// Where the last line of the key ends, if there is one and it is not an example.
fn key_material(body: &str) -> Option<usize> {
    static RUN: LazyLock<Regex> = LazyLock::new(|| pattern(r"[A-Za-z0-9+/]{16,}={0,2}"));
    let mut end = None;
    let mut most: f64 = 0.0;
    for run in RUN.find_iter(body) {
        let after = &body[run.end()..];
        let is_cut = ["…", "...", "***", "<"]
            .iter()
            .any(|cut| after.starts_with(cut));
        if is_cut && TAG.find(after).is_none_or(|tag| tag.start() > 0) {
            return None;
        }
        most = most.max(entropy(run.as_str()));
        end = Some(run.end());
    }
    end.filter(|_| most >= 3.0)
}
