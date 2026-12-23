// What a person should know about a text before using it, installing it or taking it out, and what others did to it.

import { BIG, LETTER, QUICK, SMALL, WIDE, dark, es, item, ja } from "../common.mjs";

const VOICE = "community/skills/escribir-con-tu-voz";
const STRANGER = "team/skills/publicar-ofertas";
const PAYSLIP = "community/prompts/entender-nomina-es";
const ai = { enabled: true, libraries: ["personal", "community"], write_to: "personal" };
const stranger = "skill=stranger";

const over = (selector) => async (page) => {
  await page.locator(selector).first().waitFor();
  await page.locator(selector).first().evaluate((e) => e.scrollIntoView({ block: "center" }));
};
const ready = (page) => page.locator(".install-place .path").waitFor();
const trusted = async (page) => {
  await page.locator(".dialog-actions .btn-primary").click();
  await page.locator(".dialog .mood-warn", { has: page.locator(".notice-title") }).first().waitFor({ state: "detached" }).catch(() => {});
  await ready(page);
};
const inLanguage = (name) => async (page) => {
  await trusted(page);
  await page.locator(".dialog select").selectOption({ label: name });
  await page.locator(".dialog .always-read").waitFor();
};
const program = (name) => over(`.program:has-text("${name}")`);
const replaceInList = async (page) => {
  await over(".installed")(page);
  await page.locator(".installed-item", { hasText: "tu-voz" }).or(page.locator(".installed-item", { hasText: "Codex" })).first().waitFor();
  await page.locator(".installed-item .btn").last().click();
  await page.locator("dialog[open]").waitFor();
};
const choose = (name) => async (page) => {
  await ready(page);
  await page.locator(".radio", { hasText: name }).click();
  await page.locator(".dialog .install-choices .notice").waitFor();
};
const to = (library) => async (page) => {
  await page.locator(".place", { hasText: library }).click();
};

const noCredit = (library) => async (page) => {
  await to(library)(page);
  await page.locator(".dialog-actions .btn-primary").click();
  await page.locator(".toast.mood-warn").waitFor();
};

