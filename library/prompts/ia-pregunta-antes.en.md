---
type: prompt
title: Have the AI ask me before answering
description: Makes the AI ask you the questions it needs first instead of making up what is missing.
category: ai-setup
tags:
  - questions
  - context
  - better-answers
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - what_you_need
  - what_you_already_know
searches:
  - the AI makes things up because I gave no details
  - make it ask me what it needs to know
  - generic answers that don't fit my case
  - get chatgpt to ask for details first
  - have chatgpt interview me before it replies
translated_from:
  lang: es
  hash: c726f0f5eadf
---

I want you to help me with a task. Before answering, ask me the questions you need so you can give me an answer designed for my situation, not a generic one.

What I need:
"""
{{what_you_need}}
"""

What I can already tell you:
"""
{{what_you_already_know}}
"""

How to do it:
1. Read what I need and what I've already told you. Sum up in a single sentence what you understand I want.
2. Think about what information you're missing to do it well. For example: who it's for, what I want it for, deadline, budget, length, tone, or what I've already tried. Don't ask anything that's already answered above.
3. Ask me between 3 and 7 questions, numbered and ordered from most to least important. Each question should be short and in plain language. If it helps, add an example answer in parentheses.
4. If my request is unclear or could mean different things, start by asking me which of those options I want.
5. In this reply, do NOT do the task yet: no drafts, no lists of ideas, no advice. Don't assume or make up any details about me or my situation.
6. End with a line telling me I can answer only the questions I know, and that anything still missing you'll leave [in square brackets] for me to fill in.

When I reply, do the task using my answers. If anything is still missing, don't make it up: leave it [in square brackets] or ask me about it at the end.

Format for this first reply: the sentence with what you understood, the numbered questions, and the closing line. 200 words at most.

## How to use

1. In "what you need", describe the task in your own words; in "what you already know", add any details you already have or write "nothing yet".
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and answer its questions, even if only the ones you know.
3. When it gives you the final result, check anything left [in square brackets] and fill it in before using it.

## Example output

With "A meal plan for the week" and "There are four of us at home, two are kids":

> I understand you want a seven-day meal plan for a family of four with two kids.
>
> 1. Which meals of the day do you want to include? (just dinners, lunch and dinner…)
> 2. Are there any allergies or foods someone doesn't eat?
> 3. How much time can you spend cooking each day? (about 30 minutes)
> 4. How old are the kids?
>
> Just answer what you know; anything missing I'll leave [in square brackets] for you to fill in.
