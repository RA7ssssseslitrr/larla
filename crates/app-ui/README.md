# app-ui

The interface of the program: Leptos compiled to WebAssembly, inside the window of Tauri. It decides nothing about
libraries, files or accounts. It gives **orders** (`crates/app-shared/src/api.rs`) and shows the answers.

```
src/lib.rs            start, language, the two windows (`?window=quick` is the small one)
src/transport.rs      how an order reaches the program: Tauri, a bridge or the demo
src/state.rs          what every screen shares: settings, libraries, account; `ask`, `run`
src/nav.rs            the places of the program (`Route`) and going to them
src/i18n.rs           the sentences of `locales/<language>/<area>.json`
src/failure.rs        every reason that the program gives for a failure, and its way out
src/theme.rs          the colours, with their contrast checked; `look.rs` puts them in the page
src/icons.rs          the icons, drawn here
src/ui/               pieces that know nothing of the program: buttons, fields, dialogs, lists…
src/parts/            pieces that know about items and libraries: the letter with blanks, permissions, notices…
src/screens/          one file for each screen
styles/               one file for each part; `tokens.css` has the sizes
fonts/                the letter of the program, with its license
```

## See it without the program

```sh
cd crates/app-ui
trunk serve --features demo          # http://127.0.0.1:8080
trunk build --features demo
node tests/shots.mjs /tmp/shots      # pictures of the main screens; fails if the console says anything
node tests/shots.mjs /tmp/shots item # only those whose name contains «item»
node tests/flows.mjs                 # uses it with the keyboard and the mouse, and fails if something does not answer
```

Both serve `dist` with the content policy of the program (`tests/site.mjs`). Look at the pictures: they are the review
of a screen. Add yours in a file of `tests/shots`, also in Japanese, in dark and at 900 × 600, the smallest window, and
what a person does with it in a file of `tests/flows`. If Playwright is not installed as a package, give its path in
`PLAYWRIGHT`. To build without touching the `dist` of somebody else: `trunk build --features demo --dist /tmp/my-dist`,
and then `DIST=/tmp/my-dist`.

The demo (`src/transport/demo/`) is a small library in memory that answers every order. Its address accepts:

