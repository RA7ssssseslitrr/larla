//! What is between `<!--` and `-->`: a page does not show it, so an AI does not get it either.

use std::ops::Range;

use crate::text::possible_code_blocks;

/// The text without its comments.
pub(super) fn without(text: &str) -> String {
    outside(text, &places(text))
}

fn outside(text: &str, comments: &[Range<usize>]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for comment in comments {
        out.push_str(&text[at..comment.start]);
        at = comment.end;
    }
    out.push_str(&text[at..]);
    out
}

/// Where the comments are. Inside a block of code a comment is part of the example, and it does not count: without it the
/// AI would get half of a page that the prompt asks to fill in.
///
/// It is read once, from the start, and what comes first wins: a block that starts inside a comment is not a block (a
/// second comment could hide in it), and a comment that starts inside a block is not a comment. One that is never closed
/// hides the rest only when it starts a line, as in Markdown; in the middle of a line it can be seen, so it stays.
pub(crate) fn places(text: &str) -> Vec<Range<usize>> {
    let mut comments = Vec::new();
    let mut next = text.find("<!--");
    if next.is_none() {
        return comments;
    }
    let blocks = possible_code_blocks(text);
    let mut blocks = blocks.iter().peekable();
    let mut at = 0;
    loop {
        // The same comment serves until it is passed: looking for it again after every block would take forever.
        let start = match next.filter(|start| *start >= at) {
            Some(start) => start,
            None => match text[at..].find("<!--") {
                Some(found) => at + found,
                None => break,
            },
        };
        next = Some(start);
        while blocks.next_if(|block| block.start < at).is_some() {}
        if let Some(block) = blocks.next_if(|block: &&Range<usize>| block.start <= start) {
            at = block.end;
            continue;
        }
        let inside = start + "<!--".len();
        match text[inside..].find("-->") {
            Some(end) => {
                at = inside + end + "-->".len();
                comments.push(start..at);
            }
            None => {
                let before = outside(&text[..start], &comments);
                let line = before.rsplit('\n').next().unwrap_or_default();
                if line.trim().is_empty() {
                    comments.push(start..text.len());
                }
                break;
            }
        }
    }
    comments
}
