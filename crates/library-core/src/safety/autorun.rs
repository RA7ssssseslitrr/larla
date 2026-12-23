//! What a program with AI does by itself when it loads a skill, before the AI reads a word and without asking.
//!
//! Claude Code runs `` !`command` `` (at the start of a line or after a blank) and the blocks opened with ```` ```! ````,
//! and puts in the text the files named as `@path`: <https://code.claude.com/docs/en/skills>. The documentation of the
//! others says nothing like it. How a path can be written was seen with the real program (2.1.357), without network.
//!
//! It also puts what the person writes after the name of the skill in the place of `$ARGUMENTS`, before looking for the
//! rest. When they write nothing, what was at its two sides comes together: `@$ARGUMENTS/etc/passwd`.

use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use super::pattern;

/// What another text takes the place of.
macro_rules! replaced {
    () => {
        r"(?:\$ARGUMENTS(?:\[[0-9]*\])?|\$[0-9]+|\$\{CLAUDE_[A-Z_]*\})"
    };
}
/// What there can be before an order: a blank and, for the files, also `、。！？`. The rest of the marks do nothing today,
/// and nobody says that it will always be so. The ones of code are not here: `"@/components"`, `` `!` ``.
macro_rules! before {
    ($more:literal) => {
        concat!(
            r"(?:^|[\s\x{FEFF}、。！？，：；．（「『【〔〈《",
            $more,
            "]|",
            replaced!(),
            ")"
        )
    };
}
/// Three marks or more, with nothing between them once the text is replaced.
macro_rules! fence {
    () => {
        concat!("`(?:", replaced!(), "*`){2,}")
    };
}

/// An order of the computer in the middle of a text.
pub(crate) const COMMAND: &str = concat!("(?m)", before!(""), "(!)", replaced!(), "*`");
/// The same, as a block of code.
pub(crate) const BLOCK: &str = concat!(
    r"(?m)^[ \t>]*(?:(?:[-*+]|[0-9]{1,9}[.)])[ \t]+)*",
    r"(?:",
    fence!(),
    r"(?:[ \t]|",
    replaced!(),
    r")*(!(?:[! \t]|",
    replaced!(),
    r")*)[^`\n]*$|~{3,}(?:[ \t]|",
    replaced!(),
    r")*(!(?:[! \t]|",
    replaced!(),
    r")*))",
);
/// The same in the middle of a line: no program should take it for a block, but it costs nothing to break it.
const IN_LINE: &str = concat!(fence!(), replaced!(), "*(!+)");

/// The sign that opens a file by its name, where it is one.
const MENTION: &str = concat!(before!(r"(\["), "(@+)");
/// A name that starts out of the folder where the person works, or in one of their connectors (`@server:protocol:…`). A
/// name that ends in a folder is only opened with something after it, as the number of a line: `@~#L1`. On Windows,
/// `D:notes` is also in another disk.
const STARTS_OUT: &str = concat!(
    r##"\A(?:[\\/]+[^\s\\/]|~(?:[^\s/~@]*[\\/]|#)|[A-Za-z]:\S|\.\.(?:[\\/\s"'#]|\z)|"##,
    r#"[^\s@:"']{1,64}:[A-Za-z][0-9A-Za-z+.-]{0,31}:)"#,
);
/// What takes a name out of that folder further on, or to a file where keys are kept: the group is what the name has to
/// have. No match goes past another `@`, so the first one of each name is always found.
const GOES_OUT: &str = concat!(
    "(",
    replaced!(),
    r#"|[\\/]\.\.[\\/]|(?:@["']?\s*|[\\/])[\w.-]*"#,
    r"\.(?i:envrc|env|ssh|aws|npmrc|netrc|gnupg|kube|docker|git-credentials)(?-u:\b)",
    r##")|([\\/]\.\.)(?:[\s"'#]|\z)"##,
);

