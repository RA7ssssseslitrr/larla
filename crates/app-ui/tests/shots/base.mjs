// The frame of the program, home, the list, the item, the palette, the quick window and the look.

import { BIG, LETTER, QUICK, SMALL, WIDE, copy, dark, es, inLines, item, ja, write } from "../common.mjs";

export default [
  ["home-es-light", "", BIG, es],
  ["home-es-dark", "", BIG, { ...es, look: dark }],
  ["home-ja-light", "", BIG, ja],
  ["home-en-light", "", BIG, { language: "en" }],
  ["home-pt-dark", "", BIG, { language: "pt-BR", look: dark }],
  ["home-es-small", "", SMALL, es],
  ["home-search", "", BIG, es, (page) => page.locator(".wish input").fill("contestar a un cliente enfadado")],
  ["home-search-nothing", "", BIG, es, (page) => page.locator(".wish input").fill("zzzz qqqq")],
  ["list-es-light", "#/browse", BIG, inLines],
  ["list-es-dark", "#/browse", BIG, { ...es, look: dark }],
  ["list-ja-light", "#/browse", BIG, { ...inLines, ...ja }],
  ["list-es-small", "#/browse", SMALL, inLines],
  ["list-cards", "#/browse", BIG, es],
  ["list-cards-ja-dark", "#/browse", BIG, { ...ja, look: dark }],
  ["list-cards-small", "#/browse", SMALL, { language: "pt-BR" }],
  ["list-table", "#/browse", BIG, { ...es, layout: { view: "table" } }],
  ["list-table-small", "#/browse", SMALL, { ...es, layout: { view: "table" } }],
  ["list-filters", "#/browse?kind=prompt", BIG, es, (page) => page.locator(".list-tools .btn, .list-tools .icon-btn").last().click()],
  ["list-nothing", "#/browse?q=zzzzqqq&kind=agent", BIG, es],
  ["list-empty-library", "#/browse?library=personal", BIG, es, null, "start=empty"],
  ["item-es-light", item(LETTER), BIG, inLines],
  ["item-es-dark", item(LETTER), BIG, { ...es, look: dark }],
  ["item-es-wide", item(LETTER), WIDE, es],
  ["item-es-small", item(LETTER), SMALL, es],
  ["item-es-filled", item(LETTER), BIG, es, write],
  // What was left blank is copied as a blank, so that it can be seen; what was written, in all its places.
  ["item-es-copied", item(LETTER), BIG, es, async (page) => {
    await write(page);
    const text = await copy(page);
    if (!text.includes("Marta") || !text.includes("{{solución}}")) throw new Error(`copied: ${text}`);
  }],
  ["item-es-finished", item(LETTER), BIG, { ...es, look: dark }, async (page) => {
    const values = ["Marta <b>", "Llega tarde.\n{{solución}}", "Un vale de 10 €"];
    for (const value of values) {
      await page.locator(".letter .gap:empty").first().click();
      await page.keyboard.insertText(value);
    }
    const text = await copy(page);
    if (!values.every((value) => text.includes(value))) throw new Error(`copied: ${text}`);
    if (await page.locator(".letter b").count()) throw new Error("what was written became a tag");
  }],
  ["item-es-form", item(LETTER), BIG, es, (page) => page.locator(".gaps-bar .segment").last().click()],
  ["item-ja-light", item("team/prompts/weekly-report"), BIG, ja],
  ["item-en-light", item("team/prompts/weekly-report"), BIG, { language: "en" }],
  ["item-pt-small", item("team/prompts/weekly-report"), SMALL, { language: "pt-BR" }],
  ["item-ja-small", item("team/prompts/weekly-report"), SMALL, { ...ja, look: dark }],
  ["item-agent-warnings", item("team/agents/revisor-de-propuestas"), WIDE, es],
  ["item-long-title", item("personal/processes/preparar-una-reunion"), SMALL, es],
  ["item-menu", item(LETTER), BIG, es, (page) => page.locator(".detail-actions .icon-btn").last().click()],
  ["item-delete", `${item(LETTER)}&sheet=delete`, BIG, es],
  ["palette", "", BIG, es, async (page) => {
    await page.keyboard.press("Control+k");
    await page.locator(".palette input").fill("reunión");
    await page.locator(".palette-option").first().waitFor();
  }],
  ["quick-es", "", QUICK, es, (page) => page.locator(".quick input").fill("cliente"), "window=quick"],
  ["quick-fill", "", QUICK, es, async (page) => {
    await page.locator(".quick input").fill("respuesta cliente");
    await page.locator(".quick-option").first().waitFor();
    await page.keyboard.press("Tab");
    await page.locator(".gap-field").first().waitFor();
  }, "window=quick"],
  ["quick-ja-dark", "", QUICK, { ...ja, look: dark }, null, "window=quick"],
  ["settings-es", "#/settings/look", BIG, es],
  ["settings-pt", "#/settings/look", BIG, { language: "pt-BR" }],
  ["settings-ja", "#/settings/look", BIG, { ...ja, look: dark }],
  ["settings-small", "#/settings/look", SMALL, { ...es, look: dark }],
  ["picture-light", item(LETTER), BIG, { ...es, look: { background: { kind: "picture", see_through: 35 } } }],
  ["picture-dark", "", BIG, { ...es, look: { mode: "dark", background: { kind: "picture", see_through: 45 } } }],
  ["look-forest-waves", "", BIG, { ...es, look: { theme: "forest", background: { kind: "built_in", name: "waves", see_through: 30 } } }],
  ["look-plum-roomy", item(LETTER), BIG, { ...es, look: { theme: "plum", density: "roomy", corners: "round", font: "serif", text_size: 115 } }],
  ["look-contrast", "#/browse", BIG, { ...es, look: { theme: "contrast", mode: "dark", density: "compact" } }],
  ["look-text-160", item(LETTER), SMALL, { ...es, look: { text_size: 160 } }],
  ["gallery", "#/gallery", { width: 1280, height: 3000 }, { language: "en" }],
  ["gallery-dark", "#/gallery", { width: 1280, height: 3000 }, { language: "en", look: dark }],
];
