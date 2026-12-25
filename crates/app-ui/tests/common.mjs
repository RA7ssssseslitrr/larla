// What several pictures and flows share.

export const BIG = { width: 1280, height: 800 };
export const SMALL = { width: 900, height: 600 };
export const WIDE = { width: 1600, height: 1000 };
export const QUICK = { width: 720, height: 460 };
export const es = { language: "es" };
/** With the list beside the text that is open. */
export const inLines = { ...es, layout: { view: "list" } };
export const ja = { language: "ja" };
export const dark = { mode: "dark" };
export const item = (id) => `#/browse?item=${encodeURIComponent(id)}`;
export const LETTER = "personal/prompts/respuesta-a-un-cliente";

/** Writes in the first blank of an open item. */
export async function write(page) {
  const gaps = page.locator(".letter .gap");
  await gaps.first().click();
  await page.keyboard.type("Marta");
}

/** Copies the open item and returns what was copied. */
export async function copy(page) {
  await page.locator(".copy-button button").click();
  await page.locator(".copy-button.copied").waitFor();
  return page.evaluate(() => globalThis.demoCopied ?? "");
}

export const button = (where, name) => where.getByRole("button", { name, exact: true });
export const dialog = (page) => page.locator("dialog[open]");
export const toast = (page, text) => page.locator(".toast", { hasText: text }).waitFor();
/** What the demo copied the last time. */
export const copied = (page) => page.evaluate(() => globalThis.demoCopied ?? "");
/** Opens what the page of a library has folded at the end. */
export const more = (page) => page.locator(".page-column > .fold > summary").click();
/** Waits until the keyboard is there, by its text. */
export const at = (page, text) => page.waitForFunction((text) => document.activeElement?.innerText?.includes(text), text);

/** Goes with the tabulator to the first control that has this text or this name. */
export async function tab(page, name) {
  for (let i = 0; i < 80; i++) {
    const here = await page.evaluate(() => {
      const e = document.activeElement;
      return e?.getAttribute("aria-label") || e?.innerText?.trim() || e?.labels?.[0]?.innerText?.trim() || "";
    });
    if (here.startsWith(name)) return;
    await page.keyboard.press("Tab");
  }
  throw new Error(`the keyboard does not arrive at «${name}»`);
}
