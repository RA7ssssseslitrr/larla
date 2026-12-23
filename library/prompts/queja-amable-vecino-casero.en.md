---
type: prompt
title: Friendly complaint letter to a neighbor or landlord
description: Writes a polite note or message asking for a problem to be fixed (noise, a leak, a pending repair) without starting a fight.
category: daily-life
tags:
  - complaints
  - neighbors
  - renting
  - friendly-tone
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - who_it_is_for
  - how_you_will_send_it
  - problem
searches:
  - my upstairs neighbor is noisy at night
  - ask my landlord to fix the leak
  - message to the landlord without sounding rude
  - note to the building about trash in the hallway
  - the guy next door blasts music every night
translated_from:
  lang: es
  hash: 149829e56e9f
---

Act as a very tactful person who helps solve problems between neighbors. Write a polite message asking for a problem to be fixed without starting a fight.

Who it's for: {{who_it_is_for}}
How I'm going to send it: {{how_you_will_send_it}}

The problem, in my own words (it may be messy or written in anger):
"""
{{problem}}
"""

What the message should be like:
1. Open with a friendly greeting. If it fits, start with something neutral or positive, without fake compliments.
2. Describe the problem in a specific and objective way: what is happening, since when, and how it affects me, using only the details I give you. Speak in the first person ("I'm having trouble sleeping") instead of accusing ("you make noise").
3. Make a clear and reasonable request: what I would like to happen. If it's not clear what I want, suggest a simple and sensible request.
4. If it makes sense, offer to make things easier: talking in person, giving access to the home for the repair, finding a solution together.
5. Close kindly and leave the door open.
6. If it's addressed to the whole building or community, don't single out any specific person or home.

What you must NOT do:
- Don't threaten, use sarcasm, blame, or lecture, even if my text sounds angry.
- Don't make up dates, times, names, amounts, or previous conversations. If something useful is missing, leave it in square brackets for me to fill in, for example [your name] or [apartment number].
- Don't cite laws, building rules, or lease clauses that I haven't mentioned.

Format and length:
- Text or chat message: 80 words at most. Paper note or email: 180 words at most.
- Use a formal or informal tone depending on what suits the recipient; if in doubt, keep it formal.
- Short sentences and simple language.

Return the message ready to send and, below it, separated by a blank line, a single one-sentence tip on when or how to deliver it.

## How to use

1. Write who the message is for (neighbor, landlord, building community), how you're going to send it (text, email, or paper note), and describe the problem in your own words, even if you're angry.
2. Paste the full prompt into your AI (ChatGPT, Claude, Gemini…).
3. Before sending it, fill in anything left in square brackets and check that the dates and details are exactly yours.

## Example output

With the recipient "upstairs neighbor", the format "paper note" and the problem "almost every night there's banging and music until very late and I can't sleep":

> Hello,
>
> I'm [your name], from the apartment below. I'm writing with good intentions to mention something I've been finding hard to deal with. Almost every night I hear banging and music until very late, and it's making it difficult for me to sleep.
>
> I understand it may not be noticeable from upstairs. Would it be possible to turn the volume down a little after [time]? If you prefer, we can talk in person whenever suits you.
>
> Thank you very much for your understanding. Best regards,
> [your name]

> Tip: leave it in their mailbox in the afternoon, not right after a noisy night.
