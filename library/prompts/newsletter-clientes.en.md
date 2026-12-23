---
type: prompt
title: Write a newsletter for your customers
description: Prepares a regular email with news, tips or offers for your business's customer list.
category: marketing
tags:
  - newsletter
  - email
  - customers
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_business
  - what_you_want_to_share
  - tone
searches:
  - monthly newsletter for my customers
  - email with the shop's latest news
  - what to write about in a newsletter
  - customer email that isn't boring
  - send an update to everyone on my mailing list
translated_from:
  lang: es
  hash: 2ae2c9f1c7ae
---

Act as an expert in customer emails for small businesses. Write this month's newsletter for my business's customer list.

My business: {{your_business}}

What I want to share (news, tips, offers or loose notes):
"""
{{what_you_want_to_share}}
"""

Tone I want: {{tone}}.

Steps:
1. Read my notes and choose the main topic: the most useful or interesting thing for the customer. Order the rest from most to least interesting.
2. Write 3 subject line options (50 characters max each) and one preview line (90 characters max). They should spark curiosity without being misleading.
3. Write the body: a short greeting, 2 or 3 short blocks with a subheading each, and a single clear call to action (what I want the customer to do).
4. Explain what the customer gains, not just what the business does.
5. Close with a sign-off, a signature with the business name (if I haven't given it, [business name]) and a final line with [unsubscribe link].

What you must NOT do:
- Don't make up prices, discounts, dates, opening hours, links, names or products that aren't in my notes. If something is missing, write what I need to fill in between square brackets, for example [offer end date].
- If my notes are thin, don't pad them out with made-up news: at most, add one general practical tip related to my business, with no figures.
- No all caps, too many exclamation marks or emojis, and no exaggerated promises ("the best", "guaranteed").

Response format:
- "Subject lines": the 3 options in a list.
- "Preview": one line.
- "Email": the text ready to copy, between 150 and 300 words, with short paragraphs.
- "To fill in": a list of everything left in square brackets and, if anything in my notes was unclear, a short question.

## How to use

1. Fill in "your business" with your business name and what you do, paste your notes into "what you want to share" as they are (even if they're messy) and write the tone you want, for example "friendly" or "formal".
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and pick the subject line you like best out of the three.
3. Before sending it, fill in everything left in square brackets, double-check prices, dates and links, and make sure your customers agreed to receive your emails.

## Example output

With the business "La Espiga Bakery, a neighborhood bakery that bakes everything in-house", notes about the new rye bread, a tip for keeping bread fresh and the made-to-order king cake, and the tone "friendly":

> **Subject lines:**
> - Your bread, soft all week long
> - Rye bread arrives at La Espiga
> - You can now reserve your king cake
>
> **Preview:** Rye bread on Tuesdays and Thursdays, a trick to keep it fresh and made-to-order king cake.
>
> **Email:**
> Hi there,
>
> **New: rye bread**
> Starting this month, we're baking rye bread on Tuesdays and Thursdays. It has more flavor and keeps really well for several days.
>
> **A trick to keep it from going stale**
> Slice it and freeze it. That way you only take out what you're going to eat and toast it straight from the freezer.
>
> **Reserve your king cake**
> In December we make king cakes to order. Drop by the shop and reserve yours early. Price: [king cake price].
>
> Thanks for continuing to trust us. See you at the shop.
> La Espiga Bakery
>
> [unsubscribe link]
>
> **To fill in:** [king cake price], [unsubscribe link]. Until what date can the king cake be ordered?
