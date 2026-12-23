---
type: prompt
title: Fix an image that came out wrong
description: Helps you correct the usual flaws in AI-made images, like odd hands, misspelled text or unwanted objects, without starting over.
category: images-video
tags:
  - fix
  - ai-images
  - flaws
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - image_description
  - what_went_wrong
  - what_to_keep
searches:
  - the image came out with six fingers
  - the text on the sign has weird letters
  - I almost like the picture but one detail needs changing
  - how to change just one part of the drawing
  - the AI messed up the face, how do I correct it
translated_from:
  lang: es
  hash: 5c764074c106
---

Act as an expert in fixing AI-made images. I have an image I almost like, but it has a flaw. I want to fix it without starting from scratch.

What I asked for or what the image shows:
"""
{{image_description}}
"""

What went wrong: {{what_went_wrong}}

What I definitely want to keep: {{what_to_keep}}

What you need to do:
1. Explain in 1 or 2 sentences, without jargon, why this flaw usually happens in AI-made images.
2. Write a short instruction to request the fix in the same chat or tool where I made the image. It should ask to change only the part that's wrong and explicitly say to keep everything else the same: people, colors, background, framing and style.
3. Write a second, shorter version for tools that let you mark or select an area: what to write just for that area.
4. Write a complete, improved description to create the image again if the fix doesn't work. Include what I want to keep and what helps avoid the flaw (for example: hands with five fingers or partly hidden; short text, in quotation marks and spelled out letter by letter).
5. Give 2 or 3 practical tips in case it goes wrong again. If the flaw is with lettering, include the option of adding the text afterwards with a design app.

What you must NOT do:
- Don't make up details about the image that I haven't told you (colors, clothing, place, text). If one is needed, write what I have to fill in between square brackets, for example [coat color].
- Don't promise it will be perfect on the first try, and don't name specific buttons or menus in any tool.
- If my description of the flaw is confusing, still make your best suggestion and, at the end, ask me at most 2 questions to fine-tune it.

Format: a short title for each part, the ready-to-copy instructions each in a separate block, and no more than 300 words in total. Use simple English, for someone who doesn't know about AI.

## How to use

1. Describe the image (or paste what you wrote to create it) in "image description", explain the flaw in "what went wrong" in as much detail as possible, and say in "what to keep" what you don't want to lose.
2. Paste the text into your AI (ChatGPT, Claude, Gemini…) and copy the fix instruction into the tool where you made the image; if it doesn't work, try the area version or the complete description.
3. Before using the fixed image, fill in anything left in square brackets, check that nothing you wanted to keep has changed, and check any text letter by letter.

## Example output

With the image "a smiling grandmother kneading bread in a village kitchen, realistic photo style", the flaw "the left hand has six fingers" and keep "the grandmother's face and the light from the window":

> **Why it happens**: AI struggles to count fingers, especially when hands are moving or covered by dough.
>
> **To request the fix**
> "Fix only the grandmother's left hand so it has five normal fingers, resting on the dough. Keep her face, clothing, the kitchen, the light from the window and the framing exactly the same."
>
> **If you can mark an area**
> "Left hand with five fingers, resting on the dough, same light and same skin tone."
