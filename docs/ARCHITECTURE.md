# Architecture

A desktop program, written entirely in Rust, that keeps a person's prompts, skills, agents, processes and guides as plain
Markdown files on their own computer, and shares a library only when they decide to, through a Git repository.

```
 app-ui (Leptos, WebAssembly) ──one closed list of orders (app-shared::Api)──▶ app-desktop (Tauri: windows, dialogs, shortcuts)
                                                                                     │
                                                                                     ▼
                                                                               app-service (does each order; no windows, fully testable)
                                                                    (settings, backups, AI programs)
                                                                         │           │           │
                                       library-store ◀───────────────────┘           │           └──▶ library-forge
                                 (folders, history, sync)                            ▼          (GitHub over HTTPS)
                                                                 library-mcp (what an AI can ask)

 All of them use library-core (format, rules, safety, search), and library-cli uses nothing else.
```

## Rules every crate follows

- **`library-core` never touches the disk or the network** and compiles to WebAssembly.
- **One door.** The interface cannot do anything except the orders in `crates/app-shared/src/api.rs`. Each order checks
  its own data in Rust: the interface is never trusted.
- **Codes, not sentences.** Rust returns codes (`ErrorCode`, `Finding::code`); the interface has the sentences in English,
  Spanish, Brazilian Portuguese and Japanese.
- **Text from strangers is data.** Nothing is executed, no remote picture is loaded, HTML is cleaned as the very last step.
- **The person sees the same as the AI.** What a page of Markdown leaves out (the title of a link, a definition that nothing
  uses, the first line of a block of code, an address that says more than where it goes, alone or together with the others)
  is written small beside it.
- **What somebody says of themselves is only their word.** Anybody can give their library and their texts the names of the
  ones that a person has. Until the person says that they trust a library, its scores and its reviews are not shown, what
  the person wrote in the blanks of other texts is not offered in its own, and of two texts with the same title the one of
  the person goes first. If it is a shared one, its name goes with its owner before, also for the AIs: `acme / My library`,
  or `git.example.org/acme / My library` outside of GitHub, where anybody can choose the name of an owner
  (`LibraryInfo::said_name`). One that came back with a backup has no owner any more, but the rest is the same.
- **Files are the truth.** Everything else (search index, counts) is rebuilt from them.
- No `unwrap`/`expect` on anything that comes from a file, the network or the interface. `unsafe` is forbidden in the
  whole program except in one block of `library-store/src/git.rs`, which sets the global options of libgit2 and explains
  why it is sound.
- Plain names and short comments that say *why*. English in code and comments.

## The window

The page is drawn by the webview of the system with a closed content policy: no script, picture or font from outside, no
styles inside the HTML, and one command, `order`. The quick window can give only a few of the orders. Copying from it a text
with serious findings, of an AI that nobody has looked at, or of a library that is not trusted takes two presses: the first
one says why, and another one right after it, before anybody could read, does not count.

What is installed is what was read. If others change the text while its sheet is open, the sheet closes and the page says
so; and the order carries the fingerprint of the text, for what changes at the last moment.

What this does not stop: somebody who managed to run their own code inside the main page could give any order in the name of
the person, such as installing a skill or making a library public, and nothing outside the page would ask. We know of no
way in, and this version accepts that risk instead of a second dialog of the system before each of those orders: VS Code,
Obsidian or GitHub Desktop do not have one either, and people learn to accept without reading.

## A library on disk

```
library.yaml                    format, id, name, description, color
prompts/<slug>.<lang>.md        also agents/ guides/ processes/ plugins/ flows/
skills/<slug>/SKILL.md          its language is in `lang`; translations in SKILL.<lang>.md; text support files beside it
collections/<slug>.yaml
```

The folder belongs to the person, who can change it with other programs: what changed there becomes a version. If a text
cannot be understood after that, the last one that could be stays, nothing is sent, and Home says it. What the program
cannot use is only in the folder then (`library-store/src/apart.rs`): whoever removes the library is told how many of
those files there are, and saving it in a file takes them too, or says how many it could not take.
`refs/local/shown` remembers what is in it, as the index of Git does, so a file that could not be written, or that is
behind a link, is not taken for a deletion (`library-store/src/folder.rs`). A file that somebody saved meanwhile is never
written over: it is kept as a version, or put beside when it cannot be understood.

If the versions cannot be read after a power cut, `Library::repair` goes on with what can be read and the files of the
folder, leaves the old `.git` aside as `versions.damaged` (then `versions.damaged-2`), and the person gets a notice that
names it. If the last version was the damaged one, something that was deleted in it can be here again, because nothing
says that it was not lost. Any other damaged version is only a hole: the ones after it start the history again
(`.git/shallow`, as in a shallow copy of Git), the ones before it are found in the notes of Git (`.git/logs`) and stay,
and until it is repaired everything else can be used. A damaged piece that is the same as what is in the folder is made
again from it. What this computer remembered goes on: what waits for a decision, the changes of name, what the others
had. If some of that was lost too, nothing is sent or received over a different text without asking.

Nobody writes in a library while it is repaired: `library-store/src/turn.rs` waits for the turn and looks that the
`.git` that it opens is still the one of the library. The service repairs each library only once until the program opens
again, so a disk that goes on breaking things does not fill up with copies.

Libraries live in `<data dir>/libraries/<id>/`. Each one is a Git repository that only the program writes: every save is a
version. The program never asks Git to write files on the disk; it reads each file from the repository, checks its path
with `library_core::place::understand` and writes it itself.

