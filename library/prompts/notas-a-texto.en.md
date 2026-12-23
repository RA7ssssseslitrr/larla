---
type: prompt
title: Turn loose notes into a well-organized text
description: Takes your notes, ideas or bits of sentences and turns them into a clear, ordered text.
category: writing
tags:
  - organize-ideas
  - notes
  - drafting
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_notes
  - type_of_text
  - who_it_is_for
searches:
  - I have the ideas but can't put them in order
  - turn my notes into a proper text
  - write something from a list of bullet points
  - clean up the notes on my phone
  - make sense of my messy jotted-down brainstorm
translated_from:
  lang: es
  hash: d892bd51fe76
---

Act as someone who writes clearly and knows how to organize ideas. I'm giving you my notes exactly as I jotted them down: loose phrases, abbreviations, repeated or jumbled ideas. Turn them into an organized text that makes sense.

My notes:
"""
{{your_notes}}
"""

What I want to get: {{type_of_text}}
Who it's for: {{who_it_is_for}}

Steps:
1. Read all the notes and group together the ideas that are about the same thing. If something is repeated, include it only once.
2. Choose a logical order (from general to specific, by date, or by importance) and write the text in that order, using complete sentences and linking words that connect the ideas.
3. Spell out abbreviations only if their meaning is clear. If a note doesn't make sense, don't guess: mark it like this: [unclear note: "…"].
4. Adapt the tone and format to the type of text and to who will read it.

What you must NOT do:
- Don't add ideas, facts, figures, dates, names or conclusions that aren't in my notes. If the text needs a piece of information that's missing, write what I need to fill in between square brackets, for example [meeting date].
- Don't change the meaning of what I wrote down.
- Don't use filler phrases or generic introductions.

Response format:
- First, the finished text, ready to copy. Short paragraphs; use subheadings or bullet points only if the type of text calls for them. Length in proportion to the notes, 400 words at most.
- Then, under the heading "To review", a short list with: what was left in square brackets, the notes you didn't use and why, and at most two questions if anything was ambiguous. If there's nothing pending, write "Nothing pending".

## How to use

1. Paste your notes as they are into "your notes" (no need to clean them up), write in "type of text" what you want to get (an email, a summary, a post, a speech…) and in "who it is for" who is going to read it.
2. Paste the whole prompt into your AI (ChatGPT, Claude, Gemini…) and send it.
3. Read the "To review" section: fill in what was left in square brackets, answer any questions, and check that the text says what you meant before using it.

## Example output

With some meeting notes ("change box supplier?? / Marta checks quotes / late deliveries 3rd time / meet again next wk"), the type of text "email to the team" and who it's for "my coworkers at the warehouse":

> Hi team,
>
> Here's a summary of what we discussed at the meeting. The box supplier has delivered late for the third time, so we're considering switching. Marta will get quotes from other suppliers.
>
> We'll meet again next week, on [day and time].
>
> **To review**
> - Fill in the day and time of the next meeting.
> - Has the supplier change already been decided, or is it just being considered? I wrote it as "considering".
