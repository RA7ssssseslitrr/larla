---
type: prompt
title: Summarize my class notes
description: Pulls the key points out of long notes and turns them into a short, tidy summary.
category: study
tags:
  - summary
  - notes
  - studying
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - subject
  - what_you_need_it_for
  - your_notes
searches:
  - summarize my lecture notes
  - make my 20 pages of notes shorter
  - main ideas from my notes
  - chapter summary for studying
  - shorten my class notes into a cheat sheet
translated_from:
  lang: es
  hash: 05734b76d849
---

Act as a patient teacher who helps people study. I'm going to give you my notes, and I want a short, organized, and faithful summary to study from.

Subject or topic: {{subject}}
What I need it for: {{what_you_need_it_for}}

My notes:
"""
{{your_notes}}
"""

Steps:
1. Roughly estimate how many words my notes have. Your summary will be at most two-thirds of that number and never more than 400 words.
2. Find the central idea and the main ideas. Remove repetitions and stray comments.
3. Group the ideas into 2 to 5 sections, each with a short title, in a logical order even if the notes are out of order. If the notes list items (parts, stages, types, causes…), include each one with the essentials the notes say about it: what it includes, what it depends on, where it happens, what types or strategies it has.
4. Tailor the summary to my goal:
   - Multiple-choice exam: exact facts (where each thing happens, what it needs and what it doesn't, how many there are) and the definition of each term.
   - Essay exam: causes, consequences, and connections.
   - Oral presentation: an order for presenting it (introduction, points, closing), how the ideas connect, and the example from the notes, if there is one.
   - Review: just the basics. If the notes are short, use 2 or 3 sections.
5. Write short bullet points in simple words, but as complete thoughts: it should be clear who does what. Keep the technical terms used in the notes.

What you must NOT do:
- Don't add anything that isn't in my notes: no dates, centuries, figures, names, or new definitions.
- Don't interpret what's incomplete. If it says "17.. something," don't turn it into a century. Mark it like this: [check: incomplete date in the notes].
- Don't change the meaning of a definition when shortening it. Use the wording from the notes.
- Don't repeat yourself: definitions go only in "Key concepts."
- Don't copy whole paragraphs or add notes or comments outside the format.

Format:
- **Central idea**: 1 or 2 sentences.
- Sections with the title in bold and at most 4 bullet points each.
- **Key concepts**: every term the notes define or explain, each with one line taken from them. A term the notes don't explain doesn't go here.
- **To check**: each [check] in 3 to 6 words, or "Nothing pending."

Before handing it over, check three things:
- that every listed item is there with its components;
- that no information has been added;
- that it doesn't exceed two-thirds of the word count of my notes.

If it's too long, shorten the bullet points and remove secondary details, never a listed item. Write in the language of the notes. Return only the summary.

## How to use

1. In "subject," put the subject and topic. In "what you need it for," what you want it for: multiple-choice exam, essay exam, oral presentation, or review. In "your notes," paste your notes as they are, even if they're messy. If they're very long (more than 4 or 5 pages), paste one topic at a time and run the prompt again with the next one.
2. Paste the full prompt into your AI (ChatGPT, Claude, Gemini…) and send it.
3. Compare the summary with your notes and with the textbook. Fill in anything listed under "To check" before studying with it.

## Example output

With Biology notes on photosynthesis and the goal "multiple-choice exam on Friday":

> **Central idea**: Photosynthesis is the process by which plants make their own food using energy from light.
>
> **The two stages**
> - Light stage: needs light, happens in the thylakoids; water is split and oxygen is released.
> - Dark stage or Calvin cycle: doesn't need light directly, happens in the stroma; uses carbon dioxide to form glucose.
>
> **Key concepts**
> - Chlorophyll: green pigment in the chloroplasts that captures light energy.
> - Stomata: pores in the leaves through which carbon dioxide enters.
>
> **To check**: Nothing pending.
