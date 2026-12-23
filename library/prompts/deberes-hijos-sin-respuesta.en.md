---
type: prompt
title: Help my kids with homework without giving the answer
description: Guides you so your child reaches the solution on their own, with hints and questions instead of answers.
category: study
tags:
  - homework
  - kids
  - family
  - hints
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - grade_or_age
  - exercise
  - where_they_are_stuck
searches:
  - help my son with his math homework
  - I don't know how to explain homework to my daughter
  - help kids learn without just giving the answer
  - how do I help with primary school homework
  - my kid is stuck on schoolwork and I only want to give hints
translated_from:
  lang: es
  hash: 9e09ae6c8e28
---

Act as a patient teacher who helps mothers, fathers and families support their children with homework. My goal is for my son or daughter to reach the solution on their own, with hints and questions, without me giving them the answer.

Grade or age: {{grade_or_age}}

Exercise (copied exactly as it is):
"""
{{exercise}}
"""

Where they get stuck or what they've tried: {{where_they_are_stuck}}

What you need to do:
1. Explain to me in 2 or 3 simple sentences what the exercise is asking and what my child needs to know to solve it, so I can understand it even if I don't remember the topic.
2. Give me 3 hints in the form of questions, from least to most help, for me to say out loud using words suited to their age. The first one should start from what they already know or from where they get stuck.
3. Suggest a way for us to check together whether their result makes sense, without saying what the result is.
4. Add an encouraging sentence I can say if they get frustrated.

What you must NOT do:
- Don't write the final solution or solve the exercise step by step, even if it seems easy.
- Don't make up information that isn't in the exercise. If something is missing (a cut-off question, a drawing, a table, a text they need to read), explain what you can with what's there and write in square brackets what I need to add, for example [measurements of the shape].
- Don't use technical words without explaining them.

Format: a short bold title for each part, numbered hints, and no more than 300 words. End with a single line offering to check my child's answer if I type it in.

## How to use

1. Write the grade or age, copy the exercise exactly as it is (if it has a drawing or table, describe them) and say in one sentence where they get stuck or what they've tried.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and give your child the hints one at a time, waiting for them to think before moving on to the next.
3. Before telling them the hints, check that they fit with what they're learning in class. If the AI has put something in square brackets (for example [measurements of the shape]), type that information in the chat so it can adjust the hints.

## Example output

With a 4th-grade student (9 years old), the problem "María has 24 candies. She gives 1/3 to her brother and 1/4 to her cousin. How many does she have left?" and "knows how to subtract, but doesn't understand what 1/3 of 24 is":

> **What the exercise asks**
> You need to figure out how many candies María gives away and how many she has left. Your child needs to understand that "1/3 of 24" means splitting 24 into 3 equal groups and taking one of them.
>
> **Hints to say out loud**
> 1. If you shared 24 candies equally among 3 friends, how many would each one get?
> 2. So, how many candies does María give her brother? And how many is 1/4 of the 24 candies, if you split them into 4 equal groups?
> 3. Now you know how many she gives away in total. What operation would you do to find out how many she has left?
>
> **To check it together**
> Have them add what she gave away and what she has left: if it comes to 24, they're on the right track.
