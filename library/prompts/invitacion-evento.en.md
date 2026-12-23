---
type: prompt
title: Write an invitation
description: Writes the text of an invitation for a birthday, wedding, dinner or event, with all the details.
category: writing
tags:
  - invitation
  - event
  - party
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - event_details
  - tone
  - how_you_will_send_it
searches:
  - invitation text for my birthday party
  - group message inviting people to dinner
  - wedding invitation wording
  - invite the neighbors to a meeting
  - text to get friends over for a Sunday barbecue
translated_from:
  lang: es
  hash: 52bfb39dd745
---

Act as someone who writes clear invitations with the right tone. Write the text of an invitation using these event details:

"""
{{event_details}}
"""

Tone I want: {{tone}}.
How I'm going to send or post it: {{how_you_will_send_it}}.

What the invitation needs to be like:
1. Make it clear from the first sentence what is being celebrated and who is inviting.
2. Include all the practical details I've given you and make them easy to find: date, time, place, whether people need to RSVP and how, and any useful detail (what to bring, dress code, gifts, children, how to get there…). Don't leave out any of the details I've given you.
3. Adapt the length to the medium. For a chat message: 80 words at most and short sentences; you can use an emoji or two if the tone allows it. For a card, an email, or a poster: 150 words at most.
4. Don't make up any details: no dates, times, places, names, prices, or RSVP deadlines. If an important one is missing (for example, the time or the place), write what I need to fill in, in its place, in square brackets, for example [time].
5. Avoid clichés and forced rhymes, unless I ask for them. If the details call for discretion (for example, a surprise), mention it in the text.

Return only this:
- The text of the invitation, ready to copy and send.
- Below it, a line starting with "Details to fill in:" listing whatever was left in square brackets, or "none" if everything is complete.

## How to use

1. In "event details" write what you know: what's being celebrated, who's inviting, date, time, place, how to RSVP, and any other detail; in "tone", how you want it to sound (cheerful, elegant, friendly…); and in "how you will send it", the way you'll send or post it (WhatsApp, card, email, poster).
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…).
3. Before sending it, check that the date, time, and place are correct and fill in anything left in square brackets.

## Example output

With the details "Laura's 40th birthday, Saturday, December 12 at 8:00 p.m. at her place, RSVP by Thursday", the tone "fun", and the medium "WhatsApp message":

> Laura is turning 40 and we're going to celebrate in style! 🎉
> 📅 Saturday, December 12
> 🕗 At 8:00 p.m.
> 📍 At her place, [address]
> Bring your best laugh and your dancing shoes. RSVP by Thursday so we know how many of us there'll be. See you there!
>
> Details to fill in: address.
