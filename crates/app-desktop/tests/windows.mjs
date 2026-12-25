// The real program, with its real windows, driven from outside. Only on Linux, where a webview can be driven:
//
//   xvfb-run -s "-screen 0 1280x860x24" dbus-run-session -- \
//     node crates/app-desktop/tests/windows.mjs target/debug/app-desktop [folder for the pictures]
//
// It needs WebKitWebDriver (package webkit2gtk-driver), openbox, stalonetray, xdotool, xclip and ImageMagick. With a
// development build it also reads what went wrong inside the page; a release does not tell it.

import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { createServer } from "node:http";
import { createServer as createWire } from "node:net";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const program = resolve(process.argv[2] ?? "");
const pictures = process.argv[3] && resolve(process.argv[3]);
if (!existsSync(program) || !process.argv[2]) throw new Error("say where the program is");

// A computer of its own: neither the libraries nor the settings of whoever runs this.
const place = mkdtempSync(join(tmpdir(), "desktop-"));
const environment = {
  PATH: process.env.PATH,
  DISPLAY: process.env.DISPLAY,
  XAUTHORITY: process.env.XAUTHORITY ?? "",
  DBUS_SESSION_BUS_ADDRESS: process.env.DBUS_SESSION_BUS_ADDRESS ?? "",
  LANG: "en_US.UTF-8",
  HOME: join(place, "home"),
  XDG_CONFIG_HOME: join(place, "config"),
  XDG_DATA_HOME: join(place, "share"),
  XDG_CACHE_HOME: join(place, "cache"),
  XDG_RUNTIME_DIR: join(place, "run"),
  LIBRARY_DATA_DIR: join(place, "libraries"),
  // As if it was started from the terminal of another program that is an AppImage.
  APPIMAGE: "/opt/another.AppImage",
  APPDIR: "/opt/another",
  // Everything that goes to the internet has to go through here: see `internet`.
  HTTPS_PROXY: "",
  // How a webview is told that it is being driven.
  TAURI_WEBVIEW_AUTOMATION: "true",
};
for (const folder of ["home", "config", "share", "cache", "run"]) mkdirSync(join(place, folder), { mode: 0o700 });

