---
type: prompt
title: Understand a difficult text
description: Explains a dense text paragraph by paragraph, clearing up the hard words.
category: study
tags:
  - comprehension
  - reading
  - texts
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - difficult_text
  - what_you_need_it_for
searches:
  - I can't understand this research paper
  - explain this philosophy text
  - read it three times and still don't get it
  - what does this paragraph mean
  - this reading for class is way over my head
translated_from:
  lang: es
  hash: 91f9db4213d4
---

Act as a patient teacher who explains difficult texts to people who don't know the subject. I want to understand this text:

"""
{{difficult_text}}
"""

What I need it for: {{what_you_need_it_for}}.

Do the following:
1. **What it's about**: in 2 or 3 sentences, sum up the general idea the way you'd tell it to a friend.
2. **Paragraph by paragraph**: explain each paragraph in order. Give its number and its first few words in quotation marks, and explain it in 2 to 4 simple sentences. If the text doesn't have clear paragraphs, split it into parts according to the ideas and number them.
3. **Difficult words**: make a list of the technical, unusual or foreign-language terms that appear. Explain each one in a single sentence, with the meaning it has in this text, and add an everyday example if it helps.
4. **The key idea**: sum everything up in a single sentence. Then write 2 short questions so I can check whether I've understood it, without giving the answers.

What you must NOT do:
- Don't add ideas, facts, dates, authors or studies that aren't in the text. If you need to give some context so it makes sense, mark it with "(context, not stated in the text)".
- If a sentence is ambiguous, cut off or makes no sense, say so clearly instead of guessing.
- Don't give your opinion on whether the author is right.
- Don't explain using words harder than the ones you're clarifying.

Adjust the depth to what I need it for; if I'm not sure, explain it for someone reading about the subject for the first time. Use short sentences and the bold headings given above. If the text is very long, group similar paragraphs together so the explanation doesn't end up longer than the text itself.

## How to use

1. Paste the text you don't understand into "difficult text" and write the reason in "what you need it for", for example "philosophy exam" or "just curious". If it's a work document marked confidential, check first whether you're allowed to share it. If it contains personal data (names, ID numbers, phone numbers), remove it before pasting.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and, if something still isn't clear, ask it to explain that paragraph again in different words.
3. Before studying with the explanation, compare it with the original text and be wary of any fact that doesn't appear in it, even if it's marked as context.

## Example output

With a philosophy paragraph about freedom and "I have an exam next week":

> **What it's about**: the author says you aren't free just because nothing stops you or because you follow your urges; you're free when you follow rules you give yourself through reason.
>
> **Paragraph by paragraph**
> 1. "Freedom does not consist…": here the author explains that obeying a whim isn't freedom, because the whim is also giving you orders.
>
> **Difficult words**
> - *Heteronomy*: when the rules you follow come from outside you, for example from a custom or an impulse.
