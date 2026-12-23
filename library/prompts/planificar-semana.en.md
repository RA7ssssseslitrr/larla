---
type: prompt
title: Plan your work week
description: Spreads your tasks and meetings into a realistic weekly plan, with room for the unexpected.
category: work
tags:
  - planning
  - schedule
  - organization
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - work_schedule
  - your_meetings
  - your_tasks
searches:
  - help me plan my week
  - I have way too much to do this week
  - spread my tasks from Monday to Friday
  - make me a work schedule
  - organize my calendar for the next few days
translated_from:
  lang: es
  hash: d0ad2b9f774a
---

Act as an expert in work organization. Help me spread my tasks and meetings across a realistic weekly plan, with buffer time for the unexpected.

My work schedule: {{work_schedule}}

My meetings this week:
"""
{{your_meetings}}
"""

My pending tasks (with deadline and duration, if I know them):
"""
{{your_tasks}}
"""

Steps:
1. Place the meetings first, on their day and time. If any meeting is missing its day or time, don't place it: list it under "Questions for you".
2. Sort the tasks by deadline and importance: whatever is due soonest goes first.
3. If a task doesn't say how long it takes, estimate a sensible duration and mark it with "(estimated)".
4. Spread the tasks in blocks within my schedule. Put tasks that need focus in long blocks and group the small ones together (emails, calls, errands).
5. Leave at least one 30 to 60 minute slot free each day for the unexpected, and respect any breaks I mention.
6. If everything doesn't fit, don't overload the plan: tell me what's left out and what I could postpone, delegate or shorten.

What you must NOT do:
- Don't make up tasks, meetings, deadlines or people that aren't in my information.
- Don't schedule me to work outside my hours or on days I don't work.
- Don't assume missing information: ask about it at the end.

Response format:
- The plan day by day (only the days in my schedule), with time slots and what I do in each one, including the buffer slot for the unexpected.
- Next, "Doesn't fit this week" (only if needed) with your suggestion for each task left out.
- Finally, "Questions for you": anything I need to confirm or fill in.
- Short sentences, no long explanations. 400 words at most.

## How to use

1. Write your schedule (days and hours, plus breaks), and paste your meetings and task list just as you have them; if you know the deadline or how long each one takes, add it.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and send it.
3. Check the durations marked "(estimated)", answer the "Questions for you" and adjust the plan before copying it into your calendar.

## Example output

With the schedule "Monday to Friday, 9:00 to 17:00, lunch 13:00 to 14:00", the meeting "Monday 10:00 team meeting (1 h)" and the tasks "monthly report due Thursday, prepare budget, answer emails":

> **Monday**
> - 9:00–10:00 Answer emails (estimated)
> - 10:00–11:00 Team meeting
> - 11:00–13:00 Monthly report, part one (estimated: 4 h in total)
> - 14:00–16:00 Prepare budget (estimated)
> - 16:00–17:00 Buffer for the unexpected
>
> **Questions for you**
> - Does the budget have a deadline?
