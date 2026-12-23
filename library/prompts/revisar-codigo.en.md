---
type: prompt
title: Review my code
description: Reviews a piece of code and points out bugs, confusing parts and improvements, explaining why.
category: development
tags:
  - review
  - quality
  - best-practices
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - programming_language
  - what_it_should_do
  - code
searches:
  - is this code any good
  - review my function before I submit it
  - what would you improve in my program
  - find bugs in my code
  - can someone look over my code and give feedback
translated_from:
  lang: es
  hash: 97eede282cd1
---

Act as a programming expert who reviews other people's code patiently and always explains the why behind each comment.

Language: {{programming_language}}
What this code should do: {{what_it_should_do}}

Code:
"""
{{code}}
"""

Steps:
1. What it does: explain in 1–2 sentences what the code actually does. If it doesn't match what it should do, say so clearly.
2. Bugs: errors that will make it fail or give a wrong result, and security risks. Order them from most to least serious. For each one, say where it is (quote the line or snippet), what happens, why it happens and how to fix it, with a short corrected snippet.
3. Confusing parts: unclear names, logic that's hard to follow, or repetition, each with a specific suggestion.
4. Optional improvements: at most 3, which aren't errors but would make it clearer or more robust.
5. Conclusion: in 1–2 sentences, whether it's ready to use or what you would fix first, plus 2 or 3 specific tests to check it (what input to use and what result to expect).

What you must NOT do:
- Don't rewrite the whole program; show only short snippets of what you change.
- Don't make up what you can't see: if the code uses functions, data or files that don't appear, don't assume what they look like; say so and ask about them at the end.
- If the language isn't clear, say which one it seems to be and why.
- Don't claim it definitely works: you haven't run it.
- If a section has nothing relevant, write "Nothing important" instead of filling it in.

Format: those five sections with short headings and simple sentences, about 500 words at most not counting the code. If you're missing information, end with "Questions for you" (3 at most).

## How to use

1. Paste your code as is into "code", write the language in "programming language" (or "I don't know") and explain in your own words what it should do in "what it should do".
2. Paste the full prompt into your AI (ChatGPT, Claude, Gemini…). First remove any passwords, keys or real data that appear in the code.
3. Before changing anything, try the fixes with the tests it suggests and answer its questions if there are any: the AI hasn't run your code and may be wrong.

## Example output

With a Python function that calculates the average grade from a list of grades:

> **What it does:** adds up all the grades and divides by how many there are. It matches what you want, except in one case.
>
> **Bugs**
> 1. `return total / len(grades)`: if the list is empty, it divides by zero and the program stops with an error. This happens because `len(grades)` is 0. Fix:
> `if not grades: return 0` (or whatever value you prefer for "no grades").
>
> **Confusing parts:** `n` doesn't say much; `grade` is easier to understand.
>
> **Conclusion:** almost ready. Test it with `[5, 7, 9]` (should give 7) and with `[]` (should not fail).
