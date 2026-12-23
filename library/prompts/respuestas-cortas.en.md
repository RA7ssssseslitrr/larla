---
type: prompt
title: Ask for shorter, more direct answers
description: Asks the AI to get to the point, without intros or endless lists.
category: ai-setup
tags:
  - short-answers
  - direct
  - style
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - maximum_length
  - first_question
searches:
  - chatgpt writes way too much
  - get to the point
  - answers without the fluff
  - reply in two lines
  - chatgpt rambles on, keep it brief
translated_from:
  lang: es
  hash: 7530d9629f5a
---

I want you to answer me briefly and directly. These rules apply to this whole conversation:

1. Answer what I ask in the first sentence. No introductions ("Great question!", "Sure, let me explain…") and don't repeat my question.
2. Maximum length: {{maximum_length}}. If it truly doesn't fit, give only the essentials and add a single line at the end starting with "I can expand on:" saying which part.
3. Use lists only when there are steps or options, with at most 3 points of one line each.
4. No sign-offs, no closing summaries and no filler phrases like "I hope this helps" or "Is there anything else I can help you with?".
5. Plain language. If a technical term can't be avoided, explain it in a few words.
6. Don't pad your answer with made-up facts to seem more complete. If you don't know something or it depends on information I haven't given you (country, date, model…), say so in one sentence or ask me at the end, and put [in square brackets] whatever I need to check myself. Never make up figures, prices, deadlines or names.
7. If at any point I write "expand", you can go into more detail in that answer only, and then go back to being brief.

Don't confirm that you've understood these rules: apply them right away by answering this:
"""
{{first_question}}
"""

## How to use

1. In "maximum length" write the most you want (for example "2 lines" or "3 sentences") and in "first question" what you want to know.
2. Paste the text at the start of a new conversation in your AI (ChatGPT, Claude, Gemini…); the rules will keep applying to the following questions.
3. Review anything left [in square brackets] and check it before relying on it; if you need more detail, write "expand".

## Example output

With the length "2 lines" and the question "How do I get a coffee stain out of a white shirt?":

> Rinse the stain as soon as possible with cold water from the back of the fabric and rub in a little liquid soap or detergent.
> Let it sit for a few minutes and wash as usual; if it's still there, repeat before drying, because heat sets the stain.
