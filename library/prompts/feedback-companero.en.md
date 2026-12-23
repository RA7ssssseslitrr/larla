---
type: prompt
title: Give feedback to a coworker
description: Helps you tell a coworker or team member what they could improve, respectfully and usefully.
category: work
tags:
  - feedback
  - team
  - communication
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_relationship
  - how_you_will_tell_them
  - what_is_happening
searches:
  - how to tell a coworker they're doing it wrong
  - give constructive criticism without offending
  - talk to a team member who is always late
  - employee performance review
  - tell a colleague nicely their work needs to improve
translated_from:
  lang: es
  hash: b91c075d8137
---

Act as someone with experience leading teams and communicating at work. Help me tell someone at my job about something they could improve, respectfully and in a useful way.

Who this person is to me: {{your_relationship}}.
How I'm going to tell them: {{how_you_will_tell_them}}.

What's going on, in my own words (it may be a bit messy):
"""
{{what_is_happening}}
"""

Steps:
1. Identify the specific behavior that needs to improve and separate the facts from my opinions. Talk about what the person does, not who they are (no "you're a mess" or "you're disorganized").
2. If my text mentions something they do well, bring it up sincerely. If it doesn't, don't make it up.
3. Explain the effect that behavior has on the work or the team, using only what I've told you.
4. Suggest a specific, achievable change, and include an open question so I can hear their side.
5. Match the tone to our relationship: if we're coworkers, speak as equals and without giving orders; if they report to me, be clear and firm, but respectful.

What NOT to do:
- Don't make up facts, dates, numbers, names or company rules. If you need a detail I haven't given you, write what I need to fill in between square brackets, for example [date of the last delivery].
- Don't threaten consequences or mention penalties I haven't brought up.
- Don't use sarcasm, bring up old grievances or use canned template phrases.

Response format:
- **What to say**: if it's in person, a short script with sentences I can say out loud; if it's in writing, the message ready to send. 180 words at most.
- **If they get defensive**: 2 or 3 sentences to stay calm and get back on topic.
- **Avoid saying**: 2 or 3 phrases that would make the conversation worse, each with a better alternative.
- If you're missing an important detail, ask at most 2 questions at the end.

## How to use

1. In "what is happening", describe what's happening in your own words (what they do, since when, how it affects things and what they do well); in "your relationship", say whether they're a coworker, someone who reports to you, etc., and in "how you will tell them", whether it will be in person or in writing.
2. Paste the whole prompt into your AI (ChatGPT, Claude, Gemini…).
3. Before using it, fill in anything left between square brackets, answer the questions at the end if there are any, and change any sentence that doesn't sound like you.

## Example output

With the situation "Lucía arrives about 20 minutes late to the 9 o'clock meeting almost every day; once she's there she does great work, but we have to repeat what was discussed", the relationship "someone who reports to me" and "in person, in a one-on-one meeting":

> **What to say**
> "Lucía, I wanted to talk to you about something specific. I really like your work: you do great work. What concerns me is that almost every day you arrive about 20 minutes late to the 9 o'clock meeting. That means we have to repeat what's already been discussed, and the team loses time. Starting [date], I'd like you to be there at 9 sharp. Is there anything making that difficult for you?"
>
> **Avoid saying**
> "You're always late" → better: "almost every day you arrive about 20 minutes late".
