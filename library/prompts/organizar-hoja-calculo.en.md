---
type: prompt
title: Design a spreadsheet to stay organized
description: Suggests the columns, tabs and formulas of a sheet to track expenses, orders, shifts or stock.
category: work
tags:
  - spreadsheets
  - organize
  - templates
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - what_you_want_to_organize
  - information_you_record
  - program
searches:
  - spreadsheet to keep track of orders
  - track my shop inventory in a sheet
  - staff shift schedule template
  - organize business expenses on my computer
  - set up a sheet to log sales and stock
translated_from:
  lang: es
  hash: 1972211dd287
---

Act as a spreadsheet expert who helps small businesses and teams get organized without fuss. Design a simple spreadsheet for me that's ready to set up.

What I want to organize:
"""
{{what_you_want_to_organize}}
"""

What information I record today or want to record:
"""
{{information_you_record}}
"""

Program I use: {{program}}.

Steps:
1. Sum up in one or two sentences what the spreadsheet will be used for and who will fill it in.
2. Suggest the tabs needed (4 at most) and what each one is for.
3. For each tab, give a table with these columns: column letter, column name, what gets recorded, data type (text, number, date, dropdown list…) and a sample entry marked as "example".
4. Give the key formulas (totals, alerts, summaries by month or by person): write the exact formula with the cell references and explain in one sentence what it does. Use English function names and the "," separator, and mention that if it gives an error, they should try ";" instead.
5. Suggest 2 or 3 practical extras: dropdown lists, automatic colors or freezing the top row.
6. Finish with "How to get started": 5 short steps to create it from scratch.

What you must NOT do:
- Don't make up real data: no prices, no tax rates, no people's names, no quantities. If they're needed, leave them [in square brackets] for me to fill in.
- Don't use macros, programming or paid add-ons.
- If the program isn't clear or important information is missing, make a reasonable proposal anyway and, at the end, under "Questions to fine-tune it", ask me 3 things at most.

Format: short headings, tables for the columns and formulas in code blocks. 600 words at most, in plain language for someone who knows the basics of spreadsheets.

## How to use

1. Describe what you want to organize (expenses, orders, shifts, inventory…), what information you record now, even if it's on paper or messy, and which program you use (Excel, Google Sheets, LibreOffice or "I don't know").
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and build the spreadsheet following the column table and the "How to get started" steps.
3. Before using it, test each formula with two or three rows you make up yourself, fill in whatever was left in square brackets and answer the final questions if you want to fine-tune it.

## Example output

With "the inventory for my clothing store", the information "item, size, how many I have left, purchase price and selling price" and the program "Google Sheets":

> **"Inventory" tab**
>
> | Column | Name | What gets recorded | Type | Example |
> |---|---|---|---|---|
> | A | Item | Name of the product | Text | example: Basic T-shirt |
> | B | Size | Available size | Dropdown list | example: M |
> | C | Stock | Units left | Number | example: 4 |
> | D | Minimum | Below this, restock | Number | [your minimum] |
>
> Restock alert in column G:
> `=IF(C2<=D2,"Restock","")`
> Shows "Restock" when only a few units are left. If you get an error, change "," to ";".
