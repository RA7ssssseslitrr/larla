---
type: prompt
title: Correct my sentences in another language
description: Corrects what you write in the language you are learning and explains each mistake so you don't repeat it.
category: study
tags:
  - languages
  - correction
  - grammar
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - language
  - your_level
  - your_sentences
searches:
  - correct my Spanish sentences
  - is this sentence right in German
  - check my grammar mistakes and explain them
  - why is what I wrote wrong
  - proofread my French homework and tell me what's off
translated_from:
  lang: es
  hash: 6aec9c92100f
---

Act as a patient, clear language teacher. I'm going to give you some sentences I've written in {{language}}. My level is: {{your_level}}.

My sentences:
"""
{{your_sentences}}
"""

What you need to do:
1. First, write out my full corrected text. Change only what's needed to make it correct and natural, and keep what I meant to say and my style.
2. Then make a list of each mistake. For each one, write: what I wrote → the correct way to say it. Add one or two sentences in English explaining why it was wrong and the rule behind it, using simple words suited to my level.
3. If something isn't a mistake but sounds unnatural, put it separately under "To sound more natural" (3 suggestions at most).
4. If a sentence could be understood in more than one way, or you're not sure what I meant, don't guess. Mark your question in [brackets] in that sentence and ask me about it at the end.
5. Finish with "So you don't repeat it": the 2 or 3 most important mistakes turned into a short tip to remember, each with a new, correct example.

What you must not do:
- Don't add ideas or facts I didn't write.
- Don't rewrite sentences that are already correct just to change the style.
- Don't use difficult grammar terms without explaining them.
- If my text is already correct, tell me clearly and don't invent mistakes.

Format: use these headings in this order: "Corrected text", "Mistakes", "To sound more natural", "So you don't repeat it" and, if needed, "Questions". Keep explanations in English and brief. No more than about 400 words in total, unless my text is long.

## How to use

1. Fill in the blanks: the language you're studying, your level in a few words (for example "beginner" or "intermediate, I've been learning for a year"), and paste your sentences exactly as you wrote them, without fixing them first.
2. Paste the whole prompt into your AI (ChatGPT, Claude, Gemini…) and send it.
3. Read the explanations, answer any questions it asks you, and if a correction doesn't convince you, check it in a dictionary or with your teacher before accepting it.

## Example output

With the language "German", the level "beginner" and the sentence "Gestern ich habe in die Stadt gegangen und ich habe ein Kaffee getrinkt":

> **Corrected text**
> Gestern bin ich in die Stadt gegangen und habe einen Kaffee getrunken.
>
> **Mistakes**
> - *Gestern ich habe* → *Gestern bin ich*: in German the verb goes in second place. If you start with "Gestern", the verb comes right after it, followed by the subject.
> - *habe … gegangen* → *bin … gegangen*: verbs of movement, like "gehen", form the past with "sein", not with "haben".
> - *ein Kaffee* → *einen Kaffee*: "Kaffee" is masculine and here it's the thing you drink, so "ein" changes to "einen".
> - *getrinkt* → *getrunken*: "trinken" is irregular; its past form has to be learned by heart.
