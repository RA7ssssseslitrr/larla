// What is half written: it is kept at each letter, and the way back to it is in Home and in the page of its text.

import assert from "node:assert/strict";
import { LETTER, button, dialog, es, item, toast } from "../common.mjs";

const settings = es;
const edit = (id) => `#/edit/${id}`;
const field = (page, name) => page.locator(`[data-field="${name}"] :is(input, textarea)`).first();
const block = (page) => page.locator(".home-block", { hasText: "A medias" });
const line = (page, title) => block(page).locator(".row", { hasText: title });
const kept = (page) => page.evaluate(() => Object.keys(localStorage).filter((k) => k.startsWith("draft ")));
/** Leaves something half written in those places, each one a minute older than the one before. */
const leave = (page, all) => page.evaluate((all) => {
  const model = JSON.parse(localStorage.getItem(Object.keys(localStorage).find((k) => k.startsWith("draft "))));
  all.forEach(([key, title, library = "personal"], n) => {
    const [, a, b, c] = key.split(" ");
    const kind = a === "new" ? b : { prompts: "prompt", skills: "skill", guides: "guide" }[b.split("/")[0]];
    const form = { ...model.form, title, body: `${title}.`, lang: c ?? "es", kind };
    localStorage.setItem(key, JSON.stringify({ ...model, form, library, at: model.at - 60 * (n + 1) }));
  });
}, all);
/** Goes to another place from zero, as when the program starts again: nothing gives time to save. */
const startAgain = async (page, hash) => {
  await page.evaluate((hash) => { history.replaceState(null, "", `${location.pathname}${location.search}${hash}`); }, hash);
  page.once("dialog", (d) => d.accept());
  await page.reload();
  await page.locator(".content").waitFor();
  await page.waitForFunction(() => !document.querySelector(".skeleton"));
};
/** Something new with a title, that is what the others are copied from. */
const half = async (open, extra = "") => {
  const { page, said } = await open({ hash: "#/new?kind=prompt", settings, extra });
  await field(page, "title").fill("Pedir la harina");
  return { page, said };
};

