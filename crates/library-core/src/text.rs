//! The body of an item: what is copied, the help below it and the blanks to fill in.

use std::collections::HashSet;
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::Lang;
use crate::safety::{comments, pattern};

/// The longest name of a blank, in characters.
pub const MAX_BLANK: usize = 60;

/// A text with Unix line endings and without blank space around it: how every text is stored, compared and hashed.
pub fn tidy(text: &str) -> String {
    // The mark of the start of a file is not a blank for Rust, and some editors leave it in the middle of a paste.
    let text = text.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if text.contains('\r') {
        text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        text.to_owned()
    }
}

/// Every heading of the first two levels, and whether it starts a section that explains the text to the person: how to use
/// it (`use`), or how the result looks (`example`). «## Examples» alone is part of the prompt: it is what the AI has to
/// imitate.
static HEADING: LazyLock<Regex> = LazyLock::new(|| {
    let o = "(?:ó|o\u{301}?)";
    let end = r"(?:\P{L}|$)";
    let how_to_use = [
        format!("c{o}mo usarlo"),
        "how to use".into(),
        format!("como us(?:ar|á-lo){end}"),
        "使い方".into(),
    ];
    let example = [
        format!("ejemplos? de (?:resultado|conversaci{o}n)"),
        "examples? (?:output|conversation)".into(),
        format!("exemplos? de (?:resultado|conversa){end}"),
        "(?:出力|結果|会話)の?例".into(),
    ];
    pattern(&format!(
        r"(?im)^(?:##[^\S\n]+(?:(?<use>{})|(?<example>{}))|##?[^\S\n])",
        how_to_use.join("|"),
        example.join("|")
    ))
});

/// Cuts the text that is copied from the help below it: from «How to use it» to the end, and the examples of a result
/// that are at the end. An example with something else below («## Rules») is copied: that is still for the AI. A heading
/// inside a block of code does not count, because it belongs to a template that the text asks to fill in, nor one inside
/// a comment, which nobody sees.
pub fn split_help(body: &str) -> (&str, &str) {
    let apart = [closed_code_blocks(body), comments::places(body)];
    let is_apart = |at: usize| {
        apart.iter().any(|places| {
            let next = places.partition_point(|place| place.end <= at);
            places.get(next).is_some_and(|place| place.contains(&at))
        })
    };
    let mut cut = None;
    for heading in HEADING.captures_iter(body) {
        let Some(at) = heading
            .get(0)
            .map(|h| h.start())
            .filter(|at| !is_apart(*at))
        else {
            continue;
        };
        if heading.name("use").is_some() {
            cut = cut.or(Some(at));
            break;
        }
        cut = match heading.name("example") {
            Some(_) => cut.or(Some(at)),
            None => None,
        };
    }
    match cut {
        Some(at) => (body[..at].trim(), body[at..].trim()),
        None => (body.trim(), ""),
    }
}

/// The heading from which a text is not copied, without its marks, to say it to who wrote it.
pub fn help_heading(body: &str) -> Option<&str> {
    let line = split_help(body).1.lines().next()?;
    Some(line.trim_start_matches('#').trim()).filter(|heading| !heading.is_empty())
}

/// The blocks between ``` or ~~~. One that is never closed does not count: it is nearly always a slip, and it would hide
/// everything below.
pub(crate) fn closed_code_blocks(body: &str) -> Vec<Range<usize>> {
    let mut blocks = Vec::new();
    let mut open: Option<(usize, char, usize)> = None;
    let mut at = 0;
    for line in body.split_inclusive('\n') {
        let text = line.trim_start_matches(' ');
        let mark = text
            .chars()
            .next()
            .filter(|c| matches!(c, '`' | '~') && line.len() - text.len() <= 3);
        if let Some(mark) = mark {
            let rest = text.trim_start_matches(mark);
            let count = text.len() - rest.len();
            match open {
                None if count >= 3 && !(mark == '`' && rest.contains('`')) => {
                    open = Some((at, mark, count))
                }
                Some((start, opened, least))
                    if mark == opened && count >= least && rest.trim().is_empty() =>
                {
                    blocks.push(start..at + line.len());
                    open = None;
                }
                _ => {}
            }
        }
        at += line.len();
    }
    blocks
}

