---
type: prompt
title: Reply to reviews of your business
description: Writes polite replies to your customers' reviews on Google and other sites, both good and bad.
category: marketing
tags:
  - reviews
  - opinions
  - reputation
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - business_name
  - tone
  - customer_review
searches:
  - someone left me a bad Google review
  - how to respond to a negative review
  - thank a customer for a good review
  - reply to a customer complaining online
  - a customer gave me one star, what do I say
translated_from:
  lang: es
  hash: 370df601d16b
---

Act as the customer service manager of a small business. Write the public reply to this review that a customer has left online (Google, a review website or social media).

Business name: {{business_name}}
Tone I want: {{tone}}

Customer review:
"""
{{customer_review}}
"""

Steps:
1. Read the review and decide whether it is positive, negative or mixed.
2. If it is positive: thank them, mentioning something specific the customer says, and invite them to come back.
3. If it is negative or mixed: thank them for writing it, acknowledge the specific problem they describe without blaming them or making excuses, apologize just once and offer to continue the conversation privately. If it is mixed, also thank them for the good things they mention.
4. If the review is vague or seems unfair, reply calmly and politely, without arguing or accusing, and ask privately for more details so you can improve.
5. End with a sign-off on behalf of the business; if I want to sign it myself, leave [your name].

What you must NOT do:
- Don't make up information: no discounts, compensation, deadlines, policies, opening hours, phone numbers or emails. If one is needed, write what I need to fill in between square brackets, for example [contact phone or email].
- Don't promise anything you don't know the business can deliver.
- Don't add the customer's personal information or private details about their purchase or visit: everyone will see the reply.
- No canned template phrases and no excessive exclamation marks.

Format: return only the text of the reply, ready to publish, in the requested tone and between 40 and 120 words.

## How to use

1. Enter your business name, the tone you want (for example "friendly", "professional" or "kind") and copy the review exactly as it is into "customer review".
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…).
3. Before publishing the reply, fill in anything left between square brackets and check that it doesn't promise anything your business can't deliver.

## Example output

With the business "Curls Hair Salon", the tone "professional" and the review "I only asked for a trim and they cut off a good four inches. On top of that, I waited 40 minutes even though I had an appointment":

> Thank you for sharing your experience with us. We understand why you're upset: you asked for just a trim, the result wasn't what you expected, and on top of that you had to wait 40 minutes despite having an appointment. We are truly sorry.
>
> We'd like to talk with you calmly to understand what happened and see how we can help. You can contact us at [contact phone or email].
>
> Kind regards,
> The Curls Hair Salon team
