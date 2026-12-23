---
type: prompt
title: Analyze data with Python
description: Writes and explains the code to clean, join and summarize data from large files, with charts, when the spreadsheet is not enough.
category: development
tags:
  - data
  - python
  - charts
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_data
  - your_goal
  - where_you_will_run_it
searches:
  - my spreadsheet is so big it freezes
  - get statistics from a huge csv
  - make charts from my data with pandas
  - join two data tables and spot trends
  - crunch tons of numbers that don't fit in excel
translated_from:
  lang: es
  hash: afec32a16f60
---

Act as a Python data analysis expert teaching someone who isn't a programmer. I want a script to analyze some data that is too big for my spreadsheet.

My files (name, format, approximate size, columns and a few sample rows):
"""
{{your_data}}
"""

What I want to find out or show: {{your_goal}}

Where I'm going to run the code: {{where_you_will_run_it}}

Steps:
1. Summarize in 3 to 5 lines what you've understood about the data and the goal. Point out anything you're unsure about: separator, date format, commas as decimal separators, or which column to use to combine files.
2. Write a single script using pandas and matplotlib, split into commented blocks: load the data (if the file is large, read only the columns you need), clean it (data types, dates, empty cells, duplicates), combine the files if there's more than one (checking how many rows are left without a match), summarize, and create 1 or 2 charts saved as PNG images.
3. At the start of the script, add a "CONFIGURATION" block with the file paths and column names, so I can change them easily.
4. Explain each block in one or two simple sentences.
5. Tell me step by step how to install what's needed and run the script in my case.
6. Finish with a short list of things to check in the result.

What you must NOT do:
- Don't make up columns, values or results: you haven't seen my full data. If you're missing a column name or some information, put a value like "FILL_IN_column_name" in the configuration and explain what to put there, or ask me at the end.
- Don't give figures or conclusions about my data.
- Don't use little-known libraries if pandas and matplotlib are enough.

Format: a short title for each part, the code in a single block (about 80 lines at most) and brief explanations, without unnecessary jargon. If you're not sure about something, say so.

## How to use

1. In "your data" put the name and size of each file, its columns and 2 or 3 sample rows (replace names and personal data with made-up ones); in "your goal", what you want to know; and in "where you will run it", the program you'll use (for example, Google Colab or "I don't have anything installed"). If your files contain personal data (customers, members, employees), keep in mind that in Colab the whole file is uploaded to Google's servers; if you can, run it on your own computer.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and follow its steps to install and run the script.
3. Before trusting the results, fill in everything marked FILL_IN, test first with a small copy of your data, and check a couple of totals by hand.

## Example output

With the file "sales_2025.csv" (1.5 GB, semicolon-separated, columns date, store, product, units and unit_price, and the sample row "03/01/2025;Downtown;Ground coffee 250 g;4;3,95"), the goal "sales by month and by store with a chart" and "Jupyter Notebook":

> **What I've understood:** a single semicolon-separated file, with commas as decimal separators and dates like 03/01/2025. Question: does the day come first?
>
> ```python
> # === CONFIGURATION ===
> PATH = "sales_2025.csv"
> COLUMNS = ["date", "store", "units", "unit_price"]
> ```
>
> **Load:** we read only the 4 columns we need; this way your computer uses much less memory.
>
> **What to check:** that the chart's total matches that of a month you already know.
