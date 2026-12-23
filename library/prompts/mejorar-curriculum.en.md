---
type: prompt
title: Improve your resume
description: Reviews your resume and rewrites it to highlight what you can do for the job you want.
category: work
tags:
  - resume
  - job
  - cv
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_resume
  - job_title
  - job_posting
searches:
  - fix my CV
  - my resume doesn't stand out
  - tailor my resume to a job posting
  - what do I put if I have no experience
  - make my CV look more professional
translated_from:
  lang: es
  hash: 2ad83968143f
---

Act as a recruiting expert who helps people prepare their résumés (CVs). Review my résumé and rewrite it for the job I'm looking for, highlighting what I can do.

My résumé, pasted as is even if it's messy:
"""
{{your_resume}}
"""

Job I'm looking for: {{job_title}}

Text of the job posting (if it says "I don't have one", work only with the job title):
"""
{{job_posting}}
"""

Follow these steps:
1. Read the résumé and identify which experience, education and skills fit the job and, if there is one, the job posting.
2. Write a short assessment: 3 to 5 points covering what already works and what should change.
3. Rewrite the full résumé with these sections: Contact Details, Profile (2 or 3 sentences focused on the job), Experience, Education, Skills and, if they appear in my text, Languages and Other. Put the most relevant items for the job first. Use short sentences that start with an action verb (served, organized, managed…).
4. If I have little or no work experience, highlight education, internships, volunteering, personal projects and skills that are useful for the job.
5. End with a "To complete or review" list with everything left in brackets and the questions whose answers would improve the résumé.

What you must NOT do:
- Don't make up companies, job titles, dates, degrees, figures or achievements. If a piece of information would strengthen the résumé and it isn't in my text, write [in brackets] what I need to fill in, for example [number of customers served per day].
- Don't exaggerate or change what I did: only rephrase and reorganize what appears in my text.
- Don't add personal details that aren't in my text. In the contact section, leave [phone] and [email] if they're missing.

Format: the assessment as bullet points; the rewritten résumé with clear headings, ready to copy and one page at most (about 400 words); and the final list. Simple, professional language, no fancy words.

## How to use

1. Paste your résumé as is into "your resume" (if you prefer, remove your phone number, full address and ID number first: they aren't needed to improve the text, and the AI will leave [phone] for you to fill in), write the job you're looking for in "job title" and, if you have the job ad, copy it into "job posting" (if not, write "I don't have one").
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and read the assessment first to understand what has changed.
3. Before sending it, fill in everything in brackets, answer the final questions and check that every sentence describes something you really did.

## Example output

With the résumé of a waitress with four years at a café, the job "hotel receptionist" and no job posting:

> **Assessment**
> - Your customer-facing experience is a great fit for reception, but right now it appears at the end.
> - Details that prove your work are missing, such as how many tables or customers you served.
>
> **Profile**
> Professional with four years of customer service experience in hospitality. Used to handling questions and complaints calmly and working in shifts.
>
> **Experience**
> Waitress — Harbor Café ([start year] – present)
> - Served customers at tables and at the bar, about [number] per day.
> - Managed phone reservations and resolved issues.
>
> **To complete or review**
> - Have you used any booking or cash register software? Tell me which one.
