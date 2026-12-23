// Settings and the first steps.

import { BIG, SMALL, WIDE, dark, es, ja } from "../common.mjs";

/** The whole section at once: a window as tall as what it has inside. */
const tall = (height) => ({ width: 1280, height });
const to = (section) => `#/settings/${section}`;
const night = { ...es, look: dark };
const big = { ...es, look: { text_size: 160 } };
const mine = {
  id: "mine", name: "Mi tema de otoño",
  light: { ground: "#f3ece3", surface: "#fffaf3", raised: "#fffdf9", line: "#e4d9c9", text: "#33261a", muted: "#6f5f4e", accent: "#b2541a", on_accent: "#ffffff", good: "#2c6e49", warn: "#8a5a00", bad: "#b3261e" },
  dark: { ground: "#1b1510", surface: "#241c15", raised: "#2d241b", line: "#40342a", text: "#f3e9dd", muted: "#b9a893", accent: "#e8935a", on_accent: "#1b1510", good: "#7cc79a", warn: "#e2b25c", bad: "#f2857c" },
};
const withMine = { ...es, look: { theme: "mine", custom_themes: [mine] } };
const search = (text) => async (page) => page.locator(".settings-search input").fill(text);
const button = (name, at = 0) => async (page) => page.getByRole("button", { name }).nth(at).click();
const press = (id) => async (page) => page.locator(`[data-setting=${id}] .shortcut-keys`).click();
/** Asks for other keys for the quick window, and the system says no. */
const keys = (pressed) => async (page) => {
  await press("quick_window")(page);
  await page.keyboard.press(pressed);
  await page.locator(".shortcut-bad").waitFor();
};
const savePassword = async (page) => {
  await page.locator("[data-setting=backup_save] button").click();
  await page.locator(".dialog").waitFor();
};
const restore = async (page) => {
  await page.locator("[data-setting=backup_restore] button").click();
  await page.locator(".dialog").waitFor();
};
const step = (n) => async (page) => {
  for (let i = 1; i < n; i += 1) await page.locator(".welcome-next .btn-primary").click();
  if (n === 2) await page.locator(".welcome-letter .gap").first().waitFor();
};

const pt = { language: "pt-BR" };
/** Saves a copy, or brings one back, and waits for what came of it. `open`: with the list of what was left out. */
const saved = (open) => async (page) => {
  await savePassword(page);
  await page.locator(".password-suggest").click();
  await page.locator(".dialog .btn-primary").click();
  await page.locator(".backup-done").waitFor();
  if (open) await page.locator(".dialog .fold summary").click();
};
const restored = (open) => async (page) => {
  await restore(page);
  await page.locator(".dialog input").fill("demo");
  await page.locator(".dialog .btn-primary").click();
  await page.locator(".backup-done").waitFor();
  if (open) await page.locator(".dialog .fold summary").click();
};
const notices = (page) => page.locator(".happened-line").first().waitFor();
const problems = (page) => page.locator(".fold", { has: page.locator(".ignored") }).locator("summary").click();
/** A text that somebody is writing, as the editor keeps it. */
const draft = async (page) => {
  await page.evaluate(() => localStorage.setItem("draft new prompt", "{}"));
  await button("Olvidar…")(page);
};
const leave = async (page) => {
  await page.getByRole("button", { name: "Cerrar sesión" }).click();
  await page.locator(".account-left").waitFor();
};

const sections = [["look", 1900], ["layout", 1700], ["general", 800], ["shortcuts", 800], ["privacy", 1000], ["backup", 800], ["about", 900]];

