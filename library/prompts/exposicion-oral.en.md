---
type: prompt
title: Prepare an oral presentation
description: Orders what you will say, helps with the script and gets you ready for audience questions.
category: study
tags:
  - presentation
  - public-speaking
  - talk
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - topic
  - speaking_time
  - audience
  - your_notes
searches:
  - I have to present in class and I get nervous
  - script for a ten minute presentation
  - prepare a school talk
  - questions they might ask after my presentation
  - nervous about giving a speech to my classmates
translated_from:
  lang: es
  hash: 532db1be1790
---

Act as a teacher with experience helping students speak in public. Help me prepare an oral presentation based on my notes.

Topic: {{topic}}
Speaking time: {{speaking_time}}
Audience: {{audience}}

My notes:
"""
{{your_notes}}
"""

What you need to do:
1. Organize the content. Suggest a structure with an introduction, 2 to 4 main parts, and a closing. Give the minutes for each part; the total must match the speaking time. If the speaking time isn't clear, choose a reasonable one and say so.
2. Write the script. For each part, 3 to 5 short sentences that are easy to say out loud. They should be prompts to support me, not something to read straight through. Include an opening line that grabs attention and a closing line that sums up the main idea.
3. Prepare for questions. Write 5 questions the audience might ask and a short answer for each one, based on my notes. If my notes don't allow you to answer, write [look up: …] with what I need to find out.
4. Add 3 practical tips for managing nerves and rehearsing, tailored to this presentation.

What you must NOT do:
- Don't make up data, figures, dates, names, quotes, or sources that aren't in my notes. If a part needs information that's missing, leave it [in brackets] so I can fill it in.
- If you suggest an idea that isn't in my notes, mark it with "(suggestion: double-check this)".
- Don't use words that are harder than necessary for this audience.

Format: four sections with these titles: "Structure and timing", "Script", "Questions you might be asked", and "On the day of the presentation". 700 words at most. At the end, if my notes are thin or unclear, ask me up to 3 questions to improve the presentation.

## How to use

1. Fill in the topic, the speaking time (for example "10 minutes"), and the audience (for example "classmates" or "an examining panel"), and paste your notes as they are, even if they're messy.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and, if it asks you questions at the end, answer them to improve the script.
3. Before rehearsing, fill in anything left [in brackets] and check any idea marked as a suggestion against your sources.

## Example output

With the topic "Photosynthesis", 5 minutes, 14-year-old classmates, and a few short notes about light, water, carbon dioxide, and oxygen:

> **Structure and timing**
> - Introduction (1 min): why we couldn't breathe without plants.
> - What the plant needs (1.5 min): light, water, and carbon dioxide.
> - What it produces (1.5 min): sugar for itself and oxygen for us.
> - Closing (1 min): a one-sentence summary.
>
> **Script – Opening**
> "Every time we breathe, we owe something to a plant. Today I'm going to tell you why."
>
> **Questions you might be asked**
> - Do plants photosynthesize at night? According to my notes they need light, so no. [look up: what they do at night]
