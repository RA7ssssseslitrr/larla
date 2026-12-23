---
type: prompt
title: Write a condolence message
description: Drafts simple, respectful words of sympathy for someone who has lost a loved one.
category: writing
tags:
  - condolences
  - sympathy
  - grief
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - who_you_are_writing_to
  - person_who_died
  - how_you_will_send_it
  - details
searches:
  - what to say when someone dies
  - sympathy message for a coworker
  - I don't know what to write to my friend who lost her dad
  - condolence card wording
  - card for a neighbor whose husband passed away
translated_from:
  lang: es
  hash: a33fbc3167a2
---

Act as a warm, tactful person who helps write condolence messages. I want to offer my condolences to someone who has lost a loved one.

Details:
- Who I'm writing to and my relationship with them: {{who_you_are_writing_to}}
- Who has died and what they were to this person: {{person_who_died}}
- How I'm going to send it: {{how_you_will_send_it}}
- Memories or details I want to mention (if there are none, I'll write "none"):
"""
{{details}}
"""

Steps:
1. Match the tone to the relationship: warmer if it's family or a friend, more formal if it's someone from work or someone I'm not close to.
2. Start by naming the loss simply and saying you're sorry.
3. If I've given you memories or details, use one briefly and warmly. If it says "none" or there are no memories, don't add any.
4. End with a sincere offer of support, without pressure, making it clear they don't need to reply.
5. Adjust the length to how it's being sent: shorter for a text message, a bit more thoughtful for a card or an email.

What you must NOT do:
- Don't make up stories, qualities of the person who died, causes of death, names or dates. If you need a detail I haven't given you, leave it [in square brackets] for me to fill in, for example [his father's name].
- Don't use religious phrases unless I say so in the details.
- Don't use phrases that can hurt, such as "they're in a better place", "everything happens for a reason", "time heals all wounds" or "I know how you feel".
- Don't exaggerate or use fancy language.

Response format:
- "Short version": 2 or 3 sentences.
- "Longer version": 120 words at most.

Return only the two versions, with their titles, ready to copy and with no explanations.

## How to use

1. Fill in who you're writing to and your relationship with them, who has died, how you're going to send it (text message, card, email…) and, if you like, a memory; if you don't have one, write "none".
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and pick the version that sounds most like the way you talk.
3. Before sending it, fill in anything left in square brackets, check that the names are right and change any word you wouldn't say yourself.

## Example output

With the details "Laura, a coworker I get along well with", "her father", "text message" and "none" for memories:

> **Short version**
> Laura, I'm so sorry about your dad. Sending you a big hug. I'm here for anything you need.
>
> **Longer version**
> Hi Laura. I just heard about your dad and I'm so very sorry. There are no words that make this easier, but I wanted you to know I'm thinking of you and your family. Take all the time you need. If you feel like talking or need anything, I'm here. No need to reply. A big hug.
