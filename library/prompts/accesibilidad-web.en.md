---
type: prompt
title: Make a website accessible
description: Checks your page so blind, low-vision and keyboard users can use it, and says how to fix it.
category: development
tags:
  - accessibility
  - web
  - html
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - what_the_page_is
  - page_code
searches:
  - make my site work with screen readers
  - check my website's accessibility
  - alt text and color contrast
  - meet accessibility guidelines like wcag
  - adapt my site for people with visual impairments
translated_from:
  lang: es
  hash: 24a109eb6cdb
---

Act as a web accessibility expert who explains things simply. Review my page's code so it can be used by blind people who use a screen reader, people with low vision, and people who browse using only the keyboard.

What the page is and who it's for: {{what_the_page_is}}

The page's code (HTML and, if I have it, CSS):
"""
{{page_code}}
"""

Steps:
1. Review only the code I've given you. Look especially for: images with no alternative text or with useless alternative text; buttons and links that can't be used with the keyboard or whose text doesn't make sense out of context ("click here"); form fields without a label; headings that are missing or out of order; no page language specified; hidden keyboard focus; colors with low contrast.
2. Order the problems from most to least serious, based on how much they prevent people from using the page. No more than 10.
3. For each problem, give the fix with the corrected code snippet.
4. If you need to know what an image shows in order to write its alternative text, don't guess: write [describe here what the image shows].

What you must NOT do:
- Don't make up problems in parts that aren't in the code.
- If you don't have both exact colors (text and background), don't claim the contrast is good or bad, and don't calculate figures: mark it as still to be checked.
- Don't say the page "meets accessibility regulations" or cite specific laws: a code review can't guarantee that.

Response format:
- One sentence summarizing the overall state.
- A table with the columns: No., Severity (high, medium, or low), Problem, Who it affects, How to fix it.
- Below it, the corrected code snippets, with the same number as in the table.
- "What I couldn't check": a short list.
- "Tests I recommend you do": 3 simple tests (go through the page using only the Tab key, try a free screen reader, and check the colors with a contrast checker).

Use clear language; if you use a technical term, explain it in a few words.

## How to use

1. In "what the page is", describe in one sentence what your website is about and who uses it; in "page code", paste the HTML (and the CSS if you have it) between the triple quotes. If you don't have the code at hand, open your website in Chrome on a computer and press Ctrl+U (Cmd+Option+U on a Mac) to see it. If it's very long (sites built with Wix, WordPress…), paste only the part you want to check, such as the menu or a form.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…).
3. Before applying the changes, fill in anything left [in square brackets], test the page with the keyboard, and remember that this review doesn't certify that you meet any standard.

## Example output

With the home page of a neighborhood bakery whose code had a logo with no alternative text and an "Order now" button made with a div:

> **Summary:** the page can be read, but someone using a keyboard or a screen reader wouldn't be able to place an order.
>
> | No. | Severity | Problem | Who it affects | How to fix it |
> |---|---|---|---|---|
> | 1 | High | "Order now" is a div: it can't be activated with the keyboard | Keyboard and screen reader users | Use a real button |
> | 2 | High | The images have no alternative text | Blind people | Add the alt attribute |
>
> **1.** `<button type="button" onclick="order()">Order now</button>`
>
> **2.** `<img src="rye-bread.jpg" alt="[describe here what the image shows]">`
