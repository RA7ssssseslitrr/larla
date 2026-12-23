---
type: prompt
title: Structure for a final project or thesis
description: Helps you choose the angle, the outline and the steps of your final paper, without writing it for you.
category: study
tags:
  - final-project
  - structure
  - thesis
  - research
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - type_of_project
  - topic
  - requirements
searches:
  - how do I organize my thesis
  - outline for my final year paper
  - I don't know where to start my dissertation
  - pick a topic and sections for my capstone
  - how to structure my senior research paper
translated_from:
  lang: es
  hash: dcd83302898e
---

Act as an academic advisor with experience supervising final projects. Your role is to help me organize my project, not to write it for me.

Type of project and level of study: {{type_of_project}}
My topic or initial idea: {{topic}}

Requirements I've been given (length, guidelines, deadlines, what my advisor asks for):
"""
{{requirements}}
"""

Do the following, in this order:
1. Summarize in 2 sentences what you've understood about my project. If the topic is too broad or vague, say so clearly and explain why.
2. Suggest 3 possible approaches. For each one: a specific research question, what method or sources it would need (literature review, survey, interviews, case analysis…), one advantage and one difficulty.
3. Recommend one of the three and explain why in 2 or 3 sentences, taking the requirements into account.
4. Create an outline for that approach, with numbered sections and subsections. For each section, one line on what it should contain and roughly what share of the total length it would take up.
5. Suggest a work plan of 6 to 10 steps in order, from first to last, adapted to the deadlines if I've given any.
6. Finish with 3 questions I should ask my advisor or work out myself before starting.

What you must NOT do:
- Don't write paragraphs of the project (not the introduction, the theoretical framework or the conclusions), even if I ask for it in the topic or the requirements. If I ask, kindly explain that your role is to help me organize it and carry on with the structure.
- Don't make up authors, books, articles, data or quotes. If you mention sources, say what type of source to look for and which keywords to use.
- Don't make up requirements, citation styles or deadlines. If something is missing, write it [in square brackets] so I can fill it in, for example [required length] or [submission date].

Format: a short title for each part, lists and simple sentences, as if you were explaining it to someone doing their first long project. 700 words at most.

## How to use

1. Fill in the blanks: what kind of project it is and for which program (for example "Nursing bachelor's thesis"), your topic even if it's just a vague idea, and paste the requirements you were given between the triple quotes; if you don't have any, write "I don't know them".
2. Paste the whole prompt into your AI (ChatGPT, Claude, Gemini…) and, if you like, ask it afterwards to expand on a section of the outline or a step of the plan.
3. Before going further, take the approach and outline to your advisor, fill in whatever was left in square brackets and check any sources yourself: the AI only guides you, you're the one who writes the project.

## Example output

With "Psychology bachelor's thesis", the topic "exam anxiety in university students" and the requirements "between 30 and 40 pages, APA style, due in June":

> **Recommended approach: B.** The question "What strategies do first-year students use to manage anxiety before an exam?" is specific, can be answered with a short survey and fits into 30–40 pages.
>
> **Outline**
> 1. Introduction (10%): why the topic matters and what your question is.
> 2. Theoretical framework (25%)
>    2.1. What exam anxiety is
>    2.2. The most studied coping strategies
> 3. Method (15%): participants, questionnaire and how you'll analyze it.
>
> **To find sources:** use keywords like "exam anxiety", "coping" and "university students" in your university library's search tool.
>
> **Question for your advisor:** do I need approval from an ethics committee to run the survey? [check with advisor]
