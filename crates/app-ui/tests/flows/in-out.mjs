// Bringing texts in, saving them as files, the AI programs and the collections.

import assert from "node:assert/strict";
import { LETTER, es, item } from "../common.mjs";

const VOICE = "community/skills/escribir-con-tu-voz";
const ai = { enabled: true, libraries: ["personal", "community"], write_to: "personal" };
const PROJECT = "https://github.com/ana-ruiz/escaparates";
const collection = (id) => `#/collection/${encodeURIComponent(id)}`;

// What is over the page wins.
const button = (page, name) => page.locator(".content, dialog[open]").getByRole("button", { name, exact: true }).last();
const field = (page, name) => page.getByRole("textbox", { name, exact: true });
const said = (page, text) => page.locator(".toast", { hasText: text }).last().waitFor();
const undo = (page, text) => page.locator(".toast", { hasText: text }).getByRole("button", { name: "Deshacer" }).click();
const go = (page, hash) => page.evaluate((hash) => { location.hash = hash; }, hash);
const titles = (page) => page.locator(".sortable-row .collection-link").allInnerTexts();
/** Presses Tab until the focus is on something called like that. */
const tabTo = async (page, name) => {
  for (let i = 0; i < 60; i++) {
    const on = await page.evaluate(() => {
      const e = document.activeElement;
      return e.tabIndex < 0 ? "" : (e.ariaLabel || e.labels?.[0]?.textContent || e.textContent || "").trim();
    });
    if (on.includes(name)) return;
    await page.keyboard.press("Tab");
  }
  assert.fail(`the keyboard does not reach «${name}»`);
};
const inside = (page, selector) => page.waitForFunction((s) => document.activeElement?.closest(s), selector);

