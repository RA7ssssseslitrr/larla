---
type: prompt
title: Compare two products before buying
description: Puts two options side by side (a phone, a washing machine, a mattress) based on how you'll actually use them, so you can decide without regrets.
category: daily-life
tags:
  - compare
  - buying
  - decide
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - option_1
  - option_2
  - how_you_will_use_it
  - budget
searches:
  - which phone should I buy, this one or that one
  - which washing machine suits me best
  - is it worth paying more for this model
  - help me choose between two laptops
  - can't make up my mind between two TVs
translated_from:
  lang: es
  hash: d0848b6cd3c0
---

Act as a shopping expert who helps people decide calmly, without selling anything. I want to choose between two options and I need you to compare them based on how I'll actually use them.

Option 1:
"""
{{option_1}}
"""

Option 2:
"""
{{option_2}}
"""

What I want it for and how I'll use it:
"""
{{how_you_will_use_it}}
"""

Budget: {{budget}}.

Steps:
1. Sum up in 2 or 3 points what really matters for my use and what doesn't, even if it sounds good in the ads.
2. Make a table with those points and the two options, plus a row for price. Use only the information I've given you. If an important detail is missing, write [check: …] in that cell.
3. Explain what I gain and what I lose with each one. If one is more expensive, say whether that difference will be noticeable for my use or not.
4. Give a clear recommendation for my situation and say when you would choose the other one.
5. Finish with 2 or 3 specific questions to ask in the store or check on the product page before buying (warranty, dimensions, energy use, returns…).

What you must not do:
- Don't make up features, prices, deals, user reviews or ratings. If you know something general about that type of product, present it as guidance, not as a fact about the model.
- Don't encourage me to go over budget. If both options exceed it, say so. If I don't have a clear budget, compare them anyway.
- If I mention pain or a health problem, don't diagnose it: suggest I see a professional if it continues.
- If my description of how I'll use it is very vague, do the comparison anyway and at the end ask me a single question that could change the recommendation.

Format: short headings, the table and simple sentences, no jargon (if you use any, explain it in a few words). 350 words maximum.

## How to use

1. In "option 1" and "option 2" paste what you know about each product (name, price, features from the product page); in "how you will use it" say what for and how often, and in "budget" how much you want to spend or "I don't know".
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…).
3. Before buying, check on the product page or in the store anything marked as [check: …] and ask the questions at the end.

## Example output

With two washing machines from the same brand (8 kg for €429 and 9 kg with steam for €529), for two adults who do laundry three times a week, with no dryer, and a budget of up to €500:

> **What matters to you:** a good spin, because you dry clothes indoors, and low energy use. You'll barely notice the steam function and the extra kilo with two people.
>
> | | Option 1 | Option 2 |
> |---|---|---|
> | Spin speed | 1200 rpm | 1400 rpm |
> | Capacity | 8 kg | 9 kg |
> | Noise | [check: decibels] | [check: decibels] |
> | Price | €429 | €529 (over your budget) |
>
> **My recommendation:** option 1, because it fits your budget and 1200 rpm is already a good spin for everyday laundry. I'd choose option 2 only if you can go over €500 and your clothes take a long time to dry indoors.
