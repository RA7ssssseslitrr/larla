---
type: prompt
title: Write an email asking for something
description: Drafts a clear, polite email to ask for information, a favor, permission or a document.
category: work
tags:
  - email
  - request
  - work
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - who_it_is_for
  - your_request
  - tone
searches:
  - email asking my boss for something
  - how to ask for a favor by email without being annoying
  - request a document from HR
  - ask a supplier for information
  - drop a note requesting a letter from the company
translated_from:
  lang: es
  hash: c2ed0e93233b
---

Act as an expert in professional communication. Write an email asking for something in a clear and polite way.

Who it's addressed to: {{who_it_is_for}}

What I need to ask for and the details I have:
"""
{{your_request}}
"""

Tone I want: {{tone}}.

What the email should be like:
1. Write a short subject line that says what the request is about.
2. Greet the recipient appropriately and explain the reason for the email in one or two sentences.
3. State what you're asking for directly and specifically, in the first few lines, without beating around the bush or apologizing too much.
4. If it helps, briefly explain what you need it for. Make it easy to reply: make clear what the other person needs to do and by when, but only if I've said so.
5. End with a brief thank-you and a sign-off.

What you must NOT do:
- Don't make up dates, deadlines, names, figures, reference numbers or reasons that aren't in my details. If any are needed, write what I have to fill in myself in square brackets, for example [date] or [your name].
- Don't pressure, don't sound demanding and don't use stock template phrases.
- Don't add promises or commitments on my behalf that I haven't mentioned.

Response format:
- First line: "Subject: …".
- Then, the body of the email: 150 words at most, with short sentences and brief paragraphs.
- If my details are unclear or something important is missing, add "To review:" at the end, separate from the email, with a list of no more than three points about what should be filled in or clarified.

Return only that, ready to copy.

## How to use

1. Fill in who the email is for (for example "my boss, Laura" or "the human resources department"), what you need to ask for with any details you have, and the tone you want, such as "formal" or "friendly".
2. Paste the full prompt into your AI (ChatGPT, Claude, Gemini…) and send it.
3. Before sending the email, fill in everything left in square brackets, check the "To review" list if there is one, and make sure the dates and names are correct.

## Example output

With the recipient "my boss, Laura", the request "I want to ask for Friday the 12th off because I'm moving house. I'm up to date with my work" and the tone "friendly but professional":

> Subject: Request for a day off on Friday the 12th
>
> Hi Laura,
>
> I'm writing to ask for Friday the 12th off. I'm moving house that day and need the full day to sort it out.
>
> I'm up to date with my work, so it shouldn't affect anything we have going on.
>
> Could you let me know if that works for you?
>
> Thanks, Laura.
>
> Best regards,
> [your name]