| Parameter | What it does |
| --- | --- |
| `?settings={"language":"ja","look":{"mode":"dark"}}` | changes any setting before starting |
| `?start=empty` | the first time: no own items, no account, welcome not done |
| `?slow=800` | each answer takes that many milliseconds |
| `?fail=save_item:offline:1` | that order fails with that code (`disk_failed` if none is given), that many times (always, if no number is given); `propose:already_exists:proposal` also says the field, and `propose:remote_failed:left_behind` or `share_library:remote_failed:left_behind` the address of what was left there; several go separated by commas |
| `?panic=save_item` | that order stops the interface for good, as a mistake in its code would: what is seen is `.broken` in `index.html` |
| `?meanwhile=changed` | an AI changes an item right before the first time it is saved (a language that it did not have, somebody writes it); with `deleted`, somebody deletes it; with `language`, only its text in that language |
| `?meanwhile=install` | somebody adds a line to a text right before the first time it is installed; with `install-open`, to `community/skills/escribir-con-tu-voz` as soon as the sheet that installs it opens |
| `?meanwhile=collection` | somebody takes a text out of a collection (with `by_ai=1`, puts one in) right before the first time it is saved; with `collection-order`, `collection-name` or `collection-gone`, they change its order or its name, or delete it. The same right before it is deleted |
| `?by_ai=1` | an AI changed `personal/prompts/respuesta-a-un-cliente` and wrote `personal/skills/revisar-facturas`, and nobody has looked at them |
| `?skill=stranger` | `team/skills/publicar-ofertas`: a skill of somebody else, with what other pages do not show and what it says that it needs; in English it asks for more and is dangerous |
| `?files=many` | the skills have many files: with orders inside, with letters that are not seen, too long, empty and not a text |
| `?platform=macos` | shortcuts as on a Mac |
| `?window=quick` | the quick window |
| `?update=2.0.0` | there is a newer version of the program, that with `platform=linux` is downloaded by hand and does not say what it brings; `?update=never`, this copy cannot update itself |
| `?cancel=1` | the person closes every dialog of the system without choosing anything |
| `?account=none` | nobody is signed in. `expired`: the session ended by itself. `community`: only for proposals. `forgotten`: a system without a password store. `key`: only with a key made by hand. `stuck`: signing out cannot erase the session. `cancelled`: with `none`, whoever waits for the code of GitHub is told that somebody gave it up. Several with commas |
| `?notices=list,session` | what happened while nobody looked: `settings`, `list`, `found` (libraries that were missing from the list), `repaired` (what was damaged is in its folder), `rebuilt` (nothing is left of it), `closed` (with `?libraries=broken`), `emptied`, `beside`, `broken` (another program left a text that nobody understands), `session`, `page` and `about` (the page of a shared library, or the description that GitHub shows, still say the old things), `keys` (those of the quick window did not work at the start), or `all` |
| `?system=keys` | what the system refuses: `keys` (another program has the usual keys of the quick window since the start, and there is a notice; the second «Try again» gets them), `login`, `tray`, `disk` (working offline cannot be written, so it will not be remembered), `wayland` (the keys of the quick window only work if the settings of the system give them to a command). Several with commas |
| `?folder=problems` | the folder of `personal` has files that the program cannot use |
| `?backup=beside,left` | what comes of a backup: `beside` (something was here with another text), `left` (something could not be kept or brought back), `nothing` (everything was already here) |
| `?team=reader` | how the shared library is. Its state: `up-to-date`, `syncing`, `failed`, `signed-out` (the session ended), `out` (this person was taken out; with `invited`, somebody invited them again, and with `withdrawn` too, they take it back right before it is answered), `gone` (it was deleted), `decide`, `blocked` (a key in a text), `ignored` (files that do not come). Who it is for: `reader` (only reads), `guest` (cannot invite), `public`, `organization`, `crowd` (many people), `elsewhere` (another site), `deleted` (deleted items). Several with commas |
| `?team=now-public` | what stops the shared library. A question: `now-public`, `now-organization` (all of an organization sees it now), `again` (started again), `replaced` (another library in its place), `emptied` (many deleted there), `missing` (many missing here); with `moving` it changes while it is being answered, and with `later` it only comes when updating, or when an order about its people is refused. It cannot be opened: `closed`; it was: `repaired`. It does not update: `slow`, `clock`, `newer`, `huge`, `busy`. And `whole` (the whole organization sees it), `member` (changes texts, not people), `unsent` (with `reader`, or with a failure: changes that have not left) and `apart` (files that are only in its folder; with `apart-stays`, one cannot go in the file that is saved) |
| `?libraries=local` | more libraries: `local` (only here; with `keys`, one text has a key; with `keys-late`, somebody writes it after the first look; with `data`, personal data; and the lines below), `broken` (its folder cannot be read; with `moved`, it is not there), `many`, `online` (the one of the community is updated by itself) |
| `?libraries=twin` | somebody else called their library `Mi biblioteca` and one of its texts like one of `personal`. It says of itself that a person reviewed it and that it has a 9.8, and has two orders of the same kind. The other text, `carta-al-casero`, has a title and a description without end, a link that hides where it goes and another one that cannot be opened. With `restored`, it came back with a backup: it is only here, and it is not known whose it is |
| `?libraries=local,ai` | before sharing the one that is only here. Texts that an AI wrote and nobody read, which stop it: `ai` (two), `ai-many` (forty), with `ai-turns` they come in turns of 25, and with `ai-skill` one is a skill with files. `origins`: two texts say something about where they come from. `renames`: each look gives another name to one of them |
| `?libraries=local,cut` | its first sharing was cut: `cut` (nothing had arrived), `cut-late` (it had, and trying again finds it), `cut-unknown` (it still cannot be known when trying again), `arrived` (it had, and nobody noticed: the form is still there). `sharing`: it is on its way |
| `?community=online` | the community is a shared library: it accepts proposals, and there are some |
| `?conflicts=2` | texts that two people changed in the library of the team (1 if not said; 0 is none) |
| `?conflicts=2%2B1` | the same, and one more appears while the first ones are being applied |
| `?conflicts=2&again=1` | the others change the first one again while the choices are being applied; with `away`, while the person is in another screen |
| `?blocked=1` | sending those choices finds a key inside, until it is said that it is an example |
| `?decide=without_words` | a proposal is accepted, but the words for whoever sent it cannot be sent; with `cut`, it is decided but the answer does not arrive; with `redo`, somebody changed the same text of the proposal 12 in the library and it cannot be accepted, and with `unsure` that is only known when trying |
| `?propose=credit` | the item that is proposed comes from a library that not everybody sees, so it will not say it; with `gone`, the original is not there any more; with `name`, the name of its file looks like a key. Several with commas |
| `?import=…` | what looking for texts to import finds: `many` (and more files left out than the ones that are named), `empty`, `cancel` (nothing chosen), `gone` (it took too long to choose), `library` and `collections` (one saved with this program: with collections, and with nothing else), or the code of an error, such as `no_access` |
| `?ai=none`, `?ai=strange` | no AI program on the computer; one whose settings the program cannot understand. `busy`: another program is changing its settings the first time; `same`: it has something of its own with the name of what is installed; `elsewhere`: Codex is connected to the libraries of another folder; `renamed`: in Codex there is a skill, changed by hand, with the name that it had before; `beside`: the person put a file of theirs in the folder of a skill |

