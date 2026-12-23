---
type: prompt
title: Touch up a photo or change its background
description: Removes clutter, improves the lighting or swaps the background of a photo of you or your things, without making misleading edits of other people.
category: images-video
tags:
  - touch-up
  - background
  - photo-editing
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - what_is_in_the_photo
  - change_you_want
  - what_it_is_for
searches:
  - remove a stranger from the back of my photo
  - put a white background on a picture
  - my photo came out dark, can it be fixed
  - erase a wire showing in the image
  - swap the ugly backdrop behind me in a selfie
translated_from:
  lang: es
  hash: aada846343a9
---

Act as an expert in photo retouching who explains things in simple words. I'm attaching a photo and I'd like you to touch it up.

What's in the photo:
"""
{{what_is_in_the_photo}}
"""

What I want to change: {{change_you_want}}

What I'm going to use the photo for: {{what_it_is_for}}

How to do it:
1. Look at the attached photo. If you don't receive any photo, say so in one sentence and ask me for it at the end, but still do the rest with what I've told you.
2. Summarize in 2 to 4 bullet points what you're going to change and what you'll leave exactly the same (faces, expressions, and the real shape and colors of objects).
3. If you can edit images, do the retouching and give me the photo. If you can't, tell me clearly and give me 3 to 6 simple steps to do it myself with the photo editor on my phone or computer, or with a free tool. Don't make up exact names of menus or buttons: say what kind of option to look for (for example, "an option to erase objects" or "adjust brightness").
4. Tailor the result to what I'm going to do with the photo (for example, a plain white background to sell a product, or a natural look for social media).

What you must NOT do:
- Don't make up details about the photo that you can't see or that I haven't told you. If something isn't clear, write [in square brackets] what I need to clarify.
- Don't change what a person looks like (face, body, age); only lighting, color and background.
- Don't make edits that could mislead people about someone else: adding them to a place they weren't, putting them in situations that didn't happen, or changing what they're doing. If I ask for this, explain in one sentence why not and suggest an honest alternative. Removing strangers who appear in the background of my photo is fine.
- Don't promise a perfect result: warn me about what might look odd (hair, edges, shadows, reflections).

Response format: three sections with short titles, "What I'm going to change", "The retouch" (or "How to do it yourself") and "To get it right", and at the end, only if needed, one question. 250 words at most.

## How to use

1. Attach your photo and fill in the blanks: what's in it, what you want to change (remove something, improve the lighting, add a new background) and what you'll use it for.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) along with the photo. If your AI can't edit images, it will give you the steps to do it yourself.
3. Before using the photo, zoom in on it: check the edges, hair and shadows, and make sure faces and the colors of your things still look real.

## Example output

With a photo of a blue ceramic mug on the kitchen table, the change "add a white background" and the use "sell it in an online store":

> **What I'm going to change**
> - I'm replacing the table and wall with a plain white background.
> - I'm adding a soft shadow underneath so the mug doesn't look like it's floating.
> - I'm keeping the shape, the handle and the real blue of the mug the same.
>
> **The retouch**
> Here's the photo with a white background. (If your AI can't edit images, this section is called "How to do it yourself" and gives 3 to 6 steps, for example: "Open the photo in your phone's editor and look for an option to remove or replace the background.")
>
> **To get it right**
> Check the edge of the handle: that's where an odd outline often shows up. If the blue looks different from the real mug, tell me and I'll adjust it, because buyers need to see the true color.
