---
type: prompt
title: Write a note for a gift or a card
description: Suggests short personal notes for a book, a greeting card or a gift, tailored to you.
category: writing
tags:
  - dedication
  - card
  - gift
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - who_it_is_for
  - occasion
  - tone
  - details
searches:
  - what to write in a birthday card
  - inscription for a book I'm giving
  - sweet message for an anniversary gift
  - Christmas card message for family
  - short note to tuck in a present for my teacher
translated_from:
  lang: es
  hash: 918a3ccf3fca
---

Act as someone who is very good at writing short, heartfelt messages. I want a short message for a gift or a card.

Who it's for and how we're related: {{who_it_is_for}}
Occasion and type of gift or card: {{occasion}}
Tone I want: {{tone}}
Details you can use (memories, likes, jokes we share):
"""
{{details}}
"""

How to do it:
1. Write 3 messages that are different from each other: a short one (one or two sentences), a more emotional one and a more original one. If the tone I ask for doesn't allow humor, make the third one original without jokes.
2. Tailor each one to the person, to our relationship and to the occasion. If the gift is a book, you can make a nod to reading without making up the title.
3. Use only the details I give you. Don't make up memories, anecdotes, names, dates, years together or places that don't appear above. If a message would work better with a piece of information I haven't given, leave it in square brackets for me to fill in, for example [name] or [place where we met].
4. If the details are empty or very general, write warm messages but without making up anything specific.
5. Avoid worn-out clichés and forced rhymes.
6. Each message should be 40 words at most, ready to copy by hand. End each one with [your name] if a signature fits.

Response format:
- For each option, a short bold title (Short, Emotional, Original) and the text of the message below it.
- No explanations or introductions.
- At the end, a single line with a question only if you're missing something important to fine-tune them (for example, the person's name).

## How to use

1. Fill in who it's for (and how you're related), the occasion and the type of gift, the tone you want and any real detail or memory you'd like to include; if nothing comes to mind, leave it empty.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and pick the message you like best, or mix sentences from several.
3. Before writing it on the card, fill in anything left in square brackets and check that everything it says is true and sounds like you.

## Example output

With "my mother, Rosa", "her 60th birthday, a card with a bouquet of flowers", tone "affectionate" and the detail "she always sings while she cooks":

> **Short**
> Happy birthday, Mom. May your 60s sound like your kitchen: full of music. [your name]
>
> **Emotional**
> Rosa, Mom: thank you for filling the house with songs and love. Today the flowers are for you, and the applause too. I love you so much. [your name]
>
> **Original**
> Notice to the family: the kitchen's official singer turns 60 and has the day off today. This time we sing for you, Mom. Happy birthday. [your name]
