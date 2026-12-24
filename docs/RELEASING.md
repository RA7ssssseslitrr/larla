# Publishing the program

For the owner of the project. You do not need to know how to program, but some steps only you can do: they need your
accounts, your keys or your yes. The steps marked with ✎ change a file: whoever helps you with the code, a person or an
AI, does them, and you say yes.

| | What | Cost | When |
| --- | --- | --- | --- |
| 1–5 | [The first version](#the-first-version) | free | once |
| 6 | [Each new version](#6-each-new-version) | free | every time |
| 7 | [Signature for Windows](#7-signature-for-windows) | free, if they accept you | after the first version |
| 8 | [Signature for Mac](#8-signature-for-mac) | 99 USD a year | when you want |
| 9 | [New versions that install themselves](#9-new-versions-that-install-themselves) | free | before the first version |
| 10 | [For whoever helps you with the code](#10-for-whoever-helps-you-with-the-code) | free | twice a year |

**Keys and passwords.** Never paste one in a chat, an email, a file of the project or an AI, not even to ask for help.
They only go in the page of GitHub that each step says. GitHub never shows them again, and that is fine.

The names of the menus of GitHub change from time to time. If one is not there, look for the nearest.

## The first version

### 1. Your account

Turn on [two-step verification](https://github.com/settings/security). In [Emails](https://github.com/settings/emails),
turn on **Keep my email addresses private** and **Block command line pushes that expose my email**: GitHub refuses a
change that has your address, which anybody could read there for ever.

**The name of the program does not change any more.** Once people have it installed, another name means another program
for their computer, which would not find their settings.

### 2. The settings of the repository

Everybody can read what is in it, also its past: nothing goes in that is only yours, and a correction on top does not
take away what is below. The checks look for keys with `gitleaks` and the rules of `.gitleaks.toml`. If GitHub warns you
of a «secret» in a file of tests, open what it shows: the ones of the tests are invented, and there you can say so. Some
AI assistants add to the message of a change the address of your conversation: ask for it to be taken out before it
arrives.

In **Settings**, saving each page:

| Where | What |
| --- | --- |
| General → Releases | **Enable release immutability**: nobody can change a file that was published, not even you |
| Rules → Rulesets → New branch ruleset | for the default branch: active, **Require a pull request** (leave **Required approvals** at 0: nobody can approve their own), **Require status checks to pass** with `all checks`, and **Block force pushes** |
| Rules → Rulesets → New tag ruleset | for `v*`: active, **Restrict creations**, **Restrict updates** and **Restrict deletions**, and in **Bypass list** only **Repository admin**. A tag starts a release |
| Actions → General | approval for **all external contributors**, and **Read repository contents** as the permission of the workflows |
| Advanced Security | turn on **Private vulnerability reporting**, **Dependabot alerts**, **Secret Protection** and **Push protection** |
| Environments → New environment | call it `release`. **Required reviewers**: you. **Deployment branches and tags**: selected ones, the branch `main` and the tags `v*` |

`all checks` can only be chosen after the checks have run once. They start by themselves when the files arrive, and you
see them in **Actions**.

**From here on, each ✎ reaches you as a proposal.** Open **Pull requests** and then the proposal, read **Files changed**,
wait until `all checks` is green and press **Merge pull request** and **Confirm merge**. It has to say **Merged**. If you
do not understand a line, ask before pressing.

**A proposal that changes something in `.github` can change its own checks**, so a green mark says nothing there. `guard`
turns red to tell you, but a proposal made with bad intentions can change that one too: look in **Files changed** for
names that start with `.github`. If there are any, have every line read by somebody who understands them, or decline it.
It is also red in what Dependabot and you change there, so do not ask for it in the ruleset.

### 3. The community library

1. [Make another repository](https://github.com/new), for example `larla-library`, without a README and **Private** until
   you have looked at it. Then **Settings → General**, at the bottom, **Change visibility → Change to public**.
2. ✎ Put in it what is inside [`library/`](../library) and what is inside
   [`templates/community-library/`](../templates/community-library), together and at the top, **but only the texts that
   are ready**. The program does not show the others, but there anybody could read them. In the folder of that
   repository, this takes out the ones that wait:

   ```sh
   library-cli check . --community --format json | jq -r '.items[] | select(.not_ready != []) | .path' |
     while read -r item; do rm -rf "$item" "$item".*.md; done
   library-cli check . --community
   ```

   The last line has to say the same number twice, for example «Ready to hand out: 94 of 94 checked». The ones that wait
   go there one by one, when they have their marks.
3. ✎ In its file `.github/workflows/check.yml`, write in `CHECKER` the 40 letters and digits of the last change of the
   program. Until then its check says no to everything, on purpose.
4. When it is public, follow [MAINTAINING.md](../templates/community-library/.github/MAINTAINING.md): its settings, and
   how to read what people propose.
5. ✎ Write its address in `COMMUNITY_URL`, in `crates/app-shared/src/lib.rs`. Without it, the program uses the copy that
   it carries, and nobody can propose anything to the community.

### 4. Signing in with a code

So that people can press **Sign in**, write a short code in GitHub and finish. Without this step they have to make a
token by hand, which is much harder.

1. Open [New OAuth App](https://github.com/settings/applications/new).
2. **Application name**: the name of the program. People see it when they say yes. **Homepage URL** and **Authorization
   callback URL**: the address of the repository. The second one is not used, but GitHub asks for it.
3. Tick **Enable Device Flow**. If you see **Expire user access tokens**, leave it on: the program renews them.
4. Press **Register application**. The next page has the **Client ID**: copy it. It is not a secret.
5. ✎ Write it in `GITHUB_CLIENT_ID`, in `crates/app-shared/src/lib.rs`: `Some("Ov23…")`.

**Do not press «Generate a new client secret».** The program does not need it, and whatever goes inside a program can be
taken out by anybody.

### 5. Publish it

1. **Do [part 9](#9-new-versions-that-install-themselves) now.** Whoever downloads a version made without that key has to
   download the next one by hand.
2. ✎ Take away «There is nothing to download yet» and the rest of that note from `README.md` and `README.es.md`, and look at what they say that has
   not been tried.
3. Go on with part 6, from its step 2. The first number is already written: 0.1.0.

## 6. Each new version

1. ✎ Bring to `library/` what changed in the community library since the last version, also what was taken out there, but
   not what came from `templates/community-library/`. It is the copy that the installer carries.

   Raise `version` in `Cargo.toml` (and run `cargo update --workspace`, which writes it in `Cargo.lock`): the last number
   for fixes, the one in the middle for something new.
2. Wait until the checks are green in `main`: in the page of the repository, above the list of files, the last change has
   a green mark. If you press it, you see them one by one. If only `window` is red, nothing stops, but ask why: it
   drives the real program on Linux.
3. **Actions → Release → Run workflow**, with the branch `main`, and the green button. The checks run again.
4. When they end, GitHub asks for your yes. Open what is running in **Actions**, press **Review deployments**, tick
   `release` and press **Approve and deploy**. Then it builds for each system. You can close the page.
5. When it ends there is a **draft** in **Releases**, that only you can see. Download the file for your computer and try
   it: install it, open it, look for a text and copy it. If you can, on one Windows, one Mac and one Linux. On Ubuntu,
   try also the keys of the quick window, as the [README](../README.md#install) says.
6. Check [that it comes from here](../README.md#install), as any person would do.
7. Press the pencil of the draft, read the notes and write at the top, in one or two sentences, what is new. Press
   **Publish release**. **Release** starts once more, sees that everything is done and stops.

**If something goes wrong**

- **It failed halfway**: open the red step and read its last lines. If a draft was left, delete it before trying again.
- **You found a mistake before publishing**: delete the draft, fix it and start again with the same number.
- **You found it after publishing**: what is published is not changed. Publish a new number. If the old one is
  dangerous, say it at the top of its notes and publish an advisory in **Security**.

**Once in a while**

- Every week Dependabot proposes newer components, as one more proposal, and **Actions → Known problems in the
  dependencies** says if one has something known. GitHub stops it after 60 days without changes in the repository: there
  it can be turned on again.
- Twice a year, ask whoever helps you to read [part 10](#10-for-whoever-helps-you-with-the-code). One of its points has a
  date: April 2027.

## 7. Signature for Windows

[SignPath Foundation](https://signpath.org) signs free programs without charging. Windows still warns while few people
have downloaded a version, but it shows a name, «SignPath Foundation», instead of «unknown».

**What they ask**: a free license and no paid version with another license, a version already published, two-step
verification for everybody who can change the code, a page that says how it is signed, and that a person approves each
version. They can say no.

1. ✎ Add to the README a part called «Code signing policy», with the sentence that
   [their conditions](https://signpath.org/terms) ask for, who approves each version, and a link to
   [Privacy](PRIVACY.md).
2. Ask for it in [their page](https://signpath.org). When they accept you, they help you to make the project there.
3. In **Settings → Environments → release** of the repository:

   | Kind | Name | What it is |
   | --- | --- | --- |
   | Secret | `SIGNPATH_API_TOKEN` | the token that you make there for sending installers |
   | Variable | `SIGNPATH_ORGANIZATION_ID` | the identifier of your organization |
   | Variable | `SIGNPATH_PROJECT_SLUG` | the short name of the project |
   | Variable | `SIGNPATH_SIGNING_POLICY_SLUG` | the short name of the policy, usually `release-signing` |

From then on, each version stops until you approve it in SignPath, for one hour at most. Only the installer is signed,
not the program that it leaves inside.

## 8. Signature for Mac

It takes away the warning of macOS completely. You need the [Apple Developer
Program](https://developer.apple.com/programs/) and a Mac to make the certificate.

1. Make a certificate of the kind **Developer ID Application** and export it from **Keychain Access** as a `.p12` file with
   a password. [How to do it](https://v2.tauri.app/distribute/sign/macos/).
2. Turn it into text, on the Mac: `openssl base64 -A -in certificate.p12 -out certificate.txt`.
3. Make an [app-specific password](https://account.apple.com) for your Apple account.
4. In **Settings → Environments → release**, as secrets:

   | Name | What it is |
   | --- | --- |
   | `APPLE_CERTIFICATE` | everything that is in `certificate.txt` |
   | `APPLE_CERTIFICATE_PASSWORD` | the password of the `.p12` |
   | `APPLE_SIGNING_IDENTITY` | its full name: `Developer ID Application: … (…)` |
   | `APPLE_ID` | the email address of your Apple account |
   | `APPLE_PASSWORD` | the app-specific password, not the one of your account |
   | `APPLE_TEAM_ID` | the ten letters and digits of [your membership](https://developer.apple.com/account) |

5. Delete `certificate.txt`, and keep the `.p12` in a safe place.

The name of whoever pays the membership can be seen in the signature.

## 9. New versions that install themselves

With a key of yours, the program asks GitHub once a day if there is a newer version, says it in **Settings → About this
program** and installs it when the person wants, only if it is signed with that key. On Linux it opens the downloads page,
because installing needs the password of whoever is in charge of the computer. Without a key nothing of this is in the
program, and people come back to the downloads page by themselves.

1. **On your own computer**, not in GitHub or in a chat, download the program that makes the key, for
   [Windows][key-windows] or for a [Mac][key-mac] with an Apple chip. [Its page][key-others] has the ones of other
   computers. It is from Tauri, the project that ours is built with, and there is nothing to install.
2. Open its folder in a terminal, the window where orders are written:
   - **Windows**: right-click the file, choose **Extract All** and go into the new folder. Click the bar at the top that
     says where you are, write `powershell` and press Enter.
   - **Mac**: open the file, which leaves a folder beside it. Open **Terminal**, write `cd` and a space, drag that folder
     there and press Enter.
3. Write this and press Enter. On a Mac it begins with `./` in place of `.\`:

   ```
   .\cargo-tauri signer generate -w updates.key
   ```

   It asks twice for a password. Invent a long one; nothing is seen while you write it. In the end it says «Your keypair
   was generated successfully», and there are two new files in the folder: `updates.key` and `updates.key.pub`.

   If macOS does not let it start, do the same as with [our program](../README.md#install). If Windows says that
   `VCRUNTIME140.dll` is missing, install [this piece of Microsoft](https://aka.ms/vs/17/release/vc_redist.x64.exe) and
   write it again.
4. Keep `updates.key` and its password in **two places** that do not depend on each other, for example a password
   manager and a memory stick in a drawer. **If you lose them, whoever has the program will never receive another version
   by itself. If somebody takes them, they can send a false one to everybody.**
5. In the repository, **Settings → Environments → release → Add environment secret**, two times:

   | Name | What it is |
   | --- | --- |
   | `TAURI_SIGNING_PRIVATE_KEY` | everything that is in `updates.key`: open it with Notepad or TextEdit |
   | `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | its password |

6. ✎ Give `updates.key.pub` to whoever helps you: that one is public. What it has inside goes in `pubkey`, in
   `crates/app-desktop/tauri.updates.conf.json`. Until it is there, **Release** stops and says so.
7. When the key is in the two places and in GitHub, delete that folder and empty the trash.

[key-windows]: https://github.com/tauri-apps/tauri/releases/download/tauri-cli-v2.13.1/cargo-tauri-x86_64-pc-windows-msvc.zip
[key-mac]: https://github.com/tauri-apps/tauri/releases/download/tauri-cli-v2.13.1/cargo-tauri-aarch64-apple-darwin.zip
[key-others]: https://github.com/tauri-apps/tauri/releases/tag/tauri-cli-v2.13.1

## 10. For whoever helps you with the code

Nothing of this is needed to publish the first version.

**What is raised by hand**

- The version of Rust (`RUSTUP_TOOLCHAIN`) in `ci.yml`, `release.yml` and the `check.yml` of the community library. Also
  the ones of the tools that `ci.yml`, `release.yml` and `audit.yml` install.
- The license of the loader of WebView2, a piece of Microsoft that goes inside the program for Windows. **Release** stops
  when it is another one. The file `x64/WebView2Loader.dll` of the crate `webview2-com-sys` says its version (in Windows,
  **Properties → Details**). Download that one from [its page](https://www.nuget.org/packages/Microsoft.Web.WebView2) and
  open it as a `.zip`. If its `build/native/x64/WebView2LoaderStatic.lib` is the same as the one of the crate, put its
  `LICENSE.txt` and its `NOTICE.txt`, one after the other, in `.github/licenses/webview2-loader.txt`, and the new sum in
  `.github/scripts/licenses.sh`.
- **Before April 2027**, the Ubuntu 22.04 where the Linux files are built, because GitHub will not have it any more. With
  24.04 in `release.yml`, the program needs a Linux of 2024 or later: the README says 2022.

**One file for any Linux**

An `.AppImage` works in any Linux without installing it. The first versions do not have it: to make one, Tauri downloads
four pieces without looking at what arrives, and two of them go inside the file that people open. To bring it back:

1. In `release.yml`, only on Linux and before **Make the installers**, a step that downloads the four, each from the
   address of a fixed version, compares their sums, as `ci.yml` does with actionlint, and puts them where Tauri looks first
   (these names are of tauri-cli 2.13.1; `cargo tauri bundle --verbose` says what it uses):

   | Piece | Where |
   | --- | --- |
   | `AppRun-x86_64` | `~/.cache/tauri/` |
   | `linuxdeploy-07333c6-x86_64.AppImage` | `~/.cache/tauri/linuxdeploy-07333c6-x86_64/` |
   | `linuxdeploy-plugin-appimage.AppImage` | `~/.cache/tauri/linuxdeploy-plugin-appimage-x86_64/` |
   | `runtime-x86_64`, of [type2-runtime](https://github.com/AppImage/type2-runtime) | any place: its path goes in the variable `LDAI_RUNTIME_FILE` |

   The first three need `chmod +x`.
2. In `tauri.conf.json`, `"appimage"` in `targets`, and `"appimage": { "bundleMediaFramework": false }` in `linux`.
3. In `.github/scripts`: `"$bundle"/appimage/*.AppImage` in `collect.sh`, and
   `add .AppImage linux-x86_64 linux-x86_64-appimage` in `latest-json.sh`, both with their test in `test.sh`. The program
   already installs the new versions of this kind.
4. In `.github/about.hbs`, that it brings WebKitGTK, GTK and other libraries of Ubuntu, with their licenses in
   `usr/share/doc`. And its line in the two README, in `release-notes.md`, in `bug.yml` and in
   [AI programs](AI-PROGRAMS.md#the-path-of-the-program), where its path is the place of the file.
