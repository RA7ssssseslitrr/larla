---
type: prompt
title: Change the tone of a text
description: Rewrites a text to sound more formal, friendlier, kinder or firmer, depending on what you ask.
category: writing
tags:
  - tone
  - formal
  - casual
  - rewrite
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - original_text
  - tone
  - who_it_is_for
searches:
  - make this sound more professional
  - my message sounds rude, soften it
  - make it more casual and friendly
  - I want to sound firm but polite
  - reword my email so it doesn't come across as harsh
translated_from:
  lang: es
  hash: 361b71010bd8
---

Act as an expert writer. Rewrite the text I give you to change its tone, without changing what it says.

Original text:
"""
{{original_text}}
"""

Tone I want: {{tone}}.
Who it's for: {{who_it_is_for}}.

How to do it:
1. Keep the same message: the same requests, complaints, warnings, facts and decisions. Change only the words, the order and the way it's said.
2. Adjust the tone with the reader in mind:
   - More formal: respectful address (use more formal forms of address if they suit the recipient), complete sentences, a greeting and a sign-off.
   - Friendlier: natural, direct language, the way you'd talk to that person.
   - Kinder: describe the problem without blaming, focusing on how it affects you (“I find it hard to plan when…”), with warmth. Avoid words that sound like a reproach, such as “again”, “always” or “this is impossible”.
   - Firmer: clear and straight to the point, but polite: say hello, use “please” and don't sound curt.
   - If the requested tone is ambiguous, choose the most reasonable interpretation for that recipient and say so in a final bullet point.
3. Remove insults, sarcasm, angry capital letters and excessive exclamation marks.
4. You may add polite phrases (greeting, “please”, “thank you”, sign-off). Don't add anything else: no new proposals, offers or requests (like “shall we talk about it?”), and no apologies, explanations, promises, dates, figures or names that aren't in the original.
5. Keep any figures, dates and names exactly as they appear. If a piece of information is needed but missing, put it in square brackets for me to fill in, for example [name] or [your name].
6. Keep a similar length to the original: not counting the greeting and signature, at most one third longer. Respect the language and type of text: if it's a short message, keep it short.

Response format:
- First, the rewritten text, ready to copy.
- Then, a blank line and “What I changed:” with 2 or 3 bullet points of no more than 10 words each.
- Nothing else.

## How to use

1. Paste your text as it is into “original text”, write the tone you want (for example “more formal”, “kinder” or “firm but polite”) and who it's for.
2. Copy the whole prompt into your AI (ChatGPT, Claude, Gemini…) and send it.
3. Before using it, fill in anything left in square brackets and check that the figures, dates and names are the same as in your original.

## Example output

With the text “I asked you for the report on Monday and it's late again. This is no way to work”, the tone “kinder” and the recipient “a coworker”:

> Hi [name], the report I asked you for on Monday is running late, and it's hard for me to plan my part of the work. Thanks!
>
> What I changed:
> - Friendly greeting at the start.
> - The reproach now explains how it affects you.
> - Removed “this is no way to work”.