export default [
  // What an AI loads in every conversation, and what other pages do not show.
  ["texts-always-es", item(STRANGER), WIDE, es, null, stranger],
  ["texts-always-dark", item(STRANGER), WIDE, { ...es, look: dark }, null, stranger],
  ["texts-always-ja-small", item(STRANGER), SMALL, { ...ja, look: dark }, over(".always-read"), stranger],
  ["texts-always-no-needs", item(VOICE), WIDE, { language: "pt-BR" }],
  ["texts-unseen-es", item(STRANGER), BIG, es, over(".unseen-note"), stranger],
  ["texts-unseen-dark", item(STRANGER), BIG, { ...es, look: dark }, over(".unseen-note"), stranger],
  ["texts-unseen-ja-small", item(STRANGER), SMALL, ja, async (page) => {
    await page.locator(".detail-head button", { hasText: "English" }).click();
    await page.getByRole("menuitem", { name: /Español/ }).or(page.getByRole("menuitemradio", { name: /Español/ })).first().click();
    await over(".unseen-note")(page);
  }, stranger],
  ["texts-unseen-contrast", item(STRANGER), BIG, { ...es, look: { theme: "contrast", mode: "dark" } }, over(".unseen-note"), stranger],
  ["texts-unseen-editor", `#/edit/${STRANGER}`, WIDE, es, over(".unseen-note"), stranger],
  ["texts-editor-needs", `#/edit/${STRANGER}`, BIG, es, over('[data-field="compatibility"]'), stranger],
  ["texts-editor-needs-ja", `#/edit/${STRANGER}`, SMALL, { ...ja, look: dark }, over('[data-field="compatibility"]'), stranger],
  ["texts-list-beside", "#/ai", BIG, { ...es, ai }, async (page) => {
    await over(".installed")(page);
    await page.locator(".installed-item .btn").first().click();
    await page.locator("dialog[open]").waitFor();
  }, "ai=beside"],
  ["texts-install-untrusted", `${item(STRANGER)}&sheet=install`, BIG, es, ready, stranger],
  ["texts-install-es", `${item(STRANGER)}&sheet=install`, BIG, es, trusted, stranger],
  ["texts-install-english", `${item(STRANGER)}&sheet=install`, BIG, es, inLanguage("English"), stranger],
  ["texts-install-ja-small", `${item(STRANGER)}&sheet=install`, SMALL, { ...ja, look: dark }, async (page) => {
    await trusted(page);
    await over(".dialog .always-read")(page);
  }, stranger],

  // Found by what is inside.
  ["texts-found-inside", "#/browse?q=firma%20preside", BIG, es],
  ["texts-found-inside-quick", "", QUICK, { ...es, look: dark }, async (page) => {
    await page.keyboard.type("firma preside");
    await page.locator(".quick-option").first().waitFor();
  }, "window=quick"],

  // Nobody has looked at it.
  ["texts-not-reviewed", item(PAYSLIP), WIDE, es],
  ["texts-not-reviewed-ja-dark", item(PAYSLIP), SMALL, { ...ja, look: dark }, over(".detail .mood-warn")],
  ["texts-marks-list", "#/browse?library=personal", BIG, es, null, "by_ai=1"],
  ["texts-marks-list-ja-dark", "#/browse?library=personal", SMALL, { ...ja, look: dark }, null, "by_ai=1"],
  ["texts-marks-cards", "#/browse?library=personal", BIG, { ...es, layout: { view: "cards" } }, null, "by_ai=1"],
  ["texts-marks-table", "#/browse?library=personal", BIG, { ...es, layout: { view: "table" } }, null, "by_ai=1"],
  ["texts-marks-versions", `#/versions/${LETTER}`, BIG, { ...es, look: dark }, null, "by_ai=1"],
  ["texts-marks-quick", "", QUICK, es, (page) => page.locator(".quick input").fill("respuesta"), "window=quick&by_ai=1"],
  ["texts-marks-quick-ja-dark", "", QUICK, { ...ja, look: dark }, null, "window=quick&by_ai=1"],
  ["texts-marks-quick-fill", "", QUICK, es, async (page) => {
    await page.locator(".quick input").fill("respuesta cliente");
    await page.locator(".quick-option").first().waitFor();
    await page.keyboard.press("Tab");
    await page.locator(".gap-field").first().waitFor();
  }, "window=quick&by_ai=1"],

  // The programs with AI.
  ["texts-other-folder", "#/ai", BIG, { ...es, ai }, program("Codex"), "ai=elsewhere"],
  ["texts-other-folder-dark", "#/ai", BIG, { ...es, ai, look: dark }, program("Codex"), "ai=elsewhere"],
  ["texts-other-folder-ja-small", "#/ai", SMALL, { ...ja, ai }, program("Codex"), "ai=elsewhere"],
  ["texts-other-folder-off", "#/ai", BIG, es, program("Codex"), "ai=elsewhere"],
  ["texts-other-folder-gone", "#/ai", BIG, es, async (page) => {
    const codex = page.locator(".program", { hasText: "Codex" });
    await codex.locator(".program-line .btn").first().click();
    await codex.locator(".badge").waitFor({ state: "detached" });
  }, "ai=elsewhere"],
  ["texts-copies", "#/ai", BIG, { ...es, ai }, async (page) => {
    const claude = page.locator(".program", { hasText: "Claude Desktop" });
    await claude.locator(".fold summary").click();
    await claude.scrollIntoViewIfNeeded();
  }],
  ["texts-old-name-sheet", `${item(VOICE)}&sheet=install`, BIG, es, choose("Codex"), "ai=renamed"],
  ["texts-old-name-sheet-ja", `${item(VOICE)}&sheet=install`, SMALL, { ...ja, look: dark }, choose("Codex"), "ai=renamed"],
  ["texts-beside-sheet-small", `${item(VOICE)}&sheet=install`, SMALL, { ...ja, look: dark }, async (page) => {
    await ready(page);
    await page.locator(".dialog-actions .btn").last().click();
    await page.locator(".dialog-actions .btn-danger").waitFor();
  }, "ai=beside"],
  ["texts-install-name-taken", `${item("community/agents/agente-depurador")}&sheet=install`, SMALL, { ...ja, look: dark }, async (page) => {
    await ready(page);
    await page.locator(".dialog-actions .btn-primary").click();
    await page.locator("dialog .notice").waitFor();
  }],
  ["texts-old-name-list", "#/ai", BIG, { ...es, ai }, replaceInList, "ai=renamed"],
  ["texts-beside-sheet", `${item(VOICE)}&sheet=install`, BIG, es, async (page) => {
    await ready(page);
    await page.locator(".dialog-actions .btn").last().click();
    await page.locator(".dialog-actions .btn-danger").waitFor();
  }, "ai=beside"],

  // In and out.
  ["texts-import-many", "#/import", BIG, es, async (page) => {
    await page.locator(".row-button").first().click();
    await page.locator(".import-bar").waitFor();
    await page.locator(".fold summary").last().click();
    await page.locator(".page").evaluate((p) => p.scrollTo(0, p.scrollHeight));
  }, "import=many"],
  ["texts-export-stranger", `${item(STRANGER)}&sheet=export`, BIG, es, null, stranger],
  ["texts-export-stranger-ja", `${item(STRANGER)}&sheet=export`, SMALL, { ...ja, look: dark }, null, stranger],
  ["texts-copy-by-ai", `${item(LETTER)}&sheet=my-version`, BIG, es, to("Ventas"), "by_ai=1"],
  ["texts-copy-by-ai-ja", `${item(LETTER)}&sheet=my-version`, SMALL, { ...ja, look: dark }, (page) => page.locator(".place").last().click(), "by_ai=1"],
  ["texts-copy-by-ai-halfway", `${item(LETTER)}&sheet=my-version`, BIG, { ...es, look: dark }, async (page) => {
    await to("Recetas de casa")(page);
    await page.locator(".dialog-actions .btn-primary").click();
    await page.locator("dialog .notice").waitFor();
  }, "by_ai=1&libraries=local,arrived"],
  ["texts-copy-no-credit", `${item(STRANGER)}&sheet=my-version`, BIG, es, noCredit("Recetas de casa"), `${stranger}&team=reader&libraries=local`],
  ["texts-copy-no-credit-ja", `${item(STRANGER)}&sheet=my-version`, SMALL, { ...ja, look: dark }, noCredit("Recetas de casa"), `${stranger}&team=reader&libraries=local`],

  // Somebody else changed the collection while it was open.
  ["texts-collection-changed-first", "#/collection/personal%2Flunes", BIG, es, async (page) => {
    await page.locator(".sortable-row").first().waitFor();
    await page.locator(".page-actions .icon-btn").click();
    await page.getByRole("menuitem").last().click();
    await page.locator(".toast").waitFor();
  }, "meanwhile=collection"],
  ["texts-collection-marks", "#/collection/personal%2Flunes", BIG, es, null, "by_ai=1"],
];
