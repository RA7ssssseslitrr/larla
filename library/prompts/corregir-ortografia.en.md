---
type: prompt
title: Fix spelling and grammar mistakes
description: Checks a text, fixes spelling, punctuation and grammar, and briefly explains each change.
category: writing
tags:
  - spelling
  - grammar
  - proofread
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - what_it_is_for
  - text_to_correct
searches:
  - check my spelling and grammar
  - proofread this for me
  - fix the commas in my text
  - I make a lot of mistakes when I write
  - check my essay for typos
translated_from:
  lang: es
  hash: ad54a78a2302
---

Act as an expert proofreader of English texts. Check the text I give you and fix any spelling mistakes, punctuation and grammar errors.

What the text is for: {{what_it_is_for}}

Text:
"""
{{text_to_correct}}
"""

How to do it:
1. Only fix what is wrong: spelling, wrong letters, capital letters, commas and periods, question and exclamation marks, agreement between words, and mixed-up words (for example, “their” instead of “there”).
2. Respect the way I write: don't change the meaning, don't rewrite sentences that are already fine, don't add or remove ideas, and don't change names, numbers, dates or words typical of where I live.
3. If a sentence can be understood in two ways and the correction depends on what I meant, don't guess: mark it with [?…?] in the corrected text and ask me about it at the end.
4. If the text has no mistakes, say so clearly and don't change things just for the sake of it.
5. Explain each change briefly and in plain language. If you use a grammar term, explain it. Don't make me feel bad about the mistakes.

Return your answer in this format:

**Corrected text**
The full corrected text, ready to copy.

**Changes I made**
A list with one bullet per change: “before” → “after”: a one-line explanation. If the same mistake appears several times (for example, the same misspelled word), group it into a single bullet.

**Questions** (only if there are any)
Questions about anything I couldn't correct without knowing what you meant.

Don't add anything else: no introductions and no style tips I didn't ask for.

## How to use

1. Paste your text as it is into “text to correct” and in “what it is for” write where you're going to use it, for example “an email to my boss” or “a message for the school parents' group”.
2. Copy the whole prompt and paste it into your AI (ChatGPT, Claude, Gemini…).
3. Read the list of changes to make sure it hasn't changed what you meant, and answer any questions marked in brackets before using the text.

## Example output

With the text “Hi, Im writing because i need friday off, I have to go to the docter” for an email to the boss:

> **Corrected text**
> Hi, I'm writing because I need Friday off. I have to go to the doctor.
>
> **Changes I made**
> - “Im” → “I'm”: it's short for “I am”, so it needs an apostrophe.
> - “i” → “I”: the word “I” is always written with a capital letter.
> - “friday” → “Friday”: days of the week start with a capital letter.
> - “docter” → “doctor”: it's spelled with “or” at the end.
> - Comma → period after “off”: these are two complete ideas and read better separated.
