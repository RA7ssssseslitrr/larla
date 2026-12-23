// Finding the way: the menu of what is new, the kinds without texts, Ctrl+K, and what a page says of other places.

import assert from "node:assert/strict";
import { QUICK, at, button, dialog, es, item, toast } from "../common.mjs";

const settings = es;
const VOICE = "community/skills/escribir-con-tu-voz";
const LETTER = "personal/prompts/respuesta-a-un-cliente";
const field = (page, name) => page.locator(`[data-field="${name}"] :is(input, textarea)`).first();
const address = (page, part) => page.waitForFunction((part) => decodeURIComponent(location.hash).includes(part), part);
const palette = async (page, text) => {
  await page.keyboard.press("Control+k");
  await page.locator(".palette input").fill(text);
  return page.locator(".palette-option");
};

export default {
  async "finding: the menu of what is new leads to what each kind is"({ open }) {
    const { page, said } = await open({ settings });
    await button(page, "Nuevo").click();
    const first = page.getByRole("menuitem").first();
    assert.equal((await first.textContent()).trim(), "¿Qué quieres escribir?");
    await first.click();
    await page.locator(".kind-card").nth(6).waitFor();
    return { page, said };
  },

  async "finding: a kind without texts says what it is, and how to write the first one"({ open }) {
    const { page, said } = await open({ settings });
    await page.locator(".sidebar a", { hasText: "Plugins" }).click();
    const nothing = page.locator(".empty");
    await nothing.getByText("Un enlace a una extensión hecha por otra persona.").waitFor();
    assert.equal(await button(nothing, "Quitar los filtros").count(), 0);
    await button(nothing, "Escribir el primero").click();
    await page.locator(".editor-head", { hasText: "Nuevo plugin" }).waitFor();
    // What somebody searched for is another thing, and so is a library where nobody can write.
    await page.evaluate(() => { location.hash = "#/browse?kind=plugin&q=zzzz"; });
    await button(nothing, "Quitar los filtros").waitFor();
    await page.evaluate(() => { location.hash = "#/browse?kind=plugin&library=community"; });
    await nothing.getByText("Un enlace a una extensión hecha por otra persona.").waitFor();
    assert.equal(await button(nothing, "Escribir el primero").count(), 0);
    await button(nothing, "Quitar los filtros").click();
    await page.locator(".list-title", { hasText: "Comunidad" }).waitFor();
    return { page, said };
  },

  async "finding: what was deleted, with the words that somebody would use"({ open }) {
    const { page, said } = await open({ hash: item(LETTER), settings, extra: "slow=80" });
    await page.locator(".detail-head").getByRole("button", { name: "Más opciones" }).click();
    await page.getByRole("menuitem", { name: "Borrar" }).click();
    await button(dialog(page), "Borrar").click();
    await dialog(page).waitFor({ state: "detached" });
    for (const word of ["papelera", "recuperar", "borrados"]) {
      const choice = (await palette(page, word)).filter({ hasText: "Borrados" }).filter({ hasText: "Mi biblioteca" });
      await choice.waitFor();
      await page.keyboard.press("Escape");
    }
    const choice = (await palette(page, "borrados")).filter({ hasText: "Mi biblioteca" });
    await choice.click();
    await address(page, "#/library/personal");
    // Its fold is open, and the keyboard is there.
    await at(page, "Borrados");
    assert.equal(await page.locator(".deleted-head").isVisible(), true);
    await page.locator(".page").getByRole("button", { name: /^Recuperar/ }).first().click();
    await toast(page, "ha vuelto");
    // Also from the page of another library, where there are some too.
    await page.evaluate(() => { location.hash = "#/library/team"; });
    await page.locator(".page h1", { hasText: "Ventas" }).waitFor();
    await page.locator(".deleted-head").waitFor({ state: "attached" });
    await (await palette(page, "borrados")).filter({ hasText: "Mi biblioteca" }).click();
    await address(page, "#/library/personal");
    await at(page, "Borrados");
    assert.equal(await page.locator(".deleted-head").isVisible(), true);
    return { page, said };
  },

  async "finding: the settings by their name, and any place without its accents"({ open }) {
    const { page, said } = await open({ settings });
    const all = await palette(page, "ajustes");
    await all.filter({ hasText: /^Ajustes$/ }).waitFor();
    await page.locator(".palette input").fill("guias");
    await all.filter({ hasText: /^Guías$/ }).waitFor();
    await page.locator(".palette input").fill("preferencias");
    await all.filter({ hasText: /^Ajustes$/ }).click();
    await address(page, "#/settings");
    return { page, said };
  },

  async "finding: the whole name of a place goes there, before any text with that word"({ open }) {
    const { page, said } = await open({ settings });
    // One word less is a search like any other: the texts go first.
    const all = await palette(page, "reunión");
    await all.first().filter({ hasText: /reuni[óo]n/i }).waitFor();
    assert.equal((await page.locator(".palette-part").first().textContent()).trim(), "Textos");
    await page.locator(".palette input").fill("guías");
    await page.locator(".palette-part").first().filter({ hasText: "Ir a" }).waitFor();
    await page.keyboard.press("Enter");
    await address(page, "guide");
    await page.keyboard.press("Control+k");
    await page.locator(".palette input").fill("zzzqqq");
    await page.locator(".palette-empty", { hasText: "Prueba con otras palabras" }).waitFor();
    return { page, said };
  },

  async "finding: «Done» with the name of a new collection makes it"({ open }) {
    const { page, said } = await open({ hash: `${item(LETTER)}&sheet=add-to-collection`, settings, extra: "fail=save_collection:disk_failed:1" });
    const name = dialog(page).locator(".new-collection input");
    await name.fill("Para los clientes");
    const done = button(dialog(page), "Listo");
    // If it cannot be, the sheet stays with what was written.
    await done.click();
    await dialog(page).locator(".notice.bad, [role=alert]").first().waitFor();
    assert.equal(await name.inputValue(), "Para los clientes");
    await done.click();
    await toast(page, "Para los clientes");
    await dialog(page).waitFor({ state: "detached" });
    await page.locator(".sidebar a", { hasText: "Para los clientes" }).waitFor();
    // Without a name it only closes.
    await page.evaluate(() => { location.hash += "&sheet=add-to-collection"; });
    await done.click();
    await dialog(page).waitFor({ state: "detached" });
    return { page, said };
  },

  async "finding: the page of a skill says where the old one still is"({ open }) {
    const { page, said } = await open({ hash: item(VOICE), settings });
    const notice = (names) => page.locator(".detail .notice", { hasText: `En ${names} sigue el texto de antes` });
    await notice("Claude Code y Codex").waitFor();
    await button(notice("Claude Code y Codex"), "Actualizar").click();
    await button(dialog(page), "Actualizar en Claude Code").click();
    await dialog(page).getByRole("button", { name: "Listo" }).click();
    // What is already mended is not said any more.
    await notice("Codex").waitFor();
    assert.equal(await notice("Claude Code").count(), 0);
    // The one that is there is in Spanish. From the page of the one in English it would be changed, not updated.
    await page.locator(".detail-head").getByRole("button", { name: "Español" }).click();
    await page.getByRole("menuitemradio", { name: "English" }).click();
    await page.locator(".detail-head h1", { hasText: "Write in your own voice" }).waitFor();
    await page.waitForTimeout(200);
    assert.equal(await page.locator(".detail .notice", { hasText: "sigue el texto de antes" }).count(), 0);
    return { page, said };
  },

  async "finding: a new step leaves the cursor below its heading"({ open }) {
    const { page, said } = await open({ hash: "#/new?kind=process", settings });
    await button(page.locator(".content"), "Añadir un paso").click();
    await page.keyboard.type("Encender el horno");
    assert.match(await field(page, "body").inputValue(), /## Paso \d+\nEncender el horno/);
    return { page, said };
  },

  async "finding: a long line of code scrolls inside its box"({ open }) {
    const { page, said } = await open({ hash: "#/new?kind=prompt", settings });
    await field(page, "title").fill("Una orden larga");
    await field(page, "body").fill(`Escribe esto:\n\n\`\`\`\n${"una-orden-muy-larga ".repeat(20)}\n\`\`\`\n`);
    await button(page.locator(".content"), "Guardar y cerrar").click();
    const sheet = page.locator(".detail .letter");
    await sheet.locator("pre").waitFor();
    const [box, column] = [await sheet.boundingBox(), await page.locator(".detail-column").boundingBox()];
    assert.ok(box.x + box.width <= column.x + column.width + 1, `${box.width} in ${column.width}`);
    assert.ok(await sheet.locator("pre").evaluate((e) => e.scrollWidth > e.clientWidth || e.querySelector("code").scrollWidth > e.clientWidth));
    return { page, said };
  },

  async "finding: once it has copied, any key closes the quick window"({ open }) {
    const { page, said } = await open({ size: QUICK, settings, extra: "window=quick" });
    await page.clock.install();
    await page.keyboard.type("respuesta cliente");
    await page.locator(".quick-option").first().waitFor();
    await page.keyboard.down("Enter");
    await page.locator(".quick-foot", { hasText: "Copiado" }).waitFor();
    // It closes alone in almost two seconds. With the clock stopped, only a key can do it.
    await page.clock.pauseAt(await page.evaluate(() => Date.now() + 50));
    // The key that copied is still down: that is not going on.
    await page.keyboard.down("Enter");
    assert.equal(await page.evaluate(() => Boolean(globalThis.demoClosed)), false);
    await page.keyboard.up("Enter");
    await page.keyboard.down("Control");
    await page.waitForFunction(() => globalThis.demoClosed);
    return { page, said };
  },

  async "finding: where a program cannot have keys for all, it is said what to do"({ open }) {
    const { page, said } = await open({ hash: "#/settings/shortcuts", settings, extra: "system=wayland" });
    const row = page.locator('[data-setting="quick_window"]');
    await row.getByText("En sus ajustes, crea un atajo de teclado con esta orden:").waitFor();
    assert.equal(await row.locator("code").textContent(), "larla --quick");
    await button(row, "Copiar la orden").click();
    await page.waitForFunction(() => globalThis.demoCopied === "larla --quick");
    assert.equal(await page.getByText("Solo funciona si el programa está abierto").count(), 0);
    await page.evaluate(() => { location.hash = "#/settings/general"; });
    await page.getByRole("link", { name: "Ver cómo se ponen" }).click();
    await address(page, "#/settings/shortcuts");
    // The tip of Home changes with the day: on one of these five it is the one of the keys.
    await page.clock.install();
    for (let day = 0; day < 5; day++) {
      await page.clock.setFixedTime(new Date(Date.UTC(2026, 0, 5 + day)));
      await page.evaluate(() => { location.hash = "#/settings"; });
      await page.locator(".settings, .page").first().waitFor();
      await page.evaluate(() => { location.hash = "#/"; });
      await page.locator(".tip").waitFor();
      const tip = await page.locator(".tip").textContent();
      assert.doesNotMatch(tip, /Pulsa Ctrl/);
      if (tip.includes("con la orden «larla --quick»")) return { page, said };
    }
    throw new Error("Home does not say it on any day");
  },
};
