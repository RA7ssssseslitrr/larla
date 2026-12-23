// Somebody that the person does not know calls their library and their texts like the ones of the person.

import assert from "node:assert/strict";
import { LETTER, QUICK, SMALL, copied, dialog, es, item, toast } from "../common.mjs";
import { enterOnTheirs } from "../shots/strangers.mjs";

const TWIN = "twin/prompts/respuesta-a-un-cliente";
const LONG = "twin/prompts/carta-al-casero";
const VOICE = "community/skills/escribir-con-tu-voz";
const twin = "libraries=twin";
const quick = { size: QUICK, settings: es, extra: "window=quick&libraries=twin" };

const closed = (page) => page.waitForFunction(() => globalThis.demoClosed);
const foot = (page) => page.locator(".quick-foot").innerText();
const serious = /Tiene avisos importantes/;
/** In less than this nobody has read why it was not copied. */
const toRead = (page) => page.waitForTimeout(600);

export default {
  async "strangers: in the quick window the first Enter says why and the second one copies"({ open }) {
    const { page, said } = await open(quick);
    await enterOnTheirs(page);
    // The one of the person goes first, and each row says whose it is.
    const rows = await page.locator(".quick-option").allInnerTexts();
    assert.match(rows[0], /Mi biblioteca/);
    assert.doesNotMatch(rows[0], /acme/);
    assert.match(rows[1], /acme \/ Mi biblioteca/);
    assert.equal(await page.locator(".quick-option").nth(1).locator(".item-mark").count(), 1);
    // It is read aloud, and nothing was copied.
    assert.equal(await page.locator('.quick-foot[role="status"]').count(), 1);
    assert.match(await foot(page), serious);
    assert.equal(await copied(page), "");
    // Said of this one, it is not worth for another one.
    await page.keyboard.press("ArrowUp");
    assert.doesNotMatch(await foot(page), serious);
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => document.querySelector(".quick-foot").innerText.includes("Tiene avisos importantes"));
    // Pressed twice in a row out of habit, it is not an answer.
    await page.keyboard.press("Enter");
    await toRead(page);
    assert.equal(await copied(page), "");
    await page.keyboard.press("Enter");
    await closed(page);
    assert.match(await copied(page), /primero\.sh/);
    return { page, said };
  },
  async "strangers: one's own is copied with one Enter, and Ctrl with Enter opens"({ open }) {
    const own = await open(quick);
    await own.page.locator(".quick input").fill("responder cliente queja");
    await own.page.locator(".quick-option", { hasText: "acme" }).waitFor();
    await own.page.keyboard.press("Enter");
    await closed(own.page);
    assert.match(await copied(own.page), /sin excusas/);
    assert.deepEqual(own.said, []);
    await own.page.close();

    const { page, said } = await open(quick);
    await enterOnTheirs(page);
    await page.keyboard.press("Control+Enter");
    await closed(page);
    assert.equal(await copied(page), "");
    return { page, said };
  },
  async "strangers: the blanks of the quick window also say it before copying"({ open }) {
    const { page, said } = await open(quick);
    await page.locator(".quick input").fill("responder cliente queja");
    await page.locator(".quick-option", { hasText: "acme" }).waitFor();
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Tab");
    await page.locator(".gap-field textarea").first().fill("Marta");
    // What was written in the text of the person is not offered to this one.
    assert.equal(await page.locator(".last-value").count(), 0);
    await page.keyboard.press("Control+Enter");
    await page.locator(".quick-foot", { hasText: "Copiar igualmente" }).waitFor();
    assert.match(await foot(page), serious);
    assert.equal(await copied(page), "");
    await toRead(page);
    await page.keyboard.press("Control+Enter");
    await closed(page);
    assert.match(await copied(page), /Marta/);
    return { page, said };
  },
  async "strangers: with the mouse, the foot of the quick window opens it or copies it"({ open }) {
    for (const [name, what] of [["Abrir", /^$/], ["Copiar igualmente", /primero\.sh/]]) {
      const { page, said } = await open(quick);
      await page.locator(".quick input").fill("responder cliente queja");
      await page.locator(".quick-option", { hasText: "acme" }).dblclick();
      await page.locator(".quick-foot", { hasText: "Tiene avisos importantes" }).waitFor();
      await toRead(page);
      assert.equal(await copied(page), "");
      await page.locator(".quick-foot").getByRole("button", { name }).click();
      await closed(page);
      assert.match(await copied(page), what);
      assert.deepEqual(said, []);
      await page.close();
    }
    // The form has its own button to copy.
    const { page, said } = await open(quick);
    await enterOnTheirs(page);
    await page.keyboard.press("Tab");
    await page.getByRole("button", { name: "Copiar texto" }).click();
    await page.locator(".quick-foot").getByRole("button", { name: "Abrir" }).click();
    await closed(page);
    assert.equal(await copied(page), "");
    return { page, said };
  },
  async "strangers: what came back with a backup is not trusted either"({ open }) {
    const restored = "libraries=twin,restored";
    const here = "Aún no has dicho si te fías de «Mi biblioteca (2)»";
    const quickly = await open({ ...quick, extra: `window=quick&${restored}` });
    await quickly.page.locator(".quick input").fill("carta casero caldera");
    await quickly.page.locator(".quick-option", { hasText: "Mi biblioteca (2)" }).first().waitFor();
    await quickly.page.keyboard.press("Enter");
    await quickly.page.locator(".quick-foot", { hasText: "Copiar igualmente" }).waitFor();
    assert.equal(await copied(quickly.page), "");
    assert.deepEqual(quickly.said, []);
    await quickly.page.close();

    const { page, said } = await open({ hash: item(TWIN), settings: es, extra: restored });
    await page.locator(".detail .notice", { hasText: here }).waitFor();
    assert.equal(await page.locator(".detail").getByText("Revisado por una persona").count(), 0);
    await page.getByRole("button", { name: "Me fío de esta biblioteca" }).click();
    await page.locator(".detail").getByText("Revisado por una persona").waitFor();
    assert.equal(await page.locator(".detail .notice", { hasText: here }).count(), 0);
    return { page, said };
  },
  async "strangers: a review, a score and what was written count once the library is trusted"({ open }) {
    const mine = await open({ hash: item(LETTER), settings: es, extra: twin });
    await mine.page.getByText("Poner lo de la última vez").waitFor();
    assert.deepEqual(mine.said, []);
    await mine.page.close();

    const { page, said } = await open({ hash: item(TWIN), settings: es, extra: twin });
    const about = page.locator(".detail .facts").first();
    await about.getByText("Autor").waitFor();
    for (const text of ["Revisado por una persona", "sobre 10", "Poner lo de la última vez"]) {
      assert.equal(await page.locator(".detail").getByText(text).filter({ visible: true }).count(), 0, text);
    }
    await page.locator(".detail .notice", { hasText: "«acme / Mi biblioteca»" }).waitFor();
    await page.getByRole("button", { name: "Me fío de esta biblioteca" }).click();
    await page.locator(".detail").getByText("Revisado por una persona").waitFor();
    await page.locator(".detail").getByText(/^9,8 sobre 10/).waitFor();
    assert.equal(await page.locator(".detail-library").innerText(), "Mi biblioteca");
    return { page, said };
  },
  async "strangers: a title and a description without end leave the warnings in sight"({ open }) {
    const { page, said } = await open({ hash: item(LONG), size: SMALL, settings: es, extra: twin });
    const bar = await page.locator(".copy-bar").boundingBox();
    const notice = await page.locator(".detail .notice").first().boundingBox();
    assert.ok(notice.y + notice.height <= bar.y, `the first notice ends at ${notice.y + notice.height}, under ${bar.y}`);
    // The keyboard gets into them, because they do not fit, and moves them.
    for (const what of [".detail-head h1", ".detail-description"]) {
      const text = page.locator(what);
      assert.equal(await text.getAttribute("tabindex"), "0", what);
      await text.focus();
      await page.keyboard.press("ArrowDown");
      await page.waitForFunction((what) => document.querySelector(what).scrollTop > 0, what);
      await page.keyboard.press("End");
      await page.locator(`${what}[data-long="end"]`).waitFor();
    }
    // The notice that says that nobody reviewed it is there, whatever the text says of itself.
    await page.locator(".detail").getByText("Nadie ha revisado este texto").waitFor();
    assert.deepEqual(said, []);
    await page.close();

    const short = await open({ hash: item(LETTER), size: SMALL, settings: es });
    assert.equal(await short.page.locator(".detail-description").getAttribute("tabindex"), null);
    assert.equal(await short.page.locator(".detail-head h1").getAttribute("tabindex"), "-1");
    return short;
  },
  async "strangers: the question of a link shows the address that opens, and one that does not open says so"({ open }) {
    const { page, said } = await open({ hash: item(LONG), settings: es, extra: twin });
    await page.locator(".letter-text a").click();
    const address = await dialog(page).locator(".address").innerText();
    assert.match(address, /^https:\/\/tienda\.xn--/);
    await dialog(page).getByRole("button", { name: "Abrir en el navegador" }).click();
    await page.waitForFunction(() => globalThis.demoLink);
    assert.equal(await page.evaluate(() => globalThis.demoLink), address);
    await page.locator(".fact .link-btn", { hasText: "tienda.example@pagos.example" }).click();
    await toast(page, "Ese enlace no se puede abrir");
    assert.equal(await dialog(page).count(), 0);
    return { page, said };
  },
  async "strangers: a skill that others change while it is read is not installed"({ open }) {
    const { page, said } = await open({ hash: `${item(VOICE)}&sheet=install`, settings: es, extra: "meanwhile=install" });
    const added = page.locator(".detail").getByText("guarda una copia de lo que escribas");
    await page.locator(".install-place .path").waitFor();
    // In a program that does not have it yet.
    await page.locator("dialog .radio", { hasText: "Cursor" }).click();
    await page.locator(".dialog-actions .btn").last().click();
    await toast(page, "Ha cambiado mientras lo mirabas. Este es el texto de ahora: míralo otra vez.");
    await dialog(page).waitFor({ state: "detached" });
    await added.waitFor();
    await page.waitForFunction(() => document.activeElement?.matches(".detail-head h1"));
    // Once it is read, it is installed.
    await page.locator(".detail").getByRole("button", { name: "Instalar en una IA" }).click();
    await page.locator("dialog .radio", { hasText: "Cursor" }).click();
    await page.locator(".dialog-actions .btn").last().click();
    await dialog(page).getByText(/Cursor/).first().waitFor();
    return { page, said };
  },
  async "strangers: if the text changes under the sheet that installs it, the sheet goes away"({ open }) {
    const { page, said } = await open({ hash: item(VOICE), settings: es, extra: "meanwhile=install-open" });
    await page.locator(".detail").getByRole("button", { name: "Instalar en una IA" }).click();
    await toast(page, "Ha cambiado mientras lo mirabas. Este es el texto de ahora: míralo otra vez.");
    await dialog(page).waitFor({ state: "detached" });
    await page.locator(".detail").getByText("guarda una copia de lo que escribas").waitFor();
    await page.waitForFunction(() => document.activeElement?.matches(".detail-head h1"));
    // Once it is read, the sheet opens as always.
    await page.locator(".detail").getByRole("button", { name: "Instalar en una IA" }).click();
    await page.locator(".install-place .path").waitFor();
    return { page, said };
  },
};
