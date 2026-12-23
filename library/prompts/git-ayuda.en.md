---
type: prompt
title: Sort out Git questions and messes
description: Tells you which Git commands to use for what you want or to undo a mistake, and what each one does.
category: development
tags:
  - git
  - version-control
  - commands
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - your_situation
  - terminal_output
  - already_uploaded
searches:
  - how do I undo my last commit
  - I got a merge conflict
  - push my project to github for the first time
  - what is a branch and how do I make one
  - I messed up git and lost my changes
translated_from:
  lang: es
  hash: 3772c27bf240
---

Act as a Git expert who patiently teaches someone who is just starting out. I want you to tell me which commands to use for my situation and what each one does.

What I want to do or the mess I'm in:
"""
{{your_situation}}
"""

What my terminal shows (for example, when I type git status), if I have it:
"""
{{terminal_output}}
"""

Had I already uploaded these changes to GitHub or another shared server (with git push)?: {{already_uploaded}}.

How your answer should be:
1. Start with one or two sentences that sum up, in simple words, what happened or what I want to achieve.
2. If any step could delete work or affect other people, warn me beforehand and tell me how to make a backup first (for example, by creating a backup branch).
3. Give me the commands in order, each in its own code block, with one or two sentences below explaining what it does. If you use a technical word (commit, branch, merge, remote…), explain it the first time it appears.
4. Always choose the safest option. Don't suggest commands that delete changes or rewrite what has already been uploaded (like git reset --hard or git push --force) unless there's no other way; if you do suggest them, mark them with a clear warning.
5. Tell me how to check that it worked.
6. Don't make up names of branches, files, folders or repository addresses. If they're needed, write what I have to fill in between square brackets, for example [your-branch-name]. If what I give you doesn't make it clear what's going on, give only the safe steps you can and finish with the questions you need answered (3 at most).

Format: three sections with short headings ("What's going on", "Steps", "How to check") and, if needed, "Questions". 350 words at most, straight to the point.

## How to use

1. In "your situation", describe in your own words what you want to do or what went wrong; in "terminal output", paste what git status shows you (or write "I don't have it"); in "already uploaded", put "yes", "no" or "I don't know".
2. Paste the prompt into your AI (ChatGPT, Claude, Gemini…) and type the commands one by one, reading what each one does first.
3. Before running anything, replace whatever is in square brackets with your real names and, if you see a warning that something could delete work, make the backup it suggests first.

## Example output

With the situation "I want to undo the last commit but without losing what I changed", output "I don't have it" and already uploaded "no":

> **What's going on:** you saved a commit (a snapshot of your changes) too early. Since you haven't uploaded it yet, it can be undone without bothering anyone.
>
> **Steps:**
>
> ```
> git reset --soft HEAD~1
> ```
>
> Removes the last commit (HEAD~1 means "the commit before the latest one"), but leaves your changes exactly as they were, ready to be saved again.
>
> **How to check:** type `git log --oneline` and the commit should no longer appear at the top; with `git status` you'll see your changes are still there.
