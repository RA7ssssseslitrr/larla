# Looking after the library

For the people who accept proposals. You can do nearly everything from the program.

## Settings of the repository

Once, under **Settings**:

- **Rules → Rulesets**, for the default branch: ask for a pull request and for the check `library`. Block force pushes and
  deletions. If you accept from the program, leave the approvals that are needed at 0: it joins what you read in one
  step, without a separate approval. If several people have to agree, ask for one approval of a code owner, and accept
  here.
- **Actions → General**: approval for all external contributors before their proposals run anything, and read
  permission only for the workflows.
- **Advanced Security**: private vulnerability reporting, secret scanning and push protection.
- Fill in `CHECKER` in [check.yml](workflows/check.yml), and [CODEOWNERS](CODEOWNERS) if you ask for approvals.

## Read a proposal

1. Look at the page of the check. **To fix**: it does not come in. **To look at**: read those lines with care.
2. **A proposal that changes something in `.github` can change the check itself**, so a green mark says nothing there.
   `guard` turns red to tell you, but a proposal made with bad intentions can change that one too: look in **Files
   changed** for names that start with `.github`. If there are any, read every line, or decline it. It is also red in
   what Dependabot and you change there, so do not ask for it in the ruleset.
3. Read the whole text as if you were going to give it to your own AI. Look for orders that do not match its title.
4. Check the license and where it comes from.
5. In a skill, open also the files beside `SKILL.md`.

Accept it from the program: it joins exactly the version that you read, and refuses a proposal with files that are not
texts of the library. If you do it here, look again if the author sent something after your review.

## Say that something is ready

The program does not show a text until it has these marks. But everybody can read here what you accept, so accept a text
only when it can have them, and write them right after, in a proposal of your own:

| What it is | What it needs |
| --- | --- |
| Prompt | `score` of 8 or more, and `tested_hash` |
| Prompt about health, laws, taxes, employment or money | the same, and `reviewed: true` with `reviewed_hash` |
| Everything else | `reviewed: true` and `reviewed_hash` |

`library-cli fingerprint prompts/meeting-minutes.en.md` gives the two hashes. They say of which exact text the mark is: if
the text changes, the mark does not count any more, and the program stops showing it until it has a new one. In a skill,
`reviewed_hash` is also of the files beside `SKILL.md`. Only a person who read it writes `reviewed: true`, never an AI.

The marks go in the original. A translation does not need them, but it is shown only while its
[`translated_from`](https://github.com/RA7ssssseslitrr/larla/blob/HEAD/docs/LIBRARY-FORMAT.md#an-item) is of the
text that the original has today: `library-cli fingerprint` of the original says the `hash` to write there.

To have `library-cli` you need [Rust](https://rustup.rs). Install the same version that the check uses, with the 40
letters and digits that `CHECKER` has in [check.yml](workflows/check.yml):

```sh
cargo install --locked --git https://github.com/RA7ssssseslitrr/larla --rev <CHECKER> library-cli
```

`library-cli check . --community`, in the folder of the library, says which texts are not ready, and why.