Some names get always the same answer: inviting `nobody`; sharing with the short name `taken`, `opened` (GitHub makes it
public by itself), `cut` or `cut-late` (the connection breaks in the middle, before or after it arrived), or in the
organization `taller-cerrado` or `casa-abierta` (all of it sees what is kept there, so nothing private is sent); the key
`wrong`, `weak` or `cancelled` (somebody signs out meanwhile); and the links that end in `/private`, `/not-a-library`,
`/nowhere`, `/slow`, `/clock`, `/newer`, `/huge` or `/busy`. A link of a site that is not known asks first, as in the
program.

The shortcut `Ctrl+Alt+P` pretends to belong to another program and `Ctrl+Alt+0` not to be good for the quick window. The
password of the backup that is restored is `demo`.

Proposals of the team that show one thing each: 12 is a good one, 13 has serious safety findings, 14 also changes files
that are not shown, 15 is long and has several items, one of them deleted, and 16 is changed by its author just when it is
going to be decided. 17 changes a skill with the files that go with it, and 18 brings two texts: one hides an order, letters
that are not seen and a field that the program does not know. 19 changes only the files of a skill, and two of them are
dangerous. 20 brings a program and a file that is not a text, and somebody changed the skill and one of its files after it
was sent. 9, 7 and 5 are already decided.

With `?community=online` there is also what is worth knowing before proposing: `personal/prompts/leer-facturas` has a key,
`personal/prompts/avisar-de-un-pago` the mailbox of a person, and `personal/skills/preparar-una-oferta` was written by an AI
and nobody has looked at it. A key in the message for whoever decides, or for whoever sent it, is not sent either.

Some items show a special state: `community/agents/agente-depurador` finds its name taken when it is installed, and
`team/agents/revisor-de-propuestas` is of a library not trusted yet and has a serious warning.

`#/gallery` shows every component of `src/ui`.

To use the real program from a browser: `trunk serve --features dev-bridge`, the server of `crates/dev-bridge`, and
`?bridge=http://127.0.0.1:PORT`. It sends `POST /order` with `{"name": …, "data": …}`. Status 200 brings the answer in
JSON, any other an `ApiError`. The bridge has to allow the origin of the page (CORS).

A release has neither: `trunk build --release` without features. An interface with one of them says so with the words of
`src/transport/mark.txt`, and `crates/app-desktop/build.rs` refuses to build a release around it.

## Add a screen

1. Its place in `Route` (`src/nav.rs`): the variant, `to_hash` and `from_hash`. Add it to the test of the addresses.
2. Its file in `src/screens/` and its line in `Outlet` (`src/screens/mod.rs`).
3. Its styles in `styles/<part>.css`, and their line in `index.html`.

```rust
#[component]
pub fn Versions(item: ItemRef, lang: Option<Lang>) -> impl IntoView {
    // Asks again when a signal that it reads changes. `None` asks for nothing.
    let versions = ask(move || Some(ListVersions { item: item.clone(), lang }));
    view! {
        <Page title=t("item.versions_title")>
            {when_ready(versions, |all| view! {
                <Group>
                    {all.into_iter().map(|v| view! { <Row title=i18n::date_time(v.at) text=v.author /> }).collect_view()}
                </Group>
            })}
        </Page>
    }
}
```

- `app()` gives the shared state from anywhere. `app().nav.go(Route::…)` goes to a place; `<Go to=…>` is a link.
- `app().run(order)` gives an order and shows a failure by itself; `run_then(order, |answer| …)` goes on when it is
  done; `app().toasts.done("…")` says so. `call(order).await` leaves the failure to you: `<ErrorNotice error retry=… />`.
- An answer can arrive when its screen is gone, and so does the `blur` of what had the keyboard. Then writing in a signal of
  that screen does nothing, but reading it, or calling a `Callback` or a `NodeRef` of it, stops the whole window: use
  `try_get_untracked`, `try_run`… there. What failed is said with `app().toasts.if_failed(&answer)`.
- When data has to follow what other windows or AIs change, read `app().follow_content()` inside `ask`.
- `app().change_settings(|s| …)` changes the settings, shows it at once and saves it a moment later.
- What is done over an open item (export, install…) is an `ItemSheet`: `src/screens/item_sheets/`.
- A screen with something that is not saved calls `app().nav.hold(…)`: nobody leaves it, not even going back, without
  being asked. `screens/editor/model.rs` is the example.

## Add a sentence

Write it in the four files `locales/{en,es,pt-BR,ja}/<area>.json` with the same key, and use it with `t("area.key")`.

- With values: `"Delete “{title}”?"` and `tf("item.delete_title", &[("title", &title)])`.
- With an amount: `{"one": "{n} text", "other": "{n} texts"}` and `tn("library.items", n)`. Japanese has only `other`.
- A failure with its own case: the pair in `REASONS` (`src/failure.rs`) and the sentence in `errors.json`, under
  `why.<code>.<field>`, or `field.<field>` when it is in what somebody wrote. It is said the same everywhere. When a
  place can offer something more precise, `<Problem text error>` takes its buttons.
