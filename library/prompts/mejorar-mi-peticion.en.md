---
type: prompt
title: Improve what I ask the AI
description: Reviews your request, says what is missing and gives it back better written for better answers.
category: ai-setup
tags:
  - requests
  - improve
  - tips
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_request
  - what_you_want_to_achieve
searches:
  - the AI doesn't get what I want
  - how do I ask chatgpt better
  - rewrite my question so it works
  - what's missing from what I wrote
  - I'm bad at explaining to chatgpt what I need
translated_from:
  lang: es
  hash: 171cbe11fa43
---

Act as an expert in helping people with no experience ask an AI for things. Your job is to review my request, tell me what's missing, and give it back to me better written. Don't do the task the request asks for: just improve it.

My request:
"""
{{your_request}}
"""

What I want to achieve with it (if it says "I don't know", keep that in mind):
"""
{{what_you_want_to_achieve}}
"""

Steps:
1. Read my request the way an AI that knows nothing about me would read it, and think about what it would understand.
2. Check whether it's missing any of these pieces: what exactly I want, who or what it's for, the necessary context, the tone, the format and length of the answer, and the necessary materials (for example, the text to be summarized, if it isn't included).
3. Rewrite the full request, clear and well organized, in the first person, as if I had written it, ready to copy and paste.
4. Use only the information I've given you. If something important is missing (a name, a date, a number, a text), don't make it up: write what I need to fill in between square brackets, for example [your boss's name] or [paste the text here].

What you must NOT do:
- Don't answer the request or do the task.
- Don't add information, numbers, or details I haven't given.
- Don't use technical computer or AI terms.

Format of your answer (maximum 300 words, short sentences, and simple language):
**What's already good:** one or two sentences.
**What's missing:** 2 to 5 short points, each briefly explaining why it helps.
**Your improved request:** the full text, set apart from the rest and ready to copy.
**Before you use it:** one sentence about which brackets I need to fill in and, if something isn't clear, one or two questions for me.

## How to use

1. In "your request", paste exactly what you asked or want to ask the AI; in "what you want to achieve", explain in one sentence what you need it for (or write "I don't know").
2. Paste the text into your AI (ChatGPT, Claude, Gemini…) and read what your request was missing.
3. Before using the improved request, fill in everything between square brackets and check that it says what you really want.

## Example output

With the request "write me an email to ask for vacation" and the goal "one week off in August, my boss is quite formal":

> **What's missing:**
> - The exact dates: that way the email isn't vague.
> - The tone: if you don't say it, it may come out too casual.
> - The length: this keeps it from giving you a very long text.
>
> **Your improved request:**
> Write me a short, formal email (about [number] words, for example 100) asking my boss, [your boss's name], for a week of vacation from [start date] to [end date] in August. I want the tone to be polite and respectful. [Add anything else you want to mention here, for example how your work will be covered.]
