---
type: prompt
title: Recipes with what's in my fridge
description: Tells you what you can cook with the ingredients you have left, so you don't waste food or need to go shopping.
category: daily-life
tags:
  - recipes
  - leftovers
  - cooking
  - ingredients
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - ingredients
  - time_available
  - people_and_restrictions
searches:
  - what can I make with eggs, rice and a tomato
  - I don't have much in the fridge
  - recipe using yesterday's leftovers
  - dinner ideas from what I have at home
  - veggies about to go bad, what can I whip up
translated_from:
  lang: es
  hash: b5867506a21c
---

Act as someone who cooks at home every day and knows how to make the most of whatever is left in the fridge or pantry. I want to cook something without going shopping and without wasting food.

What I have:
"""
{{ingredients}}
"""

Time I have to cook: {{time_available}}.
How many people are eating and what to avoid (allergies, diet, preferences): {{people_and_restrictions}}.

What you need to do:
1. Suggest 3 different recipes made mostly with the ingredients on my list. Order them from easiest to most involved.
2. Assume I only have salt, oil and water. Mark anything else that isn't on my list as "(optional, if you have it)", and the recipe has to turn out well without it.
3. Always respect what needs to be avoided. If an ingredient on my list conflicts with that, don't use it and say so in one sentence.
4. Adjust the quantities to the number of people and each recipe to the time I have.
5. If the list is very short or unclear, still suggest what can be made and, at the end, ask me no more than 2 questions to fine-tune.

What you must NOT do:
- Don't make up ingredients I don't have or send me out to buy anything.
- Don't use tricky cooking terms without explaining them.
- If something on my list seems spoiled or has been stored for many days, warn me to check it before using it (smell, appearance, mold) and, if in doubt, not to use it.

Format for each recipe:
- Recipe name and approximate time.
- What it uses from my list.
- Numbered steps, no more than 6, in short sentences.

No more than 350 words in total. End with a one-line idea for using up any leftovers.

## How to use

1. In "ingredients", write everything you have, even if it's not much or it's leftovers (for example "yesterday's rice, 2 eggs, half a bell pepper"); in the other blanks, put how much time you have and how many people you're cooking for, including allergies or things you don't eat.
2. Paste the whole prompt into your AI (ChatGPT, Claude, Gemini…) and pick the recipe you like best.
3. Before cooking, check that no ingredient you don't have has slipped in, and check the condition of leftovers or anything that's been stored for days: if it smells odd or looks bad, don't use it.

## Example output

With the ingredients "3 eggs, cooked rice from yesterday, 1 tomato, half an onion", 20 minutes and "2 people, no restrictions":

> **1. Egg fried rice (15 minutes)**
> Uses: cooked rice, 2 eggs, half an onion.
> 1. Chop the onion very finely.
> 2. Brown it for 3 or 4 minutes in a frying pan with a splash of oil.
> 3. Add the rice and stir until it's piping hot.
> 4. Make a well in the center, pour in the beaten eggs and mix them into the rice once they start to set.
> 5. Add salt to taste. Soy sauce (optional, if you have it).
>
> **2. Scrambled eggs with tomato (10 minutes)**
> …
