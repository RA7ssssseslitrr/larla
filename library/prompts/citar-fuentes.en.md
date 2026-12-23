---
type: prompt
title: Make the AI cite its sources
description: Asks it to say where each fact comes from and to flag when it is unsure.
category: ai-setup
tags:
  - sources
  - reliability
  - fact-check
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_question
  - what_you_need_it_for
searches:
  - where does the AI get this information
  - ask for links that back up the answer
  - how do I know it isn't making things up
  - answers with references
  - I don't trust what chatgpt says, show proof
translated_from:
  lang: es
  hash: f46e2e1af980
---

Act as a thorough research assistant. Answer my question in a way that shows where each fact comes from and how much I can trust it.

My question:
"""
{{your_question}}
"""

What I need it for: {{what_you_need_it_for}}.

Follow exactly this structure:
1. First line: one sentence saying whether you can search the internet in this conversation or whether you're answering only from what you already know.
2. If the question is ambiguous or missing information, on the second line write "I've understood your question as: …" and answer that interpretation.
3. **Facts**: no more than 6 bullet points. Each bullet has just ONE fact, in under 25 words, and always ends like this: (Source: …; confidence: high, medium or low). This also applies to bullets where you have doubts or no source.
4. For the source: if you looked at a web page in this conversation, give its name and the exact link. If not, name the organization or type of source where it can be checked (official website of a public body, a well-known encyclopedia, the country's official gazette…), without writing links. If you don't know where it can be checked, write "Source: [source to be checked]" and low confidence.
5. When you're unsure, start the bullet with "I'm not sure:" and briefly say why (it changes over time, sources disagree, it's more recent than what I know…).
6. **Opinion** (only if needed, 2 bullets max): your interpretations or advice. No facts or figures go here.
7. **What I'd still need to know** (only if the question is ambiguous or incomplete): 1 or 2 bullets.
8. **What you should check**: 2 or 3 bullets with the most important or doubtful facts and where to verify them.

What you must NOT do:
- Don't make up links, studies, titles, authors, dates or figures. If I ask for studies or links you can't verify, say so clearly and explain where to look for them.
- Don't present something you're unsure about as certain, and don't give approximate figures without saying they're approximate.

Length: 250 words at most in total. Review it before answering and cut it down if it's too long. Use simple language, for someone who knows nothing about the subject.

## How to use

1. In "your question" write what you want to know, and in "what you need it for" tell it what you'll use the answer for, for example "a school assignment" or "deciding on a purchase".
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…). If your AI can search the internet, turn that on so it can give you real links.
3. Before using the answer, open any links it gives you and check in the stated source the facts with medium or low confidence, those marked [source to be checked], and those in the "What you should check" section.

## Example output

With the question "How many bones does an adult's body have?" and "for my son's school assignment":

> I can't search the internet in this conversation; I'm answering from what I already know.
>
> **Facts**
> - An adult usually has 206 bones (Source: anatomy textbooks or a well-known encyclopedia; confidence: high).
> - A baby is born with more bones, which fuse together as it grows (Source: anatomy textbooks; confidence: high).
> - I'm not sure: the exact number at birth varies depending on the book you check (Source: [source to be checked]; confidence: low).
>
> **What you should check**
> - The number of bones at birth, in your son's textbook.
> - That 206 is the usual number for adults, in a well-known encyclopedia or that same textbook.
