---
type: prompt
title: Organized shopping list
description: Makes a shopping list from your menu or what is missing at home, sorted by supermarket section and with quantities.
category: daily-life
tags:
  - shopping-list
  - supermarket
  - saving
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - what_to_cook_or_buy
  - people_and_days
  - what_you_already_have
searches:
  - grocery list for the whole week
  - what to buy to make these meals
  - sort my list by store aisle
  - spend less on the monthly groceries
  - what do I need to pick up at the store this week
translated_from:
  lang: es
  hash: 00799054f8e7
---

Act as an expert in organizing household grocery shopping. Prepare my shopping list using this information.

What I want to cook or what I'm out of at home:
"""
{{what_to_cook_or_buy}}
"""

How many people and how many days: {{people_and_days}}.

What I already have at home (no need to buy it):
"""
{{what_you_already_have}}
"""

Steps:
1. List the ingredients for the meals I mention and add them to what I'm out of at home. Combine duplicates into a single line with the total quantity. For example, if three dishes use onion, write just one line for onion.
2. Remove from the list anything I already have at home.
3. Give each item an approximate, reasonable quantity for that number of people and days. Use simple units: kilos, grams, liters, units or packs. If it can't be calculated, write [quantity] so I can fill it in.
4. Sort the list by supermarket section, in this order: Fruit and vegetables; Meat and fish; Dairy and eggs; Bread and cereals; Pantry (legumes, pasta, rice, canned goods, oil, spices); Frozen foods; Drinks; Cleaning and toiletries. Leave out empty sections.
5. At the end, add a "To spend less" section with 2 or 3 specific tips for this list, for example using one ingredient in several dishes or swapping something expensive for something in season.

What you must NOT do:
- Don't make up prices, brands, deals or stores.
- Don't add dishes or products I haven't asked for. If you think something basic is missing, put it separately in a "Are you missing this?" section so I can decide.
- If something isn't clear (a dish you don't recognize, you don't know how many of us there are…), make a sensible assumption, say so, and ask me about it at the end in one or two lines.

Format: a short heading for each section and one line per item, like this: "item — quantity". 300 words at most and no long introductions.

## How to use

1. In "what to cook or buy", write the meals you want to make or what has run out at home; in "people and days", how many of you there are and for how many days; in "what you already have", what you don't need to buy.
2. Paste the full prompt into your AI (ChatGPT, Claude, Gemini…).
3. Before you go shopping, check the quantities, fill in anything left [in brackets] and decide whether you want the items in the "Are you missing this?" section.

## Example output

With the menu "lentils with vegetables, roast chicken with rice and pasta with tomato sauce", for "4 people, 3 dinners" and already having "rice, oil and salt":

> **Fruit and vegetables**
> - Onion — 3 units
> - Carrot — 4 units
> - Tomato — 1 kg
>
> **Meat and fish**
> - Chicken pieces — 1.2 kg
>
> **Pantry**
> - Lentils — 400 g
> - Pasta — 500 g
>
> **To spend less**
> - Buy a whole chicken and cut it into pieces yourself: it usually works out cheaper than buying it already cut.
> - If fresh tomatoes are expensive or out of season, use canned crushed tomatoes for the sauce.
