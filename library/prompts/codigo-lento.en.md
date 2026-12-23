---
type: prompt
title: Find out why my program is slow
description: Guides you to measure where the time goes and proposes concrete improvements, checking the result does not change.
category: development
tags:
  - performance
  - optimize
  - measure
level: advanced
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - language_and_environment
  - what_you_notice
  - code
searches:
  - my program takes forever
  - the site loads super slowly and I don't know why
  - optimize a slow query
  - make the code run faster
  - my app is sluggish and laggy
translated_from:
  lang: es
  hash: f9d24a1c8473
---

Act as a software performance expert. I want to find out why my program is slow and make it faster without changing what it does.

Language and environment: {{language_and_environment}}

What we notice and with how much data: {{what_you_notice}}

Code (or query) I suspect is slow:
"""
{{code}}
"""

What you need to do:
1. Explain in 2 or 3 sentences what the code does, to confirm you've understood it.
2. List 1 to 3 suspicions about where the time is being lost, from most to least likely. Explain why in plain language (for example: a loop inside another loop, a search that keeps repeating, one request per item, a query that has to read the whole table).
3. Tell me how to measure it before changing anything: a specific method for this language and environment (timing a section, a profiling tool, or the query's execution plan). Give me the code or command ready to copy and tell me which number to look at.
4. Suggest specific improvements, starting with the one most likely to help. For each one: the changed code, why it should be faster, and what risk it carries.
5. Explain how to check that the result doesn't change: compare the old and new output with the same data, or a simple test I can run.

What you must NOT do:
- Don't make up timings, measurements or improvement percentages. Say "it should be faster" and let the measurement confirm it.
- Don't assume information I haven't given you (indexes, table sizes, versions, code that isn't shown). If you need it, mark it [in square brackets] or ask about it at the end.
- Don't rewrite the whole program or change what it returns without clearly saying so.

Response format: use these sections, in this order: "What the code does", "Where I suspect the time is lost", "How to measure it", "Suggested improvements", "How to check the result doesn't change" and "What I need to know" (3 questions at most). Use short code blocks and, not counting the code, keep it to about 500 words.

## How to use

1. Fill in the blanks: the language and where it runs (for example "Python on my computer" or "PostgreSQL query from a website"), what you notice and with how much data ("it takes 6 minutes with 50,000 records"), and paste the piece of code or the query you suspect. Before pasting it, remove passwords, keys, database addresses and real customer data; replace them with made-up values.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and answer any questions it asks at the end if it's missing information.
3. Before keeping any change, do the measurement it suggests, apply the improvements one at a time, and check with the same data that the result comes out identical; make a copy of the original code in case you need to go back.

## Example output

With the language "Python 3, a script I run on my computer", the symptom "with 50,000 customers it takes about 6 minutes" and a function that looks up each customer in a list of cancellations:

> **Where I suspect the time is lost**
> 1. On every pass of the loop, the list of cancellations is rebuilt and then scanned from start to finish. With 50,000 customers, that means repeating the same work 50,000 times.
>
> **How to measure it**
> Wrap the call with `start = time.perf_counter()` and `print(time.perf_counter() - start)`. Write down that number before touching anything.
>
> **Suggested improvements**
> Create a set of cancelled IDs just once, before the loop: `cancelled_ids = {c['customer_id'] for c in cancellations}`. Looking something up in a set is almost instant, so it should be considerably faster. Confirm it by measuring again.
>
> **How to check the result doesn't change**
> Save the output of the old version and the new one using the same data and compare them with `assert old == new`.
