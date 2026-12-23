// What somebody that the person does not know can write to look like another one, and what is said of it.

import { BIG, LETTER, QUICK, SMALL, dark, dialog, es, item, ja } from "../common.mjs";

const TWIN = "twin/prompts/respuesta-a-un-cliente";
const LONG = "twin/prompts/carta-al-casero";
const VOICE = "community/skills/escribir-con-tu-voz";
const twin = "libraries=twin";
const quick = "window=quick&libraries=twin";

/** Goes to the row of the library of somebody else and presses Enter on it. */
export const enterOnTheirs = async (page) => {
  await page.locator(".quick-option").first().waitFor();
  await page.locator(".quick input").fill("responder cliente queja");
  await page.locator(".quick-option", { hasText: "acme" }).first().waitFor();
  await page.keyboard.press("ArrowDown");
  await page.locator('.quick-option[aria-selected="true"]', { hasText: "acme" }).waitFor();
  await page.keyboard.press("Enter");
  await page.locator(".quick-foot .mood-warn .icon").waitFor();
};
const link = async (page) => {
  await page.locator(".letter-text a").click();
  await dialog(page).waitFor();
};
const cannotOpen = async (page) => {
  await page.locator(".fact .link-btn").first().click();
  await page.locator(".toast").waitFor();
};
const changed = async (page) => {
  await page.locator(".install-place .path").waitFor();
  await page.locator(".dialog-actions .btn").last().click();
  await page.locator(".toast").waitFor();
};

export default [
  ["strangers-quick-es", "", QUICK, es, (page) => page.locator(".quick input").fill("responder cliente queja"), quick],
  ["strangers-quick-doubt-es", "", QUICK, es, enterOnTheirs, quick],
  ["strangers-quick-doubt-dark", "", QUICK, { ...es, look: dark }, enterOnTheirs, quick],
  ["strangers-quick-doubt-ja", "", QUICK, ja, enterOnTheirs, quick],
  ["strangers-quick-doubt-pt", "", QUICK, { language: "pt-BR" }, enterOnTheirs, quick],
  ["strangers-quick-library-ja-dark", "", QUICK, { ...ja, look: dark }, async (page) => {
    await page.locator(".quick input").fill("週次");
    await page.locator(".quick-option").first().waitFor();
    await page.keyboard.press("Enter");
    await page.locator(".quick-careful.mood-warn").waitFor();
  }, "window=quick"],
  ["strangers-quick-form-es", "", QUICK, es, async (page) => {
    await enterOnTheirs(page);
    await page.keyboard.press("Tab");
    await page.locator(".quick-gaps textarea").first().fill("Panadería Sol");
    await page.keyboard.press("Control+Enter");
    await page.locator(".quick-careful.mood-warn").waitFor();
  }, quick],
  ["strangers-quick-restored-pt-dark", "", QUICK, { language: "pt-BR", look: dark }, async (page) => {
    await page.locator(".quick input").fill("responder cliente queja");
    await page.locator(".quick-option", { hasText: "Mi biblioteca (2)" }).first().waitFor();
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    await page.locator(".quick-careful.mood-warn").waitFor();
  }, "window=quick&libraries=twin,restored"],
  ["strangers-restored-ja-small", item(TWIN), SMALL, ja, null, "libraries=twin,restored"],
  ["strangers-item-es", item(TWIN), BIG, es, null, twin],
  ["strangers-item-mine-es", item(LETTER), BIG, es, null, twin],
  ["strangers-long-es", item(LONG), BIG, es, null, twin],
  ["strangers-long-small-ja", item(LONG), SMALL, ja, null, twin],
  ["strangers-long-small-dark-end", item(LONG), SMALL, { ...es, look: dark }, async (page) => {
    await page.locator(".detail-description[data-long]").focus();
    await page.keyboard.press("End");
    await page.locator('.detail-description[data-long="end"]').waitFor();
  }, twin],
  ["strangers-library-es", "#/library/twin", BIG, es, null, twin],
  ["strangers-libraries-es", "#/libraries", BIG, es, null, twin],
  ["strangers-link-es", item(LONG), BIG, es, link, twin],
  ["strangers-link-ja-small", item(LONG), SMALL, { ...ja, look: dark }, link, twin],
  ["strangers-link-no-es", item(LONG), BIG, es, cannotOpen, twin],
  ["strangers-link-no-ja", item(LONG), SMALL, ja, cannotOpen, twin],
  ["strangers-install-changed-es", `${item(VOICE)}&sheet=install`, BIG, es, changed, "meanwhile=install"],
  ["strangers-install-changed-ja-small", `${item(VOICE)}&sheet=install`, SMALL, ja, changed, "meanwhile=install"],
];
