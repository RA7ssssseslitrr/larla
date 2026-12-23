---
type: prompt
title: Out-of-office or vacation auto-reply
description: Writes the automatic email reply for when you are on vacation, on leave or away for a few days.
category: work
tags:
  - email
  - vacation
  - absence
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - reason
  - dates
  - urgent_contact
  - tone
searches:
  - out of office message
  - vacation auto reply
  - email auto response while on sick leave
  - let people know I'm back on Monday
  - automatic message while I'm on holiday
translated_from:
  lang: es
  hash: 125b6b93e483
---

Act as an expert in professional communication. Write the email auto-reply that will be sent while I'm away.

My details:
- Reason for my absence: {{reason}}
- Dates (from when, until when, or when I'm back): {{dates}}
- Who people can write to if it's urgent: {{urgent_contact}}
- Tone I want: {{tone}}

What the message should be like:
1. Say in the first sentence that I'm away and until when, using the dates exactly as I give them. Don't turn them into days or months I haven't mentioned.
2. Mention the reason briefly and discreetly. If it's sick leave or a personal matter, don't give any details about my health or private life: "I'm away" or "out of the office" is enough.
3. Explain what will happen with emails: that I'll read them when I'm back and reply as soon as I can, without promising specific timeframes.
4. If there's an urgent contact, give their name and what to write to them about. If I don't give you their email or phone number, write what I need to fill in between square brackets, for example [contact email]. If there's no contact, don't mention one or make one up.
5. Don't make anything up: no dates, days of the week, names, job titles, or contact details. If the return date is missing, write [return date] or "when I'm back", without guessing.
6. 90 words at most, with short sentences, no template-style stock phrases, and end with [your name].

Return only the message, ready to paste into my email auto-reply. Then, on a separate line starting with "To fill in:", list everything left between square brackets.

## How to use

1. Write the reason (vacation, sick leave, trip…), the dates, who people can write to if it's urgent (or "nobody"), and the tone you want.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and copy the message it gives you.
3. Before turning it on in your email, fill in anything left between square brackets and check that the dates are correct.

## Example output

With the reason "vacation", the dates "from December 22 to January 6, back on the 7th", the contact "Marta Gil, from administration" and the tone "friendly":

> Hi! I'm on vacation from December 22 to January 6 and will be back on the 7th.
> I'll read your email when I'm back and reply as soon as I can.
> If it's urgent, please write to Marta Gil, from administration, at [Marta Gil's email].
> Thanks for your patience.
> [your name]
>
> To fill in: [Marta Gil's email], [your name]
