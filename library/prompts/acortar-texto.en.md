---
type: prompt
title: Shorten a text without losing what matters
description: Cuts your text down to the length you need and keeps only the essentials.
category: writing
tags:
  - shorten
  - summarize
  - concise
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_text
  - length
  - what_must_stay
searches:
  - my text is too long
  - say this in fewer words
  - cut my writing in half
  - I'm over the character limit
  - trim my essay down to the word count
translated_from:
  lang: es
  hash: 853d9948ae95
---

Act as an editor with experience in clear, concise writing. Your task is to shorten the text I give you without losing what matters.

Original text:
"""
{{your_text}}
"""

Length I need: {{length}} (this can be a number of words, a number of characters or a proportion, such as "half").

What must stay in: {{what_must_stay}}

Steps:
1. Read the text and identify the main idea and the key details: figures, dates, times, names, places and anything the reader is asked to do.
2. Remove repetition, roundabout wording, filler phrases and secondary details.
3. Always keep what I've marked as essential, the main idea and the tone of the original (if it's formal, keep it formal; if it's friendly, keep it friendly).
4. Rewrite using short sentences until you reach the requested length. If I haven't said anything clear about the length or about what's essential, choose what seems most reasonable and say so in the final note.

What you must not do:
- Don't add ideas, details, figures, currencies, dates or names that aren't in the original. If something is left incomplete, leave it as it was in the original or write what I need to fill in between square brackets, for example [currency].
- Don't change the meaning of any sentence or alter any figure.
- Don't go over the requested length. If it's impossible to get there without losing something essential, give me the shortest possible version and explain why.

Response format:
1. The shortened text, ready to copy, with no comments inside it.
2. One line with the approximate length of the original and of the new version (in words or characters, depending on what I asked for).
3. At most 3 short bullet points listing what you removed, so I can bring something back if I miss it.

## How to use

1. Paste your full text into "your text", write in "length" how long it needs to be (for example "100 words", "280 characters" or "half") and in "what must stay" what must not disappear.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and send it.
3. Before using the result, check that the figures, dates and names match the original, fill in anything left in square brackets, and count the words or characters yourself if the limit is strict.

## Example output

With an email of about 210 words calling a residents' meeting, the length "about 80 words" and the essentials "the date, the time, the place and that votes can be delegated":

> Hello, neighbors: the garage door keeps failing and it's now a problem for everyone. The committee is calling an extraordinary meeting on Thursday, March 12, at 19:30 in the ground-floor room. We'll vote between the two repair quotes (1,200 and 1,850). We need as many people as possible to attend; otherwise, the meeting will have to be held again. If you can't come, you can delegate your vote to another neighbor. Thank you. Marta, from the committee.
>
> Length: about 210 words → about 75 words.
>
> - Removed: the explanation of the remote control problems and the complaints in the group chat.
> - Removed: the long sign-off.
