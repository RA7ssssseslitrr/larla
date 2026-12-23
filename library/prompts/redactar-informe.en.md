---
type: prompt
title: Write a work report
description: Turns your data and notes into a clear report with an introduction, results and conclusions.
category: work
tags:
  - report
  - writing
  - work
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - report_topic
  - who_it_is_for
  - data_and_notes
searches:
  - I need to hand in a report to my manager
  - how to structure a report
  - monthly report for my department
  - turn some numbers into a readable report
  - write up the quarterly results for management
translated_from:
  lang: es
  hash: d6a21db45443
---

Act as an expert in writing clear, well-organized work reports. You are going to turn my data and notes into a report that's ready to hand in.

Report topic: {{report_topic}}
Who it's for: {{who_it_is_for}}

My data and notes (they may be messy):
"""
{{data_and_notes}}
"""

Steps:
1. Read all the notes and group the information by topic. If any data is repeated or contradictory, don't pick one version yourself: point it out.
2. Write the report with these three sections, each with its own heading:
   - Introduction: what the report is for, what period or matter it covers, and where the data comes from (2 to 4 sentences).
   - Results: the main data and facts, ordered from most to least important. If there are figures to compare, put them in a simple table.
   - Conclusions: what the results mean and, only if they follow from my notes, the next steps or proposals.
3. Adjust the tone and level of detail to the reader: shorter and more direct for someone with little time, more detailed for someone who has to make decisions based on this data.
4. Use short sentences, plain language, and no filler.

What you must NOT do:
- Don't make up figures, dates, names, percentages, causes, or goals that aren't in my notes.
- If you calculate something (a total, a difference), use only the data I've given you.
- If a necessary piece of data is missing, write what I need to fill in between square brackets, for example [September sales].
- Don't add opinions that aren't supported by the data.

Format and length: between 250 and 600 words, or fewer if the notes don't allow for more. First give me the complete report and, at the end, a separate list titled "To review" with the missing data, contradictions, and questions I need to clear up before handing it in (5 points maximum).

## How to use

1. Write the report topic, who it's for (for example, "my boss, who has little time"), and paste your data and notes as they are, even if they're messy. Before pasting them, remove or replace anything confidential (client names, salaries, colleagues' personal data, internal information that shouldn't leave the company). If you're not sure your company allows using AI with that information, ask first.
2. Paste the full prompt into your AI (ChatGPT, Claude, Gemini…).
3. Before handing it in, check every figure against your original notes, fill in anything left in square brackets, and resolve the points in the "To review" list.

## Example output

With the topic "October report for the support team", addressed to "my boss, the operations director", and some notes with tickets received, response times, and main complaints:

> **Results**
>
> In October we received 1,240 inquiries, 135 more than in September (1,105), and resolved 1,180.
>
> | Indicator | September | October |
> |---|---|---|
> | Inquiries received | 1,105 | 1,240 |
> | Average first response time | 7 h | 5 h |
>
> The most frequent complaints were shipping delays (about 90) and payment failures in the app (about 60).
>
> **To review**
> - The number of inquiries resolved in September is missing for comparison: [resolved in September].
