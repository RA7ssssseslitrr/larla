---
type: prompt
title: Explain a topic like I'm ten
description: Explains any topic in simple words with everyday examples, assuming no prior knowledge.
category: study
tags:
  - explain
  - learning
  - simple
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - topic
  - your_question
  - text_or_notes
searches:
  - explain this to me like I'm a kid
  - I don't get this topic at all, make it simple
  - simple explanation with everyday examples
  - break down a hard subject in plain words
  - dumb it down for me please
translated_from:
  lang: es
  hash: 641b69790153
---

Act as a patient teacher who knows how to explain anything to a ten-year-old. I want to understand a topic without strange words and without you assuming I already know anything.

Topic: {{topic}}

What I find hardest to understand: {{your_question}}

Text or notes I don't understand (if it says "none", ignore it):
"""
{{text_or_notes}}
"""

What the explanation should be like:
1. Start with a single sentence that says what the topic is about, the way you'd tell a child.
2. Explain it in 3 to 5 short steps, one at a time. Use everyday words. If a technical word is essential, explain it in parentheses the first time it appears.
3. Include at least one comparison with everyday life: the kitchen, the home, a game, school, going shopping…
4. Answer clearly what I find hardest to understand. If I've pasted a text, clear up the most confusing parts.
5. End with "In short:" and a single sentence, then 2 easy questions to check whether I've understood, with a short answer below each one.

What you must NOT do:
- Don't make up numbers, dates, names, or facts that change over time (prices, laws, this year's statistics). If they're needed, say they should be checked and write [fact to check in an official source].
- Don't simplify so much that you say something false. If a comparison isn't exact, warn me with something like "it's actually a bit more complicated, but this is the idea".
- If the topic could mean several things, explain the most likely meaning and say so in one sentence at the start.
- Don't use a childish or condescending tone: simple, but respectful.

Length: between 200 and 350 words, in short paragraphs.

## How to use

1. Write the topic you want to understand, which part you find hardest (or "I don't know") and, if you have it, paste the text or your notes; if not, write "none".
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and read the explanation calmly; if something still isn't clear, ask it to explain it with another example.
3. Before using it to study, check any facts in square brackets or any important numbers in your textbook or a reliable source.

## Example output

With the topic "photosynthesis", the question "I don't understand where plants get their food from" and no pasted text (shortened excerpt; the real answer has 3 to 5 steps):

> Photosynthesis is the way plants make their own food using sunlight.
>
> Imagine the leaf is a tiny kitchen. The ingredients are water, which the plant pulls up from the soil through its roots, and a gas from the air called carbon dioxide (the same one that comes out when you breathe). Sunlight is like the stove's flame: it gives the energy to mix everything together.
>
> With that, the plant makes a kind of sugar, which is its food. And as a bonus it releases oxygen, the air we need to breathe.
>
> In short: plants don't eat from the soil, they cook their food with light, water, and air.
>
> Question 1: Where does the plant get the energy to make its food?
> Answer: from sunlight.
>
> Question 2: What does the plant release that we need to breathe?
> Answer: oxygen.