const started = [];
const start = (file, args, options = {}) => {
  const child = spawn(file, args, { env: environment, stdio: ["pipe", "pipe", "inherit"], ...options });
  started.push(child);
  child.ended = new Promise((done) => child.on("exit", (code, signal) => done(code ?? signal)));
  return child;
};
const x = (...args) => execFileSync("xdotool", args, { env: environment, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
const picture = (name) => {
  if (!pictures) return;
  mkdirSync(pictures, { recursive: true });
  execFileSync("import", ["-window", "root", join(pictures, `${name}.png`)], { env: environment });
};
// The colour of a point of the screen: what a person sees, whatever the page believes.
const colour = (left, top) =>
  execFileSync("import", ["-window", "root", "-crop", `1x1+${left}+${top}`, "txt:-"], { env: environment, encoding: "utf8" }).match(/#[0-9A-F]+/)[0];
const until = async (what, look, patience = 20_000) => {
  const end = Date.now() + patience;
  for (;;) {
    const value = await look();
    if (value) return value;
    if (Date.now() > end) throw new Error(`it never happened: ${what}`);
    await sleep(100);
  }
};
const check = async (what, look) => {
  const before = Date.now();
  await look();
  console.log(`ok  ${what} (${Date.now() - before} ms)`);
};

// ── WebDriver, only what is used here ──

const port = 4444 + Math.floor(Math.random() * 1000);
const driver = async (method, path, body) => {
  const answer = await fetch(`http://127.0.0.1:${port}${path}`, { method, body: body && JSON.stringify(body) });
  const { value } = await answer.json();
  if (value?.error) throw new Error(`${value.error}: ${value.message}`);
  return value;
};
let session;
const inside = async (handle, script, ...args) => {
  await driver("POST", `${session}/window`, { handle });
  const wrapped = `const done = arguments[arguments.length - 1];
    (async (...args) => { ${script} })(...[...arguments].slice(0, -1)).then((ok) => done({ ok }), (e) => done({ failed: e?.code ? e : { code: String(e) } }));`;
  return driver("POST", `${session}/execute/async`, { script: wrapped, args });
};
const order = (handle, name, data = {}) =>
  inside(handle, "return await window.__TAURI_INTERNALS__.invoke('order', { name: args[0], data: args[1] })", name, data);
const good = async (answer) => {
  const { ok, failed } = await answer;
  assert.equal(failed, undefined, JSON.stringify(failed));
  return ok;
};

// The windows that can be seen, by their title and size.
const seen = () => {
  let ids = "";
  try {
    ids = x("search", "--onlyvisible", "--name", "^Larla$");
  } catch {
    // It ends with an error when there is none.
  }
  return ids.split("\n").filter(Boolean).map((id) => {
    const [, width, height] = x("getwindowgeometry", id).match(/Geometry: (\d+)x(\d+)/);
    // The icon beside the clock is one more window with that title.
    const kind = Number(width) === 680 ? "quick" : Number(width) < 200 ? "icon" : "main";
    return { id, width: Number(width), height: Number(height), kind };
  });
};
const visible = (kind) => seen().find((w) => w.kind === kind);
/** Where the main window is, and its size. */
const spot = () => visible("main") && x("getwindowgeometry", visible("main").id).split("\n").slice(1).join(" ");
// The one that hears the keys. The «active» one is only what the window manager announces, some milliseconds before.
const hasKeyboard = (kind) => {
  try {
    return x("getwindowfocus") === visible(kind)?.id;
  } catch {
    return false;
  }
};
// The shortcut, more or less at the speed of a hand.
const press = (second = "alt", last = "k") => {
  const pause = ["sleep", "0.06"];
  x("keydown", "ctrl", ...pause, "keydown", second, ...pause, "key", last, ...pause, "keyup", second, "keyup", "ctrl");
};
// As a person does it: openbox asks the window to close.
const closeMain = async () => {
  x("windowactivate", (await until("the window", () => visible("main"))).id);
  await until("the keyboard", () => hasKeyboard("main"));
  x("key", "alt+F4");
};

// The programs with windows that are open, wherever they were started from.
const running = () => {
  try {
    return execFileSync("pgrep", ["-f", `^${program}`], { encoding: "utf8" }).trim().split("\n");
  } catch {
    return [];
  }
};

// A place that must hear nothing: whatever the page tries to reach, it asks here.
const heard = [];
const outside = createServer((request, answer) => {
  heard.push(`${request.method} ${request.url}`);
  answer.setHeader("access-control-allow-origin", "*");
  answer.end("out");
});
await new Promise((ready) => outside.listen(0, "127.0.0.1", ready));
const away = `http://127.0.0.1:${outside.address().port}`;

// The internet, on a bad day: it accepts whoever calls and never answers.
let calls = 0;
const internet = createWire((wire) => {
  calls += 1;
  wire.on("error", () => {});
});
await new Promise((ready) => internet.listen(0, "127.0.0.1", ready));
environment.HTTPS_PROXY = `http://127.0.0.1:${internet.address().port}`;

try {
  const says = async (args, options) => {
    const child = start(program, args, { stdio: "pipe", timeout: 10000, ...options });
    let text = "";
    for (const pipe of [child.stdout, child.stderr]) pipe.on("data", (d) => (text += d));
    return [await child.ended, text];
  };
  await check("--version and --help say it and end, and without a screen it says why", async () => {
    for (const word of ["--version", "-V"]) {
      const [code, text] = await says([word]);
      assert.equal(code, 0);
      assert.match(text, /^\d+\.\d+\.\d+\n$/);
    }
    for (const word of ["--help", "-h"]) {
      const [code, text] = await says([word]);
      assert.equal(code, 0);
      for (const way of ["--quick", "--background", "--version", "mcp"]) assert.ok(text.includes(way), text);
    }
    const [code, text] = await says([], { env: { ...environment, DISPLAY: "", WAYLAND_DISPLAY: "" } });
    assert.equal(code, 1);
    assert.match(text, /^[^\n]*it needs a screen, and there is none here\n$/);
  });

  await check("«mcp» answers an AI by pipes, without windows, and ends with it", async () => {
    const child = start(program, ["mcp"], { env: { ...environment, DISPLAY: "", WAYLAND_DISPLAY: "" } });
    let text = "";
    child.stdout.on("data", (d) => (text += d));
    const say = (message) => child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", ...message })}\n`);
    say({ id: 1, method: "initialize", params: { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "test", version: "1" } } });
    await until("the answer to initialize", () => text.includes("\n"));
    say({ method: "notifications/initialized" });
    say({ id: 2, method: "tools/list" });
    await until("the list of tools", () => text.trim().split("\n").length > 1);
    const [hello, tools] = text.trim().split("\n").map((line) => JSON.parse(line));
    assert.ok(hello.result.serverInfo.name, text);
    assert.ok(tools.result.tools.length > 0, text);
    child.stdin.end();
    assert.equal(await child.ended, 0);
  });

  // Another program that already had the usual keys of the quick window, and others, when this one starts.
  const manager = join(place, "openbox.xml");
  const keep = (keys, action) => `<keybind key="${keys}"><action name="${action}"/></keybind>`;
  const hold = (...taken) => writeFileSync(manager, `<openbox_config xmlns="http://openbox.org/3.4/rc"><keyboard>
    ${keep("A-F4", "Close")}${keep("C-A-m", "ToggleMaximize")}${taken.map((keys) => keep(keys, "Focus")).join("")}
  </keyboard></openbox_config>`);
  hold("C-S-space", "C-A-p");
  const other = start("openbox", ["--config-file", manager], { stdio: "ignore" });
  start("WebKitWebDriver", [`--port=${port}`], { stdio: "ignore" });
  await until("WebKitWebDriver", () => driver("GET", "/status").catch(() => null));
  const options = { binary: program, args: [] };
  const asked = driver("POST", "/session", { capabilities: { alwaysMatch: { "webkitgtk:browserOptions": options } } });
  const { sessionId } = await asked;
  session = `/session/${sessionId}`;

  let main;
  let quick;
  await check("two windows, each with its page", async () => {
    await until("both pages", async () => {
      for (const handle of await driver("GET", `${session}/window/handles`)) {
        const { ok } = await inside(handle, "return location.href");
        if (ok === "tauri://localhost/index.html?window=quick") quick = handle;
        else if (ok?.startsWith("tauri://localhost/")) main = handle;
      }
      return main && quick;
    });
    await until("the main window", () => visible("main"));
    assert.equal(visible("quick"), undefined, "the quick window starts hidden");
  });

  await check("the interface starts under the policy, without problems", async () => {
    const problemsOf = (handle) => good(inside(handle, "return window.__problems ?? null"));
    for (const handle of [main, quick]) {
      const alive = async () => (await inside(handle, "return !!document.querySelector('body > :not(.broken)') && !document.documentElement.hasAttribute('data-broken')")).ok;
      await until("the interface", alive).catch(async (e) => {
        throw new Error(`${e.message}: ${JSON.stringify(await problemsOf(handle))}`);
      });
    }
    await sleep(1500);
    const policy = await good(inside(main, "return (await fetch('/index.html')).headers.get('content-security-policy')"));
    for (const part of ["default-src 'none'", "form-action 'none'", "base-uri 'none'", "frame-ancestors 'none'", "style-src 'self'"]) {
      assert.ok(policy.includes(part), policy);
    }
    assert.ok(!/unsafe-inline|unsafe-eval'(?<!wasm-unsafe-eval')|\*|https:/.test(policy), policy);
    for (const handle of [main, quick]) {
      const problems = await problemsOf(handle);
      if (problems === null) console.log("    (this build does not tell its problems)");
      else assert.deepEqual(problems, []);
    }
    picture("main");
  });

  await check("an order answers", async () => {
    const info = await good(order(main, "app_info"));
    assert.equal(info.platform, "linux");
    assert.equal(info.data_dir, environment.LIBRARY_DATA_DIR);
    const { failed } = await order(main, "format_disk");
    assert.equal(failed.code, "bad_request");
    const wrong = await order(main, "copy_text", { text: 7 });
    assert.equal(wrong.failed.code, "bad_request");
  });

  await check("the quick window only gives its own orders", async () => {
    assert.equal((await good(order(quick, "app_info"))).platform, "linux");
    const settings = await good(order(quick, "get_settings"));
    for (const [name, data] of [["save_settings", { settings }], ["list_ai_tools", {}], ["open_link", { url: away }], ["forget_activity", {}]]) {
      const { ok, failed } = await order(quick, name, data);
      assert.equal(ok, undefined, name);
      assert.equal(failed.code, "bad_request", name);
    }
  });

  await check("no page reaches the plugins or the windows", async () => {
    for (const handle of [main, quick]) {
      for (const [command, data] of [
        ["plugin:clipboard-manager|read_text", {}],
        ["plugin:clipboard-manager|write_text", { text: "x" }],
        ["plugin:dialog|open", { options: {} }],
        ["plugin:dialog|message", { message: "x" }],
        ["plugin:global-shortcut|register", { shortcuts: ["F8"], handler: 1 }],
        ["plugin:autostart|enable", {}],
        ["plugin:window-state|save_window_state", { flags: 1 }],
        ["plugin:opener|open_url", { url: away }],
        ["plugin:event|emit", { event: "changed", payload: "settings" }],
        ["plugin:window|close", { label: "main" }],
        ["plugin:webview|create_webview_window", { options: { label: "x", url: away } }],
        ["plugin:app|version", {}],
        ["plugin:path|resolve_directory", { directory: 1 }],
      ]) {
        const { ok, failed } = await inside(handle, "return await window.__TAURI_INTERNALS__.invoke(args[0], args[1])", command, data);
        assert.ok(failed && ok === undefined, command);
        assert.match(failed.code, /not allowed|not found/, command);
      }
    }
  });

  await check("a page that was broken cannot leave, bring anything or run text", async () => {
    const attempts = `
      const away = args[0];
      const tried = {};
      const note = async (name, f) => { try { tried[name] = await f(); } catch (e) { tried[name] = "no: " + e; } };
      await note("fetch", async () => (await fetch(away + "/fetch")).status);
      await note("eval", () => (0, eval)("1 + 1"));
      await note("open", () => window.open(away + "/open") === null ? "no" : "opened");
      const load = (tag, set) => new Promise((done) => {
        const e = Object.assign(document.createElement(tag), set);
        e.onload = () => done("loaded"); e.onerror = () => done("no");
        document.body.append(e); setTimeout(() => done("no"), 700);
      });
      await note("image", () => load("img", { src: away + "/image" }));
      await note("script", () => load("script", { src: away + "/script" }));
      await note("inline", async () => { await load("script", { textContent: "window.__inline = 1" }); return window.__inline ? "ran" : "no"; });
      // A frame that was not allowed also says that it loaded: what counts is if it was asked for, or can be read.
      await note("frame", async () => { await load("iframe", { src: away + "/frame" }); return "no"; });
      await note("frame of its own", async () => {
        await load("iframe", { src: "index.html" });
        try { return document.querySelector("body > iframe:last-of-type").contentDocument?.title ? "read" : "no"; } catch { return "no"; }
      });
      await note("beacon", () => { navigator.sendBeacon(away + "/beacon"); return "no"; });
      await note("socket", () => new Promise((done) => {
        const s = new WebSocket(away.replace("http", "ws") + "/socket"); s.onopen = () => done("opened"); s.onerror = () => done("no");
      }));
      const form = Object.assign(document.createElement("form"), { method: "post", action: away + "/form" });
      document.body.append(form); form.submit();
      // The interface asks before it opens a link. Here it is not given the occasion: what is tried is the window.
      const link = Object.assign(document.createElement("a"), { href: away + "/link", target: "_blank" });
      const quiet = (e) => e.stopImmediatePropagation();
      addEventListener("click", quiet, true);
      document.body.append(link); link.click();
      removeEventListener("click", quiet, true);
      document.querySelectorAll("body > iframe, body > form, body > img, body > script:not([src='./boot.js']), body > a").forEach((e) => e.remove());
      return tried;`;
    for (const handle of [main, quick]) {
      const tried = await good(inside(handle, attempts, away));
      for (const [name, result] of Object.entries(tried)) assert.match(String(result), /^no/, `${name}: ${result}`);
      await inside(handle, "location.href = args[0] + '/go'", away);
      await sleep(500);
      assert.match((await inside(handle, "return location.href")).ok, /^tauri:\/\/localhost\//);
    }
    assert.deepEqual(heard, []);
    assert.equal((await good(order(main, "app_info"))).platform, "linux", "it goes on working");
  });

  let item;
  await check("the dialogs of the interface can be seen", async () => {
    // In this webview, not only in the browser where the interface is written.
    const [, left, top] = x("getwindowgeometry", visible("main").id).match(/Position: (-?\d+),(-?\d+)/).map(Number);
    const corner = () => colour(left + 30, top + visible("main").height - 30);
    const clear = corner();
    await good(inside(main, `
      const link = Object.assign(document.createElement("a"), { href: args[0] + "/link" });
      document.body.append(link); link.click(); link.remove();`, away));
    const height = () => good(inside(main, "return document.querySelector('dialog[open]')?.getBoundingClientRect().height ?? 0"));
    await until("the question before opening a link", async () => (await height()) > 100);
    await until("everything behind it, darker on the screen", () => corner() !== clear, 1500);
    await sleep(300);
    picture("dialog");
    x("windowactivate", "--sync", visible("main").id);
    x("key", "Escape");
    await until("closed with Escape", async () => (await height()) === 0);
    assert.deepEqual(heard, []);
  });

  await check("the main window hears what changes", async () => {
    const meta = { title: "Weekly summary", type: "prompt" };
    await good(inside(main, `
      window.__heard = [];
      const handler = window.__TAURI_INTERNALS__.transformCallback((e) => window.__heard.push(e.payload));
      await window.__TAURI_INTERNALS__.invoke("plugin:event|listen", { event: "changed", target: { kind: "Any" }, handler });`));
    const save = { library: "personal", path: null, expected: null, draft: { lang: "en", meta, body: "Summarize in five lines what is in {{notes}}." } };
    item = (await good(order(main, "save_item", { save }))).card.item;
    await until("the notice", async () => (await good(inside(main, "return window.__heard"))).length > 0);
  });

  await check("the clipboard, the file dialogs and the trash are the ones of the system", async () => {
    await good(order(main, "copy_text", { text: "ñandú 日本語 {{x}}" }));
    const paste = () => execFileSync("xclip", ["-selection", "clipboard", "-o"], { env: environment, encoding: "utf8", timeout: 5000 });
    assert.equal(paste(), "ñandú 日本語 {{x}}");

    const asked = order(main, "import_preview", { from: "files", library: "personal" });
    const dialog = await until("the dialog", () => {
      try {
        return x("search", "--onlyvisible", "--name", "^Choose files to import$");
      } catch {
        return null;
      }
    });
    assert.equal((await good(order(quick, "app_info"))).platform, "linux", "the rest goes on meanwhile");
    await sleep(400);
    picture("files");
    x("windowactivate", "--sync", dialog.split("\n")[0]);
    x("key", "Escape");
    assert.equal(await good(asked), null, "the person cancelled");

    const draft = { name: "For the trash", description: "", color: "" };
    const { id } = await good(order(main, "create_library", { draft }));
    await good(order(main, "remove_library", { library: id }));
    const thrown = readdirSync(join(environment.XDG_DATA_HOME, "Trash", "files"));
    assert.equal(thrown.length, 1, "it can be brought back");
    assert.ok(!(await good(order(main, "list_libraries"))).some((library) => library.id === id));
  });

  let tray;
  await check("without a place for its icon, the window is not hidden where nobody could bring it back", async () => {
    const settings = await good(order(main, "get_settings"));
    settings.running = { keep_in_background: true, open_at_login: false };
    const { failed } = await order(main, "save_settings", { settings });
    assert.deepEqual([failed.code, failed.field], ["unsupported", "running.keep_in_background"]);
    assert.equal((await good(order(main, "get_settings"))).running.keep_in_background, false);
    // From here on there is one, as in a desktop.
    tray = start("stalonetray", ["--geometry", "3x1-0-0", "--window-strut", "none"], { stdio: "ignore" });
    await until("the place for the icon", async () => !(await order(main, "save_settings", { settings })).failed);
  });

  await check("keys that another program had since the start are told, and they stop nothing else", async () => {
    const keys = async () => (await good(order(main, "list_notices"))).filter((n) => n.what === "quick_keys_do_not_work");
    const settings = await good(order(main, "get_settings"));
    const usual = settings.shortcuts.quick_window;
    assert.deepEqual((await keys()).map((n) => n.values), [[usual]]);
    settings.author_name = "Ana";
    settings.shortcuts.search = "Ctrl+J";
    settings.running = { keep_in_background: true, open_at_login: false };
    settings.onboarded = true;
    await good(order(main, "save_settings", { settings }));
    await inside(main, "location.hash = '#/'");
    await until("the notice", async () => (await good(inside(main, "return document.body.innerText"))).includes("does not open the quick window"));
    await sleep(300);
    picture("keys");
    const taken = { ...settings, shortcuts: { ...settings.shortcuts, quick_window: "Ctrl+Alt+P" } };
    const { failed } = await order(main, "save_settings", { settings: taken });
    assert.deepEqual([failed.code, failed.field], ["already_exists", "shortcuts.quick_window"]);
    assert.equal((await good(order(main, "get_settings"))).shortcuts.quick_window, usual);
    // They are tried again: first in vain, and then the other program has let go of them.
    const again = await order(main, "try_quick_keys");
    assert.deepEqual([again.failed.code, again.failed.field], ["already_exists", "shortcuts.quick_window"]);
    assert.equal((await keys()).length, 1);
    hold("C-A-p");
    other.kill("SIGUSR2");
    await until("the keys", async () => !(await order(main, "try_quick_keys")).failed);
    assert.deepEqual(await keys(), []);
    press("shift", "space");
    await until("the quick window", () => visible("quick"));
    press("shift", "space");
    await until("the quick window closed", () => !visible("quick"));
    settings.shortcuts.quick_window = "Ctrl+Alt+K";
    settings.running.keep_in_background = false;
    await good(order(main, "save_settings", { settings }));
    assert.deepEqual(await keys(), []);
  });

  await check("the shortcut opens and closes the quick window, in the middle of the screen", async () => {
    press();
    const window = await until("the quick window", () => visible("quick"));
    const [, left, top] = x("getwindowgeometry", window.id).match(/Position: (-?\d+),(-?\d+)/).map(Number);
    const [width, height] = x("getdisplaygeometry").split(" ").map(Number);
    assert.ok(Math.abs(left - (width - 680) / 2) < 4 && Math.abs(top - (height - window.height) / 2) < 30, `${left},${top}`);
    await until("the keyboard", () => hasKeyboard("quick"));
    await sleep(500);
    picture("quick");
    press();
    await until("the quick window closed", () => !visible("quick"));
  });

  await check("a shortcut that cannot be is refused and the previous one goes on", async () => {
    const settings = await good(order(main, "get_settings"));
    for (const bad of ["K", "Ctrl+Nonsense", "Ctrl+Alt+Shift"]) {
      const broken = { ...settings, shortcuts: { ...settings.shortcuts, quick_window: bad } };
      const { failed } = await order(main, "save_settings", { settings: broken });
      assert.deepEqual([failed.code, failed.field], ["invalid", "shortcuts.quick_window"], bad);
    }
    assert.equal((await good(order(main, "get_settings"))).shortcuts.quick_window, "Ctrl+Alt+K");
    await sleep(300);
    press();
    await until("the quick window", () => visible("quick"));
  });

  await check("Escape and leaving it hide the quick window", async () => {
    await until("the keyboard", () => hasKeyboard("quick"));
    await sleep(150);
    // If a window hides while WebKitGTK is still working on a key, it loses the next one that comes to that window. The
    // shortcut does that when the computer is very busy, so there is a key here that can be lost.
    x("key", "shift");
    x("key", "Escape");
    await until("closed with Escape", () => !visible("quick"));
    await sleep(300);
    press();
    await until("the quick window", () => visible("quick"));
    await until("the keyboard", () => hasKeyboard("quick"));
    x("windowactivate", visible("main").id);
    await until("closed when leaving it", () => !visible("quick"));
  });

  await check("from the quick window to an item in the main one", async () => {
    await good(order(quick, "show_main", { item }));
    await until("the item", async () => (await good(inside(main, "return location.hash + document.body.innerText"))).match(/item=personal.*Weekly summary/s));
    await sleep(500);
    picture("item");
  });

  // Where something of the page is, to press it as a person does.
  const point = (find) => good(inside(main, `
    const found = ${find};
    const { x, y, width, height } = found?.getBoundingClientRect() ?? {};
    return found && { x: Math.round(x + width / 2), y: Math.round(y + height / 2) };`));
  const click = ({ x: left, y: top }) => x("mousemove", "--window", visible("main").id, String(left), String(top), "click", "1");
  const field = (name) => `document.querySelector('[data-field="${name}"] :is(input, textarea)')`;
  const places = {};
  await check("whoever copies in the quick window and pastes at once, pastes where they were", async () => {
    await inside(main, "location.hash = '#/new'");
    places.kind = await until("the kinds", () => point("document.querySelector('.kind-card')"));
    await inside(main, "location.hash = '#/new?kind=prompt'");
    x("windowactivate", "--sync", visible("main").id);
    click(await until("the editor", () => point(field("body"))));
    await until("the cursor in the text", async () => good(inside(main, `return document.activeElement === ${field("body")}`)));
    press();
    await until("the keyboard", () => hasKeyboard("quick"));
    await sleep(200);
    x("type", "--delay", "40", "weekly summary");
    await until("the text", async () => good(inside(quick, "return document.querySelector('.quick-option')?.innerText.includes('Weekly summary')")));
    x("key", "Return");
    // It says what is left to fill in, and stays almost two seconds to be read.
    await until("copied", async () => good(inside(quick, "return !!document.querySelector('.quick-done')")));
    x("keydown", "ctrl", "sleep", "0.08", "key", "v", "sleep", "0.04", "keyup", "ctrl");
    await until("the text where the person was", async () => (await good(inside(main, `return ${field("body")}.value`))) === "Summarize in five lines what is in {{notes}}.", 1500);
    assert.equal(visible("quick"), undefined);
  });

  await check("a notice is as tall as what it says, and what is under it can be pressed", async () => {
    click(await point(field("title")));
    x("type", "--delay", "20", "Pasted at once");
    click(await point("document.querySelector('.editor-bar .btn-primary')"));
    const notice = () => good(inside(main, `
      const box = document.querySelector(".toast")?.getBoundingClientRect();
      return box && { top: box.top, bottom: box.bottom, height: box.height, window: innerHeight };`));
    const box = await until("the notice", notice);
    assert.ok(box.height < 120 && box.top >= 0 && box.bottom <= box.window, JSON.stringify(box));
    // A blank of the text, in the middle of the window.
    const blank = await until("the text", () => point("document.querySelector('.letter .gap')"));
    const layer = await good(inside(main, "const { left, right } = document.querySelector('.toasts').getBoundingClientRect(); return { left, right }"));
    assert.ok(blank.x > layer.left && blank.x < layer.right, "the notice is over that column");
    click(blank);
    x("type", "--delay", "20", "nine");
    await until("what was written", async () => (await good(inside(main, "return document.querySelector('.letter .gap').innerText"))).includes("nine"), 1500);
    assert.ok(await notice(), "the notice is still there");
    picture("notice");
  });

  await check("in the background it stays ready, and a second start brings it back", async () => {
    const settings = await good(order(main, "get_settings"));
    settings.running = { keep_in_background: true, open_at_login: true };
    await good(order(main, "save_settings", { settings }));
    const autostart = join(environment.HOME, ".config", "autostart", "Larla.desktop");
    const [, command] = readFileSync(autostart, "utf8").match(/^Exec=(.*)$/m);
    assert.equal(command, `${program} --background`);
    await closeMain();
    await until("the window hidden", () => !visible("main"));
    await sleep(500);
    assert.equal(running().length, 1, "it goes on running");
    assert.equal(await start(program, []).ended, 0, "the second one ends");
    await until("the window back", () => visible("main"));
    assert.equal(await start(program, ["--quick"]).ended, 0);
    await until("the quick window, asked from outside", () => visible("quick"));
    assert.equal(await start(program, ["--quick"]).ended, 0);
    await until("and closed the same way", () => !visible("quick"));
    settings.running = { keep_in_background: false, open_at_login: false };
    await good(order(main, "save_settings", { settings }));
    assert.ok(!existsSync(autostart));
  });

  await check("without it, closing the window ends the program in a moment, even if the network hangs", async () => {
    assert.equal(calls, 0, "until here nobody asked for anything from the internet");
    // The answer never comes, and nobody waits for it here.
    const url = "https://github.com/acme/team/blob/main/hello.md";
    await inside(main, "window.__TAURI_INTERNALS__.invoke('order', { name: 'import_from_url', data: args[0] }).catch(() => {});", { url, library: "personal" });
    await until("the call", () => calls > 0);
    x("windowsize", visible("main").id, "1000", "650");
    x("windowmove", visible("main").id, "120", "90");
    await until("its new size", () => visible("main").width === 1000);
    places.window = spot();
    await inside(main, "location.hash = '#/new'");
    places.kind = await until("the kinds", () => point("document.querySelector('.kind-card')"));
    await sleep(300);
    await closeMain();
    await until("the end", () => running().length === 0, 4000);
  });

  // From here on nobody drives it: a webview that is driven forgets everything when it closes.
  delete environment.TAURI_WEBVIEW_AUTOMATION;
  const screen = () => execFileSync("import", ["-window", "root", "-depth", "8", "rgb:-"], { env: environment, maxBuffer: 2 ** 26 });
  const points = (pixels) => Array.from({ length: pixels.length / 3 }, (_, i) => pixels.readUIntBE(3 * i, 3));
  // So all that is known of the page is what can be seen: that there is one, and that it is still, except for a cursor.
  // It gives back what it saw. With `before`, it has to be another thing than that.
  const still = (what, before) => until(what, async () => {
    const one = points(screen());
    // The frame of an empty window has some four hundred colours, and a page with letters and icons, two thousand.
    if (new Set(one).size < 1000) return false;
    const unlike = (other) => one.filter((point, i) => point !== other[i]).length;
    if (before && unlike(before) < 5000) return false;
    await sleep(300);
    return unlike(points(screen())) < 100 && one;
  });
  const drafts = () => {
    const folder = join(environment.XDG_DATA_HOME, "app.larla.desktop", "localstorage");
    return existsSync(folder) ? Buffer.concat(readdirSync(folder).map((file) => readFileSync(join(folder, file)))) : Buffer.alloc(0);
  };
  await check("it comes back where it was, and what was being written is not lost", async () => {
    start(program, []);
    await until("the window where it was", () => spot() === places.window);
    const home = await still("Home");
    x("windowactivate", "--sync", visible("main").id);
    x("key", "ctrl+n");
    const kinds = await still("the kinds", home);
    click(places.kind);
    await still("the editor", kinds);
    x("type", "--delay", "40", "Closed in the middle of a wor");
    x("key", "alt+F4");
    await until("the end", () => running().length === 0, 4000);
    assert.ok(drafts().includes(Buffer.from("Closed in the middle of a wor", "utf16le")), "every letter is in the disk");
    start(program, []);
    await still("Home, with it");
    picture("half-written");
    x("key", "ctrl+alt+m");
    const whole = await until("the whole screen", () => visible("main").width > 1200 && spot());
    await closeMain();
    await until("the end", () => running().length === 0, 4000);
    start(program, []);
    await until("the whole screen, again", () => spot() === whole);
    await still("the page");
    await closeMain();
    await until("the end", () => running().length === 0, 4000);
  });

  await check("started with the computer it stays hidden, unless in the end there is no place for its icon", async () => {
    const file = join(environment.LIBRARY_DATA_DIR, "settings.json");
    const settings = JSON.parse(readFileSync(file, "utf8"));
    writeFileSync(file, JSON.stringify({ ...settings, running: { keep_in_background: true, open_at_login: false } }));
    start(program, ["--background"]);
    await until("the program", () => running().length === 1);
    await sleep(2500);
    assert.equal(visible("main"), undefined);
    for (const id of running()) process.kill(Number(id));
    await until("the end", () => running().length === 0, 4000);
    tray.kill();
    await tray.ended;
    start(program, ["--background"]);
    await sleep(2500);
    assert.equal(visible("main"), undefined, "the desktop may still be starting");
    await until("the window", () => visible("main"));
    await closeMain();
    await until("the end", () => running().length === 0, 4000);
  });

  console.log("\nEverything works.");
} finally {
  if (session) await driver("DELETE", session).catch(() => {});
  for (const child of started) child.kill();
  outside.close();
  internet.close();
  await until("everything closed", () => running().length === 0, 5000).catch((e) => console.error(e.message));
  try {
    rmSync(place, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  } catch {
    // The webview can still be writing its cache. It is a temporary folder.
  }
}
process.exit(0);
