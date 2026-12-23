---
type: prompt
title: Weekly study plan
description: Builds a realistic week-by-week schedule for several subjects based on your free time.
category: study
tags:
  - study-plan
  - schedule
  - organization
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_subjects
  - free_time
  - plan_length
searches:
  - organize my study hours for the week
  - schedule to study several subjects
  - how do I plan my semester
  - study timetable that fits around my job
  - I work full time and need a revision timetable
translated_from:
  lang: es
  hash: 8d9b77cb7d80
---

Act as an expert in study planning. Prepare a realistic weekly study plan using the following information.

Subjects or courses (with exam or assignment due dates, if I have them, and which ones I find hardest):
"""
{{your_subjects}}
"""

Free time I have to study:
"""
{{free_time}}
"""

Plan length: {{plan_length}}.

How to do it:
1. Work out how many real hours I have per week based on my free time. Don't use any day or time slot I haven't given you.
2. Split those hours across all the subjects: give more time to the ones I find hardest and to the ones with an earlier exam or deadline.
3. Organize the time into blocks of 45 to 90 minutes with short breaks, and leave at least one free slot each week as a buffer for the unexpected.
4. Give each block a specific task (for example, "do the exercises for the unit", "summarize notes", "review with practice questions"), not just the subject name. In the weeks leading up to an exam, assign more blocks to reviewing that subject.
5. If there isn't enough time for everything, say so clearly and suggest what to prioritize. Don't promise me that I'll pass with this plan.
6. Don't make up exam dates, topics, number of units or schedules. If something is missing, write what I need to fill in between square brackets, for example [Chemistry exam date], and carry on with the plan.

Response format:
- One line with the total weekly hours and how many go to each subject.
- One table per week with the columns: Day | Time slot | Subject | Task. If the plan lasts more than 3 weeks, show a typical week as a table and then, in a list, what changes each week.
- At the end, 3 short tips for sticking to the plan and, at most, 3 questions about any missing information.

Use simple language and keep it to about 700 words.

## How to use

1. In "your subjects" write your subjects with their exam or due dates and which ones you find hardest; in "free time", the days and times you can study; in "plan length", how many weeks you want to plan.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and, if it asks you questions at the end, answer them so it can adjust the plan.
3. Before following it, fill in anything left in square brackets and check that it hasn't scheduled study time when you're not available.

## Example output

With Statistics (exam on January 15, I find it hard), Economic History (exam on January 20) and English (essay every Friday), studying Monday to Friday from 18:00 to 21:00 and Saturday from 9:00 to 13:00, for 6 weeks:

> **Total: 19 hours per week** → Statistics 8 h, Economic History 6 h, English 3 h, free buffer 2 h.
>
> **Typical week**
>
> | Day | Time slot | Subject | Task |
> |---|---|---|---|
> | Monday | 18:00–19:30 | Statistics | Do the exercises for this week's unit |
> | Monday | 19:45–21:00 | Economic History | Summarize class notes |
> | Thursday | 18:00–19:00 | English | Write a draft of Friday's essay |
> | Saturday | 11:30–13:00 | Free | Buffer for anything that fell behind |
>
> **Week 5:** 2 hours move from History to Statistics to review with practice exams before January 15.