- Dates, numbers, lists and the names of kinds, levels, topics, errors and checks have their functions in `i18n.rs`.
- Two sentences together go through `i18n::both`, and «You: beginner» through `i18n::pair`: Japanese has no spaces there.

`cargo test -p app-ui` fails if a language lacks a key or a placeholder, if a key of the code does not exist, if an
error or a check has no sentence, or if a word of Git gets out of «Technical details» (keys with `technical`).

The people who read them know neither AI nor Git. Say what happens and what to do. Buttons say what they do. Spanish
speaks of «tú». No three dots (`...`): use `…`. No straight quotes.

### The words of the program

Each thing has one name in each language, here and in what people read in `README.md` and `docs`. The names of Git and what
only programmers say (*synchronize*, *repository*, *item*) stay in the code.

| What it is | English | Español | Português | 日本語 |
| --- | --- | --- | --- | --- |
| this program | program | programa | programa | アプリ |
| a program with an AI in it | AI program | programa de IA | programa de IA | AIアプリ |
| where texts are kept together | library | biblioteca | biblioteca | ライブラリ |
| what is kept, of any kind | text | texto | texto | 文章 (counted with 件) |
| its kinds with a name of our own | assistant, process, guide | asistente, proceso, guía | assistente, processo, guia | アシスタント, 手順, ガイド |
| what is written in it each time | blank | hueco | lacuna | 空欄 |
| what it is about | topic | tema | tema | カテゴリ |
| texts put in order, to use together | collection | colección | coleção | コレクション |
| a copy to change as one likes | my version | mi versión | minha versão | 自分用 (「自分用に変える」) |
| how a text was before | version | versión | versão | バージョン |
| let others have a library | share | compartir | compartilhar | 共有 |
| bring and send the changes of a shared library | update | actualizar | atualizar | 更新 |
| ask those who look after a library to take a text | propose, proposal | proponer, propuesta | propor, proposta | 提案 |
| take a text out of its library; it waits in «Deleted» | delete | borrar | apagar | 削除 |
| take something off a list or this computer | remove | quitar | remover | 取り除く, 外す |
| what happened while nobody looked | notice | aviso | aviso | お知らせ |
| what the checks find in a text | warning | aviso | aviso | 注意 |
| use the account of GitHub | sign in | entrar en tu cuenta | entrar na sua conta | サインイン |
| cut the internet on purpose | work offline | trabajar sin conexión | trabalhar sem conexão | オフラインで作業 |

## Add a component or a style

- Look at `#/gallery` first. New ones go in `src/ui/`, with a sample in `screens/gallery.rs`.
- Keyboard, visible focus and a name for screen readers are part of the component, not of whoever uses it. An icon alone
  has a `label`; any element with `data-tip="…"` shows its name when the mouse stops on it.
- When a list is drawn again, or a button goes away once it is pressed, the keyboard goes on by itself in what took its
  place, and it comes back to what is switched off while it is saved (`ui/keyboard.rs`). To send it to a better one,
  `dom::go_on_at` or `dom::go_on_in`.
- A bar with buttons at the foot of a screen has `anchor-name: --foot` (`styles/ui.css`), so that no notice covers it.
- A dialog gives the keyboard to its first field or button; `data-first` on another element chooses that one.
- A title, a description or a message of somebody else has `use:few_lines`: it moves inside its own lines, so it cannot
  push what has to be known out of sight. A name of a library is always `i18n::library_name`, never `library.name`.
- Colours only from the variables that `theme.rs` gives (`--text`, `--muted`, `--surface`, `--accent-text`…), sizes from
  `tokens.css` in `rem`, and space with `--s1`…`--s6`, which follow the density that the person chose.
- `--accent` is for painting, `--accent-text` for letters and icons. `--line` separates; `--field-line` is the edge of
  what can be touched.
- A picture of the person may be behind the panels. `theme.rs` works out the colours for the worst picture, and only
  counting on the filter of `styles/shell.css`. Do not put text straight on the background.

## Rules that are not negotiable

- **Content policy.** No scripts, no `<style>` and no `style="…"` inside the HTML: the webview blocks them. In Leptos,
  `style:name=value` is fine, because it goes through the object of styles.
- **HTML of others.** Only `text_html`, `help_html` and the answer of `Preview` are inserted as HTML, with `<Prose>` or
  `<Letter>`: the program already cleaned them. Everything else is text.
- **Links.** Those of a text go through `LinkGuard`, which shows the real address before opening it. From a button, use
  `app().ask_to_open(url)`. Nothing opens by itself.
- **Nothing from the network.** No fonts, pictures or scripts that are not in this folder.
