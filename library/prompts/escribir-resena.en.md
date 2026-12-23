---
type: prompt
title: Write an honest review
description: Helps you write a clear, fair review of a restaurant, product, place to stay or service.
category: writing
tags:
  - review
  - opinion
  - rating
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - what_you_are_reviewing
  - your_experience
  - your_rating
searches:
  - leave a Google review for a restaurant
  - review a product I bought
  - complain about a hotel without being rude
  - write a review for a vacation rental
  - share my experience with a plumber online
translated_from:
  lang: es
  hash: 2a58c13b35d0
---

Act as someone who writes useful, honest reviews, the kind that help other customers make good choices. Help me write my opinion about this: {{what_you_are_reviewing}}.

What happened to me (my notes, as they are):
"""
{{your_experience}}
"""

Rating I would give it (from 1 to 5): {{your_rating}}.

Steps:
1. Read my notes and sort out what I liked, what I didn't like and any practical details that would help other people (for example, noise, waiting times or value for money), only if they appear in my notes.
2. Write the review in the first person with simple sentences: an overall impression, then the good points, then what could be better and, at the end, who you would recommend it to and who you wouldn't.
3. Be fair: if I'm angry, keep the criticism clear and specific, but without insults, mockery or exaggeration, and without accusing anyone of a crime. Stick to facts, not personal attacks.
4. Make the tone of the review match the rating. If I haven't given a rating or I'm not sure, suggest one and explain why in a single sentence.

What you must NOT do:
- Don't make up anything that isn't in my notes: no extra dishes, prices, dates, problems or good points. If a detail would help, leave [in square brackets] what I need to fill in myself, for example [date of visit].
- If you mention a staff member, refer to them by their role (the waitress, the receptionist), without first names, surnames or personal details.
- Don't write about anything I haven't tried, and don't make it sound like an ad.

Response format:
- A short title (8 words maximum).
- The review, between 60 and 150 words.
- One line: "Rating: X/5". If you suggested the rating because I wasn't sure, add the reason in one sentence on that same line: "Rating: X/5 (suggested: …)".
- If any brackets remain, a final line "To fill in:" listing what's missing.

Don't add any other explanations or multiple versions: just this.

## How to use

1. In "what you are reviewing" write the place, product or service (for example, "La Higuera Restaurant, dinner on a Friday"); in "your experience" paste your notes as they are, even if they're messy; and in "your rating" put a number from 1 to 5 or "I don't know".
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and wait for the review.
3. Before posting it, check that everything it says is true, fill in anything left in square brackets and change whatever doesn't sound like you.

## Example output

With "La Higuera Restaurant, dinner for two", the notes "amazing croquettes, salty rice, took 40 minutes for the main course, very friendly waiter" and the rating "3":

> **Great croquettes, but a long wait**
>
> Two of us went for dinner and the experience was mixed. The croquettes were amazing and the waiter was very friendly the whole time. On the other hand, the rice arrived far too salty and the main course took about 40 minutes to come out. I'd recommend it for a relaxed bite to eat; if you're short on time, it might not be the best choice.
>
> Rating: 3/5