/// Every line that can open a block of code, with the end of the block that it would open; the ones that nothing closes
/// are left out. They overlap: which of them are blocks depends on what is before, and whoever asks knows it.
pub(crate) fn possible_code_blocks(body: &str) -> Vec<Range<usize>> {
    let mut fences = Vec::new();
    let mut at = 0;
    for line in body.split_inclusive('\n') {
        let text = line.trim_start_matches(' ');
        let mark = text
            .chars()
            .next()
            .filter(|c| matches!(c, '`' | '~') && line.len() - text.len() <= 3);
        if let Some(mark) = mark {
            let rest = text.trim_start_matches(mark);
            let count = text.len() - rest.len();
            if count >= 3 {
                let opens = !(mark == '`' && rest.contains('`'));
                let closes = rest.trim().is_empty();
                fences.push((at..at + line.len(), mark, count, opens, closes));
            }
        }
        at += line.len();
    }
    // From the end: the marks that can close what is above, the nearest one last. One that is shorter than a nearer one
    // never closes anything, so they get longer towards the start and each search is short.
    let mut closers: [Vec<(usize, usize)>; 2] = Default::default();
    let mut blocks = Vec::new();
    for (line, mark, count, opens, closes) in fences.into_iter().rev() {
        let closers = &mut closers[usize::from(mark == '~')];
        if opens {
            let long_enough = closers.partition_point(|(_, long)| *long >= count);
            if let Some((end, _)) = long_enough.checked_sub(1).and_then(|i| closers.get(i)) {
                blocks.push(line.start..*end);
            }
        }
        if closes {
            while closers.pop_if(|(_, long)| *long <= count).is_some() {}
            closers.push((line.end, count));
        }
    }
    blocks.reverse();
    blocks
}

static BLANK: LazyLock<Regex> = LazyLock::new(|| pattern(r"\{\{([\p{L}\p{M}\p{N} _-]+)\}\}"));

/// Where each blank is in the text, braces included, and its name without spaces around it.
pub fn blank_places(text: &str) -> impl Iterator<Item = (Range<usize>, &str)> {
    BLANK.captures_iter(text).filter_map(|c| {
        let (whole, name) = (c.get(0)?, c.get(1)?.as_str().trim());
        (name.chars().any(char::is_alphanumeric) && name.chars().count() <= MAX_BLANK)
            .then_some((whole.range(), name))
    })
}

/// The blanks of a text, once each and in order. A blank is `{{name}}`: letters of any language, digits, spaces,
/// hyphens and underscores, up to 60 characters. Two names that are read the same (`{{client_name}}` and
/// `{{client name}}`) are one blank, with the first of them.
pub fn blanks(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut seen = HashSet::new();
    for (_, name) in blank_places(text) {
        if seen.insert(blank_label(name)) {
            names.push(name.to_owned());
        }
    }
    names
}

