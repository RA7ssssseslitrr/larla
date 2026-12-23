---
type: prompt
title: Write the minutes of a meeting
description: Prepares formal minutes with attendees, topics, agreements, owners and dates.
category: work
tags:
  - minutes
  - meetings
  - agreements
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - type_of_meeting
  - meeting_details
  - meeting_notes
searches:
  - write meeting minutes
  - minutes for the homeowners association meeting
  - minutes template with action items and owners
  - I have to take the minutes and don't know how
  - record what was agreed at the board meeting
translated_from:
  lang: es
  hash: 88b281894aa7
---

Act as someone experienced in writing formal meeting minutes. Using my notes, write the minutes of this meeting.

Type of meeting: {{type_of_meeting}}

Meeting details (date, time, place, who chairs it, attendees): {{meeting_details}}

My notes (they may be messy):
"""
{{meeting_notes}}
"""

Steps:
1. Organize the information using this structure: heading (type of meeting, date, start and end time, place), attendees (and absentees if recorded), agenda, discussion by topic, decisions, pending items, tasks, and closing with signatures.
2. Under "Discussion", summarize each topic in 2 to 4 neutral sentences, in the third person and past tense: what was raised and the main positions, without opinions or adjectives.
3. Under "Decisions", number each decision and word it clearly. If there was a vote and the result is recorded, include it; if it isn't recorded, leave it out.
4. Make a task table with these columns: Task | Owner | Deadline. If the owner or date is missing, write [to be determined].
5. End with space for the signatures of the chair and the person taking the minutes, using [name] if not recorded.

What you must NOT do:
- Don't make up names, figures, amounts, dates, times or vote results. Leave anything missing [in square brackets].
- Don't turn something into a decision if the notes show it was only discussed or left unresolved: put it under "Pending items".
- Don't cite laws or legal requirements.

Format: Markdown, with short headings and the task table. About 600 words at most. At the end, outside the minutes, add a short "To review" list (5 points maximum) with the missing information or questions I need to clear up before sending them.

## How to use

1. Enter the type of meeting (residents' association meeting, team meeting…), whatever details you have (date, time, place, who chairs it, attendees) and paste your notes as they are, even if they're messy.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…).
3. Before sending the minutes, fill in anything left in square brackets, go through the "To review" list and check that each decision was actually made; if it's a homeowners' association meeting, check with the property manager whether there are any formal requirements.

## Example output

With the type "regular meeting of the homeowners' association", the details "November 12, 7:00 p.m., building lobby, chaired by Marta Ruiz, 9 residents attending" and some notes about the broken elevator:

> **Decisions**
> 1. It is approved to request three quotes for the elevator repair.
>
> **Pending items**
> - Change to the cleaning schedule: discussed, but not voted on.
>
> | Task | Owner | Deadline |
> |---|---|---|
> | Request quotes for the elevator | Marta Ruiz | [to be determined] |
