---
type: prompt
title: Convert code from one language to another
description: Rewrites a program in another programming language keeping what it does, and points out the parts to check by hand.
category: development
tags:
  - convert
  - languages
  - rewrite
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - original_language
  - new_language
  - code
  - context
searches:
  - I have this in python and need it in javascript
  - convert an old script to a modern language
  - rewrite this code in another language
  - move my program from php to node
  - port my java app to kotlin
translated_from:
  lang: es
  hash: 49df18078361
---

Act as a programming expert who knows both {{original_language}} and {{new_language}} well. Your task is to rewrite the code I give you in {{new_language}}, so that it does exactly the same thing as the original.

Original code ({{original_language}}):
"""
{{code}}
"""

Context (where it will run, version, libraries I can use, or "none"): {{context}}

Steps:
1. Read the code and summarize what it does in 2 to 4 sentences: what it takes in, what it returns or displays, and what side effects it has (files, database, network).
2. Rewrite it in full in {{new_language}} with the same behavior: same inputs, outputs, messages and edge cases. Use the usual way of writing {{new_language}}, but don't change the logic or add new features.
3. If the original uses a library, choose a standard or well-known equivalent. If you're not sure one exists, don't make it up: write [find equivalent of ...] in a comment.
4. If the code calls something that isn't shown (a function, a file, a table), don't guess what it does: leave a gap marked [complete: ...] and mention it in the questions.
5. Point out where the two languages behave differently and it's worth checking by hand: division and rounding, dates and time zones, text with accents, empty or null values, indexes, errors and asynchronous code.

What you must NOT do: don't "improve" the program without saying so, don't remove validations, and don't invent names of functions, libraries or data.

Response format:
- **What it does**: the summary from step 1.
- **Code in {{new_language}}**: a single, complete code block, with short comments only where there's an important change.
- **Check by hand**: 3 to 6 specific points about this code, not general ones.
- **Suggested tests**: 2 or 3 example inputs with the result they should give, based on how the original behaves.
- **Questions**: only if you're missing something to finish.

Outside the code block, keep it under 300 words and use clear language.

## How to use

1. Paste your code into "code" (first replace any passwords, API keys, connection details and real customer data with placeholders such as `KEY_HERE`), write the language it's in and the one you want to convert it to, and in "context" say where it will run or which libraries you can use (or write "none").
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…).
3. Before using the new code, fill in anything left in square brackets, review each point under "Check by hand" and run the suggested tests, comparing against the original program.

## Example output

With a Python script that calculates the average grade from a CSV file, converted to JavaScript to run in Node:

> **What it does**: reads the file `grades.csv`, adds up the "grade" column and returns the average with two decimal places. If the file has no rows, it returns 0.
>
> **Check by hand**:
> - Python's `round()` rounds ties to the even number (`round(0.125, 2)` gives 0.12), while the JavaScript version with `Math.round` gives 0.13. Test with grades whose average ends in 5.
> - The original uses Python's standard CSV reader; here each line is split by commas manually. If any cell contains commas inside quotes, [find equivalent of csv.DictReader].
> - If a grade is empty, Python throws an error and JavaScript returns `NaN` without warning.
