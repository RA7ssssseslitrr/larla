# Security

## Report a problem in private

Use **[Report a vulnerability](https://github.com/RA7ssssseslitrr/larla/security/advisories/new)**. Only the people
who look after the program can read it. Please do not open a public issue for it.

Tell us what somebody could do with it, the steps to see it, and the version and system. An invented text or library
that shows the problem helps a lot. Never send real keys or data of other people.

We try to answer within a week. When it is fixed we publish an advisory, with your name if you want.

## Versions with support

Only the last published version. Fixes come out as a new one.

## What counts

The program opens texts written by strangers, so all of these are serious:

- Something in a text, a library, an import, a backup or a proposal that runs code, opens a file outside its place, or
  shows a page that does something without asking.
- The session of GitHub, or a private text, that ends up where it should not.
- An AI that reads a library that you did not choose, or writes where it was not allowed.
- A connection that [Privacy](docs/PRIVACY.md) does not list.
- A secret key that is of a [known kind](crates/library-core/src/safety/secrets/rules.rs) and is shared without a
  warning.
- A text that an AI wrote and nobody looked at, and that leaves the computer without a question.
- An installer, or a step of [how it is built](.github/workflows/release.yml), that somebody else could change.
- A proposal that gets more permissions than it should in the checks of this project.

## What does not count here

- **A tricky text that the checks do not notice.** They look for known tricks and cannot find them all. If the text is in
  the community library, do report it, so that it can be taken out. If you know how to notice it, open an
  [idea](https://github.com/RA7ssssseslitrr/larla/issues/new/choose).
- What an AI answers or does with a text.
- Somebody who already controls your computer or your account. Your texts are plain files, not encrypted.
- The warning of Windows and macOS about [programs without a paid signature](README.md#install).
- Problems of GitHub, of your system or of an AI program: tell them.
- An old version of a component, if you cannot say how it affects this program. We already look at those every week.
