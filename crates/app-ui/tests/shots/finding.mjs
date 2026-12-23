// The menu of what is new, a kind without texts, Ctrl+K, and what is said of other places.

import { BIG, SMALL, dark, es, item, ja } from "../common.mjs";

const VOICE = "community/skills/escribir-con-tu-voz";
const pt = { language: "pt-BR" };
const menu = (page) => page.locator(".btn-new, .btn-new button").first().click();
const search = (text) => async (page) => {
  await page.keyboard.press("Control+k");
  await page.locator(".palette input").fill(text);
  await page.waitForTimeout(200);
};
/** Goes to Home on the day whose tip is the one of the quick window. */
const tip = async (page) => {
  await page.clock.install();
  for (let day = 0; day < 5; day++) {
    await page.clock.setFixedTime(new Date(Date.UTC(2026, 0, 5 + day)));
    await page.evaluate(() => { location.hash = "#/settings"; });
    await page.locator(".tip").waitFor({ state: "detached" });
    await page.evaluate(() => { location.hash = "#/"; });
    await page.locator(".tip").waitFor();
    if ((await page.locator(".tip").textContent()).includes("--quick")) return page.locator(".tip").scrollIntoViewIfNeeded();
  }
  throw new Error("Home does not say it on any day");
};

/** The one that the AI programs of the demo have. */
const spanish = async (page) => {
  await page.locator(".detail-head").getByRole("button", { name: "English" }).click();
  await page.locator("[popover] button", { hasText: "Español" }).click();
  await page.locator(".detail .notice").waitFor();
};

export default [
  ["finding-new-es", "", BIG, es, menu],
  ["finding-new-ja-dark", "", SMALL, { ...ja, look: dark }, menu],
  ["finding-kind-es", "#/browse?kind=plugin", BIG, es],
  ["finding-kind-pt-dark", "#/browse?kind=flow&library=community", SMALL, { ...pt, look: dark }],
  ["finding-deleted-es", "", BIG, es, search("papelera")],
  ["finding-deleted-ja", "", SMALL, ja, search("ゴミ箱")],
  ["finding-settings-en-dark", "", BIG, { language: "en", look: dark }, search("settings")],
  ["finding-old-es", item(VOICE), BIG, es],
  ["finding-old-pt-dark", item(VOICE), SMALL, { ...pt, look: dark }, spanish],
  ["finding-keys-es", "#/settings/shortcuts", BIG, es, null, "system=wayland"],
  ["finding-keys-ja-dark", "#/settings/shortcuts", SMALL, { ...ja, look: dark }, null, "system=wayland"],
  ["finding-hand-pt", "#/settings/general", SMALL, pt, null, "system=wayland"],
  ["finding-hand-en", "#/settings/general", BIG, { language: "en" }],
  ["finding-tip-es", "", BIG, es, tip, "system=wayland"],
  ["finding-tip-ja", "", SMALL, ja, tip, "system=wayland"],
];
