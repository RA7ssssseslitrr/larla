# Larla

**English** · [Español](README.es.md)

[![Checks](https://github.com/RA7ssssseslitrr/larla/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/RA7ssssseslitrr/larla/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A free desktop program to keep your prompts, skills, assistants, processes and guides for AI on your own computer, find
them in a second and copy them from any other program. If you want, you share a library with your team or a text with
everybody.

A *prompt* is what you write to an AI such as ChatGPT or Claude. A *skill* is a set of instructions that some AI
programs load when they need them.

> **This is the first version.** Its tests pass on Windows, macOS and Linux, but few people have used it yet, and nobody
> on a Mac. It does not update itself. If something fails, [tell us](https://github.com/RA7ssssseslitrr/larla/issues).

![The main window: what you want to do, and your texts in cards that show how they begin](docs/images/main.png)

- **Fill in and copy.** A text has blanks. Write in them, press one button and paste it in your AI.
- **From anywhere.** While the program is open, <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>Space</kbd> opens a small
  window over any other (<kbd>Cmd</kbd> on a Mac). In Settings you can leave it ready when you close the window.
- **Every change is kept.** See each version, compare it and go back.
- **Checks before you use it.** It looks for hidden text, secret keys and dangerous orders. It does not find everything:
  read what you give to an AI.
- **Yours.** Plain text files in a folder. Without an account, without internet, without paying.
- In English, Spanish, Brazilian Portuguese and Japanese. It brings a library to start with, in English and Spanish,
  written with AI.

<img src="docs/images/quick.png" width="520" alt="The small window, with what it finds for «angry customer»">

## Install

From the [downloads page](https://github.com/RA7ssssseslitrr/larla/releases/latest):

| Computer | File |
| --- | --- |
| Windows 10 or 11 | ends in `-setup.exe` |
| Mac with an Apple chip (M1 or later) | ends in `_aarch64.dmg` |
| Mac with an Intel chip, and macOS 11 or later | ends in `_x64.dmg` |
| Linux from 2022 or later | ends in `.deb` (Debian, Ubuntu) or in `.rpm` (Fedora, openSUSE) |

**About This Mac**, in the Apple menu, says which chip it has.

**Windows and macOS will warn you**, as with any program without a paid signature.

- **Windows**: «Windows protected your PC». Press **More info** and **Run anyway**.
- **macOS**: close the message, open **System Settings → Privacy & Security**, go down and press **Open Anyway**. It is
  there for about an hour.

**On Linux with Wayland**, as in Ubuntu and Fedora, the keys of the small window do not work by themselves. In the
settings of your system, make a keyboard shortcut with the command `larla --quick`. **Settings → Shortcuts** in the
program shows it with a button to copy it.

<details>
<summary><b>Check the file that you downloaded</b></summary>

**The checksum.** Download also `SHA256SUMS` and compare:

```sh
Get-FileHash .\the-file.exe                      # Windows, in PowerShell
shasum -a 256 the-file.dmg                       # macOS
sha256sum --check --ignore-missing SHA256SUMS    # Linux
```

**Where it was built.** The [program of GitHub](https://cli.github.com) says if it was built here, from this code:

```sh
gh attestation verify the-file --repo RA7ssssseslitrr/larla
```

</details>

## First steps

1. Open **Community** and look for something that you need: «answer an angry customer».
2. Write in the blanks, press **Copy text** and paste it in your AI.
3. **Make my version** puts a copy in **My library**, to change it as you want.
4. **Import** brings your own prompts from files, folders or an address of GitHub.

## Share with a team

1. Make a library and press **Share** (**My library** is never shared). You need a free
   [GitHub](https://github.com/signup) account, and so does everybody you invite.
2. Choose who can see it: only who you invite, or anybody.
3. Invite people by their GitHub name. Each one sees the invitation in their program.

From then on, each change reaches the rest by itself. If two people change the same text at once, the program shows both
and you choose.

> **A limit of GitHub:** everybody that you invite to a library of your personal account can change it. For people who
> can only read, make it in an [organization](https://docs.github.com/organizations), also free.

To give a text to everybody, open it and choose **Propose to a library**. The people who look after that one read it and
answer.

## Connect your AI

In **AI programs** you choose which libraries your AI can read. It is made for Claude, Codex, Cursor, Gemini CLI, GitHub
Copilot, Visual Studio Code and others that speak MCP, the common way to connect programs with an AI. It has not been
tried with the real programs yet. [What was checked, and which files change](docs/AI-PROGRAMS.md).

## Privacy

- No server of ours and no data about how you use it.
- Your texts leave your computer only when you share or propose them, and they go to GitHub.
- What a connected AI reads goes to the company of that AI.
- [Every connection](docs/PRIVACY.md), and a switch to cut them all.

## Build it from the source

You need [Rust](https://rustup.rs) and, on Linux, the packages of [crates/app-desktop](crates/app-desktop/README.md).

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.3 --locked
cargo install tauri-cli --version 2.13.1 --locked
cd crates/app-desktop
cargo tauri build
```

The installers are in `target/release/bundle`. [How it is made](docs/ARCHITECTURE.md) ·
[The format of the files](docs/LIBRARY-FORMAT.md)

## Take part

A good text, a translation, a problem that you found or an idea are worth as much as code.
[How to do it](CONTRIBUTING.md), and [how we treat each other](CODE_OF_CONDUCT.md). A security problem goes
[in private](SECURITY.md).

## License

The program is [MIT](LICENSE). The texts of the community library are [CC BY 4.0](LICENSE-CONTENT),
unless a text says another one.
