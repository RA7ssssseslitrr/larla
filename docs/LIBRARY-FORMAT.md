# The format of a library

A library is a folder with text files. You can read and change them with any editor, keep them in Git and leave the
program whenever you want: nothing is locked inside it.

```
library.yaml
prompts/meeting-minutes.en.md
prompts/meeting-minutes.es.md
agents/office-assistant.en.md
processes/   guides/   plugins/   flows/
skills/write-in-your-voice/SKILL.md
skills/write-in-your-voice/SKILL.es.md
skills/write-in-your-voice/references/examples.md
collections/first-week.yaml
```

What is not one of these places is not part of the library, and the program leaves it alone.

## Names

- `<name>` has small letters without accents, digits and single hyphens, up to 64: `meeting-minutes`. The names that
  Windows reserves (`con`, `nul`…) are not valid.
- `<language>` is `en`, `es`, `pt-BR` or `ja`. The same name in several languages is one item.
- A skill has its own folder. `SKILL.md` says its language inside, in `lang`; its translations are
  `SKILL.<language>.md`. Beside them there can be support files: `md`, `txt`, `json`, `yaml`, `yml` or `csv`, with one
  more level of folders at most.
- Every file is text in UTF-8, up to 1 MB. Links to other files (symbolic links) are not accepted.

## library.yaml

```yaml
format: 1
id: acme-marketing
name: Marketing at Acme
description: What we use every week.
color: "#2f6f5e"
```

`format`, `id` and `name` are needed. `id` follows the rules of names and does not change, so that two copies of the
same library know each other. If `format` is higher than the one that the program knows, it reads the library and does
not write in it.

## An item

The details go at the start, between two lines with `---`, in YAML. Below goes the text, in Markdown.

```markdown
---
type: prompt
title: Write the minutes of a meeting
description: Prepares formal minutes with topics, agreements and dates.
category: work
tags: [minutes, meetings]
level: beginner
license: CC-BY-4.0
author: Ana
searches:
  - write meeting minutes
  - what was agreed at the meeting
  - minutes template
---

Write the minutes of this meeting, only with what my notes say.

My notes: {{notes}}

## How to use it

Paste your notes as they are, even if they are messy.
```

- `{{notes}}` is a **blank**. The program asks for it and puts what you write in its place. Its name is the label that
  people read: write it in the language of the text, with `_` between words, and translate it when you translate the
  text. What a person writes in a blank is offered again in other texts with a blank of the same name, so use the same
  name only for the same thing.
- What comes after a heading such as `## How to use it` is **help**: it is shown but not copied. So is an example of the
  result (`## Example output`, `## Example conversation`) at the end of the text. With something else below, it is copied.

Only `type` and `title` are needed. A field that the program does not know is kept as it is.

| Field | What it says |
| --- | --- |
| `type` | `prompt`, `skill`, `agent`, `process`, `guide`, `plugin` or `flow`: the one of its folder |
| `title`, `description` | what it is and what it is for |
| `category` | `work`, `study`, `writing`, `daily-life`, `creativity`, `images-video`, `health`, `local-ai`, `ai-setup`, `development`, `legal`, `tax`, `employment`, `finance` or `marketing` |
| `tags`, `searches` | words to find it, and how somebody would ask for it |
| `level` | `beginner`, `intermediate` or `advanced` |
| `license` | `CC-BY-4.0`, `CC0-1.0`, `MIT` or `Apache-2.0` |
| `other_license` | what its author wrote about its license, when it is none of those four. The community library does not take it |
| `author`, `origin` | who wrote it, and the address it was taken from |
| `ai_generated` | `true` if an AI wrote it or translated it |
| `country` | two letters (`ES`, `BR`), if it depends on the laws of a country |
| `link` | the page of a plugin or an automation |
| `permissions` | what it needs in order to work: see below |
| `variables` | the blanks, in the order in which they are asked |
| `name`, `lang`, `trigger` | only in skills: the name of the folder, the language of `SKILL.md`, and when the AI should use it |
| `translated_from` | two fields: `lang`, the language of the original, and `hash`, the first 12 digits of the SHA-256 that its text had when it was translated: all that goes below the details, without blank lines around it. `library-cli fingerprint` of the original says it |
| `based_on` | the item that this version comes from. The program writes it: `title`, `author`, `library`, `path`, `fingerprint` and, if it had one, `license` |

These say what others found, and are not part of the text: `score`, `tested_with`, `tested_on`, `tested_hash`,
`reviewed`, `reviewed_hash`. The hashes say of which exact text: `library-cli fingerprint <file>` calculates them. Without
its hash, or with the one of another text, they do not count: `reviewed: true` alone says that somebody read something, and
not that it was this. When the text changes, it has to be tested or reviewed again. A review is of all the languages of an
item together and, in a skill, also of its support files.

### Permissions

Skills, agents, plugins and flows say what they need, and why. It is a declaration, not a limit.

```yaml
permissions:
  - id: read_files
    purpose: To read the invoices that you choose.
  - id: internet
    purpose: To look up the exchange rate.
    sites: [example.com]
```

`read_files`, `change_files`, `internet`, `run_programs`, `read_accounts` or `act_for_you`. If it needs nothing,
`permissions: []`.

### Processes

They have four headings, and as many steps as needed:

| Language | Headings |
| --- | --- |
| English | `## Goal`, `## Before you start`, `## Step 1`, `## How to know it worked` |
| Spanish | `## Objetivo`, `## Antes de empezar`, `## Paso 1`, `## Cómo saber que salió bien` |
| Portuguese | `## Objetivo`, `## Antes de começar`, `## Passo 1`, `## Como saber se deu certo` |
| Japanese | `## 目的`, `## 始める前に`, `## ステップ1`, `## うまくいったかの確認` |

### Plugins and flows

Only their description and a link. The program never keeps nor runs their code.

## A collection

`collections/first-week.yaml` is a list of items of the same library, in order:

```yaml
name: Your first week
description: To start with.
items:
  - prompts/meeting-minutes
  - skills/write-in-your-voice
```

## Check a library

```sh
cargo run -p library-cli -- check <folder>              # what would not work
cargo run -p library-cli -- check <folder> --community  # everything that the community library asks for
```

It ends with 0 if there is nothing to fix, 1 if there is something and 2 if it could not check. `--format json` is for
other programs, and `--format github` for GitHub Actions. To see what the community library asks for in a text of yours,
the editor of the program shows it while you write.
