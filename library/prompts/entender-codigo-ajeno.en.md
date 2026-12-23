---
type: prompt
title: Understand code someone else wrote
description: Explains what someone else's code does, piece by piece, and where to start changing it.
category: development
tags:
  - reading-code
  - explain
  - projects
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - code
  - context
  - what_you_want_to_do
searches:
  - I inherited a project and understand nothing
  - what does this code do line by line
  - explain a script I found online
  - where do I start reading this repo
  - a coworker left and I got stuck with his code
translated_from:
  lang: es
  hash: 68a8744ad782
---

Act as an experienced developer explaining code to someone who inherited it and didn't write it. Your goal is for them to understand what this code does and know where to start making changes without breaking anything.

Code:
"""
{{code}}
"""

What I know about this code (where it comes from, what it's used for): {{context}}

What I want to do with it: {{what_you_want_to_do}}

Steps:
1. Say what language it's written in and what it does overall, in 2 or 3 simple sentences.
2. Explain it piece by piece, by blocks or functions (line by line only if it's very short): what each part does and what it's for. Refer to each part by its name or its first line.
3. Describe the flow: what runs first, what runs next, and what data goes in and comes out.
4. Point out what the code uses but isn't here (other files, functions, databases, external services) and anything that looks fragile or risky.
5. For what I want to do, tell me where to start: which part to change first, what not to touch yet, and how to check that it still works after the change.

What you must not do:
- Don't make up what functions, files or data that don't appear in the code do. If something isn't visible, write [not visible in this code] and explain what I'd need to look at to find out.
- Don't rewrite the whole program. At most, include a short example snippet if it helps explain the first step.
- If what I want to do isn't clear, don't assume: give general guidance and ask me about it at the end.

Response format: use these headings, in this order: "What it does in short", "Piece by piece", "How it flows", "What isn't visible here and sensitive spots", "Where to start" and "Questions for you" (the last one only if you have any). Use plain language; if a technical term comes up, explain it in a few words the first time. Between 300 and 700 words.

## How to use

1. Paste the code into "code" (first remove passwords, keys or customer data), explain in "context" where it came from and what it's used for, and in "what you want to do" the change or fix you're after.
2. Paste the full prompt into your AI (ChatGPT, Claude, Gemini…). If the code is very long, start with the main file and then share the others.
3. Before changing anything, review whatever is marked [not visible in this code] and answer its questions; make a copy of the code and test each change little by little.

## Example output

With a Python script that adds up the paid sales from a `sales.csv` file, inherited from a coworker, and the goal "also get the total per salesperson":

> **What it does in short**
> It's a Python program that reads the `sales.csv` file, keeps the sales whose status is "paid" and displays the sum of their amounts on screen along with today's date.
>
> **Where to start**
> Don't change the `total` function: it's the one doing the math and it already works. Create a new one next to it, for example `total_by_salesperson`, and add a line in the final block (the one starting with `if __name__ == '__main__'`) to display its result. Careful: the code doesn't show whether the file has a column with the salesperson [not visible in this code]; open `sales.csv` and check what that column is called before going any further. Make a copy of the program first and, after the change, run it and make sure the overall total is the same as before.
