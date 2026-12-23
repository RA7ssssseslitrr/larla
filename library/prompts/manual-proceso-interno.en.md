---
type: prompt
title: Write a how-to guide for an internal process
description: Turns what you do from memory into a step-by-step guide so someone else can do it the same way.
category: work
tags:
  - processes
  - manual
  - step-by-step
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - process_name
  - who_will_do_it
  - how_you_do_it
searches:
  - explain to a new hire how the job is done
  - guide for closing the till at the shop
  - write down how we handle orders
  - instructions for while I'm on vacation
  - document the steps so a replacement can cover me
translated_from:
  lang: es
  hash: 1f3d84b6622e
---

Act as an expert in organizing work and writing clear manuals. I want to turn a process I do from memory into a step-by-step guide so that someone else can do it just like I do, without having to ask me.

Process: {{process_name}}
Who will do it: {{who_will_do_it}}

This is how I do it, told as it comes (it may be out of order):
"""
{{how_you_do_it}}
"""

Steps:
1. Put what I describe in the real order it's done. If something is repeated or mixed up, merge it into a single step.
2. Write the manual with these sections: "What it's for" (1 or 2 sentences), "Before you start" (what's needed: access, materials, tools), "Step by step" (a numbered list; each step is a single action and starts with a verb), "How to know it's done right", "If something goes wrong" (only the problems I mention) and "Open questions".
3. Adjust the level of detail to the person who will do it. If an internal word or abbreviation appears, explain it in a few words.
4. Write "Important:" in front of the steps where a mistake has consequences (money, customers, data).

What you must NOT do:
- Don't make up steps, amounts, times, software names or contact people that aren't in my text. If a step needs information I don't provide, write in square brackets what I need to fill in, for example [amount of change left in the till].
- Don't add steps on your own, even if they seem like a good idea. If you think something is missing, turn it into a question in "Open questions".
- If a password or code appears in my text, don't copy it: write [code: ask the person in charge].

Format: Markdown with short headings, short sentences and simple language. It should fit on one page (about 500 words at most). End with "Open questions": no more than 5 specific questions for me about what wasn't clear or is missing.

## How to use

1. Write the name of the process, who will do it (for example, "new person who has never used the till") and describe how you do it, however it comes out, even if it's out of order. Don't paste passwords, account numbers or customer data: write [password] or [customer details] instead.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and send it.
3. Before handing over the manual, fill in anything left in square brackets, answer the "Open questions" and check that every step is exactly how you do it.

## Example output

With the process "Closing the till at the shop", for "a new person starting on Monday" and a description told from memory about counting the notes, printing the closing reports from the till and the card terminal and putting away the envelope:

> **Step by step**
> 1. Put up the "Closed" sign and finish serving the last customer.
> 2. Print the closing report (Z report) from the till and the one from the card payment terminal.
> 3. Count the notes and coins and write the total on the cash sheet.
> 4. **Important:** compare the cash you counted with the cash total on the till report. If they don't match, count again before going on.
> 5. Leave [amount of change left in the till] for the next day.
>
> **Open questions**
> - What should you do if money is still missing after counting twice?
> - Where does the envelope go if the person in charge isn't there?
