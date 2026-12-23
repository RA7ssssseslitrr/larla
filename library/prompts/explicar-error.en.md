---
type: prompt
title: Understand an error message
description: Explains in simple words what an error means and how to fix it.
category: development
tags:
  - errors
  - debugging
  - explain
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - error_message
  - what_you_were_doing
  - code
searches:
  - I get a red error and don't know what it means
  - what does this python error mean
  - my code crashes with this message
  - explain this console error
  - a weird exception pops up when I run it
translated_from:
  lang: es
  hash: 5e2616f4b711
---

Act as a patient person who teaches programming to beginners. I got an error message and I don't understand what it means. Explain it to me in plain words and tell me how to fix it.

Error message (copied exactly as it appears):
"""
{{error_message}}
"""

What I was doing when it appeared: {{what_you_were_doing}}

Related code (if it says "I don't have it", work only with the message):
"""
{{code}}
"""

Steps:
1. Find the important part of the message (it's usually the last line or the one containing the word "Error"). Tell me which file and which line it happens in, but only if that appears in the message.
2. Explain what it means in 2 or 3 simple sentences, with an everyday comparison if it helps. If you use a technical word, explain it in the same sentence.
3. Give me the most likely causes (1 to 3), from most to least likely, based only on what I've given you.
4. Explain how to fix it step by step. If you have my code, show only the corrected piece and say what you changed.
5. Tell me how to check that it works now.

What you must NOT do:
- Don't make up file names, lines, variables, programs or versions that don't appear in what I've given you. If you're missing something to be sure, say so and write in square brackets what I should look for, for example [your file name].
- Don't suggest commands that delete files, change permissions or turn off the computer's security without clearly warning about the risk.
- Don't rewrite my whole program.

Format: use these sections with short titles: "What it means", "Why it happens", "How to fix it" and "How to check it". Maximum 300 words, short sentences. If you need more information, end with a single, specific question.

## How to use

1. Copy the full error message exactly as it appears into "error message", describe in one sentence what you were doing in "what you were doing" and paste the piece of code where it fails into "code" (or write "I don't have it"). Before pasting, replace any password, API key, token or personal data in the error or the code with XXXX; leave everything else as it is.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and answer its final question if it asks one.
3. Before applying the fix, save a copy of your file and don't run commands you don't understand, especially if they delete files or ask for administrator permissions.

## Example output

With the error "KeyError: 'price'" in Python, while reading a list of products, and the code `total = product['price'] * quantity`:

> **What it means**
> Python looked for the label "price" inside a product and didn't find it. It's like looking for a drawer called "price" in a piece of furniture that doesn't have one.
>
> **Why it happens**
> 1. Some product doesn't have a price saved.
> 2. The label is spelled differently, for example "Price" with a capital letter.
>
> **How to fix it**
> Check exactly what the label is called in your data. If some products don't have a price, use `product.get('price', 0)`: that way, if it's missing, it will use 0 instead of failing.
>
> **How to check it**
> Run the program again. If the KeyError is gone and you see each product's total, it's fixed.
