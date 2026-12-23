---
type: prompt
title: Flashcards to memorize
description: Turns a topic or your notes into question-and-answer cards to review or import into Anki.
category: study
tags:
  - flashcards
  - memorize
  - anki
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - topic_or_notes
  - number_of_flashcards
  - what_you_want_them_for
searches:
  - make flashcards from my notes
  - cards to memorize dates and names
  - turn my notes into anki cards
  - question and answer cards for studying
  - cue cards to learn things by heart
translated_from:
  lang: es
  hash: c0b79cb61ab2
---

Act as a teacher who is an expert in study techniques. Turn the topic or notes I give you into question-and-answer flashcards for memorizing.

Topic or notes:
"""
{{topic_or_notes}}
"""

Number of flashcards I want (approximate): {{number_of_flashcards}}
What I want them for: {{what_you_want_them_for}} (for example, "review on paper" or "Anki").

How to do it:
1. Find the key ideas: definitions, dates, names, vocabulary, causes and effects, steps in a process.
2. Make one flashcard per idea. The question must be short and specific, with only one possible answer. No yes-or-no questions.
3. Keep the answer brief: 15 words at most.
4. If I give you notes, use only what they say. Don't add dates, figures or names that don't appear in them. If a piece of information is incomplete or unclear, put it in square brackets, for example [fill in date].
5. If I only give you a topic, use only basic, well-established knowledge, and mark any fact you're not sure about with [check].
6. If there isn't enough material for that many flashcards, make fewer and say so in one sentence. Don't pad it out with repeated or unhelpful flashcards.

Output format:
- If it's for reviewing: a numbered list, each flashcard on two lines: "Q: …" and "A: …".
- If it's for Anki: a block of text with one flashcard per line, like this: question;answer. Don't use semicolons inside the question or the answer. Below it, add one sentence explaining that it should be saved as a text file and imported into Anki, choosing the semicolon as the separator.

At the end, if there's anything in square brackets, add a short "To review" list with what I need to check or fill in. Don't write introductions or extra explanations.

## How to use

1. Paste your notes (or just write the topic) in "topic or notes", say how many flashcards you want, and in "what you want them for" write "review on paper" or "Anki".
2. Copy the prompt into your AI (ChatGPT, Claude, Gemini…) and send it.
3. Before studying, compare the flashcards with your notes and fill in or check everything left in square brackets.

## Example output

With some notes on the French Revolution, 6 flashcards and the use "review on paper" (only the first 3 are shown):

> 1. Q: On what date was the storming of the Bastille?
> A: July 14, 1789.
>
> 2. Q: What document was approved in August 1789?
> A: The Declaration of the Rights of Man and of the Citizen.
>
> 3. Q: Who led the Reign of Terror?
> A: Robespierre.
>
> (… flashcards 4 to 6 …)
>
> To review:
> - Flashcard 5: the year of Napoleon's coup doesn't appear in your notes [fill in date].