/// The first lines of a text, for a list: without its help, without empty lines, without the marks of a heading or
/// a quote and without letters that are not seen. It is never cut inside a blank. For looking at, not for copying.
pub fn beginning(body: &str, letters: usize) -> String {
    let mut out = String::new();
    let mut left = letters;
    for line in split_help(body).0.lines() {
        let line = crate::safety::for_a_list(line);
        let line = line.trim_start_matches(['#', '>']).trim();
        // Only signs: a ruler, or what opens and closes a quote.
        if !line.chars().any(char::is_alphanumeric) {
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        let Some((cut, _)) = line.char_indices().nth(left) else {
            out.push_str(line);
            left -= line.chars().count();
            if left == 0 {
                break;
            }
            continue;
        };
        let inside = blank_places(line).find(|(place, _)| place.contains(&cut));
        let cut = inside.map_or(cut, |(place, _)| place.start);
        out.push_str(line[..cut].trim_end());
        out.push('…');
        break;
    }
    out
}

/// How people read the name of a blank: `client_name` → `client name`. It is also what tells one from another.
pub fn blank_label(name: &str) -> String {
    let words = name.split(|c: char| c == '_' || c.is_whitespace());
    let words: Vec<&str> = words.filter(|w| !w.is_empty()).collect();
    words.join(" ")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filled {
    pub text: String,
    /// The blanks that had no value: they stay as they were.
    pub missing: Vec<String>,
}

/// Puts each value in its blank, in one pass: a value that contains `{{other}}` is not filled again. An empty value is
/// the same as none: the blank stays where it can be seen. `value` gets the name as it is written each time.
pub fn fill<'a>(text: &str, value: impl Fn(&str) -> Option<&'a str>) -> Filled {
    let mut out = String::with_capacity(text.len());
    let mut missing: Vec<String> = Vec::new();
    let mut seen = HashSet::new();
    let mut done = 0;
    for (place, name) in blank_places(text) {
        out.push_str(&text[done..place.start]);
        match value(name).filter(|v| !v.is_empty()) {
            Some(v) => out.push_str(v),
            None => {
                out.push_str(&text[place.clone()]);
                if seen.insert(blank_label(name)) {
                    missing.push(name.to_owned());
                }
            }
        }
        done = place.end;
    }
    out.push_str(&text[done..]);
    Filled { text: out, missing }
}

/// The language a text seems to be written in, for what comes from outside without saying it. Japanese is known by its
/// kana (Chinese has none); the others, by their most common words. `doubt` is the one of a text without any of them.
pub fn guess_lang(text: &str, doubt: Lang) -> Lang {
    const PT: &[&str] = &[
        "o", "os", "as", "do", "da", "dos", "das", "de", "que", "e", "em", "no", "na", "um", "uma",
        "para", "com", "por", "é", "não", "você", "seu", "sua", "se", "ao", "ou", "mais", "são",
        "isso", "também",
    ];
    const ES: &[&str] = &[
        "el", "la", "los", "las", "de", "que", "y", "en", "un", "una", "para", "con", "por", "es",
        "lo", "del", "se", "tu", "si",
    ];
    const EN: &[&str] = &[
        "the", "and", "to", "of", "you", "is", "for", "with", "this", "that", "your", "are", "it",
        "be", "on", "if",
    ];

    let letters = text.chars().filter(|c| c.is_alphabetic()).count();
    let kana = text
        .chars()
        .filter(|c| matches!(c, '\u{3041}'..='\u{30ff}' | '\u{ff66}'..='\u{ff9f}'))
        .count();
    if kana * 100 > letters * 15 {
        return Lang::Ja;
    }
    let (mut es, mut en, mut pt) = (0, 0, 0);
    for word in text
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
    {
        let word = word.to_lowercase();
        es += usize::from(ES.contains(&word.as_str()));
        en += usize::from(EN.contains(&word.as_str()));
        pt += usize::from(PT.contains(&word.as_str()));
    }
    if (es, en, pt) == (0, 0, 0) {
        doubt
    } else if pt > es && pt > en {
        Lang::PtBr
    } else if es > en {
        Lang::Es
    } else {
        Lang::En
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[test]
    fn tidy_only_touches_line_endings_and_the_edges() {
        assert_eq!(tidy("\u{feff}\r\n a\r\nb\rc  d \r\n\r\n"), "a\nb\nc  d");
        assert_eq!(tidy(""), "");
        assert_eq!(tidy(" \u{3000}\n"), "");
    }

    #[test]
    fn the_block_that_each_line_would_open() {
        let blocks = |body: &str| {
            possible_code_blocks(body)
                .into_iter()
                .map(|b| body[b].to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(blocks("a\n```x\nb\n```\nc"), ["```x\nb\n```\n"]);
        assert_eq!(
            blocks("````\n```\n~~~\n````"),
            ["````\n```\n~~~\n````", "```\n~~~\n````"]
        );
        assert_eq!(
            blocks("```\n~~~\n```\n~~~"),
            ["```\n~~~\n```\n", "~~~\n```\n~~~"]
        );
        // The nearest one that is long enough.
        assert_eq!(
            blocks("```a\n````\n`````\n```"),
            ["```a\n````\n", "````\n`````\n"]
        );
        assert_eq!(blocks("```\nnever closed\n    ```\n``` x"), [""; 0]);
    }

    #[test]
    fn the_help_is_cut_in_the_four_languages() {
        for heading in [
            "## Cómo usarlo",
            "## Co\u{301}mo usarlo",
            "## como usarlo",
            "## Ejemplo de resultado",
            "## Ejemplos de conversación",
            "## How to use it",
            "##  HOW TO USE",
            "## Example output",
            "## Examples conversation",
            "## Como usar",
            "## Como usá-lo",
            "## Exemplo de resultado",
            "## Exemplos de conversa",
            "## 使い方",
            "## 出力例",
            "## 会話の例",
        ] {
            let body = format!("Text.\n\n{heading}\n\nHelp.\n");
            assert_eq!(
                split_help(&body),
                ("Text.", format!("{heading}\n\nHelp.").as_str()),
                "{heading}"
            );
        }
    }

    #[test]
    fn what_only_looks_like_help_is_copied() {
        for body in [
            "Text.\n\n## Como usaremos los datos\n\nMore.",
            "Text.\n\n## Exemplo de conversação\n\nMore.",
            "Text.\n\n### How to use it\n\nMore.",
            "Text.\n\n# How to use it\n\nMore.",
            "Text with ## How to use it in the middle.",
            "Text.\n\n## Examples\n\nInput: hello → greeting",
            "",
        ] {
            assert_eq!(split_help(body), (body, ""), "{body}");
        }
    }

    #[test]
    fn examples_for_the_ai_stay_and_the_help_below_goes() {
        let body = "Classify it.\n\n## Examples\n\nhello → greeting\n\n## How to use it\n\nPaste.\n\n## Example output\n\nx";
        let (text, help) = split_help(body);
        assert_eq!(text, "Classify it.\n\n## Examples\n\nhello → greeting");
        assert!(help.starts_with("## How to use it") && help.ends_with("x"));
    }

    #[test]
    fn what_is_below_an_example_is_copied_too() {
        for heading in ["## Rules", "# Rules"] {
            let body = format!(
                "Text.\n\n## Example output\n\nx\n\n## Ejemplo de conversación\n\ny\n\n{heading}\n\nNever invent."
            );
            assert_eq!(split_help(&body), (body.as_str(), ""), "{heading}");
            assert_eq!(help_heading(&body), None);
        }
        // Only the example that is at the end is help.
        let two = "Text.\n\n## Example output\n\nx\n\n## Rules\n\nBe kind.\n\n## Example output\n\ny\n\n### Detail";
        let (text, help) = split_help(two);
        assert!(text.ends_with("Be kind.") && help.ends_with("### Detail"));
        assert_eq!(help_heading(two), Some("Example output"));
        // A heading of a block of code is not a section.
        let code = "Text.\n\n## Example output\n\n```md\n# Title\n\n## Rules\n```";
        assert_eq!(split_help(code).0, "Text.");
        // Everything below the way of using it explains it, whatever it is called.
        let how = "Text.\n\n## How to use it\n\nPaste.\n\n## Rules\n\nx";
        assert_eq!(split_help(how).0, "Text.");
        assert_eq!(help_heading("##  使い方 \n\nx"), Some("使い方"));
    }

    #[test]
    fn a_heading_inside_a_comment_is_not_help() {
        let body = "<!--\n## How to use\n\nPaste it.\n-->\n\nBake the bread.";
        assert_eq!(split_help(body), (body, ""));
        let (text, help) = (
            format!("{body}\n\n<!-- x -->"),
            "## How to use\n\nPaste it.",
        );
        assert_eq!(split_help(&format!("{text}\n\n{help}")), (&*text, help));
        // The comment of an example is part of it, and one that is not closed hides nothing in the middle of a line.
        for text in ["```\n<!--\n```", "a <!-- b"] {
            assert_eq!(split_help(&format!("{text}\n\n{help}")), (text, help));
        }
    }

    #[test]
    fn a_template_inside_a_block_of_code_is_not_help() {
        let readme = "Write a README like this:\n\n```md\n# Name\n\n## How to use\n\n~~~\nrun\n~~~\n```\n\nBe brief.";
        assert_eq!(split_help(readme), (readme, ""));
        let both = format!("{readme}\n\n## How to use it\n\nPaste.");
        assert_eq!(split_help(&both), (readme, "## How to use it\n\nPaste."));
        // A block that is never closed hides nothing.
        let open = "Text.\n\n```\ncode\n\n## How to use it\n\nPaste.";
        assert_eq!(split_help(open).0, "Text.\n\n```\ncode");
        // Code in a line is not a block.
        let inline = "```x``` text\n\n## How to use it\n\n```x```";
        assert_eq!(split_help(inline).0, "```x``` text");
    }

    #[test]
    fn blanks_once_each_and_in_order() {
        assert_eq!(
            blanks("Hola {{nombre}} y {{nombre}} {{x_1}}"),
            ["nombre", "x_1"]
        );
        assert_eq!(
            blanks(
                "{{tipo_reunion}} {{Nombre del cliente}} {{ reunión }} {{会議の名前}} {{e-mail}} {{reunio\u{301}n b}}"
            ),
            [
                "tipo_reunion",
                "Nombre del cliente",
                "reunión",
                "会議の名前",
                "e-mail",
                "reunio\u{301}n b"
            ]
        );
    }

    #[test]
    fn what_is_not_a_blank() {
        for text in [
            "{{}}",
            "{{  }}",
            "{{--}}",
            "{nombre}",
            "{{a.b}}",
            "{{#if x}}",
            "{{/each}}",
            "{{a\nb}}",
            "{{a|b}}",
            "{{<b>}}",
            "{{$json}}",
            "{{\"a\"}}",
            "{{a\u{200b}b}}",
            "{{a",
            "a}}",
        ] {
            assert!(blanks(text).is_empty(), "{text:?}");
        }
        let long = "a".repeat(MAX_BLANK);
        assert_eq!(blanks(&format!("{{{{{long}}}}}")), [long.as_str()]);
        assert!(blanks(&format!("{{{{{long}a}}}}")).is_empty());
        // More braces around do not hide the blank.
        assert_eq!(blanks("{{{a}}}"), ["a"]);
    }

    #[test]
    fn labels_for_people() {
        assert_eq!(blank_label("client_name"), "client name");
        assert_eq!(blank_label("_x_"), "x");
        assert_eq!(blank_label("client__name  now"), "client name now");
    }

    #[test]
    fn fill_is_a_single_pass() {
        let values = HashMap::from([
            ("a", "{{b}}"),
            ("b", "B"),
            ("c", ""),
            ("cash", "$1 ${a} \\0"),
        ]);
        let filled = fill("{{a}}-{{ b }}-{{c}}-{{d}}-{{d}}-{{cash}}é", |name| {
            values.get(name).copied()
        });
        assert_eq!(filled.text, "{{b}}-B-{{c}}-{{d}}-{{d}}-$1 ${a} \\0é");
        assert_eq!(filled.missing, ["c", "d"]);
    }

    #[test]
    fn two_names_that_are_read_the_same_are_one_blank() {
        let text = "{{client_name}}, {{client name}}, {{client  name}}, {{Client}}";
        assert_eq!(blanks(text), ["client_name", "Client"]);
        let filled = fill(text, |name| {
            (blank_label(name) == "client name").then_some("Ana")
        });
        assert_eq!(filled.text, "Ana, Ana, Ana, {{Client}}");
        assert_eq!(fill(text, |_| None).missing, ["client_name", "Client"]);
    }

    #[test]
    fn a_text_without_blanks_stays_the_same() {
        let filled = fill("hello {x} {{y", |_| Some("z"));
        assert_eq!(
            (filled.text.as_str(), filled.missing.len()),
            ("hello {x} {{y", 0)
        );
    }

    #[test]
    fn many_braces_are_read_quickly() {
        let text = "{{a ".repeat(200_000);
        assert!(blanks(&text).is_empty());
        assert_eq!(fill(&text, |_| None).text, text);
        let blocks = "```\n## How to use it\n```\n".repeat(40_000);
        assert_eq!(split_help(&blocks).1, "");
    }

    #[test]
    fn the_language_of_a_text() {
        let guess_lang = |text| guess_lang(text, Lang::En);
        assert_eq!(
            guess_lang("Write a short summary of the text for the client."),
            Lang::En
        );
        assert_eq!(
            guess_lang("Escribe un resumen corto del texto para el cliente."),
            Lang::Es
        );
        assert_eq!(
            guess_lang("Escreva um resumo do texto para o cliente e não invente dados."),
            Lang::PtBr
        );
        assert_eq!(guess_lang("次の文章をAIで要約してください。"), Lang::Ja);
        assert_eq!(guess_lang("请总结以下文字"), Lang::En);
        assert_eq!(guess_lang(""), Lang::En);
        for short in ["Precio: {{precio}}", "uno", ""] {
            assert_eq!(super::guess_lang(short, Lang::Es), Lang::Es, "{short:?}");
        }
        assert_eq!(super::guess_lang("Fix the bug", Lang::Es), Lang::En);
    }

    #[test]
    fn the_beginning_is_for_a_list() {
        let body = "# Reply\n\n---\nYou work for {{name}}.\u{200b}\n> {{message}}\n\"\"\"\n\n## How to use it\nNever here";
        assert_eq!(
            beginning(body, 100),
            "Reply\nYou work for {{name}}.\n{{message}}"
        );
        // Never half a blank, and never half a letter.
        assert_eq!(beginning("Hi {{name}} and more", 7), "Hi…");
        assert_eq!(beginning("Hi {{name}} and more", 13), "Hi {{name}} a…");
        assert_eq!(beginning("こんにちは", 2), "こん…");
        assert_eq!(beginning("Hi", 2), "Hi");
        assert_eq!(beginning("", 5), "");
    }
}
