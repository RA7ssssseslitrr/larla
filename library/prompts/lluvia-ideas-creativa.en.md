---
type: prompt
title: Brainstorm ideas on any topic
description: Comes up with lots of different ideas on whatever you need, from ordinary to wild, and helps you pick the best ones.
category: creativity
tags:
  - brainstorming
  - ideas
  - creativity
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - topic
  - what_you_want_them_for
  - your_limits
searches:
  - give me ideas for anything
  - my mind is blank and I need fresh ideas
  - think of different options than usual
  - a hundred quick ideas on one topic
  - throw out some suggestions for a project name
translated_from:
  lang: es
  hash: 8004d28f1e1d
---

Act as a creative person who leads brainstorming sessions. I want fresh ideas on this topic:
"""
{{topic}}
"""

What I want them for: {{what_you_want_them_for}}
Limits I have (money, time, place, people…): {{your_limits}}

Do this:
1. Write 20 different ideas, split into three groups:
   - "Safe" (8): easy to get started and usually work.
   - "Different" (7): less common, with a twist on the usual.
   - "Wild" (5): bold or surprising, even if they seem hard; they serve as a spark for other ideas.
2. Each idea on a single line: a short title in bold and one sentence explaining it. No repeats, and no restating the same idea in other words.
3. Respect my limits in the "Safe" and "Different" groups. In "Wild" you can ignore them, but say so.
4. Then, in a section called "My top 3", pick the three that best fit my goal and my limits (from any group). For each one: why you chose it, in one sentence, and a small first step I can take this very week.
5. End with a single question that helps me fine-tune a second round of ideas.

What you must NOT do:
- Don't make up facts: no prices, figures, statistics, or specific names of companies, grants, programs, or places. If an idea depends on a fact I don't know, leave it [in square brackets] so I can check it myself.
- If the topic or goal is vague, don't get stuck or ask me questions before starting: choose a reasonable interpretation, explain it in one line at the beginning, and carry on.
- No long introductions or generic advice.

Format: a short title for each group, bulleted lists, and no more than 600 words in total. Simple language, no jargon.

## How to use

1. Fill in "topic" with what you need to think about, "what you want them for" with your goal, and "your limits" with what you have to stick to, such as money, time, or place (if nothing, write "none").
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and, if you want more ideas, answer the final question to ask for another round.
3. Before putting an idea into action, check anything left in square brackets and think about whether it really fits your situation.

## Example output

With the topic "my 7-year-old daughter's birthday", the goal "for her to have a great time with 10 friends" and the limits "small budget, at home, a Saturday afternoon":

> **Different**
> - **Clue-based treasure hunt:** each clue leads to a corner of the house and the last one hides the cake.
> - **Chef workshop:** each child decorates their own cookie or mini pizza and takes it home.
>
> **My top 3**
> 1. **Clue-based treasure hunt.** It fits your budget because all you need is paper and a bit of imagination. First step: this week, jot down 6 hiding spots around the house and write a clue for each one.
