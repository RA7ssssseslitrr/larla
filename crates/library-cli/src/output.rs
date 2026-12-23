//! Showing a report. Titles, names of files and pieces of text were written by strangers: whatever they say, they must
//! not move the cursor of a terminal, give an order to GitHub Actions or draw something in a page.

use std::fmt::Write;

use library_core::safety::hidden;
use serde::Serialize;

use crate::check::{Level, Notice, Report};
use crate::sentences::sentence;

/// The longest piece of somebody else's text in a line.
const MAX_SHOWN: usize = 200;
/// What fits in a page that somebody is going to read.
const MAX_LISTED: usize = 100;

/// One line where every letter can be seen.
pub fn visible(text: &str) -> String {
    let mut out = String::new();
    for piece in hidden::reveal(text) {
        match piece.hidden {
            Some(code) => out.push_str(&format!("⟦{code}⟧")),
            None => out.extend(
                piece
                    .text
                    .chars()
                    .map(|c| if c.is_control() { ' ' } else { c }),
            ),
        }
    }
    let mut shown: String = out.chars().take(MAX_SHOWN).collect();
    if out.chars().nth(MAX_SHOWN).is_some() {
        shown.push('…');
    }
    // GitHub Actions obeys an old kind of order wherever it is in a line.
    shown.replace("##[", "## [")
}

/// A value inside a sentence: between quotes, unless it is a number or one of our own words.
fn quoted(value: &str) -> String {
    if is_plain(value) {
        value.to_owned()
    } else {
        format!("“{}”", visible(value))
    }
}

fn is_plain(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 40
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn say(notice: &Notice, value: fn(&str) -> String) -> String {
    let values: Vec<String> = notice.values.iter().map(|v| value(v)).collect();
    let mut said = sentence(&notice.code, &values);
    // The first one can be harmless and hide the rest.
    if notice.more > 0 {
        let _ = write!(said, " And {} more like it below.", notice.more);
    }
    said
}

fn word(level: Level) -> &'static str {
    match level {
        Level::Error => "error",
        Level::Warning => "warning",
        Level::Note => "note",
    }
}

fn reasons(codes: &[&str]) -> String {
    codes
        .iter()
        .map(|c| sentence(c, &[]))
        .collect::<Vec<_>>()
        .join("; ")
}

fn amount(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The last line: only numbers.
fn totals(report: &Report, community: bool) -> String {
    let mut line = format!(
        "{}, {}. {} to fix, {} to look at, {}.",
        amount(report.item_count, "item", "items"),
        amount(report.text_count, "text", "texts"),
        report.count(Level::Error),
        report.count(Level::Warning),
        amount(report.count(Level::Note), "note", "notes"),
    );
    if community {
        let _ = write!(
            line,
            " Ready to hand out: {} of {} checked.",
            report.ready(),
            report.items.len()
        );
    }
    line
}

/// For a person in a terminal. Every line starts with a word of ours.
pub fn text(report: &Report, community: bool) -> String {
    let mut out = String::new();
    for n in &report.notices {
        let line = n.line.map(|l| format!(":{l}")).unwrap_or_default();
        let _ = write!(
            out,
            "{:<8} {}{line}  {} [{}]",
            word(n.level),
            visible(&n.file),
            say(n, quoted),
            n.code
        );
        if let Some(excerpt) = &n.excerpt {
            let _ = write!(out, "  > {}", visible(excerpt));
        }
        out.push('\n');
    }
    for i in report.items.iter().filter(|i| !i.not_ready.is_empty()) {
        let _ = writeln!(
            out,
            "{:<8} {}  Not ready to hand out: {}.",
            "waiting",
            i.path,
            reasons(&i.not_ready)
        );
    }
    let _ = writeln!(out, "total    {}", totals(report, community));
    out
}

/// For another program.
pub fn json(report: &Report, community: bool) -> Result<String, serde_json::Error> {
    #[derive(Serialize)]
    struct Said<'a> {
        #[serde(flatten)]
        notice: &'a Notice,
        message: String,
    }
    #[derive(Serialize)]
    struct Whole<'a> {
        rules: &'static str,
        errors: usize,
        warnings: usize,
        notes: usize,
        library: &'a Option<String>,
        item_count: usize,
        text_count: usize,
        #[serde(skip_serializing_if = "Option::is_none")]
        ready_count: Option<usize>,
        notices: Vec<Said<'a>>,
        items: &'a [crate::check::ItemReport],
    }
    let whole = Whole {
        rules: if community { "community" } else { "basic" },
        errors: report.count(Level::Error),
        warnings: report.count(Level::Warning),
        notes: report.count(Level::Note),
        library: &report.library,
        item_count: report.item_count,
        text_count: report.text_count,
        ready_count: community.then(|| report.ready()),
        notices: report
            .notices
            .iter()
            .map(|n| Said {
                notice: n,
                message: say(n, quoted),
            })
            .collect(),
        items: &report.items,
    };
    let mut out = plain_json(&serde_json::to_string_pretty(&whole)?);
    out.push('\n');
    Ok(out)
}

