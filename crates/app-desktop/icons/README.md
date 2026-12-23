# The icon

`app.svg` is the drawing: a text with a gap to fill in. `app-macos.svg` is the same one with the margins that macOS asks,
and `tray-macos.svg` the shape for its menu bar. Every other file is made from them with `node render.mjs`, which needs
Playwright with Chromium and `cargo tauri`.
