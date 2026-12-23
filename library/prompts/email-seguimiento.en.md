---
type: prompt
title: Write a follow-up email
description: Writes a friendly reminder when someone hasn't replied, without sounding pushy.
category: work
tags:
  - email
  - follow-up
  - reminder
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - who_you_are_writing_to
  - previous_message
  - what_you_need
searches:
  - they haven't answered my email, what do I write
  - remind a client they owe me a reply
  - follow up without being pushy
  - follow up after a job interview
  - nobody got back to me, I need a gentle nudge
translated_from:
  lang: es
  hash: 1afcca9061bf
---

Act as an expert in professional communication. Write a follow-up email to someone who hasn't replied to me. It should be a friendly reminder that doesn't sound pushy or reproachful.

Who I'm writing to and what our relationship is: {{who_you_are_writing_to}}

What I sent them (or a summary) and when, if I know:
"""
{{previous_message}}
"""

What I need them to do now: {{what_you_need}}

What the email should be like:
1. Suggest a short, clear subject line.
2. Start with a warm greeting and recall in one sentence what we talked about. Don't complain about the silence: no "since you haven't replied…" or "just reminding you again."
3. Ask for one specific thing that's easy to answer. If it fits, offer a simple way out, for example a quick call or letting me know if they're no longer interested.
4. End on a kind note, without pressuring or giving ultimatums.
5. Don't make up anything that isn't in my details: no dates, deadlines, amounts, names, or details of what we discussed. If one is needed, write what I need to fill in between square brackets, for example [interview date] or [your name].
6. Adjust the tone (formal or casual) to the relationship I've described. 120 words at most, with short sentences and no template-style clichés.

Return only the subject line and the email text, ready to send. If any important detail is missing, add a line at the end starting with "To complete:" listing what I should check.

## How to use

1. In "who you are writing to" name the person and say what your relationship is; in "previous message" paste what you sent or a summary, and in "what you need" what you want them to do.
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…).
3. Before sending it, fill in anything left in square brackets and check that the dates and details are correct.

## Example output

With the recipient "Laura Méndez, hiring manager who interviewed me," a summary of the interview for the administrative assistant position, and the request "find out if I'm still being considered":

> **Subject:** Following up on my interview for the administrative assistant position
>
> Hi Laura,
>
> I hope you're well. I'm writing to follow up on the interview we had on [interview date] for the administrative assistant position. I'm still very keen to join the team.
>
> Could you let me know if the process is still open and what the next steps would be? If you've already chosen someone else, I'd also appreciate knowing.
>
> Thank you for your time.
>
> Best regards,
> [your name]
