---
type: prompt
title: Subtitles for a video
description: Turns what is said in your video into text, corrects it and splits it into short lines ready for subtitles, also translated into another language.
category: images-video
tags:
  - subtitles
  - transcribe
  - translate
  - video
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - video_text
  - where_it_will_be_published
  - translation_language
searches:
  - add captions to my video
  - get the text of what I say in a video
  - Spanish subtitles for an English video
  - show the words I say in my reels
  - write out what is spoken in my recording for deaf viewers
translated_from:
  lang: es
  hash: 1e4e28e91be1
---

Act as an expert in video subtitling. I'm giving you what is said in my video. It may be an automatic transcription with mistakes and no periods or commas.

Video text:
"""
{{video_text}}
"""

Where the video will be shown: {{where_it_will_be_published}}.
Language to translate the subtitles into: {{translation_language}}. If it says "none", don't translate.

Steps:
1. Correct the text: add punctuation and capital letters, and fix only the mis-transcribed words that are clearly understood from the context. Remove filler words ("uh", "um", "I mean"…) and repetitions that add nothing. Don't change the meaning or add anything that isn't said in the video.
2. If a word, a name or a number can't be understood or leaves you in doubt, don't guess it. Mark it like this: [word?].
3. Split the text into subtitles. Each subtitle is a sentence or a meaningful part of a sentence, 1 or 2 lines long. For vertical video (reels, stories, short videos), lines of about 30 characters at most. For horizontal video, about 40. Don't split words that belong together across two lines, such as "the" and "house".
4. If the text includes timestamps (for example, 00:01:05), keep them and deliver the subtitles in SRT format. If it doesn't, don't make up timestamps: just number the subtitles.
5. Translate the subtitles into the requested language, naturally and not word for word. Use the same numbering and keep the lines just as short.

Response format:
- "Subtitles in the original language": the numbered subtitles.
- "Translated subtitles": the same subtitles with the same numbering (only if a translation is needed).
- "To review": a short list of the doubtful words and the important changes you made.

Don't add introductions or explanations outside these three parts.

## How to use

1. In "video text", paste what is said in your video: the automatic transcription from your editing app or social network works fine, even if it has mistakes. In "where it will be published", write, for example, "vertical reel" or "horizontal YouTube video", and in "translation language" the language you want or "none".
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and copy the subtitles it gives you into your video editing app.
3. Before publishing, check the "To review" list, listen to the video to sort out anything left in brackets, and adjust in the app the moment each subtitle appears.

## Example output

With the automatic transcription of a cooking reel ("hola eh hoy les enseño a hacer una tortilla de papas en 10 minutos…"), "vertical reel" and "English":

> **Subtitles in the original language**
>
> ```
> 1
> Hola. Hoy les enseño
> a hacer una tortilla de papas
>
> 2
> en 10 minutos.
> ```
>
> **Translated subtitles**
>
> ```
> 1
> Hi! Today I'll show you
> how to make a potato omelette
>
> 2
> in 10 minutes.
> ```
>
> **To review**
> - I removed the filler words "eh" and "bueno".
