---
type: prompt
title: Summarize a meeting
description: Turns your notes or a meeting transcript into a short summary of what was decided and what is pending.
category: work
tags:
  - meetings
  - summarize
  - notes
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - meeting_notes
  - who_it_is_for
searches:
  - summarize what we talked about in the meeting
  - key points from a video call recording
  - what did we decide in the meeting
  - recap of a Zoom call
  - I missed the team call, what was said
translated_from:
  lang: es
  hash: b7ae9b8c6181
---

Act as an expert in writing clear, brief meeting summaries. I'm giving you my notes or the transcript of a meeting. They may be messy, incomplete, or contain errors from automatic transcription.

Notes or transcript:
"""
{{meeting_notes}}
"""

The summary is for: {{who_it_is_for}}.

What you need to do:
1. Read everything and keep only what matters. Ignore greetings, jokes, repetition, and topics that led nowhere.
2. Pull out what was actually decided. If something was discussed but it isn't clear it was decided, put it under "Open questions", not "Decisions".
3. List the pending tasks: what needs to be done, who's responsible, and by when.
4. Don't make up anything that isn't in the notes: no names, dates, figures, or agreements. If a task is missing an owner or a deadline, write [no owner assigned] or [no date].
5. Adapt the language to whoever will read it. Use short, simple sentences.

Response format (250 words at most):
**What it was about:** a single sentence.
**Decisions:** bulleted list.
**Pending tasks:** bulleted list in the format "Task — Owner — Date".
**Open questions:** anything left unresolved or that needs confirming. If there are none, write "None".

At the end, if anything in the notes was unclear (a mistranscribed word, an uncertain name, a confusing figure), add a line "To check:" listing those points. Don't add anything else.

## How to use

1. If you only have the recording, turn it into text first. Check whether Zoom, Google Meet or Microsoft Teams saved a transcript: on some plans they do if it was turned on during the meeting. If not, use a transcription app and paste that text.
2. In "meeting notes", paste your notes or the transcript as they are, even if they're messy; in "who it is for", write who will read it, for example "my team", "my boss", or "the client".
3. Paste the prompt into your AI (ChatGPT, Claude, Gemini…). If the meeting covers confidential or personal information (clients, salaries, health…), first check that your company allows that AI, or remove that information from the text.
4. Before sending the summary, check that the decisions and owners are correct, and fill in anything left in square brackets.

## Example output

With notes from the weekly meeting about launching the new website and "who it is for": "my team":

> **What it was about:** how the new website is going and when it will launch.
>
> **Decisions:**
> - The launch moves to December 15.
>
> **Pending tasks:**
> - Review the shop copy — Marcos — before Friday
> - Check the advertising budget with management — Inés — [no date]
>
> **Open questions:**
> - Whether to raise the advertising budget to €800: waiting on management.
