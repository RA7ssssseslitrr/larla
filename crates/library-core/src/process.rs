//! The fixed sections of a process: goal, before you start, at least one step and how to know it worked.

use std::sync::LazyLock;

use regex::Regex;

use crate::Lang;
use crate::safety::pattern;

/// The heading that is asked for and how it is recognised.
type Section = (&'static str, Regex);

fn sections(list: [(&'static str, &str); 4]) -> [Section; 4] {
    // The heading ends there or goes on with something that is not a letter: «## Goals» is another section.
    list.map(|(heading, words)| (heading, pattern(&format!(r"(?im)^##[^\S\n]+(?:{words})"))))
}

static ENGLISH: LazyLock<[Section; 4]> = LazyLock::new(|| {
    sections([
        ("## Goal", r"Goal(?:\P{L}|$)"),
        ("## Before you start", r"Before you start(?:\P{L}|$)"),
        ("## Step 1", r"Step\s+\d"),
        (
            "## How to know it worked",
            r"How to know it worked(?:\P{L}|$)",
        ),
    ])
});

static SPANISH: LazyLock<[Section; 4]> = LazyLock::new(|| {
    sections([
        ("## Objetivo", r"Objetivo(?:\P{L}|$)"),
        ("## Antes de empezar", r"Antes de empezar(?:\P{L}|$)"),
        ("## Paso 1", r"Paso\s+\d"),
        (
            "## Cómo saber que salió bien",
            r"C(?:ó|o\x{301}?)mo saber que sali(?:ó|o\x{301}?) bien(?:\P{L}|$)",
        ),
    ])
});

static PORTUGUESE: LazyLock<[Section; 4]> = LazyLock::new(|| {
    sections([
        ("## Objetivo", r"Objetivo(?:\P{L}|$)"),
        (
            "## Antes de começar",
            r"Antes de come(?:ç|c\x{327}?)ar(?:\P{L}|$)",
        ),
        ("## Passo 1", r"Passo\s+\d"),
        (
            "## Como saber se deu certo",
            r"Como saber (?:se|que) deu certo(?:\P{L}|$)",
        ),
    ])
});

// Japanese does not separate words, and many people write the digits in full width («ステップ１», which `\d` accepts).
static JAPANESE: LazyLock<[Section; 4]> = LazyLock::new(|| {
    sections([
        ("## 目的", "目的"),
        ("## 始める前に", "(?:始める|はじめる)前に"),
        ("## ステップ1", r"(?:ステップ|手順)\s*\d"),
        ("## うまくいったかの確認", "うまくいった"),
    ])
});

/// The headings that are missing, in order, written in the language of the text.
pub fn missing_sections(body: &str, lang: Lang) -> Vec<&'static str> {
    let sections = match lang {
        Lang::En => &*ENGLISH,
        Lang::Es => &*SPANISH,
        Lang::PtBr => &*PORTUGUESE,
        Lang::Ja => &*JAPANESE,
    };
    sections
        .iter()
        .filter(|(_, re)| !re.is_match(body))
        .map(|(heading, _)| *heading)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ES: &str = "## Objetivo\n\nx\n\n## Antes de empezar\n\nx\n\n## Paso 1: lista\n\nx\n\n## Cómo saber que salió bien\n\nx";
    const EN: &str = "## Goal\n\nx\n\n## Before you start\n\nx\n\n## Step 1\n\nx\n\n## How to know it worked\n\nx";
    const PT: &str = "## Objetivo\n\nx\n\n## Antes de começar\n\nx\n\n## Passo 1: x\n\nx\n\n## Como saber se deu certo\n\nx";
    const JA: &str = "## 目的\n\nx\n\n## 始める前に\n\nx\n\n## ステップ1：準備\n\nx\n\n## うまくいったかの確認\n\nx";

    #[test]
    fn a_whole_process_misses_nothing() {
        for (body, lang) in [
            (ES, Lang::Es),
            (EN, Lang::En),
            (PT, Lang::PtBr),
            (JA, Lang::Ja),
        ] {
            assert!(missing_sections(body, lang).is_empty(), "{lang}");
        }
        let loose = "## OBJETIVO:\n## antes de empezar\n## Paso 12.\n## Como saber que salio bien?";
        assert!(missing_sections(loose, Lang::Es).is_empty());
        assert!(missing_sections(&JA.replace("ステップ1", "手順２"), Lang::Ja).is_empty());
    }

    #[test]
    fn it_says_what_is_missing_in_order_and_in_the_language_of_the_text() {
        assert_eq!(
            missing_sections(&ES.replace("## Paso 1: lista", "## Otra cosa"), Lang::Es),
            ["## Paso 1"]
        );
        assert_eq!(
            missing_sections(&PT.replace("## Objetivo", "## Meta"), Lang::PtBr),
            ["## Objetivo"]
        );
        assert_eq!(
            missing_sections(PT, Lang::Ja),
            [
                "## 目的",
                "## 始める前に",
                "## ステップ1",
                "## うまくいったかの確認"
            ]
        );
        assert_eq!(
            missing_sections("", Lang::En),
            [
                "## Goal",
                "## Before you start",
                "## Step 1",
                "## How to know it worked"
            ]
        );
    }

    #[test]
    fn what_only_looks_like_a_section() {
        assert_eq!(
            missing_sections(&EN.replace("## Goal", "## Goals"), Lang::En),
            ["## Goal"]
        );
        assert_eq!(
            missing_sections(&EN.replace("## Goal", "### Goal"), Lang::En),
            ["## Goal"]
        );
        assert_eq!(
            missing_sections(&EN.replace("## Step 1", "## Step one"), Lang::En),
            ["## Step 1"]
        );
        assert_eq!(
            missing_sections(&ES.replace("## Objetivo", "El ## Objetivo"), Lang::Es),
            ["## Objetivo"]
        );
    }
}
