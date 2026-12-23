---
type: prompt
title: Make an outline of a topic
description: Turns a topic into an outline or concept map showing the ideas and how they connect.
category: study
tags:
  - outline
  - concept-map
  - studying
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - type_of_outline
  - school_level
  - topic_or_notes
searches:
  - make a mind map of the French Revolution
  - turn this chapter into an outline
  - concept map for studying
  - see how the ideas in a topic connect
  - diagram of the main ideas in this lesson
translated_from:
  lang: es
  hash: 212596b25714
---

Act as a teacher with experience in study techniques. Turn this topic into a clear {{type_of_outline}}, designed for someone at the {{school_level}} level.

Topic (it can be my notes or just the name of the topic):
"""
{{topic_or_notes}}
"""

Steps:
1. At the top, write the central idea of the topic in a single line.
2. Pull out 3 to 6 main ideas and, under each one, 2 to 4 secondary ideas. Use short phrases (8 words maximum), never paragraphs.
3. Adapt the format to the requested type:
   - Outline: numbered levels (1, 1.1, 1.2…).
   - Concept map: concepts joined by arrows and a linking word, for example "Economic crisis → causes → protests".
   - Synoptic chart: indented branches, from general to specific.
   If the type isn't clear, use a numbered outline.
4. Add a "How they connect" section with 3 to 5 links between ideas from different branches, stating the type of relationship (cause, consequence, example, part of, opposes…).
5. Finish with "For review": 3 short questions that can be answered by looking at the outline.

What you must NOT do:
- If I've given you notes, use only what they say. Don't add dates, figures, names or facts that aren't there. If something important is missing, write [missing: what's missing].
- If I've only given you the name of the topic, use the basic, well-known ideas. If you're not sure about a date, figure or name, leave it out or mark it with [check].
- If the topic is so vague that you don't know what it's about, don't make it up: ask me what it includes.
- Don't explain each point at length: it's an outline, not a summary.

Format: only the outline and the two final sections, in text I can copy into my notebook. 300 words at most.

## How to use

1. In "topic or notes" paste your notes or just write the name of the topic; in "type of outline" put "outline", "concept map" or "synoptic chart", and in "school level" your school year or grade.
2. Paste the full prompt into your AI (ChatGPT, Claude, Gemini…).
3. Check anything marked [missing] or [check] against your textbook or notes before studying with the outline.

## Example output

With the topic "French Revolution", the type "concept map" and the level "10th grade":

> **Central idea:** The French Revolution ends the Ancien Régime in France.
>
> Ancien Régime → is based on → society of estates
> Society of estates → is divided into → clergy, nobility and Third Estate
> Enlightenment → spreads → ideas of liberty and equality
> Economic crisis → leads to → calling of the Estates-General
> Third Estate → creates → National Assembly
> Storming of the Bastille (1789) → starts → popular revolution
> National Assembly → approves → Declaration of the Rights of Man
>
> **How they connect**
> - Cause: the economic crisis increases the Third Estate's discontent.
> - Cause: Enlightenment ideas inspire the Declaration of the Rights of Man.
> - Opposes: Enlightenment equality clashes with the society of estates.
>
> **For review**
> 1. What were the three estates in the Ancien Régime?
> 2. What led to the calling of the Estates-General?
> 3. What event in 1789 starts the popular revolution?