export default [
  ...sections.flatMap(([section, height]) => [
    [`settings-${section}-light`, to(section), tall(height), es],
    [`settings-${section}-dark`, to(section), tall(height), night],
    [`settings-${section}-ja`, to(section), tall(height), ja],
    [`settings-${section}-small`, to(section), SMALL, es],
  ]),
  ["settings-look-picture", to("look"), tall(2100), { ...es, look: { background: { kind: "picture", see_through: 35, blur: 8 } } }],
  ["settings-look-waves-dark", to("look"), tall(2000), { ...es, look: { mode: "dark", background: { kind: "built_in", name: "waves", see_through: 30 } } }],
  ["settings-look-mine", to("look"), tall(1900), { ...withMine, look: { ...withMine.look, accent: "#f7e463" } }],
  ["settings-look-160", to("look"), BIG, big],
  ["settings-look-160-small", to("look"), SMALL, big],
  ["settings-shortcuts-160-small", to("shortcuts"), SMALL, big],
  ["settings-privacy-160-small", to("privacy"), SMALL, big],
  ["settings-layout-160-small", to("layout"), SMALL, big],
  ["settings-editor", to("look"), tall(1300), withMine, button("Cambiar sus colores")],
  ["settings-editor-dark", to("look"), tall(1500), { ...withMine, look: { ...withMine.look, mode: "dark" } }, async (page) => {
    await button("Cambiar sus colores")(page);
    await page.locator(".more-colors summary").click();
  }],
  ["settings-editor-small", to("look"), SMALL, withMine, button("Cambiar sus colores")],
  ["settings-search", to("look"), BIG, es, search("fondo")],
  ["settings-search-nothing", to("look"), BIG, es, search("zzzz")],
  ["settings-search-160-small", to("look"), SMALL, big, search("teclado")],
  ["settings-import-failed", to("look"), BIG, es, button("Traer uno de un archivo"), "fail=import_theme:invalid"],
  ["settings-picture-failed", to("look"), tall(1700), es, button("Elegir una imagen"), "fail=pick_background:too_big"],
  ["settings-keys-listening", to("shortcuts"), BIG, es, press("search")],
  ["settings-keys-refused", to("shortcuts"), BIG, night, async (page) => {
    await press("search")(page);
    await page.keyboard.press("Control+n");
  }],
  ["settings-keys-taken", to("shortcuts"), BIG, es, async (page) => {
    await press("quick_window")(page);
    await page.keyboard.press("Control+Alt+p");
    await page.locator(".shortcut-bad").waitFor();
  }],
  ["settings-keys-of-all-es", to("shortcuts"), BIG, es, keys("Control+Shift+s")],
  ["settings-keys-of-all-ja-small", to("shortcuts"), SMALL, { ...ja, look: dark }, keys("Control+Shift+s")],
  ["settings-privacy-offline", to("privacy"), tall(1000), { ...es, privacy: { offline: true } }],
  ["settings-privacy-forget", to("privacy"), BIG, es, button("Olvidar…")],
  ["settings-backup-password", to("backup"), BIG, es, savePassword],
  ["settings-backup-wrong", to("backup"), BIG, night, async (page) => {
    await savePassword(page);
    await page.locator(".dialog input").first().fill("1234567");
    await page.locator(".dialog .btn-primary").click();
  }],
  ["settings-backup-suggested", to("backup"), SMALL, es, async (page) => {
    await savePassword(page);
    await page.locator(".password-suggest").click();
  }],
  ["settings-backup-saved", to("backup"), BIG, es, async (page) => {
    await savePassword(page);
    await page.locator(".password-suggest").click();
    await page.locator(".dialog .btn-primary").click();
    await page.locator(".backup-done").waitFor();
  }],
  ["settings-backup-restore-wrong", to("backup"), BIG, es, async (page) => {
    await restore(page);
    await page.locator(".dialog input").fill("otra");
    await page.locator(".dialog .btn-primary").click();
    await page.locator(".has-error").waitFor();
  }],
  ["settings-backup-restored", to("backup"), BIG, ja, async (page) => {
    await restore(page);
    await page.locator(".dialog input").fill("demo");
    await page.locator(".dialog .btn-primary").click();
    await page.locator(".backup-done").waitFor();
  }],
  ["settings-about-update", to("about"), tall(1000), es, async (page) => {
    await button("Buscar una versión nueva")(page);
    await page.locator(".update").waitFor();
  }, "update=2.0.0"],
  ["settings-about-update-by-hand", to("about"), SMALL, ja, async (page) => {
    await button("新しいバージョンを確認")(page);
    await page.locator(".update").waitFor();
    await page.locator(".update-do").scrollIntoViewIfNeeded();
  }, "update=2.0.0&platform=linux"],
  ["settings-about-failed", to("about"), BIG, night, async (page) => {
    await button("Buscar una versión nueva")(page);
    await page.locator(".group-notice").waitFor();
  }, "fail=check_update:no_connection"],
  ["settings-about-no-updates", to("about"), BIG, es, null, "update=never"],
  ["settings-about-technical", to("about"), tall(1000), es, (page) => page.locator(".technical summary").click()],
  ...[1, 2, 3].flatMap((n) => [
    [`settings-welcome-${n}-light`, "#/welcome", BIG, { ...es, onboarded: false }, step(n)],
    [`settings-welcome-${n}-dark`, "#/welcome", BIG, { ...night, onboarded: false }, step(n)],
    [`settings-welcome-${n}-ja`, "#/welcome", BIG, { ...ja, onboarded: false }, step(n)],
    [`settings-welcome-${n}-small`, "#/welcome", SMALL, { ...es, onboarded: false }, step(n)],
    [`settings-welcome-${n}-160`, "#/welcome", SMALL, { ...big, onboarded: false }, step(n)],
  ]),
  ["settings-welcome-picture", "#/welcome", BIG, { language: "en", onboarded: false, look: { background: { kind: "built_in", name: "hills", see_through: 45 } } }],
  // What happened while nobody looked.
  ["settings-notice-one", "#/", BIG, es, notices, "notices=settings"],
  ["settings-notice-broken", "#/", BIG, es, notices, "notices=broken"],
  ["settings-notice-broken-ja-small", "#/", SMALL, { ...ja, look: { mode: "dark" } }, notices, "notices=broken"],
  ["settings-notices-all", "#/", { width: 1280, height: 1250 }, es, notices, "notices=all&libraries=broken"],
  ["settings-notices-all-dark", "#/", { width: 1280, height: 1250 }, { ...night, privacy: { offline: true } }, notices, "notices=all&libraries=broken"],
  ["settings-notices-ja", "#/", { width: 1280, height: 1250 }, ja, notices, "notices=all&libraries=broken"],
  ["settings-notices-pt", "#/", { width: 1280, height: 1250 }, pt, notices, "notices=all&libraries=broken"],
  ["settings-notices-small", "#/", SMALL, es, notices, "notices=beside,session"],
  ["settings-notices-wide", "#/", WIDE, es, notices, "notices=beside,session,repaired"],
  // The page that others see, what was damaged and the keys: each one with its way out.
  ["settings-notices-page", "#/", BIG, es, notices, "notices=page,about,repaired"],
  ["settings-notices-page-ja", "#/", SMALL, { ...ja, look: { mode: "dark" } }, notices, "notices=page,about,repaired"],
  ["settings-notices-keys", "#/", BIG, es, notices, "system=keys"],
  ["settings-notices-keys-small", "#/", SMALL, { ...pt, look: { text_size: 160 } }, notices, "system=keys"],
  ["settings-notices-160-small", "#/", SMALL, big, notices, "notices=beside,session"],
  ["settings-notices-elsewhere", "#/collections", BIG, es, (page) => page.locator(".side-news").waitFor(), "notices=beside,session"],
  ["settings-notices-no-panel", "#/collections", SMALL, big, (page) => page.locator(".with-news").waitFor(), "notices=beside,session"],
  ["settings-collections-failed", "#/", BIG, es, (page) => page.getByText("No se han podido leer").waitFor(), "fail=list_collections"],
  ["settings-new-library", "#/libraries?new=1", BIG, es, (page) => page.locator(".dialog").waitFor()],
  // The files of the folder of a library that cannot be used.
  ["settings-library-problems", "#/library/personal", BIG, es, null, "folder=problems"],
  ["settings-library-problems-open", "#/library/personal", BIG, night, problems, "folder=problems"],
  ["settings-library-problems-ja", "#/library/personal", SMALL, ja, problems, "folder=problems"],
  // Backups: what came of them.
  ["settings-backup-saved-left", to("backup"), BIG, es, saved(false), "backup=left"],
  ["settings-backup-saved-left-open", to("backup"), BIG, night, saved(true), "backup=left"],
  ["settings-backup-saved-left-small", to("backup"), SMALL, es, saved(true), "backup=left"],
  ["settings-backup-saved-left-ja", to("backup"), BIG, ja, saved(true), "backup=left"],
  ["settings-backup-restored-well", to("backup"), BIG, es, restored(false)],
  ["settings-backup-restored-beside", to("backup"), BIG, es, restored(false), "backup=beside"],
  ["settings-backup-restored-left", to("backup"), BIG, es, restored(true), "backup=beside,left"],
  ["settings-backup-restored-left-dark", to("backup"), BIG, night, restored(false), "backup=beside,left"],
  ["settings-backup-restored-left-pt", to("backup"), BIG, pt, restored(true), "backup=beside,left"],
  ["settings-backup-restored-nothing", to("backup"), BIG, es, restored(false), "backup=nothing"],
  // The account, before and after leaving it.
  ["settings-account-none", "#/account", tall(1000), es, null, "account=none"],
  ["settings-account-left", "#/account", tall(1000), es, leave],
  ["settings-account-left-dark", "#/account", tall(1000), night, leave, "account=key"],
  ["settings-account-left-small", "#/account", SMALL, es, leave],
  ["settings-account-offline", "#/account", tall(1000), { ...es, privacy: { offline: true } }, null, "account=none"],
  // What the system refuses, and forgetting.
  ["settings-keys-idle-general", to("general"), BIG, es, null, "system=keys"],
  ["settings-keys-idle-general-ja", to("general"), SMALL, ja, null, "system=keys"],
  ["settings-keys-idle", to("shortcuts"), BIG, es, null, "system=keys"],
  ["settings-keys-again-ja", to("shortcuts"), SMALL, { ...ja, look: dark }, button("もう一度試す"), "system=keys"],
  ["settings-keys-no-good", to("shortcuts"), BIG, night, keys("Control+Alt+0")],
  ["settings-offline-not-kept", to("privacy"), BIG, es, async (page) => {
    await page.locator("[data-setting=offline] label").click();
    await page.locator(".toast").waitFor();
  }, "system=disk"],
  ["settings-privacy-forget-draft", to("privacy"), BIG, es, draft],
  ["settings-privacy-places", to("privacy"), tall(1000), es, null, "team=elsewhere&libraries=online,many"],
  ["settings-about-offline", to("about"), BIG, { ...es, privacy: { offline: true } }],
];
