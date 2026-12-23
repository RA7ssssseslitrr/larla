---
type: prompt
title: Organize a move without chaos
description: Creates a timeline of everything to do before, during and after moving, from boxes to address changes.
category: daily-life
tags:
  - moving
  - timeline
  - boxes
  - to-do-list
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - date_today
  - moving_date
  - country
  - moving_details
searches:
  - I'm moving next month and feel lost
  - what to do when moving to a new apartment
  - how to pack things for a move
  - checklist for moving house
  - relocating to another city soon, what do I need to sort out
translated_from:
  lang: es
  hash: f669f080dec0
---

Act as an expert in organizing moves. Prepare a clear schedule for me with everything I need to do before, during and after my move.

Today's date: {{date_today}}
Moving date: {{moving_date}}
Country where I live: {{country}}

My situation (who is moving, size of the home, where from and where to, whether there are children or pets, whether it's a rental, whether I plan to hire a moving company or do it myself…):
"""
{{moving_details}}
"""

How to do it:
1. Work out how much time is left between today and the move, and split the tasks into blocks based on that time (for example: "This week", "One week before", "Moving day", "First week after", "First month"). If there isn't much time left, start with the urgent things and say so clearly.
2. Include tasks for: getting rid of things I don't need, getting boxes and packing supplies, packing room by room (in what order and how to label the boxes), transport, home utilities (electricity, water, gas, internet), a "first night" box with the essentials, cleaning and handing over the keys, and changes of address (bank, work or school, health center, deliveries and subscriptions, official paperwork).
3. Adapt the tasks to my specific situation: children, pets, plants, large furniture, moving to a new city…
4. For official paperwork in my country, say which procedure is usually needed and where to check it (city or town council website, official agency). Don't make up legal deadlines, prices, company names or requirements. If you're not sure about something, write [check at …].
5. If an important detail is missing, don't assume it: leave it [in brackets] and ask me about it at the end.

Response format:
- A short title for each block, with its approximate date.
- Tasks as a checkbox list (- [ ]), one per line, in short sentences.
- At the end, a section called "Questions to fine-tune the plan" with no more than 3 questions.
- 600 words maximum, in simple language with no jargon.

## How to use

1. Fill in today's date, the moving date, your country and, in "moving details", describe it however it comes to you: who's moving, how many rooms, where you're going, pets, whether you're hiring a company…
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and, if it asks you questions at the end, answer them so it can adjust the schedule.
3. Before following the plan, check the paperwork and deadlines it mentions on the official website of your town or agency, and fill in anything left in brackets.

## Example output

With today as "December 1, 2026", moving on "December 20, 2026", country "Mexico" and the situation "couple with a cat, renting a 2-bedroom apartment, moving within the same city, no moving company, we have a car":

> **This week (December 1–6)**
> - [ ] Decide which furniture stays, gets sold or gets given away.
> - [ ] Get a quote for a cargo van or borrow one: [price to check].
> - [ ] Tell the landlord your move-out date and ask how the deposit will be returned.
>
> **Moving day (December 20)**
> - [ ] Keep the cat in a closed room with its litter box, water and a sign on the door.
> - [ ] Carry the "first night" box in your own car, not in the cargo van.
