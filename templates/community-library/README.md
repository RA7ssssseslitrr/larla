# Community library

Prompts, skills, agents, processes and guides for AI programs, shared with everybody. The first ones were written with
AI, and each file says so (`ai_generated`). They are plain text files: you can read all of them here.

The easy way to use them is [Larla](https://github.com/RA7ssssseslitrr/larla), a free program that brings this
library to your computer. There you can search it, fill in the blanks, copy a text or make your own version. You can
also open any file here and copy it.

## What is here

| Folder | What it has |
| --- | --- |
| `prompts/` | texts to paste in an AI, with blanks such as `{{topic}}` |
| `skills/` | instructions that an AI loads when it needs them, in the standard `SKILL.md` format |
| `agents/` | instructions that give an AI a role |
| `processes/` | recipes with fixed steps |
| `guides/` | explanations for people |
| `plugins/`, `flows/` | extensions and automations: only their description and a link |
| `collections/` | lists of items that go well together |

A folder that is not there has nothing ready yet. Each file says its language in its name: `meeting-minutes.en.md`.
[The format](https://github.com/RA7ssssseslitrr/larla/blob/HEAD/docs/LIBRARY-FORMAT.md) explains the rest.

## Before you use something

- A prompt needs 8 or more out of 10 in a test (`score`). Everything else, and what talks about health, laws, taxes,
  employment or money, needs a person who read it (`reviewed: true`). A translation does not repeat these marks: they are
  in the original, in the language that `translated_from` says. What does not have them still waits: the program does not
  show it, and you should not trust it.
- Even so, read what you are going to give to an AI.
- Skills and agents declare what they need (`permissions`). It is what their author says, not a limit that somebody
  enforces.
- What talks about health, laws, taxes, employment or money helps you prepare. It does not replace a professional.

## Take part

[CONTRIBUTING.md](CONTRIBUTING.md) says how to propose a text or a correction. If a text tries to trick people or an
AI, or has private data, [tell us in private](../../security/advisories/new).

## License

[CC BY 4.0](LICENSE), unless a file says another one in its `license`. Use them for anything, also to sell, if you name
the author that the file says, link to the license and say if you changed something.
