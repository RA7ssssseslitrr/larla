// Settings and the first steps, as a person would use them: with the mouse and with the keyboard.

import assert from "node:assert/strict";
import { LETTER, item } from "../common.mjs";

const es = { language: "es" };
const to = (section) => `#/settings/${section}`;
const root = (page, name) => page.evaluate((n) => document.documentElement.getAttribute(n), name);
const colour = (page, name) => page.evaluate((n) => getComputedStyle(document.documentElement).getPropertyValue(n).trim(), name);
const until = (page, name, value) => page.waitForFunction(([n, v]) => document.documentElement.getAttribute(n) === v, [name, value]);
const focused = (page) => page.evaluate(() => {
  const active = document.activeElement;
  return (active?.getAttribute("aria-label") || active?.textContent || "").trim();
});
const button = (page, name) => page.getByRole("button", { name, exact: true });
const option = (page, id) => page.locator(`[data-setting="${id}"]`);
const toast = (page, text) => page.locator(".toast", { hasText: text });
const undo = (page, text) => toast(page, text).getByRole("button", { name: "Deshacer" }).click();

export default {
  async "a setting is found by another of its names, with the keyboard"({ open }) {
    const { page, said } = await open({ hash: to("look"), settings: es });
    const search = page.locator(".settings-search input");
    await search.focus();
    await page.keyboard.type("segundo plano");
    await page.locator(".settings-found button").first().waitFor();
    assert.match(await page.locator(".settings-found").innerText(), /Seguir listo al cerrar la ventana/);
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => location.hash.includes("settings/general"));
    // It is there, it has the keyboard, and the search is empty for the next one.
    await page.waitForFunction(() => document.activeElement?.closest("[data-setting=keep_in_background]"));
    assert.equal(await search.inputValue(), "");
    await page.keyboard.press("Space");
    assert.equal(await option(page, "keep_in_background").locator("input").isChecked(), true);
    // Accents do not matter, and the arrows go from one to another.
    await search.fill("tamano");
    await page.locator(".settings-found button", { hasText: "Tamaño del texto" }).waitFor();
    await search.fill("teclado");
    await search.press("ArrowDown");
    await page.keyboard.press("ArrowDown");
    assert.match(await focused(page), /Buscar en todo el programa/);
    await search.fill("zzzz");
    await page.locator(".settings-nothing").waitFor();
    return { page, said };
  },

  async "every option of the search exists in its section"({ open }) {
    const { page, said } = await open({ hash: to("look"), settings: es });
    const ids = {
      look: ["mode", "theme", "own_theme", "accent", "background", "font", "text_size", "density", "corners", "motion", "look_reset"],
      layout: ["sidebar", "home", "view", "kinds", "other_languages"],
      general: ["language", "author_name", "keep_in_background", "open_at_login"],
      shortcuts: ["quick_window", "search", "new_item", "copy"],
      privacy: ["offline", "sync", "check_updates", "remember", "forget", "leaves", "folder"],
      backup: ["backup_save", "backup_restore"],
      about: ["version", "help", "license", "see_welcome", "technical"],
    };
    for (const [section, all] of Object.entries(ids)) {
      await page.evaluate((hash) => { location.hash = hash; }, to(section));
      for (const id of all) await option(page, id).first().waitFor({ state: "attached" });
    }
    return { page, said };
  },

  async "the look changes at once and goes back"({ open }) {
    const { page, said } = await open({ hash: to("look"), settings: es });
    const before = await colour(page, "--accent");
    await option(page, "accent").getByRole("button", { name: "Morado" }).click();
    await page.waitForFunction(() => getComputedStyle(document.documentElement).getPropertyValue("--accent").trim() === "#a251d4");
    await option(page, "density").getByRole("radio", { name: "Mucho" }).check();
    await until(page, "data-density", "roomy");
    await option(page, "corners").getByRole("radio", { name: "Redondas" }).check();
    await until(page, "data-corners", "round");
    await option(page, "motion").locator("label").click();
    await until(page, "data-motion", "less");
    // A colour that would not be readable is corrected, and it says so.
    await page.locator(".accent-other input").evaluate((input) => {
      input.value = "#ffee88";
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await page.locator(".accent-note", { hasText: "un poco más oscuro" }).waitFor();
    assert.notEqual(await colour(page, "--accent"), "#ffee88");
    await button(page, "Volver a como estaba").click();
    await until(page, "data-density", "normal");
    assert.equal(await colour(page, "--accent"), before);
    await undo(page, "Vuelve a verse como antes");
    await until(page, "data-density", "roomy");
    await button(page, "Restablecer").click();
    await until(page, "data-corners", "soft");
    assert.equal(await button(page, "Restablecer").isDisabled(), true);
    return { page, said };
  },

  async "the size of the text is tried before it is worn"({ open }) {
    const { page, said } = await open({ hash: to("look"), settings: es });
    const size = () => page.evaluate(() => getComputedStyle(document.documentElement).fontSize);
    await option(page, "text_size").locator("input").focus();
    assert.equal(await size(), "16px");
    for (let i = 0; i < 4; i += 1) await page.keyboard.press("ArrowRight");
    await page.waitForFunction(() => getComputedStyle(document.documentElement).fontSize === "19.2px");
    return { page, said };
  },

  async "a background of the program, and a picture of one's own"({ open }) {
    const { page, said } = await open({ hash: to("look"), settings: es });
    const background = option(page, "background");
    assert.equal(await background.locator(".stage").count(), 0);
    await background.getByRole("button", { name: "Colinas" }).click();
    await until(page, "data-background", "hills");
    await background.locator(".stage").waitFor();
    await background.getByRole("button", { name: "Elegir una imagen" }).click();
    await until(page, "data-background", "picture");
    await background.getByRole("button", { name: "Tu imagen" }).waitFor();
    const blur = background.getByRole("slider", { name: "Desenfoque" });
    await blur.focus();
    for (let i = 0; i < 4; i += 1) await page.keyboard.press("ArrowRight");
    await page.waitForFunction(() => parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--picture-blur")) > 0);
    await background.getByRole("button", { name: "Ninguno" }).click();
    await until(page, "data-background", "none");
    // The picture is still there, for whoever comes back to it.
    await background.getByRole("button", { name: "Tu imagen" }).click();
    await until(page, "data-background", "picture");
    return { page, said };
  },

  async "a picture that is not one says so and changes nothing"({ open }) {
    const { page, said } = await open({ hash: to("look"), settings: es, extra: "fail=pick_background:invalid" });
    await button(page, "Elegir una imagen").click();
    await page.locator("[data-setting=background] .notice", { hasText: "no se puede abrir como imagen" }).waitFor();
    assert.equal(await root(page, "data-background"), "none");
    return { page, said };
  },

  async "a theme of one's own: made, painted, named, deleted and brought back"({ open }) {
    const { page, said } = await open({ hash: to("look"), settings: es });
    await button(page, "Crear el mío a partir de este").click();
    const name = page.getByLabel("Nombre", { exact: true });
    await name.waitFor();
    assert.equal(await name.inputValue(), "Tu propio tema");
    await name.fill("");
    await page.getByText("Ponle un nombre.").waitFor();
    await name.fill("Mi otoño");
    const row = page.locator(".color-row", { hasText: "Botones y enlaces" });
    await row.locator(".color-code").fill("b2541a");
    await row.locator(".color-code").press("Enter");
    await page.waitForFunction(() => getComputedStyle(document.documentElement).getPropertyValue("--accent").trim() === "#b2541a");
    const text = page.locator(".color-row", { hasText: "Texto" }).first();
    assert.match(await text.innerText(), /Se lee muy bien/);
    await text.locator(".color-code").fill("#e8e8e8");
    await text.locator(".color-code").press("Enter");
    await text.getByText(/Cuesta leerlo/).waitFor();
    await text.locator(".color-code").fill("rojo");
    await text.locator(".color-code").press("Enter");
    await page.waitForFunction(() => document.querySelector(".color-code[aria-invalid=true]"));
    // Done, and the keyboard is where it was.
    await button(page, "Listo").click();
    await page.waitForFunction(() => document.activeElement?.classList.contains("edit-theme"));
    await page.locator(".theme-card[aria-pressed=true]", { hasText: "Mi otoño" }).waitFor();
    await button(page, "Más opciones para este tema").click();
    await page.getByRole("menuitem", { name: "Borrar este tema" }).click();
    await page.locator(".theme-card", { hasText: "Mi otoño" }).waitFor({ state: "detached" });
    await undo(page, "«Mi otoño» borrado");
    await page.locator(".theme-card[aria-pressed=true]", { hasText: "Mi otoño" }).waitFor();
    // As a file, and one from a file.
    await button(page, "Más opciones para este tema").click();
    await page.getByRole("menuitem", { name: "Guardar en un archivo" }).click();
    await toast(page, "Guardado en").waitFor();
    const before = await page.locator("[data-setting=theme] .theme-grid .theme-card").count();
    await button(page, "Traer uno de un archivo").click();
    await page.waitForFunction((n) => document.querySelectorAll("[data-setting=theme] .theme-grid .theme-card").length === n + 1, before);
    return { page, said };
  },

  async "the home and the side panel: hide, show and put in order"({ open }) {
    const { page, said } = await open({ hash: to("layout"), settings: es });
    const side = page.locator(".sidebar");
    await side.getByText("Colecciones").first().waitFor();
    const panel = option(page, "sidebar");
    await panel.locator(".sortable-row", { hasText: "Colecciones" }).locator("label").click();
    await side.getByText("Colecciones").first().waitFor({ state: "detached" });
    // With the keyboard: the second goes up, and the panel follows.
    await panel.getByRole("button", { name: "Subir Favoritos" }).focus();
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => document.querySelector(".sidebar .side-link")?.textContent.includes("Favoritos"));
    // The home is seen in the drawing, and later in the home itself.
    const home = option(page, "home");
    assert.equal(await home.locator(".home-sample .drawn-question").count(), 1);
    await home.locator(".block-first label").click();
    await home.locator(".home-sample .drawn-title").waitFor();
    await home.locator(".sortable-row", { hasText: "Consejos" }).locator("label").click();
    await home.locator(".home-sample", { hasText: "Consejos" }).waitFor({ state: "detached" });
    await page.locator(".sidebar .side-link", { hasText: "Inicio" }).click();
    await page.locator(".home-title").waitFor();
    assert.equal(await page.locator(".question").count(), 0);
    await page.goBack();
    await button(page, "Volver a lo habitual").click();
    await side.getByText("Colecciones").first().waitFor();
    await undo(page, "Todo está en su sitio de siempre");
    await side.getByText("Colecciones").first().waitFor({ state: "detached" });
    return { page, said };
  },

  async "how lists look and what is in them"({ open }) {
    const { page, said } = await open({ hash: to("layout"), settings: es });
    await option(page, "view").getByRole("button", { name: "Tabla" }).click();
    const kinds = option(page, "kinds").locator("input");
    const many = await kinds.count();
    for (let i = 1; i < many; i += 1) await kinds.nth(i).click();
    // The last one cannot be hidden.
    assert.equal(await kinds.first().isDisabled(), true);
    await kinds.nth(1).click();
    assert.equal(await kinds.first().isDisabled(), false);
    await page.evaluate(() => { location.hash = "#/browse"; });
    await page.locator("table.table tbody tr").first().waitFor();
    return { page, said };
  },

  async "the language changes and the keyboard stays there"({ open }) {
    const { page, said } = await open({ hash: to("general"), settings: es });
    const language = option(page, "language").locator("select");
    await language.focus();
    await language.selectOption({ label: "日本語" });
    await page.waitForFunction(() => document.documentElement.lang === "ja");
    await page.waitForFunction(() => document.activeElement?.closest("[data-setting=language]"));
    // The name of the account is offered, and it goes away once there is one.
    const known = option(page, "author_name").getByRole("button");
    await known.click();
    await page.waitForFunction(() => document.activeElement?.value === "Ana Ruiz");
    assert.equal(await known.count(), 0);
    await option(page, "author_name").locator("input").fill("海");
    await page.waitForTimeout(400);
    await page.evaluate(() => { location.hash = "#/settings/privacy"; });
    await option(page, "offline").waitFor();
    await page.goBack();
    assert.equal(await option(page, "author_name").locator("input").inputValue(), "海");
    return { page, said };
  },

  async "a shortcut is recorded by pressing it, only with the keyboard"({ open }) {
    const { page, said } = await open({ hash: to("shortcuts"), settings: es });
    const row = option(page, "search");
    const keys = row.locator(".shortcut-keys");
    await keys.focus();
    await page.keyboard.press("Enter");
    await row.getByText("Pulsa las teclas…").waitFor();
    await page.keyboard.press("k");
    await row.getByText(/Esas teclas son para escribir/).waitFor();
    await page.keyboard.press("Control+n");
    await row.getByText("Ya usas esas teclas para: Escribir algo nuevo").waitFor();
    assert.equal(new URL(page.url()).hash, "#/settings/shortcuts", "what is pressed while recording is not done");
    await page.keyboard.press("Control+c");
    await row.getByText(/El ordenador ya usa esas teclas/).waitFor();
    await page.keyboard.press("Control+j");
    await row.locator("kbd", { hasText: "J" }).waitFor();
    assert.equal(await page.locator(".palette").count(), 0);
    // And from now on it works.
    await page.keyboard.press("Control+k");
    await page.waitForTimeout(100);
    assert.equal(await page.locator(".palette").count(), 0);
    await page.keyboard.press("Control+j");
    await page.locator(".palette input").waitFor();
    await page.keyboard.press("Escape");
    // Esc leaves it as it was, and Tab does not trap anybody.
    await keys.focus();
    await page.keyboard.press("Space");
    await row.locator(".listening").waitFor();
    await page.keyboard.press("Escape");
    await row.locator("kbd", { hasText: "J" }).waitFor();
    await page.keyboard.press("Enter");
    await row.locator(".listening").waitFor();
    await page.keyboard.press("Tab");
    await row.locator(".listening").waitFor({ state: "detached" });
    return { page, said };
  },

  async "a shortcut that another program has stays as it was and says why"({ open }) {
    const { page, said } = await open({ hash: to("shortcuts"), settings: es });
    const row = option(page, "quick_window");
    await row.locator(".shortcut-keys").click();
    await page.keyboard.press("Control+Alt+p");
    await row.getByText(/Otro programa ya usa Ctrl \+ Alt \+ P/).waitFor();
    assert.deepEqual(await row.locator("kbd").allInnerTexts(), ["Ctrl", "Mayús", "Espacio"]);
    await row.getByRole("button", { name: /^Quitar el atajo/ }).click();
    await row.getByText("Ninguno").waitFor();
    await button(page, "Volver a los de siempre").click();
    await row.locator("kbd").first().waitFor();
    await undo(page, "Han vuelto los atajos de siempre");
    await row.getByText("Ninguno").waitFor();
    return { page, said };
  },

  async "privacy says what leaves, and working offline cuts it all"({ open }) {
    const { page, said } = await open({ hash: to("privacy"), settings: es });
    const leaves = option(page, "leaves");
    assert.match(await leaves.innerText(), /GitHub/);
    assert.match(await leaves.innerText(), /Una vez al día/);
    await option(page, "check_updates").locator("label").click();
    await leaves.getByText(/Una vez al día/).waitFor({ state: "detached" });
    await option(page, "offline").locator("label").click();
    await leaves.getByText(/Ahora mismo no sale nada/).waitFor();
    assert.equal(await option(page, "sync").locator("select").isDisabled(), true);
    await page.locator(".sidebar-foot", { hasText: "Sin conexión, a propósito" }).waitFor();
    await option(page, "offline").locator("label").click();
    await option(page, "sync").locator("select").selectOption({ label: "Solo cuando yo lo pida" });
    // Forgetting cannot be undone: it asks before.
    await button(page, "Olvidar…").focus();
    await page.keyboard.press("Enter");
    await page.getByRole("dialog").getByText(/no se puede recuperar/).waitFor();
    await page.keyboard.press("Escape");
    await page.getByRole("dialog").waitFor({ state: "detached" });
    await page.waitForFunction(() => document.activeElement?.textContent.includes("Olvidar…"));
    await button(page, "Olvidar…").click();
    await page.getByRole("dialog").getByRole("button", { name: "Olvidar", exact: true }).click();
    await toast(page, "Olvidado").waitFor();
    await page.locator(".sidebar .side-link", { hasText: "Inicio" }).click();
    await page.locator(".home").waitFor();
    assert.equal(await page.getByText("Lo último que usaste").count(), 0);
    return { page, said };
  },

  async "a backup with a password, only with the keyboard"({ open }) {
    const { page, said } = await open({ hash: to("backup"), settings: es });
    await option(page, "backup_save").getByRole("button").focus();
    await page.keyboard.press("Enter");
    const dialog = page.getByRole("dialog");
    await dialog.waitFor();
    await page.keyboard.type("corta");
    await page.keyboard.press("Enter");
    await page.keyboard.press("Enter");
    await dialog.getByText("Faltan 5 caracteres más.").waitFor();
    // It went back to the field that is wrong, with what was typed still there.
    await page.keyboard.press("End");
    await page.keyboard.type(" pero buena");
    await page.keyboard.press("Enter");
    await page.keyboard.type("otra");
    await page.keyboard.press("Enter");
    await dialog.getByText("Las dos no son iguales.").waitFor();
    await page.keyboard.press("Control+a");
    await page.keyboard.type("corta pero buena");
    await page.keyboard.press("Enter");
    await dialog.getByText("Copia guardada").waitFor();
    await page.waitForFunction(() => document.activeElement?.classList.contains("backup-done"));
    await page.keyboard.press("Enter");
    await dialog.waitFor({ state: "detached" });
    await option(page, "backup_save").getByText(/La última desde aquí: ahora mismo/).waitFor();
    return { page, said };
  },

  async "the suggested password can be read, and closing the file window loses nothing"({ open }) {
    const { page, said } = await open({ hash: to("backup"), settings: es, extra: "cancel=1" });
    await option(page, "backup_save").getByRole("button").click();
    const dialog = page.getByRole("dialog");
    await dialog.getByRole("button", { name: "Propónme una buena" }).click();
    const fields = dialog.locator("input");
    const password = await fields.first().inputValue();
    assert.match(password, /^([a-z]{4}-){4}[a-z]{4}$/);
    assert.equal(await fields.nth(1).inputValue(), password);
    assert.equal(await fields.first().getAttribute("type"), "text");
    await dialog.getByRole("button", { name: "Elegir dónde…" }).click();
    await page.waitForTimeout(300);
    assert.equal(await fields.first().inputValue(), password);
    await dialog.getByRole("button", { name: "Ocultar la contraseña" }).first().click();
    assert.equal(await fields.first().getAttribute("type"), "password");
    return { page, said };
  },

  async "a backup comes back; a wrong password keeps what was typed"({ open }) {
    const { page, said } = await open({ hash: to("backup"), settings: es });
    await button(page, "Recuperar…").click();
    const dialog = page.getByRole("dialog");
    await dialog.waitFor();
    await page.keyboard.press("Enter");
    await dialog.getByText("Escribe una contraseña.").waitFor();
    await page.keyboard.type("demu");
    await page.keyboard.press("Enter");
    await dialog.getByText("La contraseña no es correcta.").waitFor();
    assert.equal(await dialog.locator("input").inputValue(), "demu");
    await page.keyboard.press("Backspace");
    await page.keyboard.type("o");
    await page.keyboard.press("Enter");
    await dialog.getByText("Copia recuperada").waitFor();
    await page.waitForFunction(() => document.activeElement?.classList.contains("backup-done"));
    await page.keyboard.press("Enter");
    await dialog.waitFor({ state: "detached" });
    return { page, said };
  },

  async "a new version is said once, quietly, and installed from About"({ open }) {
    const { page, said } = await open({ settings: es, extra: "update=2.0.0" });
    const line = page.locator(".sidebar-foot .side-link", { hasText: "Versión nueva" });
    assert.equal(await line.count(), 0, "first, what the person came for");
    await line.waitFor({ timeout: 9000 });
    await line.click();
    await page.getByText("Qué trae la versión 2.0.0").waitFor();
    // What it says is only text.
    assert.match(await page.locator(".update-notes").innerText(), /<b>/);
    assert.equal(await page.locator(".update-notes b").count(), 0);
    await button(page, "Instalarla ahora").waitFor();
    return { page, said };
  },

  async "where the program cannot install it, a new version leads to the downloads"({ open }) {
    const { page, said } = await open({ hash: to("about"), settings: es, extra: "update=2.0.0&platform=linux" });
    await button(page, "Buscar una versión nueva").click();
    await page.locator(".update h3", { hasText: /^Versión 2\.0\.0$/ }).waitFor();
    assert.equal(await button(page, "Instalarla ahora").count(), 0);
    await button(page, "Ir a descargarla").click();
    await page.waitForFunction(() => globalThis.demoLink?.endsWith("/releases/latest"));
    return { page, said };
  },

  async "a question that fails by itself bothers nobody, and one asked by hand says it"({ open }) {
    const { page, said } = await open({ hash: to("about"), settings: es, extra: "fail=check_update:no_connection" });
    await page.waitForTimeout(6000);
    assert.equal(await page.locator(".toast, .group-notice").count(), 0);
    await button(page, "Buscar una versión nueva").click();
    await page.locator(".group-notice", { hasText: "No hay conexión a internet" }).waitFor();
    return { page, said };
  },

  async "a copy that does not update itself does not talk of it"({ open }) {
    const { page, said } = await open({ hash: to("about"), settings: es, extra: "update=never" });
    await option(page, "version").waitFor();
    assert.equal(await button(page, "Buscar una versión nueva").count(), 0);
    await page.evaluate(() => { location.hash = "#/settings/privacy"; });
    await option(page, "offline").waitFor();
    assert.equal(await option(page, "check_updates").count(), 0);
    await page.locator(".settings-search input").fill("versiones nuevas");
    await page.waitForTimeout(100);
    assert.equal(await page.locator(".settings-found button", { hasText: "Avisarme" }).count(), 0);
    return { page, said };
  },

  async "what is copied to ask for help does not have the folder"({ open }) {
    const { page, said } = await open({ hash: to("about"), settings: es });
    await page.locator("[data-setting=technical] summary").click();
    await button(page, "Copiar para pedir ayuda").click();
    await toast(page, "Copiado").waitFor();
    const copied = await page.evaluate(() => globalThis.demoCopied);
    assert.match(copied, /system: /);
    assert.doesNotMatch(copied, /home|Users|data:/);
    return { page, said };
  },

  async "the first steps, only with the keyboard"({ open }) {
    const { page, said } = await open({ settings: { ...es, onboarded: false } });
    await page.locator(".welcome h1").waitFor();
    // Another language in the first step: the same step, and the keyboard in its place.
    await page.locator("[data-setting=language] select").selectOption({ label: "English" });
    await page.getByRole("heading", { name: "Welcome" }).waitFor();
    await page.waitForFunction(() => document.activeElement?.closest("[data-setting=language]"));
    await page.locator(".theme-card").nth(2).focus();
    await page.keyboard.press("Enter");
    await page.locator(".theme-card").nth(2).and(page.locator("[aria-pressed=true]")).waitFor();
    await page.locator(".welcome-next button").focus();
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => document.activeElement?.tagName === "H1");
    assert.match(await focused(page), /Write in the blanks/);
    await page.keyboard.press("Tab");
    await page.keyboard.type("Marta");
    await page.keyboard.press("Tab");
    await page.keyboard.type("Where is my order?");
    await page.keyboard.press("Tab");
    await page.keyboard.type("it arrives tomorrow");
    await page.keyboard.press("Tab");
    await page.keyboard.press("Enter");
    await page.getByText(/Copied\. Now you would paste it/).waitFor();
    const copied = await page.evaluate(() => globalThis.demoCopied);
    assert.match(copied, /reply to Marta/);
    assert.match(copied, /it arrives tomorrow/);
    assert.doesNotMatch(copied, /\{\{|\[/);
    await page.locator(".welcome-next button").focus();
    await page.keyboard.press("Enter");
    await page.getByRole("heading", { name: "Do you already have something?" }).waitFor();
    // Back, and what was written is still there.
    await button(page, "Back").click();
    await page.locator(".gap", { hasText: "Marta" }).waitFor();
    await page.locator(".welcome-next button").click();
    await button(page, "Start").click();
    await page.locator(".sidebar").waitFor();
    await page.locator(".home").waitFor();
    return { page, said };
  },

  async "the first steps can be skipped, lead to what the person has and be seen again"({ open }) {
    const { page, said } = await open({ settings: { ...es, onboarded: false } });
    await button(page, "Saltar").click();
    await page.locator(".home").waitFor();
    await page.evaluate(() => { location.hash = "#/settings/about"; });
    await option(page, "see_welcome").locator("a").click();
    await page.locator(".welcome").waitFor();
    await button(page, "Cerrar").click();
    await page.waitForFunction(() => location.hash.includes("settings/about"));
    await page.close();
    const again = await open({ settings: { ...es, onboarded: false } });
    await again.page.locator(".welcome-next button").click();
    await again.page.locator(".welcome-next button").click();
    await again.page.locator(".welcome-way", { hasText: "Mis prompts" }).click();
    await again.page.waitForFunction(() => location.hash.includes("import"));
    await again.page.goBack();
    await again.page.locator(".home").waitFor();
    return { page: again.page, said: [...said, ...again.said] };
  },

  // ── What happened while nobody looked ─────────────────────────────────────────────────────────────────

  async "a notice is seen from another screen, read and taken away, only with the keyboard"({ open }) {
    const { page, said } = await open({ hash: "#/collections", settings: es, extra: "notices=settings,session" });
    const news = page.locator(".side-news");
    await news.filter({ hasText: "2 avisos" }).waitFor();
    await news.focus();
    await page.keyboard.press("Enter");
    const lines = page.locator(".happened-line");
    await lines.first().waitFor();
    // Here they are in sight: the panel does not say it again.
    await news.waitFor({ state: "detached" });
    await page.getByRole("button", { name: /^Entendido: No se han podido leer tus ajustes/ }).focus();
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => document.querySelectorAll(".happened-line").length === 1);
    // The keyboard goes on in the next one, and after the last one, in what the screen is for.
    await page.waitForFunction(() => document.activeElement?.classList.contains("got-it"));
    await page.keyboard.press("Enter");
    await page.locator(".happened").waitFor({ state: "detached" });
    await page.waitForFunction(() => document.activeElement?.matches(".home input"));
    await page.locator(".sidebar .side-link", { hasText: "Favoritos" }).click();
    assert.equal(await news.count(), 0);
    return { page, said };
  },

  async "many notices are few lines, and each one leads somewhere"({ open }) {
    const { page, said } = await open({ settings: es, extra: "notices=all&libraries=broken" });
    const lines = page.locator(".happened-line");
    await lines.first().waitFor();
    assert.equal(await lines.count(), 3);
    await button(page, "Ver 10 más").click();
    assert.equal(await lines.count(), 13);
    const line = (text) => lines.filter({ hasText: text });
    await line("Hemos reparado «panaderia-sol / Ventas").getByRole("link", { name: "Ver la biblioteca" }).click();
    await page.waitForFunction(() => location.hash === "#/library/team");
    await page.goBack();
    await button(page, "Ver 10 más").click();
    await line("No se han podido leer tus ajustes").getByRole("link").click();
    await page.waitForFunction(() => location.hash === "#/settings/privacy");
    await page.goBack();
    await button(page, "Ver 10 más").click();
    // Three files of one library are one line, which tells their names.
    await line("3 archivos").locator("summary").click();
    await line("3 archivos").getByText("library (2).yaml").waitFor();
    // Where to finish signing out: it asks before leaving the program.
    await line("Tu sesión sigue guardada").getByRole("button", { name: "Quitar el permiso en GitHub" }).click();
    await page.getByRole("dialog").getByText("github.com").first().waitFor();
    await page.keyboard.press("Escape");
    await page.getByRole("dialog").waitFor({ state: "detached" });
    await button(page, "Todo entendido").click();
    await page.locator(".happened").waitFor({ state: "detached" });
    return { page, said };
  },

  async "what was damaged and the page of a library are one press away from their notices"({ open }) {
    const { page, said } = await open({ settings: es, extra: "notices=repaired,page,about" });
    const line = (text) => page.locator(".happened-line").filter({ hasText: text });
    const repaired = line("Hemos reparado «Mi biblioteca»");
    await repaired.getByText("dentro de «versions.damaged»").waitFor();
    await button(repaired, "Abrir la carpeta").click();
    for (const about of ["no está al día", "aún enseña la descripción antigua"]) {
      await button(line(about), "Abrir su página").click();
      const dialog = page.getByRole("dialog");
      await dialog.getByText("github.com/panaderia-sol/ventas").first().waitFor();
      await page.keyboard.press("Escape");
      await dialog.waitFor({ state: "detached" });
    }
    return { page, said };
  },

  async "the files of a folder that cannot be used are told in its library, and only there"({ open }) {
    const { page, said } = await open({ hash: "#/library/personal", settings: es, extra: "folder=problems" });
    const fold = page.locator(".fold", { hasText: "Hay 4 archivos con un problema en su carpeta" });
    await fold.locator("summary").focus();
    await page.keyboard.press("Enter");
    await fold.getByText("No se entiende lo que tiene dentro").waitFor();
    await fold.getByText("prompts/foto-del-escaparate.png").waitFor();
    await button(fold, "Mostrar carpeta").click();
    await page.evaluate(() => { window.location.hash = "#/library/team"; });
    await page.getByRole("heading", { level: 1, name: /Ventas/ }).waitFor();
    assert.equal(await page.getByText("con un problema en su carpeta").count(), 0);
    return { page, said };
  },

  async "with the panel hidden, its button says that there are notices"({ open }) {
    const { page, said } = await open({ hash: "#/collections", settings: { ...es, look: { text_size: 160 } }, size: { width: 900, height: 600 }, extra: "notices=beside" });
    await page.getByRole("button", { name: "Mostrar el panel lateral. 1 aviso" }).waitFor();
    return { page, said };
  },

  // ── Backups ───────────────────────────────────────────────────────────────────────────────────────────

  async "what a backup could not keep is told, and by which library"({ open }) {
    const { page, said } = await open({ hash: to("backup"), settings: es, extra: "backup=left" });
    await option(page, "backup_save").getByRole("button").click();
    const dialog = page.getByRole("dialog");
    await dialog.getByRole("button", { name: "Propónme una buena" }).click();
    await dialog.getByRole("button", { name: "Elegir dónde…" }).click();
    await dialog.getByText("Copia guardada, pero no todo ha ido bien").waitFor();
    await dialog.getByText("Lleva 3 bibliotecas y tus ajustes.").waitFor();
    assert.equal(await dialog.getByText("No se entiende lo que tiene dentro").isVisible(), false);
    await dialog.locator("summary", { hasText: "16 archivos" }).click();
    await dialog.getByText("No se entiende lo que tiene dentro").waitFor();
    await dialog.getByText("Y 12 más.").waitFor();
    // The password is still at hand.
    await dialog.getByRole("button", { name: "Copiar la contraseña" }).click();
    await page.waitForFunction(() => /^([a-z]{4}-){4}[a-z]{4}$/.test(globalThis.demoCopied));
    await dialog.getByRole("button", { name: "Listo" }).click();
    return { page, said };
  },

  async "three ends of a backup that comes back are told apart"({ open }) {
    const ends = [
      ["", "mood-good", ["3 cosas que aquí faltaban"]],
      ["backup=beside", "mood-info", ["3 cosas que aquí faltaban", "2 textos eran distintos aquí"]],
      ["backup=beside,left", "mood-warn", ["3 cosas que aquí faltaban", "2 textos eran distintos aquí", "4 cosas no han vuelto bien"]],
    ];
    let last;
    const all = [];
    for (const [extra, mood, lines] of ends) {
      await last?.close();
      const { page, said } = await open({ hash: to("backup"), settings: es, extra });
      await button(page, "Recuperar…").click();
      const dialog = page.getByRole("dialog");
      await dialog.locator("input").fill("demo");
      await page.keyboard.press("Enter");
      await dialog.locator(`.notice.${mood}`).waitFor();
      await dialog.getByText("La copia no lleva las versiones antiguas").waitFor();
      const told = await dialog.locator(".backup-told li").allInnerTexts();
      assert.equal(told.length, lines.length);
      lines.forEach((line, n) => assert.ok(told[n].includes(line), told[n]));
      all.push(...said);
      last = page;
    }
    return { page: last, said: all };
  },

  // ── Without internet, signing out, forgetting ─────────────────────────────────────────────────────────

  async "without internet, what needs it says how to have it back"({ open }) {
    const offline = { ...es, privacy: { offline: true } };
    const { page, said } = await open({ hash: to("about"), settings: offline });
    assert.equal(await button(page, "Buscar una versión nueva").count(), 0);
    await option(page, "version").getByRole("link", { name: "Cambiarlo en Privacidad" }).click();
    await page.waitForFunction(() => location.hash === "#/settings/privacy");
    await page.close();
    // Something asked for just before going offline: it is not a failure.
    const late = await open({ hash: to("about"), settings: es, extra: "fail=check_update:offline" });
    await button(late.page, "Buscar una versión nueva").click();
    await late.page.locator(".notice.mood-info", { hasText: "Estás trabajando sin conexión" }).waitFor();
    assert.equal(await late.page.locator(".mood-bad").count(), 0);
    return { page: late.page, said: [...said, ...late.said] };
  },

  async "offline that cannot be written says that it will not last"({ open }) {
    const { page, said } = await open({ hash: to("privacy"), settings: es, extra: "system=disk" });
    await option(page, "offline").locator("label").click();
    await toast(page, "la próxima vez que se abra el programa volverá a conectarse").waitFor();
    assert.equal(await option(page, "offline").locator("input").isChecked(), true);
    return { page, said };
  },

  async "after signing out, the permission can be taken back on GitHub"({ open }) {
    const { page, said } = await open({ hash: "#/account", settings: es, extra: "account=stuck" });
    await button(page, "Cerrar sesión").click();
    const left = page.locator(".account-left");
    await left.getByText("Has cerrado la sesión").waitFor();
    await page.waitForFunction(() => document.activeElement?.classList.contains("account-left"));
    await page.keyboard.press("Tab");
    assert.equal(await focused(page), "Quitar el permiso en GitHub");
    await page.keyboard.press("Enter");
    await page.getByRole("dialog").getByText(/github\.com\/settings\/applications/).waitFor();
    await page.keyboard.press("Escape");
    // The system did not let it be erased: there is a notice, although this is not the home.
    await page.locator(".side-news", { hasText: "1 aviso" }).waitFor();
    return { page, said };
  },

  async "forgetting tells apart what is not saved yet"({ open }) {
    const { page, said } = await open({ hash: "#/new?kind=prompt", settings: es });
    const drafts = () => page.evaluate(() => Object.keys(localStorage).filter((k) => k.startsWith("draft ")).length);
    await page.locator('[data-field="title"] input').fill("A medias");
    await page.waitForFunction(() => Object.keys(localStorage).some((k) => k.startsWith("draft ")));
    await page.evaluate(() => localStorage.setItem("update-asked", "{}"));
    // The program is closed and opened again.
    await page.goto(page.url().replace(/#.*/, "&again#/settings/privacy"));
    await button(page, "Olvidar…").click();
    const dialog = page.getByRole("dialog");
    const keep = dialog.getByRole("checkbox", { name: /Conservar 1 texto que aún no has guardado/ });
    assert.equal(await keep.isChecked(), true);
    await dialog.getByRole("button", { name: "Olvidar", exact: true }).click();
    await toast(page, "Olvidado").waitFor();
    assert.equal(await drafts(), 1);
    assert.equal(await page.evaluate(() => localStorage.getItem("update-asked")), null);
    await button(page, "Olvidar…").click();
    await keep.focus();
    await page.keyboard.press("Space");
    await dialog.getByRole("button", { name: "Olvidar", exact: true }).click();
    await page.waitForFunction(() => localStorage.length === 0);
    // There are none now: nothing is asked about them.
    await button(page, "Olvidar…").click();
    await dialog.waitFor();
    assert.equal(await dialog.getByRole("checkbox").count(), 0);
    return { page, said };
  },

  // ── The quick window and its keys ─────────────────────────────────────────────────────────────────────

  async "keys taken since the start are told, and other keys solve it"({ open }) {
    const { page, said } = await open({ settings: es, extra: "system=keys" });
    const advice = page.getByText("en cualquier programa para buscar aquí");
    const line = page.locator(".happened-line", { hasText: "Ctrl + Mayús + Espacio no abre la ventana rápida" });
    await line.waitFor();
    // Dismissing it does not make them work: the home does not give them as advice, and the settings say it.
    await line.getByRole("button", { name: /^Entendido/ }).click();
    await line.waitFor({ state: "detached" });
    assert.equal(await advice.count(), 0);
    await page.goto(page.url().replace(/#.*/, to("general")));
    const idle = page.getByText("Estas teclas no funcionan: seguramente las usa otro programa.");
    await idle.waitFor();
    // The rest of the settings are saved as always.
    await option(page, "keep_in_background").locator("label").click();
    assert.equal(await option(page, "keep_in_background").locator("input").isChecked(), true);
    await page.getByRole("link", { name: "Elegir otras teclas" }).click();
    const row = option(page, "quick_window");
    await idle.waitFor();
    const record = async (keys) => {
      await row.locator(".shortcut-keys").click();
      await page.keyboard.press(keys);
    };
    await record("Control+Alt+p");
    await row.getByText("Otro programa ya usa Ctrl + Alt + P. Tu atajo se queda como estaba.").waitFor();
    await record("Control+Alt+0");
    await row.getByText("Ctrl + Alt + 0 no sirve aquí. Tu atajo se queda como estaba.").waitFor();
    await record("Control+Alt+j");
    await row.locator(".shortcut-bad").waitFor({ state: "detached" });
    await page.locator(".settings-sections").getByText("Idioma y nombre").click();
    await option(page, "keep_in_background").waitFor();
    assert.equal(await idle.count(), 0);
    assert.equal(await option(page, "keep_in_background").locator("input").isChecked(), true);
    assert.equal(await page.locator(".toast").count(), 0);
    return { page, said };
  },

  async "the quick window does not take the keys that every program uses"({ open }) {
    const { page, said } = await open({ hash: to("shortcuts"), settings: es });
    const row = option(page, "quick_window");
    const usual = await row.locator(".shortcut-keys").innerText();
    for (const keys of ["Control+Shift+s", "Control+Shift+n"]) {
      await row.locator(".shortcut-keys").click();
      await page.keyboard.press(keys);
      await row.getByText("Casi todos los programas usan esas teclas. Elige otras.").waitFor();
      await page.keyboard.press("Escape");
    }
    assert.equal(await row.locator(".shortcut-keys").innerText(), usual);
    return { page, said };
  },

  async "keys that did not work are tried again, with a button or pressing them"({ open }) {
    for (const by of ["button", "keys"]) {
      const { page, said } = await open({ hash: to("shortcuts"), settings: es, extra: "system=keys" });
      const row = option(page, "quick_window");
      const press = async () => {
        if (by === "button") return page.keyboard.press("Enter");
        await row.locator(".shortcut-keys").click();
        await page.keyboard.press("Control+Shift+Space");
      };
      await row.getByText("Estas teclas no funcionan").waitFor();
      await button(row, "Reintentar").focus();
      await press();
      // Still of the other program. The keyboard stays where it was.
      await row.getByText("Otro programa ya usa esas teclas. Elige otras.").waitFor();
      if (by === "button") assert.equal(await page.evaluate(() => document.activeElement.textContent), "Reintentar");
      await press();
      await toast(page, "Ctrl + Mayús + Espacio ya abre la ventana rápida").waitFor();
      assert.equal(await row.locator(".shortcut-bad").count(), 0);
      await page.waitForFunction(() => document.activeElement?.classList.contains("shortcut-keys"));
      if (by === "keys") return { page, said };
      assert.deepEqual(said, []);
      await page.close();
    }
  },

  async "Esc closes the quick window wherever the keyboard is"({ open }) {
    const quick = { size: { width: 720, height: 460 }, settings: es, extra: "window=quick" };
    const { page, said } = await open(quick);
    await page.locator(".quick input").waitFor();
    await page.evaluate(() => document.activeElement.blur());
    await page.keyboard.press("Escape");
    await page.waitForFunction(() => globalThis.demoClosed);
    return { page, said };
  },

  async "what the quick window opens does not take away what is being written"({ open }) {
    const { page, said } = await open({ hash: "#/new?kind=prompt", settings: es });
    const title = page.locator('[data-field="title"] input');
    // As the program does it: it writes the address of this window.
    const outside = (hash) => page.evaluate((h) => { window.location.hash = h; }, hash);
    await title.fill("A medias");
    await outside("#/browse?favorites=1");
    const dialog = page.getByRole("dialog");
    await dialog.getByText("¿Guardar los cambios?").waitFor();
    await dialog.getByRole("button", { name: "Seguir escribiendo" }).click();
    await dialog.waitFor({ state: "detached" });
    assert.equal(await title.inputValue(), "A medias");
    assert.match(await page.evaluate(() => location.hash), /^#\/new/);
    await outside("#/browse?favorites=1");
    await dialog.getByRole("button", { name: "No guardar" }).click();
    await page.waitForFunction(() => location.hash === "#/browse?favorites=1");
    // Without changes nobody is asked, going back works, and the search that was open goes away.
    await page.keyboard.press("Control+k");
    await page.getByRole("dialog").waitFor();
    await outside("#/collections");
    await page.getByRole("dialog").waitFor({ state: "detached" });
    await page.goBack();
    await page.waitForFunction(() => location.hash === "#/browse?favorites=1");
    return { page, said };
  },

  // ── The side panel, the bar of progress and the menu of the webview ───────────────────────────────────

  async "collections that could not be read are not «none»"({ open }) {
    const { page, said } = await open({ settings: es, extra: "fail=list_collections" });
    const again = page.locator(".sidebar").getByRole("button", { name: /No se han podido leer. Reintentar/ });
    await again.waitFor();
    assert.equal(await page.locator(".sidebar").getByText("Hacer una colección").count(), 0);
    await again.focus();
    await page.keyboard.press("Enter");
    await again.waitFor();
    return { page, said };
  },

  async "a new library is one step away from anywhere"({ open }) {
    const { page, said } = await open({ settings: es });
    const dialog = page.getByRole("dialog");
    await page.locator(".sidebar").getByRole("button", { name: "Nueva biblioteca" }).click();
    await dialog.locator("input").first().waitFor();
    await page.keyboard.press("Escape");
    await dialog.waitFor({ state: "detached" });
    // The form does not come back by itself.
    await page.waitForFunction(() => location.hash === "#/libraries");
    await page.goBack();
    await page.locator(".home").waitFor();
    await page.keyboard.press("Control+k");
    await page.keyboard.type("nueva biblioteca");
    // The whole name of a place: it goes before the texts that speak of it.
    await page.locator(".palette [aria-selected=true]", { hasText: "Nueva biblioteca" }).waitFor();
    await page.keyboard.press("Enter");
    await dialog.locator("input").first().waitFor();
    await page.waitForFunction(() => location.hash === "#/libraries?new=1");
    return { page, said };
  },

  async "a wait without a known end moves, also with less movement"({ open }) {
    const all = [];
    let last;
    for (const [reduce_motion, animation] of [[false, "pass"], [true, "breathe"]]) {
      await last?.close();
      const { page, said } = await open({ hash: "#/account", settings: { ...es, look: { reduce_motion } }, extra: "account=none" });
      await button(page, "Entrar con GitHub").click();
      const bar = page.locator("progress:indeterminate");
      await bar.waitFor();
      assert.equal(await bar.evaluate((e) => getComputedStyle(e).animationName), animation);
      all.push(...said);
      last = page;
    }
    return { page: last, said: all };
  },

  async "the menu of the webview is only for writing and copying"({ open }) {
    const { page, said } = await open({ settings: es });
    const allowed = (selector) => page.locator(selector).first().evaluate((e) => e.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })));
    assert.equal(await allowed(".sidebar"), false);
    assert.equal(await allowed(".home h1"), false);
    assert.equal(await allowed(".home input"), true);
    await page.evaluate((hash) => { location.hash = hash; }, item(LETTER));
    const text = page.locator(".detail-head h1");
    await text.waitFor();
    assert.equal(await allowed(".detail-head h1"), false);
    await text.selectText();
    assert.equal(await allowed(".detail-head h1"), true);
    assert.equal(await allowed(".sidebar"), false);
    return { page, said };
  },
};