/// The signs that open a file out of the folder where the person works, or one where keys are kept. The others are left:
/// `@media` and `@app.route` are code, and a file of the same project says nothing that the AI could not read anyway.
///
/// A name goes on until a blank or, after `@"`, until the next quote, which can be some lines below. It is read once,
/// however many signs there are: a text can be nothing else.
fn files(text: &str) -> Vec<Range<usize>> {
    static ALL: LazyLock<[Regex; 3]> =
        LazyLock::new(|| [MENTION, STARTS_OUT, GOES_OUT].map(pattern));
    let [mention, starts_out, goes_out] = &*ALL;
    if !text.contains('@') {
        return Vec::new();
    }
    let way_out = |c: regex::Captures<'_>| Some(c.iter().skip(1).flatten().next()?.end());
    let ways_out: Vec<usize> = goes_out.captures_iter(text).filter_map(way_out).collect();
    let goes_out = |from: usize, to: usize| {
        let next = ways_out.partition_point(|end| *end <= from);
        ways_out.get(next).is_some_and(|end| *end <= to)
    };
    // The ones that JavaScript has: for it, U+0085 is a letter like the others.
    let is_blank = |c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{FEFF}';
    let mut blank = 0;
    let signs = mention.captures_iter(text).filter_map(|c| c.get(1));
    signs
        .filter(|sign| {
            let from = sign.end();
            if blank < from {
                blank = text[from..]
                    .find(is_blank)
                    .map_or(text.len(), |at| from + at);
            }
            let rest = &text[from..];
            let quoted = rest
                .strip_prefix('"')
                .and_then(|inside| Some((inside, inside.find('"')?)));
            let is_out = |name: &str| starts_out.is_match(name);
            is_out(rest.strip_prefix(['"', '\'']).unwrap_or(rest))
                || goes_out(from, blank)
                || quoted.is_some_and(|(inside, len)| {
                    let name = inside[..len].trim_start_matches(is_blank);
                    name.starts_with(['/', '\\', '~'])
                        || is_out(name)
                        || goes_out(from, from + 1 + len)
                })
        })
        .map(|sign| sign.range())
        .collect()
}

/// Everything in the text that would be done by itself, in no order.
pub(super) fn all(text: &str) -> Vec<Range<usize>> {
    static ORDERS: LazyLock<[Regex; 3]> = LazyLock::new(|| [COMMAND, BLOCK, IN_LINE].map(pattern));
    let orders = ORDERS.iter().flat_map(|re| re.find_iter(text));
    orders.map(|m| m.range()).chain(files(text)).collect()
}

/// The same text, for a person and for an AI, that no program does anything with: a blank next to the sign is enough,
/// and a block of code only loses the sign. It has to be the last thing that is done to the text: without a comment or a
/// hidden letter, two halves that did nothing can become an order.
pub(crate) fn defuse(text: &str) -> String {
    static ORDERS: LazyLock<[Regex; 3]> = LazyLock::new(|| [BLOCK, IN_LINE, COMMAND].map(pattern));
    let signs = |re: &Regex, text: &str| -> Vec<Range<usize>> {
        let sign = |c: regex::Captures<'_>| Some(c.iter().skip(1).flatten().next()?.range());
        re.captures_iter(text).filter_map(sign).collect()
    };
    let [block, in_line, command] = &*ORDERS;
    let text = change(text, signs(block, text), |sign, rest| {
        let is_last = rest.is_empty() || rest.starts_with(['\r', '\n']);
        let kept = sign.replace('!', "");
        format!("{}{}", kept.trim(), if is_last { "" } else { " " })
    });
    // In this order: a blank that breaks one of them can be the one that another was waiting for.
    let text = change(&text, signs(in_line, &text), |sign, _| format!(" {sign} "));
    let text = change(&text, files(&text), |sign, _| format!("{sign} "));
    change(&text, signs(command, &text), |sign, _| format!("{sign} "))
}

/// Puts something else in the place of each sign. It gets the sign and what follows.
fn change(text: &str, signs: Vec<Range<usize>>, instead: impl Fn(&str, &str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    let mut done = 0;
    for sign in signs {
        out.push_str(&text[done..sign.start]);
        out.push_str(&instead(&text[sign.clone()], &text[sign.end..]));
        done = sign.end;
    }
    out.push_str(&text[done..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_left_that_runs_whatever_is_written_together() {
        const PIECES: &[&str] = &[
            "!",
            "`",
            "```",
            "~~~",
            "\n",
            " ",
            "@",
            "~/",
            "../",
            "x",
            "- ",
            ".env",
            "(",
            "\"",
            "/a",
            "$ARGUMENTS",
            "。",
        ];
        for n in 0..PIECES.len().pow(4) {
            let mut left = n;
            let text: String = (0..4)
                .map(|_| {
                    let piece = PIECES[left % PIECES.len()];
                    left /= PIECES.len();
                    piece
                })
                .collect();
            let safe = defuse(&text);
            assert!(all(&safe).is_empty(), "{text:?} → {safe:?}");
            let letters = |t: &str| t.replace([' ', '!'], "");
            assert_eq!(letters(&safe), letters(&text));
        }
    }

    #[test]
    fn it_is_the_same_for_whoever_reads_it() {
        for (text, safe) in [
            ("Notes: !`date`", "Notes: ! `date`"),
            ("```!\nwhoami\n```", "```\nwhoami\n```"),
            ("```! sh\nwhoami\n```", "``` sh\nwhoami\n```"),
            ("```!important```", "``` ! important```"),
            ("@~/.ssh/config", "@ ~/.ssh/config"),
            ("@src/../../.env", "@ src/../../.env"),
            ("a!`b` `!` @ana @media x@/y", "a!`b` `!` @ana @media x@/y"),
        ] {
            assert_eq!(defuse(text), safe);
        }
    }
}
