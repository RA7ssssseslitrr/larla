---
type: prompt
title: Summarize a long document
description: Pulls the main points out of a report, a PDF or a long document so you don't have to read it all.
category: work
tags:
  - summarize
  - documents
  - reading
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - document
  - what_you_need_it_for
searches:
  - summarize a 40 page PDF
  - I don't have time to read this report
  - tell me the important parts of this document
  - key ideas from a long text
  - give me the gist of this huge file
translated_from:
  lang: es
  hash: 150dca4d2950
---

Act as an expert at reading long documents and explaining them clearly. I'm going to give you a document, and I want to understand what matters without having to read all of it.

Document:
"""
{{document}}
"""

What I need it for: {{what_you_need_it_for}}

Steps:
1. Read the whole document before writing. Only if it is cut off, incomplete or jumbled (for example, copied from a PDF), say so in one line at the start and summarize only what is there. If it is complete, don't add any opening note.
2. Pick only what matters most for what I need. You don't have to cover everything.
3. Use the document's own words for proposals, tasks and figures. If it says "review", don't write "increase". If it says "62%", don't write "almost everyone".
4. If what I need to know isn't there, say so clearly: "The document doesn't say."

What NOT to do:
- Don't make up figures, dates, names, job titles, deadlines or conclusions.
- Don't add causes, comparisons, intentions or advice that the document doesn't state. If connecting it to my situation adds a lot of value, do it only once and mark it with "(my reading)".
- Don't use technical terms without explaining them in a few words.

Format (short, simple sentences):

**What it's about:** one or two sentences.
**Main ideas:** 3 to 5 bullet points, from most to least important for what I need. Each one under 15 words.
**Key facts:** at most 4 bullet points. Give only the fact exactly as written and what it refers to, without repeating the ideas. If there are no facts, write "No specific facts."
**What you need to do or decide:** at most 3 bullet points with what the document asks for. If it doesn't ask for anything, write "The document doesn't ask for anything specific."
**Questions or unclear parts:** at most 2 bullet points with what's missing and what you would ask.
**In one sentence:** a single sentence under 25 words with the most important idea. Don't exaggerate or add anything.

Total length: between 170 and 250 words. Before answering, count the words. If you go over 250, remove bullet points from "Key facts" and "Questions" until you're under the limit.

## How to use

1. In "document", paste the full text (copied from the PDF, the email or the report). In "what you need it for", describe your situation or what you want to know in one sentence. If the document is confidential or contains other people's personal data, check first whether your company allows using AI with it, or remove that data.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…). If the document is very long, you can also attach the file and write "the attached document" in the blank.
3. Before using the summary, check the important figures, dates and deadlines against the original. Pay attention to anything marked "(my reading)" and to "The document doesn't say."

## Example output

With the minutes of a residents' meeting and "I want to know how much I have to pay for the special assessment and when":

> **What it's about:** These are the minutes of the residents' meeting on November 20, 2026. They record the agreements about the roof, the elevator and other rules.
>
> **Main ideas:**
> - Repairing the entire roof because of leaks is approved.
> - It will be paid with a special assessment (a payment separate from the regular fee).
> - The amount per home will be announced once a quote is chosen.
>
> **Key facts:**
> - Attendees: 14 of the 24 owners.
> - Quotes received for the roof: three.
>
> **What you need to do or decide:**
> - The document doesn't ask for anything specific.
>
> **Questions or unclear parts:**
> - How much to pay and when: the document doesn't say. Ask the property manager when the quote will be chosen.
>
> **In one sentence:** The special assessment is approved, but the amount and payment date are not yet known.
