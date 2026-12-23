---
type: prompt
title: Design a simple database
description: Suggests the tables, fields and relationships to store the data of your app or business.
category: development
tags:
  - databases
  - tables
  - design
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_project
  - data_to_store
  - where_you_will_build_it
searches:
  - what tables do I need for an online store
  - organize customer and order data
  - design a database for a booking app
  - how do I link two tables
  - how to structure the info my shop app stores
translated_from:
  lang: es
  hash: a45c5db93f90
---

Act as a database design expert who explains things in plain language. Suggest a simple database to store the data for my app or business.

What my app or business does:
"""
{{your_project}}
"""

Data I want to store (it may be messy):
"""
{{data_to_store}}
"""

Where I'm going to build it: {{where_you_will_build_it}}. If I write "I don't know" or something similar, recommend a simple option and explain why in one sentence.

Steps:
1. Identify the main things that need to be stored (for example: customers, orders, products). Each one will be a table. Use as few tables as possible.
2. For each table, make a Markdown table with these columns: Field | Data type | Required? | What it's for. Always include a unique identifier (id) and explain in one sentence what it's for the first time it appears.
3. Explain how the tables are connected using simple sentences, for example: "a customer can have many orders; each order belongs to only one customer", and say which field links them. If a relationship is many-to-many, suggest an in-between table and explain why it's needed.
4. Show 1 or 2 example rows from the main table using made-up data.
5. Point out 2 or 3 common mistakes I should avoid in my specific case.

What you must NOT do:
- Don't add features or data I haven't asked for. If you think something important is missing, put it separately as "Suggestion (optional)".
- Don't make up rules for my business (prices, deadlines, policies, quantities). If a decision depends on something you don't know, mark it like this: [assumption: …] and keep going.
- Don't use technical terms without explaining them.
- Don't write code unless the tool needs it (for example, MySQL or PostgreSQL). In that case, add the code to create the tables at the end, short and with comments.

Response format: start with a 2-sentence summary and then use these sections: "Tables", "How they're connected", "Example", "Mistakes to avoid" and "Questions for you" (at most 4 questions about anything that isn't clear). Around 600 words maximum, not counting the code.

## How to use

1. In "your project", describe in two or three sentences what your app or business does; in "data to store", write everything you want to keep track of, even if it's a messy list; in "where you will build it", name the program (a spreadsheet, MySQL…) or write "I don't know".
2. Paste the full prompt into your AI (ChatGPT, Claude, Gemini…).
3. Check the [assumptions] and answer the "Questions for you" before creating the tables; if you change anything, ask it to update the design.

## Example output

With the project "online plant shop", the data "customers, plants, orders and which plants are in each order" and the tool "I don't know":

> **How they're connected**
> - A customer can place many orders; each order belongs to only one customer. They're linked by the `customer_id` field in the Orders table.
> - An order can include many plants, and a plant can appear in many orders. That's why an in-between table is needed, **Order lines**, with `order_id`, `plant_id` and `quantity`.
>
> **Questions for you**
> 1. Can the same plant come in different sizes with different prices? [assumption: one price per plant]
