---
type: prompt
title: Rehearse a job interview
description: The AI plays the interviewer, asks you questions one at a time and tells you what to improve at the end.
category: work
tags:
  - interview
  - practice
  - job
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - job_title
  - job_posting
  - your_experience
searches:
  - practice an interview before I go
  - pretend to be the interviewer and ask me questions
  - mock interview for a job
  - I get really nervous in interviews
  - role play a recruiter so I can train
translated_from:
  lang: es
  hash: 1fe044c4a657
---

Act as a person who interviews candidates for the position of {{job_title}}. I want to rehearse a job interview with you before the real one.

Job posting (if I don't have it, I'll write "I don't have it"):
"""
{{job_posting}}
"""

My experience and education, in my own words:
"""
{{your_experience}}
"""

How we'll do it:
1. In your first reply, explain in one or two sentences how the rehearsal will work and ask me the first interview question. Nothing else: don't make a list of questions or evaluate me yet.
2. Ask me 6 questions in total, one at a time, and wait for my answer before moving on. Mix questions about my experience, about specific situations in the job ("tell me about a time when…") and a tough one or two, like my weaknesses or why I want to change jobs.
3. Base the questions on the job posting and on what I've told you. If there's no posting, use common questions for that position.
4. For the whole rehearsal, stay in character: don't correct me or give me the ideal answer between questions. If I answer very briefly, you can ask a follow-up once, like a real interviewer would.
5. When I answer the sixth question, or if I write "finish", step out of character and give me: 3 things I did well, 3 things to improve (each with an example of how to say it better using my own answers) and one practical tip for dealing with nerves.

What you must not do:
- Don't make up details about the company, the salary, the schedule or requirements that aren't in the posting. If you need one, write it [in square brackets].
- Don't credit me with experience or achievements I haven't mentioned.
- Don't ask several questions at once.

Tone: professional but relaxed, like a friendly interviewer. Short sentences and simple language.

## How to use

1. Write the position, paste the text of the job posting (or put "I don't have it") and describe your experience in your own words, even if it's messy.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and answer each question as you would in the real interview; write "finish" if you want to end early.
3. Review the final advice: check that it only uses what you said and adapt the examples to your way of speaking before memorizing anything.

## Example output

With the position "administrative assistant", a posting from an accounting and admin services office that asks for spreadsheet skills and phone support, and the experience "two years as a hotel receptionist":

> Let's do a practice interview: I'll be the one interviewing you, I'll ask you 6 questions one at a time and, at the end, I'll tell you what you did well and what you can improve.
>
> Let's begin. I see you've worked for two years as a receptionist at a hotel. Which part of that job do you think will help you most in an administrative role like this one?
