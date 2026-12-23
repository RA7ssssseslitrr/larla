// What is half written: in Home, in the page of its text, and the editor when it cannot go back to its place.

import { BIG, LETTER, SMALL, dark, es, item, ja } from "../common.mjs";

/** Leaves something half written in those places and goes to `hash`, as when the program starts again. */
const leave = (hash, all) => async (page) => {
  await page.evaluate(([hash, all]) => {
    const meta = JSON.parse(localStorage.getItem("draft new prompt"));
    localStorage.removeItem("draft new prompt");
    all.forEach(([key, title, library = "personal"], n) => {
      const form = { ...meta.form, title, body: `${title}.` };
      localStorage.setItem(key, JSON.stringify({ ...meta, form, library, at: meta.at - 3600 * (n + 1) }));
    });
    history.replaceState(null, "", `${location.pathname}${location.search}${hash}`);
  }, [hash, all]);
  page.once("dialog", (d) => d.accept());
  await page.reload();
  await page.locator(".content").waitFor();
  await page.waitForFunction(() => !document.querySelector(".skeleton"));
};
const letter = (lang = "es") => `draft ${LETTER.replace("/", " ")} ${lang}`;
const many = [
  [letter(), "Responder a un cliente que se queja de un pedido que llegó tarde y además equivocado"],
  ["draft new skill", "Contestar reseñas"],
  ["draft new guide", ""],
  ["draft personal guides/no-esta es", "Una guía que ya no está"],
];
const some = [[letter("ja"), "お客様への返信"], ["draft new skill", ""]];
const start = "#/new?kind=prompt";
const title = (then) => async (page) => {
  await page.locator('[data-field="title"] input').fill("x");
  await then(page);
};

export default [
  ["half-home-es", start, BIG, es, title(leave("", many))],
  ["half-home-es-dark-small", start, SMALL, { ...es, look: dark }, title(leave("", many))],
  ["half-home-ja", start, BIG, ja, title(leave("", some))],
  ["half-home-en", start, BIG, { language: "en" }, title(leave("", many.slice(0, 1)))],
  ["half-home-pt", start, SMALL, { language: "pt-BR" }, title(leave("", many.slice(1, 3)))],
  ["half-page-es", start, BIG, es, title(leave(item(LETTER), many))],
  ["half-page-ja-dark", start, SMALL, { ...ja, look: dark }, title(leave(item(LETTER), some))],
  ["half-throw-es", start, BIG, es, title(async (page) => {
    await leave("", many)(page);
    await page.locator(".home-block .icon-btn").first().click();
    await page.locator("dialog[open]").waitFor();
  })],
  ["half-gone-es", start, BIG, es, title(leave("#/edit/personal/guides/no-esta?lang=es", many))],
  ["half-closed-pt", start, SMALL, { language: "pt-BR" }, title(leave("#/edit/rota/guides/precios?lang=es", [["draft rota guides/precios es", "Os preços", "rota"]])), "libraries=broken"],
];
