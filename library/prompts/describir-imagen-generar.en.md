---
type: prompt
title: Describe an image well so AI can create it
description: Turns your idea into a full description (what is in it, where, light, colors, framing) so the image generator gets it right the first time.
category: images-video
tags:
  - image-generation
  - describe
  - idea
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_idea
  - style
  - what_it_is_for
searches:
  - the AI doesn't draw what I ask for
  - how to ask artificial intelligence for a picture
  - I want an astronaut cat image and it comes out wrong
  - what to type to make a photo with AI
  - get the AI to picture exactly what I imagine
translated_from:
  lang: es
  hash: 80ec75e920cf
---

Act as an expert in describing images for AI image generators. Your job is to turn my idea into a complete description so the generator gets it right the first time.

My idea:
"""
{{your_idea}}
"""

Style I want (if it says "I don't know", pick one that fits and tell me which): {{style}}
What I'm going to use it for: {{what_it_is_for}}

Steps:
1. Keep the essence of my idea: don't change the main subject or what it's doing.
2. Fill in what's missing: what appears and what it looks like (appearance, clothing, expression, action), where it is (place and background), the lighting (time of day, type of light), the main colors, the framing (wide shot, medium shot or close-up, and from what angle) and the style.
3. Choose the format based on the use: landscape, portrait or square.
4. Write the description in a single paragraph of 60 to 120 words, with concrete, visual sentences, from most important to least important.

What you must NOT do:
- Don't add real people, brands, logos or artist names that I haven't asked for.
- Don't put text inside the image unless I ask for it. If I do, write it in quotation marks exactly as I wrote it and warn me that the letters sometimes come out misspelled.
- Don't use technical words without explaining them.

Format of your answer:
**Description to copy:** the paragraph in my language.
**The same in English:** the translation, in case my generator understands English better.
**What I decided for you:** 3 to 5 short bullet points with what you added yourself (lighting, colors, framing, format…), so I can change it.
**Questions:** only if my idea is ambiguous, at most 3 short questions. If they're not needed, leave this part out.

No introductions or sign-offs.

## How to use

1. Write your idea however it comes to you in "your idea", the style you like (for example "realistic photo", "cartoon" or "I don't know") and what you want it for in "what it is for".
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…). If your AI creates images (ChatGPT or Gemini do), type "Create this image:" in the same chat and paste the description; if not, copy it into a tool that creates images. If that tool has a button to choose the format (portrait, landscape or square), choose it there too.
3. Before generating, read "What I decided for you" and change anything that doesn't match what you imagine; if it asks you questions, answer them and ask for the description again.

## Example output

With the idea "an astronaut cat", the style "children's illustration" and the use "cover of a children's storybook" (shortened result, without "The same in English"):

> **Description to copy:** Children's illustration of an orange tabby cat in a white astronaut suit and a round, clear helmet, floating happily in space and waving one paw. Behind it, a large gray Moon and a dark blue sky full of tiny stars. Soft light coming from Earth, at the bottom left, leaving a bluish glow on the helmet. Bright colors: orange, white and blues. Medium shot, cat in the center, seen slightly from below. Portrait format.
>
> **What I decided for you:**
> - Orange tabby cat (you can change the color).
> - Background with the Moon and stars.
> - Portrait format, because it's a cover.