export default {
  async "half written: every letter is kept, and Home takes the person back to it"({ open }) {
    const { page, said } = await open({ hash: "#/new?kind=prompt", settings });
    await field(page, "title").fill("Pedir la harina");
    await field(page, "body").focus();
    await page.keyboard.type("Escribe al moli");
    // Right after the last letter, with no time for anything else.
    assert.match(await page.evaluate(() => localStorage.getItem("draft new prompt")), /Escribe al moli"/);
    await startAgain(page, "");
    assert.match(await line(page, "Pedir la harina").textContent(), /Nuevo prompt · /);
    await button(line(page, "Pedir la harina"), "Seguir escribiendo").click();
    await page.getByText("Tenías cambios sin guardar").waitFor();
    assert.equal(await field(page, "body").inputValue(), "Escribe al moli");
    await page.keyboard.press("Control+s");
    await page.locator(".copy-status.good").waitFor();
    assert.deepEqual(await kept(page), []);
    await page.locator(".sidebar a", { hasText: "Inicio" }).click();
    await page.locator(".wish input").waitFor();
    assert.equal(await block(page).count(), 0);
    return { page, said };
  },

  async "half written: Home shows three at most, and throwing one away asks"({ open }) {
    const { page, said } = await half(open);
    await leave(page, [
      [`draft ${LETTER.replace("/", " ")} es`, "La carta"],
      ["draft new skill", "Contestar reseñas"],
      ["draft new guide", ""],
      ["draft personal guides/no-esta es", "Una guía que ya no está"],
    ]);
    await startAgain(page, "");
    assert.deepEqual(await block(page).locator(".row-title").allTextContents(), ["Pedir la harina", "La carta", "Contestar reseñas"]);
    await button(block(page), "Ver 2 más").focus();
    await page.keyboard.press("Enter");
    await line(page, "Una guía que ya no está").waitFor();
    assert.equal(await line(page, "Sin título").count(), 1);
    // The keyboard goes on at the first one that was hidden.
    await page.waitForFunction(() => document.activeElement?.closest(".row")?.textContent.includes("Sin título"));

    const bin = button(line(page, "Contestar reseñas"), "Descartar «Contestar reseñas»");
    await bin.click();
    await dialog(page).getByText("no se ha guardado nunca").waitFor();
    await page.keyboard.press("Escape");
    await dialog(page).waitFor({ state: "detached" });
    assert.equal((await kept(page)).length, 5);
    await bin.click();
    await button(dialog(page), "Descartar").click();
    await line(page, "Contestar reseñas").waitFor({ state: "detached" });
    assert.equal((await kept(page)).length, 4);
    return { page, said };
  },

  async "half written: the page of a text shows what is saved, and says that there is more"({ open }) {
    const { page, said } = await open({ hash: edit(LETTER), settings });
    await field(page, "title").fill("La carta a medias");
    await startAgain(page, item(LETTER));
    const notice = page.locator(".detail .notice", { hasText: "Aquí dejaste cambios sin guardar" });
    await notice.waitFor();
    assert.match(await page.locator(".detail h1").textContent(), /Responder a un cliente que se queja/);
    await button(notice, "Seguir escribiendo").click();
    assert.equal(await field(page, "title").inputValue(), "La carta a medias");
    // A translation that was never saved is not in the list of languages of the text, but it is said here too.
    await leave(page, [[`draft ${LETTER.replace("/", " ")} en`, "A reply"]]);
    await startAgain(page, item(LETTER));
    await button(notice, "Descartar").click();
    await dialog(page).getByText("Se perderán los cambios que no guardaste en «La carta a medias».").waitFor();
    await button(dialog(page), "Descartar").click();
    await notice.waitFor({ state: "detached" });
    assert.equal((await kept(page)).length, 1);
    await startAgain(page, item(LETTER));
    await page.locator(".detail .notice", { hasText: "Dejaste sin guardar el texto en English" }).waitFor();
    return { page, said };
  },

  async "half written: looking at it does not make it of today"({ open }) {
    const { page, said } = await half(open);
    await page.evaluate(() => {
      const kept = JSON.parse(localStorage.getItem("draft new prompt"));
      localStorage.setItem("draft new prompt", JSON.stringify({ ...kept, at: kept.at - 7200 }));
    });
    await startAgain(page, "");
    const when = () => line(page, "Pedir la harina").textContent();
    assert.match(await when(), /hace 2 horas/);
    await button(line(page, "Pedir la harina"), "Seguir escribiendo").click();
    await page.getByText("Son de hace 2 horas").waitFor();
    await page.waitForTimeout(700);
    await startAgain(page, "");
    assert.match(await when(), /hace 2 horas/);
    // Writing does.
    await button(line(page, "Pedir la harina"), "Seguir escribiendo").click();
    await field(page, "body").fill("Diez sacos");
    await startAgain(page, "");
    assert.match(await when(), /ahora mismo/);
    return { page, said };
  },

  async "half written: of a text that was deleted, it goes on as a new one"({ open }) {
    const { page, said } = await half(open);
    await leave(page, [["draft personal guides/no-esta es", "Una guía que ya no está"]]);
    await startAgain(page, "");
    await button(line(page, "Una guía que ya no está"), "Seguir escribiendo").click();
    await page.getByText("El texto que cambiabas ya no está").waitFor();
    assert.equal(await field(page, "title").inputValue(), "Una guía que ya no está");
    // The program closes again before it is saved: it is still in its place, and the other new one in its own.
    await field(page, "title").fill("Una guía recuperada");
    assert.equal((await kept(page)).length, 2);
    await page.keyboard.press("Control+s");
    await page.waitForFunction(() => decodeURIComponent(location.hash).includes("/edit/personal/guides/una-guia-recuperada"));
    assert.deepEqual(await kept(page), ["draft new prompt"]);
    return { page, said };
  },

  async "half written: of a library that cannot be opened, or changed any more, it is saved in another one"({ open }) {
    const { page, said } = await half(open, "libraries=broken&team=reader");
    await leave(page, [
      ["draft rota prompts/precios es", "Los precios", "rota"],
      ["draft team prompts/weekly-report es", "El informe", "team"],
    ]);
    const notice = page.locator(".editor-write .notice", { hasText: "Al guardarlo será un texto nuevo" });
    await startAgain(page, "");
    await button(line(page, "Los precios"), "Seguir escribiendo").click();
    await notice.waitFor();
    assert.match(await notice.textContent(), /Notas antiguas/);
    await startAgain(page, "");
    await button(line(page, "El informe"), "Seguir escribiendo").click();
    await notice.waitFor();
    assert.match(await notice.textContent(), /Ventas · Panadería Sol/);
    assert.equal(await field(page, "title").inputValue(), "El informe");
    // Neither of the two is offered to write in.
    assert.match(await page.locator(".editor-place").textContent(), /Mi biblioteca/);
    assert.equal(await page.locator(".editor-place select").count(), 0);
    await button(page.locator(".content"), "Guardar y cerrar").click();
    await toast(page, "Guardado en «Mi biblioteca»");
    assert.deepEqual((await kept(page)).sort(), ["draft new prompt", "draft rota prompts/precios es"]);
    // Something new that was going there goes where the screen says.
    await leave(page, [["draft new guide", "Los hornos", "rota"]]);
    await startAgain(page, "");
    await button(line(page, "Los hornos"), "Seguir escribiendo").click();
    assert.match(await page.locator(".editor-place").textContent(), /Mi biblioteca/);
    await button(page.locator(".content"), "Guardar y cerrar").click();
    await toast(page, "Guardado en «Mi biblioteca»");
    return { page, said };
  },

  async "half written: saving a text as new leaves alone another new one"({ open }) {
    const { page, said } = await half(open, "meanwhile=deleted");
    await startAgain(page, edit(LETTER));
    await field(page, "title").fill("El mío");
    await button(page.locator(".content"), "Guardar y cerrar").click();
    await button(dialog(page), "Guardarlo como nuevo").click();
    await page.locator(".detail h1", { hasText: "El mío" }).waitFor();
    assert.deepEqual(await kept(page), ["draft new prompt"]);
    return { page, said };
  },
};
