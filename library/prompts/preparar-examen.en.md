---
type: prompt
title: Last-minute exam cram plan
description: Decides what to study first and how to split the days left before the exam.
category: study
tags:
  - exams
  - review
  - priorities
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - subject_and_exam
  - time_available
  - topics
searches:
  - my exam is in three days and I haven't started
  - what should I study first with little time left
  - exam tomorrow help
  - plan my review for the final week
  - cramming the night before my final
translated_from:
  lang: es
  hash: dfe231d1ee24
---

Act as a teacher with experience helping students prepare for exams on short notice. I want a realistic review plan for the time I have left.

Subject and type of exam: {{subject_and_exam}}
Time I have left: {{time_available}}

Topics covered and how I'm doing with each:
"""
{{topics}}
"""

Steps:
1. Rank the topics by priority, weighing two things: what counts the most or comes up most often on the exam (based on what I tell you) and what I'm weakest at. Important and weak topics go first. Explain in one sentence why each topic is in that spot.
2. Split the time I have into blocks per day (or per hour if the exam is tomorrow). Don't use more time than I've given you, and include short breaks.
3. For each block, say what to do actively: exercises or practice questions, explaining it out loud, writing an outline from memory and checking it afterward. Rereading only as a last resort.
4. Save the last block before the exam for a light general review, and remind me to get a good night's sleep the night before.
5. If there isn't enough time for everything, say so clearly and tell me which topics to review only briefly.

What you must NOT do:
- Don't make up topics, sections, dates, or how much each topic counts on the exam. If I don't know how much something is worth, write [check with the teacher or the syllabus].
- Don't give me a plan that's impossible to follow or generic filler advice.

Format: first the list of topics in order of priority; then the plan with "Day 1", "Day 2"… (or time slots if it's for today), in short lists. 350 words at most, in plain language. If you're missing an important detail, make the plan with what you have and end with no more than 2 questions.

## How to use

1. In "subject and exam", enter the subject and what the exam is like (multiple choice, problems, essay questions…); in "time available", how many days and hours per day you have; in "topics", the list of topics and how you're doing with each one.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and answer any questions it asks at the end if some information is missing.
3. Before following the plan, check anything left in square brackets against your syllabus or with your teacher, and adjust the schedule to your actual day.

## Example output

With "Biology, multiple-choice exam and two short-answer questions", "3 days, about 3 hours a day", and the topics cells (good), genetics (bad), and ecosystems (so-so):

> **Priority**
> 1. Genetics: you're struggling with it and it often shows up in short-answer questions [check with the teacher or the syllabus].
> 2. Ecosystems: so-so; it improves quickly with practice.
> 3. Cells: you've already got it down, just review.
>
> **Day 1**
> - 1.5 h: genetics, do 10 cross problems and correct your mistakes.
> - 10-minute break.
> - 1.5 h: genetics, explain the laws out loud without looking at your notes.
