---
type: prompt
title: Write a formal letter
description: Drafts a formal letter or request to a company, the council, a school or another institution.
category: writing
tags:
  - letter
  - formal
  - request
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - who_it_is_for
  - your_goal
  - details
searches:
  - how to write a formal letter
  - letter asking the city council for something
  - write a complaint letter to a company
  - formal letter to my child's school
  - draft an official request to the town hall
translated_from:
  lang: es
  hash: 0620d874b747
---

Act as an expert in writing formal letters and documents for companies and institutions. Write a formal letter using this information.

Who it is addressed to: {{who_it_is_for}}

What I want to achieve with the letter: {{your_goal}}

Information and details I have (they may be in no particular order):
"""
{{details}}
"""

How to do it:
1. Organize the information and decide what kind of letter it is: request, claim, complaint, inquiry or notice.
2. Use this structure: place and date, the sender's details, recipient, "Subject:" on a single line, formal greeting, the facts explained in short paragraphs and in order, a clear request, a polite closing and signature.
3. Make the request specific and easy to find, in its own paragraph starting, for example, with "In view of the above, I request…".
4. If it makes sense to attach documents, add a list titled "Attached documents" including only the ones I have mentioned.

What NOT to do:
- Do not make up names, dates, addresses, case or customer numbers, amounts, laws or regulations. If a piece of information is missing or unclear, write what I need to fill in between square brackets, for example [your full name] or [exact amount].
- Do not cite articles of law or legal deadlines.
- Do not make threats or exaggerate: the tone should be respectful and firm.

Response format:
- First, the letter ready to copy, 150 to 300 words long, formal but simple, without overly complicated phrasing.
- Then, under the heading "Before you send it", no more than 3 lines: which bracketed details I need to fill in, which document I should attach if any is missing and, if it is a claim or a legal matter, that it's a good idea to have a professional review it or to ask the organization itself how to submit it.

## How to use

1. Fill in who the letter is for, what you want to achieve and all the details you have (dates, numbers, what you've already done), even if they're in no particular order.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…).
3. Before sending it, fill in everything in square brackets and check that the details and the request are exactly yours.

## Example output

With the recipient "Valdeloma Town Council", the goal "get them to fix the streetlight on my street" and the details "it's been out for a month, the street is dark, I already called to report it", the full letter has the place and date, your details and the recipient's at the top, and the "Before you send it" section at the end. Here is the main part:

> **Subject:** Request to repair the street lighting on [street name]
>
> Dear Sir or Madam,
>
> I am writing to inform you that the streetlight located at [street name and number] has been out for approximately one month. At night the street is left in darkness, which makes it difficult for residents to get around.
>
> I already reported this situation by phone on [date of the call], but it has not been repaired so far.
>
> In view of the above, I request that the streetlight be inspected and repaired as soon as possible.
>
> Sincerely,
> [your full name]
