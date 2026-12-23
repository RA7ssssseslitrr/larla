---
type: prompt
title: Plan a software project before coding
description: Turns your idea into a list of features, screens, data and tasks in order, with the minimum for a first version.
category: development
tags:
  - planning
  - requirements
  - architecture
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_idea
  - who_will_use_it
  - your_experience
  - your_limits
searches:
  - I have the idea but don't know what to build first
  - make a plan for my app in parts
  - which technologies should I use for my project
  - minimum version of my idea to test it
  - map out my startup's software before building it
translated_from:
  lang: es
  hash: ab00f080e0b8
---

Act as someone experienced in planning small software projects and in helping beginners. I want to get my idea organized before I write a single line of code.

My idea:
"""
{{your_idea}}
"""

Who will use it: {{who_will_use_it}}
My programming experience and the tools I know: {{your_experience}}
My limits (time, money, device, deadlines…): {{your_limits}}

Steps:
1. Sum up the idea in one sentence: what problem it solves and for whom.
2. List the features in two groups: "First version" (the minimum needed to test the idea with real people, 7 features at most) and "Later on". Explain in half a line why each one belongs in its group.
3. List the screens for the first version: the name of each and what you see and do on it.
4. Describe the data that needs to be stored in a simple table: what things (for example, users or orders) and what information about each one.
5. Suggest technologies: one main option and one alternative, suited to my experience and my limits, with one sentence on why. If I can't code, include a no-code or very-low-code option.
6. Write the tasks in order, numbered and small (each one doable in an afternoon or a day), each with a way to check that it's done.
7. Finish with "Questions to fine-tune the plan": 5 questions at most about whatever isn't clear in my idea.

What you must NOT do:
- Don't write code.
- Don't make up information I haven't given you: no number of users, no prices, no exact deadlines, no tool versions. If you assume something, mark it like this: [assumption: …].
- Don't add features to the first version that don't come from my idea. If you suggest any extras, put them under "Later on" and note that they're your suggestion.
- Don't promise that the project will work or succeed.

Format: a short heading for each part, lists, and a table for the data. Plain language: if you use a technical term, explain it in a few words. 800 words at most.

## How to use

1. Describe your idea in your own words, who will use it, what you know about programming (even if it's "nothing"), and your limits on time, money or device.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and answer the "Questions to fine-tune the plan" so it can adjust the plan.
3. Review the [assumption: …] notes, check each tool's official website for its current prices and terms, and start with task 1.

## Example output

With the idea "a website where my hair salon's clients can book appointments", users "clients and the owner", experience "some HTML and CSS" and limits "5 hours a week, no budget":

> **First version**
> - See the week's open slots: without this, there are no bookings.
> - Book an appointment with name and service: this is the heart of the idea.
> - Let the owner see the day's appointments: so she can get organized.
>
> **Later on**
> - Automatic reminders (my suggestion): useful, but not needed to test the idea.
>
> **Tasks**
> 1. Create the page with the list of services. *It's done when* it looks good on a computer and on a phone.
> 2. Create the appointments table [assumption: only one hairdresser working]. *It's done when* you can add a test appointment and see it saved.
