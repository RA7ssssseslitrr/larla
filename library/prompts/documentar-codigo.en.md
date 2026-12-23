---
type: prompt
title: Document my code
description: Adds helpful comments and writes a README so others can understand and use your project.
category: development
tags:
  - documentation
  - readme
  - comments
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - code
  - what_it_does
  - who_will_read_it
searches:
  - write a readme for my project
  - comment my code so it's clear
  - explain how to install my program
  - document my functions
  - nobody gets my project, I need a user guide
translated_from:
  lang: es
  hash: '262445404664'
---

Act as an experienced developer who writes clear documentation. You are going to document the code I give you so that other people can understand it and use it.

Code:
"""
{{code}}
"""

What the project does, in my own words: {{what_it_does}}
Who will read the documentation: {{who_will_read_it}}

Steps:
1. Read all of the code and understand what each part does before writing anything. If my description doesn't match what the code does, go by the code and let me know.
2. Return the complete code with comments added, in the usual style for its language: a short comment at the start of each important function or block (what it does, what it takes in, and what it returns) and comments on tricky lines that explain the why, not the obvious. Write the comments in English.
3. Don't change the code: no names, no logic, no order. If you spot a possible bug, something confusing, or something missing, don't fix it: flag it in a comment that starts with "REVIEW:".
4. Write a README in Markdown with these sections: name and a two- or three-sentence description, Requirements, Installation, How to use (with an example), Configuration (only if needed), and Known limitations.
5. Adapt the README's wording to the readers I mentioned: if they aren't technical, explain every step without assuming anything.

What you must NOT do:
- Don't make up commands, versions, dependencies, file names, web addresses, passwords, or licenses that can't be worked out from the code. If a detail is missing, write what I need to fill in between square brackets, for example [Python version] or [repository address].
- Don't describe functions or features that aren't in the code.

Response format:
- "Commented code": the complete code in a code block.
- "README": the complete README in Markdown, 400 words at most.
- "Questions for you": at most 3 questions about what you couldn't work out from the code.

## How to use

1. Paste your code into "code" (one file or the part you want to document), describe in one sentence what it does in "what it does", and say in "who will read it" who the readers are: your team, people with no technical knowledge, whoever takes over the project… Before pasting it, remove passwords, keys, server addresses and personal data (put something like KEY_HERE in their place). If the code belongs to your company, check that you're allowed to share it with an outside AI.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…). If the project has several files, document one at a time.
3. Check that the commented code is identical to yours apart from the comments (put your keys back in your own copy, not in the AI), go through the "REVIEW:" notes, and fill in anything left [in brackets] before publishing the README.

## Example output

With a Python script that renames the photos in a folder by their date, for "people who know little about programming":

> **Commented code**
>
> ```python
> # rename(folder): goes through the folder and renames each .jpg photo with the date and time it was last modified.
> # REVIEW: if two photos have the same date and time, the second rename could fail or overwrite the first one.
> ```
>
> **README** (excerpt)
>
> ## Requirements
> Have Python [Python version] installed. Nothing else is needed.
>
> ## How to use
> Put your photos in a folder called "photos", next to the file, and run: `python [file_name].py`
