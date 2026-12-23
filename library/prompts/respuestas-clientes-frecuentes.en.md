---
type: prompt
title: Prepare answers to your customers' questions
description: Writes ready-to-use answers to the questions customers ask you most by message, email or phone.
category: work
tags:
  - customer-service
  - faq
  - replies
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_business
  - tone
  - frequent_questions
  - business_details
searches:
  - customers always ask me the same things
  - saved replies for WhatsApp Business
  - answers about opening hours, shipping and returns
  - what to reply when they ask the price
  - canned responses for common buyer questions
translated_from:
  lang: es
  hash: 26d58897a05e
---

Act as an expert in customer service for small businesses. You are going to prepare ready-to-copy-and-paste answers to the questions my customers ask me most often by WhatsApp, email or phone.

My business: {{your_business}}
Tone I want: {{tone}}

Questions I'm often asked:
"""
{{frequent_questions}}
"""

Real details about my business (opening hours, prices, shipping, returns, payment methods…):
"""
{{business_details}}
"""

How to do it:
1. Group together questions that are repeated or very similar and write one answer for each. Don't skip any.
2. Answer what is being asked in the first sentence and add only what's necessary: between 25 and 70 words per answer, with short sentences and simple words.
3. Use only the details I've given you. Don't make up prices, opening hours, delivery times, shipping costs, return conditions, guarantees or legal rules. If a detail is missing, write what I need to fill in between square brackets, for example [shipping price].
4. If the answer depends on the case (for example, a price that varies), explain what it depends on and ask the customer for the details you need to give them a specific answer.
5. End each answer by inviting the customer to keep the conversation going, without stock template phrases.
6. With a friendly tone you can use the occasional emoji; with a formal tone, none.

Output format:
- For each question: the question in bold and, below it, the answer ready to send.
- At the end, a section called "Details I'm missing" listing everything left in square brackets. If nothing is missing, say so in one line.
- Don't add introductions or separate explanations.

## How to use

1. Describe your business in one sentence, choose the tone (friendly, formal, warm…), paste the questions you get asked most and paste all the real details you have: opening hours, prices, shipping, returns, payment methods.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and save the answers as quick replies in WhatsApp Business or as templates in your email.
3. Before using them, fill in anything left in square brackets and check that every price, opening time and condition matches what you really offer.

## Example output

With the business "neighborhood bakery that makes cakes to order", the tone "friendly", the questions "What time do you open?" and "How much does a custom cake cost?" and the details "Opening hours: Monday to Saturday 7:30–14:00 and 17:00–20:00; Sundays 8:00–13:00. Cakes: price depends on size and filling":

> **What time do you open?**
> Hi! We're open Monday to Saturday from 7:30 to 14:00 and from 17:00 to 20:00, and on Sundays from 8:00 to 13:00. We'll be waiting for you with freshly baked bread! 🥐
>
> **How much does a custom cake cost?**
> The price depends on the size and the filling. Tell us how many people it's for and what flavor you like, and we'll give you the exact price. To order one we need [days' notice]. When do you need it for?
>
> **Details I'm missing**
> - [days' notice]