/// The same data, without letters that a terminal or a log would obey.
fn plain_json(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    for line in json.split_inclusive('\n') {
        for piece in hidden::reveal(line) {
            if piece.hidden.is_some() {
                for unit in piece.text.encode_utf16() {
                    let _ = write!(out, "\\u{unit:04x}");
                }
            } else {
                out.push_str(piece.text);
            }
        }
    }
    // Outside of a text there is never a `#`.
    out.replace("##[", "##\\u005b")
}

/// For GitHub Actions: a note beside each line of the proposal.
/// https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-commands
pub fn github(report: &Report, community: bool, folder: &str) -> String {
    let mut out = String::new();
    for n in &report.notices {
        let level = if n.level == Level::Note {
            "notice"
        } else {
            word(n.level)
        };
        let _ = write!(
            out,
            "::{level} file={}",
            property(&format!("{folder}{}", n.file))
        );
        if let Some(line) = n.line {
            let _ = write!(out, ",line={line}");
        }
        let _ = write!(
            out,
            ",title={}::{}",
            property(&n.code),
            data(&say(n, quoted))
        );
        if let Some(excerpt) = &n.excerpt {
            let _ = write!(out, "{}", data(&format!("\n> {}", visible(excerpt))));
        }
        out.push('\n');
    }
    let _ = writeln!(out, "{}", totals(report, community));
    out
}

/// The three signs that would end the message, as the tools of GitHub write them.
fn data(text: &str) -> String {
    text.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

fn property(text: &str) -> String {
    data(&visible(text)).replace(':', "%3A").replace(',', "%2C")
}

/// A page in Markdown for the person who proposed the change. Everything from the files goes as code, where nothing
/// else means anything.
pub fn summary(report: &Report, community: bool) -> String {
    let (errors, warnings) = (report.count(Level::Error), report.count(Level::Warning));
    let mut out = String::from("## Check of the library\n\n");
    out.push_str(&match (errors, warnings) {
        (0, 0) => "**There is nothing to fix.**\n".to_owned(),
        (0, _) => "**There is nothing to fix.** A person has to look at some things before accepting it.\n".to_owned(),
        (n, _) => format!("**There {} to fix.** Change the files and the check starts again by itself.\n", if n == 1 { "is 1 thing".into() } else { format!("are {n} things") }),
    });
    for (level, title) in [
        (Level::Error, "To fix"),
        (Level::Warning, "To look at"),
        (Level::Note, "Advice"),
    ] {
        let notices: Vec<&Notice> = report.notices.iter().filter(|n| n.level == level).collect();
        if notices.is_empty() {
            continue;
        }
        let _ = writeln!(out, "\n### {title}\n");
        for n in notices.iter().take(MAX_LISTED) {
            let line = n.line.map(|l| format!(", line {l}")).unwrap_or_default();
            let _ = write!(out, "- {}{line}: {}", code(&n.file), say(n, coded));
            if let Some(excerpt) = &n.excerpt {
                let _ = write!(out, " {}", code(excerpt));
            }
            out.push('\n');
        }
        more(&mut out, notices.len());
    }
    if community && !report.items.is_empty() {
        out.push_str("\n### Items\n\n");
        for i in report.items.iter().take(MAX_LISTED) {
            let state = if i.not_ready.is_empty() {
                "ready to hand out".to_owned()
            } else {
                format!("waiting: {}", reasons(&i.not_ready))
            };
            let title = if i.title.trim().is_empty() {
                String::new()
            } else {
                format!(" {}", code(&i.title))
            };
            let _ = writeln!(out, "- {}{title}: {state}.", code(&i.path));
        }
        more(&mut out, report.items.len());
        out.push_str("\nWaiting for a score or a review is normal in something new: the people who look after the library do that.\n");
    }
    out.push_str("\nThese checks are automatic and do not find everything. A person reads each proposal before accepting it.\n");
    out
}

fn more(out: &mut String, all: usize) {
    if all > MAX_LISTED {
        let _ = writeln!(
            out,
            "- And {} more: the log of the check has them all.",
            all - MAX_LISTED
        );
    }
}

fn coded(value: &str) -> String {
    if is_plain(value) {
        value.to_owned()
    } else {
        code(value)
    }
}

/// A piece of code of Markdown that its content cannot close.
fn code(text: &str) -> String {
    let text = visible(text);
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest + 1);
    // With a blank at each side, one that starts or ends with ` is also read well.
    format!("{fence} {text} {fence}")
}
