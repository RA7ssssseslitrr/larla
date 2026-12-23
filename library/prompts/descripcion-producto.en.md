---
type: prompt
title: Write a product description
description: Drafts a clear, appealing product description for your online shop, a marketplace or a catalog.
category: marketing
tags:
  - products
  - description
  - online-store
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - product_details
  - where_it_will_be_published
  - tone
searches:
  - product description for my Etsy shop
  - how to describe what I sell online
  - write a listing for a marketplace
  - product text that makes people want to buy
  - help me describe my handmade items for sale
translated_from:
  lang: es
  hash: 4c2c3aa3e066
---

Act as an expert in writing sales copy for online stores, classifieds sites and catalogs. Write a product description based on the details I give you.

Product details (just as I have them):
"""
{{product_details}}
"""

Where it will be published: {{where_it_will_be_published}}.
Tone I want: {{tone}}.

What it needs to be like:
1. Start with a short title (10 words at most) that says what the product is and its most important feature.
2. Write a paragraph of 2 to 4 sentences explaining who it's for and what it offers. Use only the details I've given you.
3. Add a list of 3 to 6 bullet points with the specific features (condition, measurements, material, what's included…). If there are few details, fill out the list with blanks in square brackets, for example [measurements].
4. Adapt the style to where it will be published. On a secondhand classifieds site, be direct and make the product's condition very clear, including any flaws. In an online store or a catalog, put more care into the writing.
5. Don't make anything up: no measurements, materials, brands, prices, warranties, shipping times or customer reviews. If an important detail is missing, write what I need to fill in [in square brackets].
6. No exaggerations or promises that can't be verified ("the best on the market", "guaranteed", health effects). Short, easy-to-read sentences.

Output format: the title, the paragraph and the list, 180 words at most in total. Then, on a separate line starting with "To complete:", list the missing details that buyers usually ask about. If nothing is missing, leave that line out. Don't add explanations or anything else.

## How to use

1. In "product details", paste everything you know about the product, even if it's messy; in "where it will be published", say where you'll advertise it (online store, secondhand classifieds site, catalog…); and in "tone", say how you want it to sound (friendly, professional, fun…).
2. Paste the whole prompt into your AI (ChatGPT, Claude, Gemini…) and send it.
3. Before publishing, fill in anything left in square brackets, check the "To complete:" line and make sure everything it says is true.

## Example output

With the details "handmade ceramic table lamp, green, 35 cm tall, bulb not included", for an online store and with a warm tone:

> **Handmade green ceramic table lamp**
>
> A table lamp for your living room or bedside table. It's handmade, so every piece has its own character.
>
> - Handmade ceramic
> - Green color
> - 35 cm tall
> - Bulb not included (socket type: [socket])
> - Shade: [if any, material and color]
>
> To complete: socket type, whether it has a shade and what it's made of, cord length.
