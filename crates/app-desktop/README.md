# app-desktop

The program that people install: two windows, what they need from the system and one door to the service. It decides
nothing about libraries: that is in `crates/app-service`, and the screens are in `crates/app-ui`.

| File | What is there |
| --- | --- |
| `src/arguments.rs` | how it can be started: nothing, `--quick`, `--background`, `--help`, `--version`, `mcp` |
| `src/door.rs` | the only command that a page can call, `order`, and which window can give which order |
| `src/windows.rs` | the main window and the quick one |
| `src/desk.rs` | dialogs, clipboard, browser, trash, shortcut, icon beside the clock, start with the computer |
| `src/program.rs` | the service while the program runs: opening it, synchronizing by itself, closing |
| `src/updates.rs` | new versions, only with the feature `updates` |
| `capabilities/`, `tauri.conf.json` | what the webview allows: the content policy, and one command for each window |

## Running it

```sh
cd crates/app-ui && trunk build && cd ../..
cargo run -p app-desktop
```

On Debian or Ubuntu it needs `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, `libdbus-1-dev`, `librsvg2-dev` and
`libxdo-dev`.
To try it without touching your own libraries, set `LIBRARY_DATA_DIR` to an empty folder.

On Linux it starts itself again at once with `WEBKIT_DISABLE_DMABUF_RENDERER=1`, so that it can be seen in every computer
(`src/lib.rs` says why). With `WEBKIT_DISABLE_DMABUF_RENDERER=0` it paints as WebKitGTK prefers.

## Testing it

`cargo test -p app-desktop` checks what does not need a window. `tests/windows.mjs` drives the real program on Linux, with
its windows, dialogs, shortcut and trash; its first lines say how. Do both when you touch this folder: a page can work in
a browser and not here. GitHub also runs the second one in each proposal, in the job `window`, which only warns: the computer
that runs it can lack something.

## Making the installers

```sh
cd crates/app-desktop
cargo tauri build                      # the ones of this system
cargo tauri build --bundles nsis       # only one of them
```

The installers carry the licenses of everything that the program is made of. GitHub gathers them for each version. If you
are going to hand out one that you made, gather them before, with [cargo-about](https://github.com/EmbarkStudios/cargo-about)
0.9.3 and `jq`: `.github/scripts/licenses.sh crates/app-desktop/THIRD-PARTY-LICENSES.txt`. Without them, that file only
says that they are missing.

A release refuses to be built with an interface that has the demo or the bridge of the developers inside (`build.rs`).

`cargo tauri build` also builds the interface. Always make them like this, not with `cargo build --workspace --release`:
that one would share the options of the test tools with the program.

## Updates

They are off. To turn them on, the owner of the project needs a key. How to make it, and where each half goes, is in part
9 of [docs/RELEASING.md](../../docs/RELEASING.md#9-new-versions-that-install-themselves). With it, to build them here:

```sh
TAURI_SIGNING_PRIVATE_KEY=… cargo tauri build --features updates --config tauri.updates.conf.json
```

Without a public key, `updates::possible` says no and the program never asks for new versions.