## The files of the program

Beside `libraries/` there are small JSON files (`settings.json`, `libraries.json`, `activity.json`, `notices.json`…).
They go through `Home` (`app-service/src/home.rs`), which keeps four promises:

- **Only a file that is not there means the first time.** One that cannot be read now is never written over.
- **One value that is not understood does not lose the rest.** The file is copied aside (`settings.json.damaged`,
  `-2`…), whole, before what was understood of it takes its place.
- **Two processes do not undo each other.** A change is made on what the file says at that moment, under a lock.
- **The connector for AIs only looks**, except at `ai_writes.json`: when each of the last items of an AI was saved, to stop
  at 60 in an hour whatever the number of AIs. Whether an AI can write is looked at again when it is its turn to write, with
  the library locked: it may have waited while the library was being sent for the first time.

`looked_at.json` says which texts of an AI the person said are fine, by their fingerprint. Who wrote a text is in the reason
of its version; a text that came from a backup, which has no versions, is noted down in that same file.

If the settings cannot be understood, «Work offline» is on. The list of libraries can be made again from the folders: the
record of each one is also in its `.git/library.json`. Those libraries come back without trust. Nothing stops the program
from opening: what fails is left out, with a notice that stays until the person dismisses it.

## Backups

One file, `age` with a ZIP inside: the files of every library byte by byte, also the ones that are not understood, and the
settings. If another program broke a file, its last good text goes in its place and the broken one apart, in `broken/`:
restoring leaves both as they were. Its list also has the fingerprints of the texts that an AI wrote and nobody has looked
at, so that they do not come back as if the person had written them. It is read again whole before saying that it is done.
Restoring adds what is missing and puts beside what is different. It only writes in a library that lives nowhere else than
in this computer: what was in a shared one goes to a library of its own.

## Sharing

| What the person sees | What happens |
|---|---|
| Share a library | A new repository (private or public) with the current state in a single commit: the old history stays at home |
| Update a library | Fetch apart, measure, merge item by item, check for secret keys, push one exact version |
| «You and Ana changed the same text» | A merge conflict in that item only; the choice is mine, theirs or both |
| Propose | Fork, branch and pull request |
| Accept a proposal | Merge pinned to the exact commit that was reviewed |

What arrives waits in a repository of its own (`.git/arriving-…`) until it was measured, merged and, when something is
odd, asked about: the shared library started again, became public or loses half of its items. A yes is only for the items
that were asked about: if others are missing when the answer comes, it is asked again. Only then does it enter the
library. An item is always merged whole, with its translations and support files.

The page of a proposal has every text that it changes and every file that goes with its skills (`.md`, `.txt`, `.json`,
`.yaml`, `.yml` and `.csv` in the folder of the skill), whole, with what the checks find in them. What is accepted is
exactly what was read: if its author sends something else, or somebody changes the same files in the library, it has to be
read again. Anything else (a program, a picture, a file that is not a text, a link, something outside of the items) is
only named, and with it the proposal cannot be accepted here. A proposal of more than 2,000 files, 20 MB or 200,000 lines
is not opened.

Of the community library the program only gives what is ready (`checks::ready_langs`): tested or reviewed as it is now,
and each translation, up to date. `Service::snapshot` leaves out the rest, only when something changed, and everything
goes through there: the window, the search, the lists, the counts, the AIs, what is installed and what is saved to a file.
What waits stays in its folder and can be read on GitHub. A star, a copy of one's own and something installed stay as they
were, and the text is back when it is ready again. Its old versions are the ones that were ready some day. It is the same
for who looks after that library: they read a proposal whole before they accept it, and write the marks on GitHub.

When a sending is cut (the first of a library, or a proposal), nobody knows whether it arrived. What was leaving is noted
down before, so that the program ends it or takes it back when it can look at the site again.

The page that people see first there (`README.md`) and the description on GitHub have the name and the description of the
library, and change with them in the next update. What somebody wrote by hand in the page is not touched, and
only who manages the library can change its description: if something old stays there, the person is told.

What is looked at before anything leaves, always on this computer and before the first request:

- **Keys.** `library_core::safety::secrets` has the only list. It reads the text as it is and without its escapes, every
  field of a file and the names of the files. A key stops the sending; the person can say that it is an example.
- **What an AI wrote and nobody has looked at** does not leave until the person says that it is fine, or that it can go as
  it is. That yes is only for that text: when it changes, it is asked again.
- **Personal data** is shown and stops nothing.
- **The size.** What the others would refuse for being too big when it arrives (more than 200 MB in all, with 1 MB for each
  file) is not sent.
- **Where an item comes from** (`based_on`) tells the title and the library of the original. It stays in «My library»;
  anywhere else, only if it names that same library or a public one: on GitHub, one that GitHub says is public; at another
  site, one of `KNOWN_SITES`, where only what is public can be read. If it names that same library, it goes with the title
  and the name that the original has when it is sent. If the original is not there any more, the origin goes only when
  somebody else wrote it, to keep the credit. When the credit of somebody else cannot go, the person is told before.
- **The name of the file** of an item, or of a list, follows its title until it is sent for the first time. From then on it
  does not change. With a title that an AI corrects it waits until the person is going to send the library, before what
  goes is looked at: the connector cannot change the stars nor the list of what is installed, which go by that name.
- **What a list names** and is not in the library any more is taken out of it, except what others already know.
