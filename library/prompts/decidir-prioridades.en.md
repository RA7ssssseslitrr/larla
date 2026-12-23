---
type: prompt
title: Decide what to do first
description: Sorts a long task list by urgency and importance, and tells you what you can drop or hand off.
category: work
tags:
  - priorities
  - tasks
  - productivity
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_tasks
  - time_available
  - your_situation
searches:
  - I have a million things to do and don't know where to start
  - what's most urgent on my list
  - sort my to-do list
  - what can wait until later
  - overwhelmed with tasks, which one comes first
translated_from:
  lang: es
  hash: 3ec772312620
---

Act as an expert in organizing work and helping people set priorities. I'm giving you my to-do list, exactly as I have it written down, and I need to know where to start.

My tasks:
"""
{{your_tasks}}
"""

Time I have available: {{time_available}}.

My situation (what I do, whether anyone can help me, deadlines I know about): {{your_situation}}.

What you need to do:
1. Read the list. If it's messy or has repeated tasks, combine them without changing what they mean.
2. Put each task into one of these four groups: "Do it first" (urgent and important), "Schedule it" (important but not urgent), "Delegate or simplify" (urgent but not very important), "You can drop it" (neither urgent nor important). Next to each task, give a one-line reason.
3. Suggest a concrete plan for the time I have: what I do first, what comes next, without going over that time. Give each step an approximate time and make clear it's your estimate.
4. In "Delegate or simplify", say who to delegate to only if I've mentioned them in my situation. If there's no one, suggest how to make the task quicker or simpler, or write [person to delegate to] if it isn't clear.
5. Don't make up deadlines, dates, people, or consequences that aren't in my information. If you don't know whether a task is urgent, classify it with what you have, mark it with (?), and ask about it at the end.

Response format:
- The four groups as short headings, with bullet points underneath.
- Then, "Your plan" with a numbered list of 5 steps at most.
- At the end, "Questions to fine-tune", with 3 at most and only if needed.

Use simple language, no productivity jargon, and don't go over 400 words.

## How to use

1. Paste your to-do list just as you have it (even if it's messy), write how much time you have, and describe your situation in one or two sentences: what you do, whether someone can help you, and any deadlines you know about.
2. Copy the whole prompt and paste it into your AI (ChatGPT, Claude, Gemini…).
3. Check the tasks marked with (?) and answer the questions at the end so it can adjust the order; the times in the plan are estimates, so change them if you know something takes more or less time.

## Example output

With a list of 7 office tasks, the time "today, about 5 hours" and the situation "office administrator at a small company; Daniel, the intern, can help", here is an excerpt of the answer (the full one places all 7 tasks in the four groups and the plan covers the rest of the 5 hours without going over):

> **Do it first**
> - Monthly report: your boss needs it on Friday and it's what will take you the longest.
> - Call the supplier about the incorrect invoice: it depends on someone else, so it's best to start early. (?)
>
> **Delegate or simplify**
> - Book the meeting room for Thursday: Daniel can take care of it.
>
> **Your plan** (times are an estimate)
> 1. Call the supplier (about 20 minutes).
> 2. Monthly report (about 2 and a half hours).
>
> **Questions to fine-tune**
> - Does the incorrect invoice have a payment deadline?
