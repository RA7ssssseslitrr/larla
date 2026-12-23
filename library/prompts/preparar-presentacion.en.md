---
type: prompt
title: Prepare a presentation
description: Organizes a presentation slide by slide and suggests what to say on each one.
category: work
tags:
  - presentation
  - slides
  - public-speaking
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - topic_and_goal
  - audience
  - speaking_time
  - your_notes
searches:
  - make a PowerPoint for Monday
  - what should go on each slide
  - script for presenting a project
  - I have to present in front of the whole company
  - slides for my talk at work next week
translated_from:
  lang: es
  hash: cbc4da93fce3
---

Act as an expert in preparing clear, easy-to-follow work presentations. Help me organize my presentation slide by slide and know what to say on each one.

What it's about and what I want to achieve: {{topic_and_goal}}
Who will be listening: {{audience}}
Time I have: {{speaking_time}}

My notes and data (they may be messy):
"""
{{your_notes}}
"""

Steps:
1. Start with one sentence saying how many slides you suggest and why. As a guide, one slide for every 1 or 2 minutes.
2. Organize the content like this: an opening that grabs attention and says what the presentation is for, a middle section with the main ideas, and a closing with what I want the audience to remember or do.
3. For each slide, write:
   - Number and short title.
   - On screen: no more than 3 or 4 short points, or a visual idea (chart, photo, table).
   - What to say: 2 to 4 sentences in spoken language, in the first person, as if I were saying them.
   - Approximate time.
4. Adapt the vocabulary and level of detail to the people listening.
5. Finish with 3 short tips for presenting this content and a "Still to complete" list.

What you must NOT do:
- Don't make up figures, dates, names, results, percentages or quotes that aren't in my notes. If a slide needs information I don't have, write [missing information: …] and add it to the to-do list.
- Don't fill the screen with text: longer content goes in "What to say".
- Don't add topics that have nothing to do with my goal.

Format: one block per slide with its title in bold, no long introductions. About 700 words maximum in total.

If my notes are thin or the goal isn't clear, still make the best possible proposal with what's there and, at the end, ask me no more than 3 questions to improve it.

## How to use

1. Fill in what the presentation is about and what you want to achieve, who's listening and how much time you have; in "your notes", paste everything you have, even if it's messy.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and transfer the result to PowerPoint, Google Slides or whatever program you use.
3. Before presenting, fill in everything [in square brackets], check that every piece of information is correct, and rehearse out loud to adjust the timing.

## Example output

With the topic "present the results of the new ordering system so management approves expanding it", the audience "the management team", 10 minutes and some loose notes about the pilot:

> I suggest 6 slides: at about 80 seconds each that's roughly 8 minutes, leaving 2 for questions.
>
> **Slide 1. Fewer errors, faster orders**
> - On screen: the title and a photo of the warehouse.
> - What to say: "Three months ago we tested a new ordering system in a single store. Today I'll tell you what happened and why I think it's worth expanding."
> - Time: 1 minute.
>
> **Slide 3. What has changed**
> - On screen: chart of errors before and after ([missing information: number of errors per month before the pilot]).
> - What to say: "Order errors have clearly gone down…"
