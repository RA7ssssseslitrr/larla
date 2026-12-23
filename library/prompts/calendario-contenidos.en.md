---
type: prompt
title: Make a posting calendar
description: Plans what to post each day of the month on your business's social media, with key dates and varied topics.
category: marketing
tags:
  - calendar
  - social-media
  - planning
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_business
  - month_and_country
  - social_networks_and_frequency
  - your_own_dates
searches:
  - plan my posts for the month
  - what to post each day of the week
  - holiday season social media calendar
  - organize my business's social media without stress
  - content schedule for Instagram this month
translated_from:
  lang: es
  hash: 221d0db30362
---

Act as a social media expert for small businesses. Put together a one-month posting calendar for my business.

My business (what I sell and who to):
"""
{{your_business}}
"""

Month, year and country: {{month_and_country}}
Social networks and how many days a week I want to post: {{social_networks_and_frequency}}
The business's own dates (promotions, events, closures, launches): {{your_own_dates}}

Steps:
1. Spread the posts across the whole month, sticking to the networks and frequency I give. If I ask for something unrealistic for a small business (for example, every network every day), suggest a more manageable frequency and explain why in one sentence.
2. Include my own dates exactly as I write them. Only add special dates in my country that are very well known and always fall on the same day (for example, Christmas or New Year's Day). If a date changes every year or you're not sure it's celebrated in my country, don't treat it as certain: write [check date].
3. Mix up the topics: product or service, useful tips, behind the scenes, questions for followers, customer reviews and special dates. At most 1 in every 3 posts can be a direct sales post.
4. For each post, write a specific idea I can make with a phone, without professional equipment.

What NOT to do:
- Don't make up prices, discounts, products, customer reviews or business details I haven't given you. If one is needed, leave it in square brackets, for example [price] or [real customer review].
- If the exact month or year is missing, don't work out the days of the week: write [day] and ask me at the end.

Response format:
- A table with the columns: Date | Day | Network | Topic | Idea (20 words max) | Format (photo, carousel, short video, story…).
- One row per post, in date order, covering the whole month.
- At the end, no more than 3 questions or things I need to confirm.

## How to use

1. Describe your business in "your business", write the month, year and country in "month and country", list your social networks and how many days a week you want to post, and note your own dates (or "none").
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and ask for changes if any idea doesn't suit your business.
3. Before using the calendar, check any dates marked [check date], make sure the days of the week match your calendar, and fill in anything left in square brackets.

## Example output

With a neighborhood bakery in Valencia, "December 2026, Spain", "Instagram and Facebook, Monday to Friday" and "Three Kings cake (roscón) orders until January 3; closed on December 25":

> | Date | Day | Network | Topic | Idea | Format |
> |---|---|---|---|---|---|
> | Dec 1 | Tuesday | Instagram | Behind the scenes | Kneading the first roscón of the season at five in the morning | Short video |
> | Dec 2 | Wednesday | Facebook | Sales | Roscón orders now open: price [price] and how to reserve in the shop | Photo |
> | Dec 3 | Thursday | Instagram | Question | Roscón with cream, with chocolate truffle or plain? Vote in the poll | Story |
> | Dec 25 | Friday | Instagram and Facebook | Special date | Closed today: Christmas greetings from the whole team in aprons | Photo |
>
> To confirm: are you open on the afternoon of December 24?
