# Privacy

The program has no server of its own, and nobody receives data about how you use it: no statistics, no error reports,
no identifiers. Your texts leave your computer only when you share or propose them.

This page lists every connection. If you find one that is missing, [it is a security problem](../SECURITY.md).

## Without an account

You can write, search, copy, import files, make backups and connect your AI without an account and without internet.
The community library comes inside the installer.

## Every connection

| When | Where to | What goes |
| --- | --- | --- |
| You add a library by its address, and each time its changes are brought | the site of that address and, if it is GitHub, also `api.github.com` | a request of Git and, on GitHub, the question of who can see that library and what you can do there. Your session only goes to GitHub, never to another site |
| The community library brings its news, once it has a public address | `github.com`, `api.github.com` | a request of Git, and the same question about that library. None of your texts |
| You import from an address of GitHub | `api.github.com`, `raw.githubusercontent.com` | which repository and which files you ask for |
| You sign in, and when your session has to be renewed | `github.com`, `api.github.com` | the code that you confirm in your browser, the token that you paste, or the session that is renewed |
| You share a library, or bring or send its changes | `github.com`, `api.github.com` | the texts of that library, with your name and the date of each change. Before sharing it, the question of which organizations you have |
| You invite somebody, look at who is in a library or at the invitations that you have | `api.github.com` | which library it is and, if you invite, the GitHub name of that person and what they can do |
| You open the page of a library that is on GitHub, or look at its proposals | `github.com`, `api.github.com` | which library and which proposal |
| You propose a text, or answer a proposal | `github.com`, `api.github.com` | that text, what you write with it, and your GitHub name |
| Once a day, or when you press the button, to know if there is a new version of the program | `github.com`, which sends to its place for downloads | a request for one file, the same for everybody |
| You install that new version (on Linux, your browser opens the page to download it) | `github.com`, which sends to its place for downloads | a request for the installer |

- **By itself**, the program only does three things. In Settings you can change the first two.
  - It brings and sends the changes of the shared libraries that you have, and brings the news of the community: ten
    seconds after opening, and then every 15 minutes. You can leave it to do it only when you ask.
  - It asks once a day if there is a new version. Only the copies made to update themselves do it: the others say in
    Settings that new versions arrive the same way you installed the program. You can turn it off. A new version is
    never installed without you, and the program checks who signed what it installs.
  - If something was cut while it was being sent (a library that you shared for the first time, or a proposal), it looks
    on GitHub whether it arrived, to end it or to take it back.
- **Work offline**, in Settings, cuts all of them. If the program cannot read its settings, it turns it on by itself,
  just in case, and tells you.
- Requests go straight there, or through the proxy that `HTTPS_PROXY` or Windows say, and with the certificates of your
  system. As always on the internet, the other side sees your IP address and the name of the part of the program that
  asks: `library-desktop`, `git/2.0 (libgit2 …)` when it brings or sends a library, or the one of its updater. Those names
  do not say who you are. **If you signed in, the questions to `api.github.com` carry your session, so GitHub knows that
  it is you**, also when the program asks by itself.
- Pictures from the internet are not loaded. A link opens in your browser, after showing you its real address.
- On Windows, if the computer does not have WebView2, the installer downloads it from Microsoft. The window is drawn
  by the web engine of your system, which follows the settings of your system.

GitHub sees what you send there, like everything that is kept with them: [its privacy
statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) applies. A private
library is only for the people that you invite, but it is not encrypted against GitHub. To take back what you gave the
program, go to [your authorized applications](https://github.com/settings/applications) or, if you pasted a token, to
[your tokens](https://github.com/settings/tokens).

## What goes with a library that you share

- Its texts as they are at that moment. What you wrote and deleted before stays on your computer.
- Its name and its description, also in the page that people see first there. When you change them, they change there too,
  and if the program cannot do it, it tells you. As with every text, what was already sent stays among the older versions
  that the others have.
- Your name: the one that you chose in Settings or your GitHub name. As an email address, the private one that GitHub
  gives you, never yours.
- **My library** cannot be shared. It is always only yours.

A proposal goes to the library that you choose, and everybody who can see that library can read it. If you take it back,
GitHub closes it, but its page stays there with what you proposed. If you can only read that library, the program
makes a copy of it in your GitHub account to send the proposal from, as visible as the library itself, and what you
proposed stays there too. You can delete that copy on GitHub when no proposal of yours is waiting.

Before anything leaves, the program looks for secret keys and stops if it finds one. It also stops at what an AI wrote and
you have not looked at, until you say that it can go. It does not know every kind of key: read what you share. What was
public once can have been copied.

## What the program keeps, and where

Almost everything is in one folder that you can open from Settings:

| System | Folder |
| --- | --- |
| Windows | `%APPDATA%\larla` |
| macOS | `~/Library/Application Support/larla` |
| Linux | `~/.local/share/larla` |

- `libraries/`: your texts, as plain files, with their old versions. They are not encrypted: use the encryption of
  your system (BitLocker, FileVault, LUKS).
- Your settings, the picture of your background, your favorites, what you used lately and what you last wrote in each
  blank. You can turn off the last two, and forget them, in Settings.
- What an AI wrote and you said that is fine, and the notices that you have not taken away yet.
- Your GitHub name and number. **The session is in the place where your system keeps passwords**, not in a file. If
  your system has none, it is forgotten when you close the program.
- What you installed in your AI programs, to be able to update it or take it away.
- Small notes of its own: the list of your libraries, where each one is shared and with which of your accounts it did not
  open, when an AI saved the last texts, which copy of the community library is unpacked, and a proposal or a sign-out
  that was cut before it ended.
- `settings-copies/`: how the settings of each AI program were before the last two changes. **They can have keys of
  yours**, if the settings had them before, so on macOS and Linux no other person of the computer can read them.
- If a file is damaged, a copy of it as it was, with a name that ends in `.damaged`. The program makes another one and
  never deletes that copy: you can.

What you are writing and have not saved is not there, but in the folder of the web engine that draws the window. With
it are the place of the windows and the days of the last backup and of the last question about new versions. «Forget
what I have used» clears that too, except the place of the windows, and asks you before clearing a text that is not
saved. The folder is called `app.larla.desktop`, in the place where your system keeps the data of the programs.

A **backup** is a file encrypted with your password. If you lose the password, nobody can open it. It has your
libraries, with their collections, your settings and your picture. It does not have your session, the old versions of
your texts, your favorites, what you have half written or what you used lately.

**Uninstalling the program does not delete these folders**, nor undo what you asked it to do outside of them. On
Windows, the box that offers to delete the data only deletes the small folder. Before uninstalling, in the program:

- In **AI programs**, press **Disconnect** in each one, and take out what you installed there. If not, your AI will go on
  looking for a program that is no longer there.
- Sign out, so that the session does not stay among the passwords of your system.
- Turn off **Open when the computer starts**. Only the uninstaller of Windows does it for you.

## Your AI programs

If you connect an AI, it can read the libraries that you choose and, only if you say so, write in one of them. It is
off until you turn it on. The connection stays inside your computer, but **what the AI reads goes to the company of
that AI**, like everything you write to it. [AI programs](AI-PROGRAMS.md) explains what is changed in each one.