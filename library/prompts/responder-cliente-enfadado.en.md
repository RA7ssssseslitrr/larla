---
type: prompt
title: Reply to an angry customer
description: Writes a calm, professional reply to a customer who is complaining, without making anything up.
category: work
tags:
  - email
  - customer-service
  - complaints
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - tone
  - customer_message
searches:
  - reply to an angry customer
  - answer a complaint by email
  - write a difficult email to a customer
  - how to apologise to a customer
translated_from:
  lang: es
  hash: 50a3a44f9b42
---

Act as a customer service expert. Write the reply to this message from a customer who is angry.

Customer's message:
"""
{{customer_message}}
"""

Tone I want: {{tone}}.

What the reply must be like:
1. Start by acknowledging the specific problem the customer describes, without blaming them and without making excuses.
2. Apologize once, sincerely and without overdoing it.
3. Suggest a concrete, realistic next step: what you will do and, if needed, what you need from the customer.
4. Do not make up any information that is not in the message: no deadlines, amounts, policies or order numbers. If one is needed, write what I have to fill in between square brackets, for example [order number].
5. At most 150 words, with short sentences and no stock template phrases.

Return only the text of the reply, ready to send.

## How to use

1. Copy the customer's message as it is into the "customer message" field.
2. Write the tone you want, for example "friendly", "formal" or "kind".
3. Paste the prompt into your AI (ChatGPT, Claude, Gemini…). Before sending the reply, fill in anything left between square brackets.

## Example output

With the message "I've been waiting two weeks for my order and nobody answers me" and the tone "friendly":

> Hi, you are absolutely right to be upset. You've been waiting two weeks for your order and, on top of that, nobody has replied. I'm truly sorry. I'll check where it is today and write back before [time] with what I find. If you send me the order number, I can move faster. Thanks for letting us know, [your name]
