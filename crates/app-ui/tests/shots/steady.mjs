// What the window does while it waits, where the notices go, and what is seen when it breaks.

import { BIG, LETTER, SMALL, dark, dialog, es, item, ja } from "../common.mjs";

const EDIT = `#/edit/${LETTER}`;
const title = (page) => page.locator('[data-field="title"] input');
/** As the program does when it stops. A flow breaks it for real, which also writes in the console. */
const breaks = (page) => page.evaluate(() => document.documentElement.setAttribute("data-broken", ""));
/** The first load, once the screen is there and what goes in it is not. */
async function loading(page) {
  await page.reload();
  await page.locator(".side-link").first().waitFor({ timeout: 60_000 });
}
/** A notice with something to do, in the editor: somebody changed the text meanwhile, and theirs is the one that stays. */
async function notice(page) {
  await title(page).fill("Contestar a un cliente enfadado");
  await page.keyboard.press("Control+s");
  await dialog(page).locator(".dialog-actions button").first().waitFor();
  await dialog(page).getByRole("button", { name: /Dejar el otro|相手/ }).click();
  await page.locator(".toast").waitFor();
}
const reader = `${item(LETTER)}&sheet=propose`;

export default [
  ["steady-loading", "", BIG, es, loading, "slow=1200"],
  ["steady-loading-list-dark", "#/browse", BIG, { ...es, look: dark }, loading, "slow=1200"],
  ["steady-broken", EDIT, BIG, es, breaks],
  ["steady-broken-ja-small", EDIT, SMALL, { ...ja, look: dark }, breaks],
  ["steady-notice-small", EDIT, SMALL, { ...es, look: { text_size: 130 } }, notice, "meanwhile=changed"],
  ["steady-organization", reader, BIG, es, null, "team=reader,whole"],
  ["steady-organization-copy", reader, BIG, { ...es, look: dark }, null, "team=whole"],
  ["steady-organization-ja", reader, SMALL, ja, null, "team=reader,whole"],
  ["steady-exact-needs", "#/proposal/team/20", BIG, es, (page) => page.locator(".exact").scrollIntoViewIfNeeded()],
  ["steady-exact-needs-ja", "#/proposal/team/20", SMALL, ja, (page) => page.locator(".exact").scrollIntoViewIfNeeded()],
];