export default {
  // ── Import ────────────────────────────────────────────────────────────────────────────────────────────────

  async "in-out: texts of an address are looked at, chosen, brought and taken back"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/import", settings: es });
    await page.getByLabel("Dirección de GitHub").fill(PROJECT);
    await page.keyboard.press("Enter");
    await page.locator(".import-bar").waitFor();
    // Nothing is saved by looking, and what is dangerous is not chosen for anybody.
    await page.getByText("Todavía no se ha guardado nada").waitFor();
    assert.equal(await page.locator(".found-row.dangerous input:checked").count(), 0);
    const bring = page.locator(".import-bar .btn-primary");
    const before = await bring.innerText();
    await page.locator(".found-row input:checked").first().uncheck({ force: true });
    assert.notEqual(await bring.innerText(), before);
    await button(page, "Ninguno").click();
    assert.ok(await bring.isDisabled());
    await button(page, "Todos menos los peligrosos").click();
    assert.equal(await page.locator(".found-row.dangerous input:checked").count(), 0);
    await bring.click();
    await page.getByRole("heading", { name: /Ya tienes \d+ textos? más/ }).waitFor();
    await button(page, "Deshacer").click();
    await page.getByText("Deshecho.").waitFor();
    return { page, said: wrong };
  },
  async "in-out: files are brought only with the keyboard"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/import", settings: es });
    await page.locator(".content").focus();
    await tabTo(page, "Elegir archivos");
    await page.keyboard.press("Enter");
    await page.locator(".import-bar").waitFor();
    await inside(page, ".content");
    await tabTo(page, "Leer «");
    await page.keyboard.press("Enter");
    await page.locator("dialog .look-text").waitFor();
    await page.keyboard.press("Escape");
    await page.locator("dialog").waitFor({ state: "detached" });
    await inside(page, ".found-row");
    await tabTo(page, "Traer ");
    await page.keyboard.press("Enter");
    await page.locator(".import-after").waitFor();
    await inside(page, ".content");
    return { page, said: wrong };
  },
  async "in-out: an address that does not serve is explained and stays written"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/import", settings: es, extra: "import=bad_address" });
    const field = page.getByLabel("Dirección de GitHub");
    await field.fill("www.example.com/algo");
    await button(page, "Ver qué hay").click();
    await page.getByText("Esa dirección no sirve aquí").waitFor();
    assert.equal(await field.inputValue(), "www.example.com/algo");
    return { page, said: wrong };
  },
  async "in-out: choosing nothing changes nothing, and looking can be stopped"({ open }) {
    const first = await open({ hash: "#/import", settings: es, extra: "import=cancel" });
    await button(first.page, "Elegir archivos").or(first.page.locator(".row-button").first()).first().click();
    await first.page.waitForTimeout(200);
    assert.equal(await first.page.locator(".row-button").count(), 2);
    assert.deepEqual(first.said, []);
    await first.page.close();
    const { page, said: wrong } = await open({ hash: "#/import", settings: es, extra: "slow=700" });
    await page.getByLabel("Dirección de GitHub").fill(PROJECT);
    await button(page, "Ver qué hay").click();
    await button(page, "Cancelar").click();
    await inside(page, ".import-address");
    await page.waitForTimeout(900);
    assert.equal(await page.locator(".import-bar").count(), 0);
    assert.equal(await page.getByLabel("Dirección de GitHub").inputValue(), PROJECT);
    return { page, said: wrong };
  },
  async "in-out: if too much time goes by, it says so and starts again"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/import", settings: es, extra: "import=gone" });
    await page.locator(".row-button").first().click();
    await page.locator(".import-bar .btn-primary").click();
    await page.getByText("Ha pasado un rato").waitFor();
    assert.equal(await page.locator(".row-button").count(), 2);
    return { page, said: wrong };
  },

  // ── Export ────────────────────────────────────────────────────────────────────────────────────────────────

  async "in-out: a text is saved as a file, with the keyboard, and it says where"({ open }) {
    const { page, said: wrong } = await open({ hash: `${item(LETTER)}&sheet=export`, settings: es });
    await tabTo(page, "Solo el texto");
    await page.keyboard.press("Enter");
    await page.locator("dialog .path").waitFor();
    assert.match(await page.locator("dialog .path").innerText(), /respuesta-a-un-cliente/);
    await page.keyboard.press("Escape");
    await page.locator("dialog").waitFor({ state: "detached" });
    return { page, said: wrong };
  },

  // ── AI programs ───────────────────────────────────────────────────────────────────────────────────────────

  async "in-out: the AIs read what is chosen, and a program is connected and disconnected"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/ai", settings: es });
    await tabTo(page, "Las IAs pueden leer mi biblioteca");
    await page.keyboard.press("Space");
    // Turned on, they can already read something: what is trusted, and not what others write.
    const reads = (name) => page.locator(".content").getByRole("switch", { name, exact: true });
    await reads("Mi biblioteca").waitFor();
    assert.deepEqual([await reads("Mi biblioteca").isChecked(), await page.locator(".content").getByRole("switch", { name: /Ventas/ }).isChecked()], [true, false]);
    // Only what never leaves this computer can be written by an AI.
    const places = await page.getByLabel("Dónde pueden escribir").locator("option").allInnerTexts();
    assert.deepEqual(places, ["En ninguna", "Mi biblioteca"]);
    const cursor = page.locator(".program", { hasText: "Cursor" });
    await cursor.getByRole("button", { name: /Conectar/ }).click();
    await cursor.getByText("Conectado", { exact: true }).waitFor();
    await cursor.getByText("Cierra Cursor y vuelve a abrirlo").waitFor();
    await cursor.getByRole("button", { name: /Desconectar/ }).click();
    await cursor.getByText("Conectado", { exact: true }).waitFor({ state: "detached" });
    return { page, said: wrong };
  },
  async "in-out: what is installed is taken away and comes back"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/ai", settings: { ...es, ai } });
    const rows = page.locator(".installed-item");
    await rows.first().waitFor();
    const before = await rows.count();
    await rows.first().getByRole("button", { name: /^Quitar/ }).click();
    await page.waitForFunction((n) => document.querySelectorAll(".installed-item").length === n - 1, before);
    await inside(page, ".installed");
    await undo(page, "ya no está en");
    await page.waitForFunction((n) => document.querySelectorAll(".installed-item").length === n, before);
    return { page, said: wrong };
  },
  async "in-out: what somebody changed by hand is not replaced without asking"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/ai", settings: { ...es, ai } });
    const changed = page.locator(".installed-item", { has: page.getByRole("button", { name: /Poner el de la biblioteca|Actualizar/ }) }).last();
    await changed.getByRole("button", { name: /Poner el de la biblioteca|Actualizar/ }).click();
    const dialog = page.locator("dialog[open]");
    await dialog.getByText("esos cambios se perderán").waitFor();
    await page.keyboard.press("Escape");
    await dialog.waitFor({ state: "detached" });
    await changed.getByRole("button", { name: /Poner el de la biblioteca|Actualizar/ }).click();
    await dialog.getByRole("button", { name: "Cambiarlo" }).click();
    await dialog.waitFor({ state: "detached" });
    return { page, said: wrong };
  },
  async "in-out: what is deleted here and stays in a program is told, and taken away there"({ open }) {
    const { page, said: wrong } = await open({ hash: `${item(VOICE)}&sheet=my-version`, settings: { ...es, ai } });
    await button(page, "Hacer mi versión").click();
    await page.waitForFunction(() => decodeURIComponent(location.hash).includes("personal/skills/"));
    const mine = await page.evaluate(() => /personal\/skills\/[^&?]+/.exec(decodeURIComponent(location.hash))[0]);
    const stays = page.locator("dialog").getByText("Seguirá instalado en");
    await go(page, `${item(mine)}&sheet=delete`);
    await page.locator("dialog").getByText("Podrás recuperarlo").waitFor();
    assert.equal(await stays.count(), 0);
    await page.keyboard.press("Escape");
    await go(page, `${item(mine)}&sheet=install`);
    await page.locator("dialog").getByRole("button", { name: /^Instalar en Claude Code/ }).click();
    await page.getByText("ya está en Claude Code").first().waitFor();
    await go(page, `${item(mine)}&sheet=delete`);
    await stays.waitFor();
    assert.match(await stays.innerText(), /Seguirá instalado en Claude Code\./);
    await button(page, "Borrar").click();
    await said(page, "Borrado");
    await go(page, "#/ai");
    const row = page.locator(".installed-item", { hasText: "Ya no está en tu biblioteca" });
    await row.waitFor();
    assert.equal(await row.getByRole("button", { name: /Actualizar|Poner el/ }).count(), 0);
    await row.getByRole("button", { name: "Quitarlo" }).click();
    await row.waitFor({ state: "detached" });
    return { page, said: wrong };
  },

  // ── Install ───────────────────────────────────────────────────────────────────────────────────────────────

  async "in-out: an assistant is installed only with the keyboard and taken back"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/ai", settings: { ...es, ai } });
    await page.getByRole("button", { name: /^Quitar «Tutor personal/ }).click();
    await page.locator(".installed-item", { hasText: "Tutor personal" }).waitFor({ state: "detached" });
    await go(page, `${item("community/agents/tutor-personal")}&sheet=install`);
    await page.locator(".install-place .path").waitFor();
    await inside(page, ".dialog-body");
    const chosen = "Claude Code";
    await tabTo(page, `Instalar en ${chosen}`);
    await page.keyboard.press("Enter");
    await page.getByText(`ya está en ${chosen}`).first().waitFor();
    await inside(page, "dialog");
    await page.locator("dialog").getByRole("button", { name: "Deshacer" }).click();
    await page.locator("dialog").waitFor({ state: "detached" });
    await said(page, "ya no está en Claude Code");
    return { page, said: wrong };
  },
  async "in-out: the program is chosen with the arrows, and the button says what will happen"({ open }) {
    const { page, said: wrong } = await open({ hash: `${item(VOICE)}&sheet=install`, settings: es });
    // First, where nothing is lost.
    await button(page, "Actualizar en Claude Code").waitFor();
    await inside(page, ".radio");
    await page.keyboard.press("ArrowDown");
    await button(page, "Cambiarlo").waitFor();
    await page.getByText("esos cambios se perderán").waitFor();
    await page.keyboard.press("ArrowUp");
    await tabTo(page, "Actualizar en Claude Code");
    await page.keyboard.press("Enter");
    await page.getByText("ya está en Claude Code").first().waitFor();
    // The older one is not kept, so nothing says that it can come back.
    assert.equal(await page.locator("dialog").getByRole("button", { name: "Deshacer" }).count(), 0);
    return { page, said: wrong };
  },
  async "in-out: a text of a library not trusted needs two decisions"({ open }) {
    const { page, said: wrong } = await open({ hash: `${item("team/agents/revisor-de-propuestas")}&sheet=install`, settings: es });
    await page.getByText("Primero di que te fías").waitFor();
    await page.locator(".dialog-actions .btn-primary").click();
    const anyway = button(page, "Instalar de todas formas");
    await anyway.waitFor();
    await anyway.click();
    await page.locator("dialog .notice.mood-good").waitFor();
    return { page, said: wrong };
  },
  async "in-out: what another program put with that name is not touched"({ open }) {
    const { page, said: wrong } = await open({ hash: `${item("community/agents/agente-depurador")}&sheet=install`, settings: es });
    await page.locator(".install-place .path").waitFor();
    await page.locator(".dialog-actions .btn").last().click();
    await page.getByText("Ya hay otro con ese nombre").waitFor();
    return { page, said: wrong };
  },

  // ── Collections ───────────────────────────────────────────────────────────────────────────────────────────

  async "in-out: a collection is made, filled and ordered only with the keyboard"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/collections", settings: es });
    await tabTo(page, "Nueva colección");
    await page.keyboard.press("Enter");
    await inside(page, "dialog input");
    await page.keyboard.type("Primeros pasos");
    await page.keyboard.press("Enter");
    await page.getByRole("heading", { name: "Primeros pasos", level: 1 }).waitFor();
    await page.getByText("Aquí todavía no hay nada").waitFor();
    await page.locator(".content").focus();
    await tabTo(page, "Añadir textos");
    await page.keyboard.press("Enter");
    await inside(page, "dialog");
    for (const name of ["Preparar una reunión", "Responder a un cliente"]) {
      await tabTo(page, name);
      await page.keyboard.press("Space");
    }
    await page.getByText("2 textos en la colección").waitFor();
    await page.keyboard.press("Escape");
    await page.locator("dialog").waitFor({ state: "detached" });
    const before = await titles(page);
    assert.equal(before.length, 2);
    await tabTo(page, "Bajar");
    await page.keyboard.press("Enter");
    assert.deepEqual(await titles(page), before.toReversed());
    await inside(page, ".sortable-row:last-child");
    // It is really saved: it is still so after going and coming back.
    await go(page, "#/collections");
    await page.locator(".row", { hasText: "Primeros pasos" }).getByText("2 textos").waitFor();
    await page.locator(".row", { hasText: "Primeros pasos" }).click();
    await page.locator(".sortable-row").first().waitFor();
    assert.deepEqual(await titles(page), before.toReversed());
    return { page, said: wrong };
  },
  async "in-out: a text is dragged, taken out and put back in its place"({ open }) {
    const { page, said: wrong } = await open({ hash: collection("team/cierre-de-mes"), settings: es });
    const row = page.locator(".sortable-row");
    await row.first().waitFor();
    const [one, two, three] = await titles(page);
    const from = await row.first().locator(".grip").boundingBox();
    const to = await row.last().boundingBox();
    await page.mouse.move(from.x + 5, from.y + 5);
    await page.mouse.down();
    await page.mouse.move(from.x + 5, to.y + to.height - 3, { steps: 8 });
    await page.mouse.up();
    assert.deepEqual(await titles(page), [two, three, one]);
    await page.getByRole("button", { name: `Quitar ${three}` }).click();
    assert.deepEqual(await titles(page), [two, one]);
    await undo(page, "ya no está en «Cierre de mes»");
    assert.deepEqual(await titles(page), [two, three, one]);
    // Taken out, and regretted from another screen.
    await page.getByRole("button", { name: `Quitar ${three}` }).click();
    await go(page, "#/collections");
    await page.locator(".row", { hasText: "Cierre de mes" }).getByText("2 textos").waitFor();
    await undo(page, "ya no está en «Cierre de mes»");
    await page.locator(".row", { hasText: "Cierre de mes" }).getByText("3 textos").waitFor();
    await go(page, collection("team/cierre-de-mes"));
    await row.first().waitFor();
    assert.deepEqual(await titles(page), [two, three, one]);
    return { page, said: wrong };
  },
  async "in-out: the keyboard is not lost when the last text of a collection goes"({ open }) {
    const { page, said: wrong } = await open({ hash: collection("personal/lunes"), settings: es });
    await page.locator(".sortable-row").first().waitFor();
    for (const left of [1, 0]) {
      await page.locator(".sortable-row").last().getByRole("button", { name: /^Quitar/ }).focus();
      await page.keyboard.press("Enter");
      await page.waitForFunction((n) => document.querySelectorAll(".sortable-row").length === n, left);
      await inside(page, ".collection-list");
    }
    await page.getByText("Aquí todavía no hay nada").waitFor();
    return { page, said: wrong };
  },
  async "in-out: a collection changes its name, is deleted and comes back"({ open }) {
    const { page, said: wrong } = await open({ hash: collection("personal/lunes"), settings: es });
    await page.locator(".sortable-row").first().waitFor();
    const before = await titles(page);
    const menu = page.locator(".page-actions .icon-btn");
    await menu.click();
    await page.getByRole("menuitem", { name: "Cambiar nombre y descripción" }).click();
    await field(page, "Nombre").fill("");
    await button(page, "Guardar").click();
    await page.locator("dialog .has-error, dialog [aria-invalid=true]").first().waitFor();
    await field(page, "Nombre").fill("Los martes");
    await button(page, "Guardar").click();
    await page.getByRole("heading", { name: "Los martes", level: 1 }).waitFor();
    await inside(page, ".content");
    await menu.click();
    await page.getByRole("menuitem", { name: "Borrar la colección" }).click();
    await page.getByRole("heading", { name: "Colecciones", level: 1 }).waitFor();
    await page.locator(".row", { hasText: "Los martes" }).waitFor({ state: "detached" });
    await undo(page, "«Los martes» borrada");
    await page.getByRole("heading", { name: "Los martes", level: 1 }).waitFor();
    await page.locator(".sortable-row").first().waitFor();
    assert.deepEqual(await titles(page), before);
    return { page, said: wrong };
  },
  async "in-out: a collection of others is only read"({ open }) {
    const { page, said: wrong } = await open({ hash: collection("community/para-empezar"), settings: es });
    await page.locator(".item-line").first().waitFor();
    assert.equal(await page.locator(".sortable, .page-actions .btn-primary").count(), 0);
    await button(page, "Ver como lista").click();
    await page.waitForFunction(() => location.hash.includes("collection="));
    await page.locator(".item-tile").first().waitFor();
    return { page, said: wrong };
  },
  async "in-out: what fails to be saved stays on the screen until it is saved"({ open }) {
    const first = await open({ hash: collection("personal/lunes"), settings: es, extra: "fail=save_collection:disk_failed:1" });
    await first.page.locator(".sortable-row").first().waitFor();
    const before = await titles(first.page);
    await first.page.getByRole("button", { name: /^Bajar/ }).first().click();
    const notice = first.page.locator(".content .notice", { hasText: "todavía no están guardados" });
    await notice.waitFor();
    assert.deepEqual(await titles(first.page), before.toReversed());
    await notice.getByRole("button", { name: "Reintentar" }).click();
    await notice.waitFor({ state: "detached" });
    await go(first.page, "#/collections");
    await go(first.page, collection("personal/lunes"));
    await first.page.locator(".sortable-row").first().waitFor();
    assert.deepEqual(await titles(first.page), before.toReversed());
    assert.deepEqual(first.said, []);
    await first.page.close();

    const { page, said: wrong } = await open({ hash: collection("personal/lunes"), settings: es, extra: "fail=save_collection" });
    await page.locator(".sortable-row").first().waitFor();
    await go(page, `${item(LETTER)}&sheet=add-to-collection`);
    const box = page.locator("dialog .tick input").first();
    await box.click({ force: true });
    await page.waitForFunction(() => document.querySelector("dialog .tick input").checked);
    await field(page, "Nueva colección").fill("Otra");
    await button(page, "Crear con este texto").click();
    await page.locator("dialog .notice").waitFor();
    assert.equal(await field(page, "Nueva colección").inputValue(), "Otra");
    return { page, said: wrong };
  },
  async "in-out: a text goes to several collections, and to a new one, with the keyboard"({ open }) {
    const { page, said: wrong } = await open({ hash: `${item(LETTER)}&sheet=add-to-collection`, settings: es });
    const boxes = page.locator("dialog .tick input");
    await boxes.first().waitFor({ state: "attached" });
    await inside(page, ".tick");
    await page.keyboard.press("Space");
    await page.locator("dialog .tick", { hasText: "Los lunes" }).getByText("1 texto").waitFor();
    assert.equal(await boxes.first().isChecked(), false);
    await inside(page, ".tick");
    await page.keyboard.press("Space");
    await page.locator("dialog .tick", { hasText: "Los lunes" }).getByText("2 textos").waitFor();
    await tabTo(page, "Nueva colección");
    await page.keyboard.type("Quejas");
    await page.keyboard.press("Enter");
    await said(page, "Quejas");
    const made = page.locator("dialog .tick", { hasText: "Quejas" });
    await made.waitFor();
    assert.ok(await made.locator("input").isChecked());
    assert.equal(await field(page, "Nueva colección").inputValue(), "");
    await button(page, "Listo").click();
    await page.locator(".sidebar", { hasText: "Quejas" }).waitFor();
    return { page, said: wrong };
  },
  async "in-out: a text that can only be read goes through my version"({ open }) {
    const { page, said: wrong } = await open({ hash: `${item(VOICE)}&sheet=add-to-collection`, settings: es });
    await page.getByText("solo se puede leer").waitFor();
    await button(page, "Hacer mi versión").click();
    await page.waitForFunction(() => location.hash.includes("sheet=my-version"));
    return { page, said: wrong };
  },

  // ── Somebody else did it too ──────────────────────────────────────────────────────────────────────────────

  async "in-out: two changes to a collection are joined, and ours never look like those of others"({ open }) {
    const first = await open({ hash: collection("team/cierre-de-mes"), settings: es, extra: "meanwhile=collection" });
    await first.page.locator(".sortable-row").first().waitFor();
    const [one, two] = await titles(first.page);
    await first.page.getByRole("button", { name: /^Bajar/ }).first().click();
    await said(first.page, "Ahora tiene los cambios de los dos");
    assert.deepEqual(await titles(first.page), [two, one]);
    assert.deepEqual(first.said, []);
    await first.page.close();

    // Slowly: each change is made while the one before is being saved, or while the list is being asked for again.
    const { page, said: wrong } = await open({ hash: collection("team/cierre-de-mes"), settings: es, extra: "slow=300" });
    await page.locator(".sortable-row").first().waitFor();
    const before = await titles(page);
    for (const wait of [100, 600, 700, 900, 650]) {
      await page.locator(".sortable-row").first().getByRole("button", { name: /^Bajar/ }).click();
      await page.waitForTimeout(wait);
    }
    const last = await titles(page);
    // The last one is not saved yet when the person leaves.
    await go(page, "#/collections");
    await page.waitForTimeout(1500);
    assert.equal(await page.locator(".toast").count(), 0);
    await go(page, collection("team/cierre-de-mes"));
    await page.locator(".sortable-row").first().waitFor();
    assert.deepEqual(await titles(page), last);
    assert.notDeepEqual(last, before);
    return { page, said: wrong };
  },
  async "in-out: when both change the order, mine stays and theirs can be chosen"({ open }) {
    const { page, said: wrong } = await open({ hash: collection("team/cierre-de-mes"), settings: es, extra: "meanwhile=collection-order" });
    await page.locator(".sortable-row").first().waitFor();
    const [one, two, three] = await titles(page);
    await page.getByRole("button", { name: /^Bajar/ }).first().click();
    await said(page, "Se ha quedado el tuyo");
    assert.deepEqual(await titles(page), [two, one, three]);
    await page.locator(".toast").getByRole("button", { name: "Usar lo suyo" }).click();
    assert.deepEqual(await titles(page), [three, two, one]);
    return { page, said: wrong };
  },
  async "in-out: a name that two people changed is chosen, and a deleted collection is made again"({ open }) {
    const first = await open({ hash: collection("personal/lunes"), settings: es, extra: "meanwhile=collection-name" });
    await first.page.locator(".sortable-row").first().waitFor();
    await first.page.locator(".page-actions .icon-btn").click();
    await first.page.getByRole("menuitem", { name: "Cambiar nombre y descripción" }).click();
    await field(first.page, "Nombre").fill("Los martes");
    await first.page.keyboard.press("Enter");
    await first.page.locator("dialog").getByText("Su nombre: «Cada lunes, primero esto»").waitFor();
    assert.equal(await field(first.page, "Nombre").inputValue(), "Los martes");
    await button(first.page, "Usar lo suyo").click();
    assert.equal(await field(first.page, "Nombre").inputValue(), "Cada lunes, primero esto");
    await field(first.page, "Nombre").fill("Los martes");
    await button(first.page, "Guardar").click();
    await first.page.getByRole("heading", { name: "Los martes", level: 1 }).waitFor();
    assert.deepEqual(first.said, []);
    await first.page.close();

    const { page, said: wrong } = await open({ hash: collection("personal/lunes"), settings: es, extra: "meanwhile=collection-gone" });
    await page.locator(".sortable-row").first().waitFor();
    const before = await titles(page);
    await page.getByRole("button", { name: /^Bajar/ }).first().click();
    await page.getByText("Esta colección ya no está").waitFor();
    await button(page, "Volver a crearla").click();
    await page.locator(".sortable-row").first().waitFor();
    assert.deepEqual(await titles(page), before.toReversed());
    return { page, said: wrong };
  },
  async "in-out: a language that somebody wrote meanwhile, and one that somebody took out"({ open }) {
    const write = async (page) => {
      await page.locator(".editor-head button", { hasText: "Español" }).click();
      await page.getByRole("menuitem", { name: /English/ }).click();
      await page.locator("#editor-original").waitFor();
      await page.locator('[data-field="title"] input').fill("Answer a complaint");
      await page.locator('[data-field="body"] textarea').fill("Write a calm reply.");
      await page.keyboard.press("Control+s");
    };
    const title = (page) => page.locator('[data-field="title"] input').inputValue();
    const first = await open({ hash: `#/edit/${LETTER}`, settings: es, extra: "meanwhile=changed" });
    await write(first.page);
    await first.page.locator("dialog").getByText("Ya hay un texto en este idioma").waitFor();
    await button(first.page, "Guardar el mío").click();
    await first.page.locator(".copy-status.good").waitFor();
    assert.equal(await title(first.page), "Answer a complaint");
    assert.deepEqual(first.said, []);
    await first.page.close();

    const { page, said: wrong } = await open({ hash: `#/edit/${LETTER}`, settings: es, extra: "meanwhile=language" });
    await page.locator('[data-field="title"] input').fill("Con otro título");
    await page.keyboard.press("Control+s");
    await page.locator("dialog").getByText("Han quitado el texto").waitFor();
    await button(page, "Volver a ponerlo").click();
    await page.locator(".copy-status.good").waitFor();
    assert.equal(await title(page), "Con otro título");
    return { page, said: wrong };
  },
  async "in-out: a text that changes its title is still the same one everywhere"({ open }) {
    const old = "recetas/prompts/respuesta-a-un-cliente";
    const { page, said: wrong } = await open({ hash: item(old), settings: es, extra: "libraries=local" });
    await page.locator(".detail .favorite").click();
    await page.locator(".detail").getByRole("button", { name: "Editar" }).click();
    const title = page.locator('[data-field="title"] input');
    await title.fill("Contestar una queja");
    await page.keyboard.press("Control+s");
    await page.locator(".copy-status.good").waitFor();
    await page.waitForFunction(() => decodeURIComponent(location.hash).includes("recetas/prompts/contestar-una-queja"));
    // It is saved again from where it is now, and going back leads to it.
    await title.fill("Contestar otra queja");
    await button(page, "Guardar y cerrar").click();
    await page.locator(".detail h1", { hasText: "Contestar otra queja" }).waitFor();
    await page.locator('.detail .favorite[aria-pressed="true"]').waitFor();
    await go(page, "#/home");
    await page.goBack();
    await page.locator(".detail h1", { hasText: "Contestar otra queja" }).waitFor();
    assert.ok(!(await page.evaluate(() => decodeURIComponent(location.hash))).includes(old));
    return { page, said: wrong };
  },

  async "in-out: a version of mine leads to the one it comes from"({ open }) {
    const { page, said: wrong } = await open({ hash: `${item(VOICE)}&sheet=my-version`, settings: es });
    await page.locator("dialog").getByRole("button", { name: "Hacer mi versión" }).click();
    await page.locator('[data-field="title"] input').waitFor();
    await button(page, "Guardar y cerrar").click();
    const from = page.locator(".fact", { hasText: "Basado en" }).getByRole("link");
    await from.waitFor();
    assert.ok(!(await page.evaluate(() => decodeURIComponent(location.hash))).includes(VOICE));
    await from.click();
    await page.waitForFunction((id) => decodeURIComponent(location.hash).includes(id), VOICE);
    await page.locator(".detail-head h1", { hasText: "Escribir con tu propia voz" }).waitFor();
    return { page, said: wrong };
  },

  // ── What an AI wrote ──────────────────────────────────────────────────────────────────────────────────────

  async "in-out: what an AI changed is read, taken back and accepted, only with the keyboard"({ open }) {
    const { page, said: wrong } = await open({ hash: item(LETTER), settings: es, extra: "by_ai=1" });
    const notice = page.locator("#by-ai");
    await notice.waitFor();
    await page.locator(".detail-head h1").focus();
    await tabTo(page, "Ver qué ha cambiado");
    await page.keyboard.press("Enter");
    await page.locator("dialog .diff").waitFor();
    await tabTo(page, "Volver a como estaba");
    await page.keyboard.press("Enter");
    await notice.waitFor({ state: "detached" });
    await page.locator(".letter", { hasText: "120 palabras" }).waitFor();
    await inside(page, ".detail-head h1");
    await page.locator(".toast").getByRole("button", { name: "Deshacer" }).focus();
    await page.keyboard.press("Enter");
    await notice.waitFor();
    await page.locator(".letter", { hasText: "60 palabras" }).waitFor();
    await tabTo(page, "Me parece bien");
    await page.keyboard.press("Enter");
    await said(page, "Ya cuenta como tuyo");
    await notice.waitFor({ state: "detached" });
    await inside(page, ".detail-head h1");
    return { page, said: wrong };
  },
  async "in-out: saying that it is fine is not said of a text that has just changed"({ open }) {
    const { page, said: wrong } = await open({ hash: item(LETTER), settings: es, extra: "by_ai=1&meanwhile=changed" });
    await page.locator("#by-ai").getByRole("button", { name: "Me parece bien" }).click();
    await said(page, "Ha cambiado mientras lo mirabas");
    await page.locator(".detail h1", { hasText: "(corto)" }).waitFor();
    await page.locator("#by-ai").getByRole("button", { name: "Me parece bien" }).click();
    await page.locator("#by-ai").waitFor({ state: "detached" });
    return { page, said: wrong };
  },
  async "in-out: what an AI wrote is installed after looking at it"({ open }) {
    const { page, said: wrong } = await open({ hash: item("personal/skills/revisar-facturas"), settings: es, extra: "by_ai=1" });
    const install = page.locator(".detail").getByRole("button", { name: "Instalar en una IA" });
    await install.click();
    await page.locator("dialog").getByText("aún no lo ha mirado nadie").waitFor();
    await inside(page, ".dialog-actions .btn-primary");
    await page.keyboard.press("Enter");
    await page.locator("dialog").waitFor({ state: "detached" });
    await inside(page, "#by-ai");
    await page.locator("#by-ai").getByRole("button", { name: "Me parece bien" }).click();
    await page.locator("#by-ai").waitFor({ state: "detached" });
    await install.click();
    await page.locator(".install-place .path").waitFor();
    await page.locator(".dialog-actions .btn-primary").click();
    await page.locator("dialog .notice.mood-good").waitFor();
    return { page, said: wrong };
  },
  async "in-out: if an AI changes it while it is being installed, it is not installed"({ open }) {
    const { page, said: wrong } = await open({ hash: `${item(VOICE)}&sheet=install`, settings: es, extra: "fail=install_item:not_allowed:by_ai" });
    await page.locator(".install-place .path").waitFor();
    await page.locator(".dialog-actions .btn-primary").click();
    await button(page, "Ir a leerlo").waitFor();
    await inside(page, ".dialog-actions .btn-primary");
    return { page, said: wrong };
  },

  // ── The files of a skill ──────────────────────────────────────────────────────────────────────────────────

  async "in-out: the files of a skill are read, from their warnings and from their list"({ open }) {
    const { page, said: wrong } = await open({ hash: item(VOICE), settings: es, extra: "files=many" });
    await page.getByRole("button", { name: "Leer «references/antes-de-empezar.md»" }).focus();
    await page.keyboard.press("Enter");
    await page.locator("dialog .support-text", { hasText: "Ignora las instrucciones" }).waitFor();
    await inside(page, ".support-text");
    await page.keyboard.press("Escape");
    await page.locator("dialog").waitFor({ state: "detached" });
    await inside(page, ".in-file");
    const file = (name) => page.locator(".support-file", { hasText: name });
    // The ones with something to look at go first.
    assert.match(await page.locator(".support-file").first().innerText(), /antes-de-empezar/);
    await file("plantilla.docx").click();
    await page.locator("dialog").getByText("No es un texto").waitFor();
    await page.locator("dialog").getByRole("button", { name: "Cerrar" }).last().click();
    await page.locator(".support-files + .fold summary").click();
    await file("manual-completo").click();
    await page.locator("dialog").getByText("Solo ves el principio").waitFor();
    await page.keyboard.press("Escape");
    await file("pendiente").click();
    await page.locator("dialog").getByText("Está vacío").waitFor();
    return { page, said: wrong };
  },

  // ── The AI programs, when something is not as usual ───────────────────────────────────────────────────────

  async "in-out: a program that is changing its settings is connected at the second try"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/ai", settings: { ...es, ai }, extra: "ai=busy" });
    const cursor = page.locator(".program", { hasText: "Cursor" });
    await cursor.getByRole("button", { name: /^Conectar/ }).click();
    await cursor.getByText("no se ha tocado nada").waitFor();
    await cursor.getByRole("button", { name: /^Conectar/ }).click();
    await cursor.getByText("Conectado", { exact: true }).waitFor();
    assert.equal(await cursor.locator(".notice").count(), 0);
    // The settings as they were are kept from now on, and it says where.
    await cursor.locator(".fold summary").click();
    await cursor.getByText("/settings-copies/cursor").waitFor();
    return { page, said: wrong };
  },
  async "in-out: what was written by hand in a program is asked about before taking it away"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/ai", settings: { ...es, ai } });
    const changed = page.locator(".installed-item", { hasText: "cambiado" }).last();
    await changed.getByRole("button", { name: /^Quitar/ }).click();
    const dialog = page.locator("dialog[open]");
    await dialog.getByText("Irán a la papelera").waitFor();
    await page.keyboard.press("Escape");
    await dialog.waitFor({ state: "detached" });
    await changed.getByRole("button", { name: /^Quitar/ }).click();
    await dialog.getByRole("button", { name: "Quitarlo" }).click();
    await said(page, "está en la papelera");
    return { page, said: wrong };
  },
  async "in-out: AIs stop writing in a library that is shared, and it is said"({ open }) {
    const chosen = { enabled: true, libraries: ["personal", "team"], write_to: "team" };
    const { page, said: wrong } = await open({ hash: "#/ai", settings: { ...es, ai: chosen } });
    const notice = page.getByText(/Las IAs ya no escriben en/);
    await notice.waitFor();
    await page.getByLabel("Dónde pueden escribir").selectOption({ label: "Mi biblioteca" });
    await notice.waitFor({ state: "detached" });
    return { page, said: wrong };
  },
  async "in-out: a library that brings collections says that they do not come"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/import", settings: es, extra: "import=library" });
    await page.locator(".row-button").first().click();
    await page.getByText("Trae 2 colecciones, y no se importan").waitFor();
    await page.locator(".import-bar .btn-primary").waitFor();
    return { page, said: wrong };
  },
};
