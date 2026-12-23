// Bringing texts in, taking them out, the AI programs and the collections.

import { BIG, LETTER, SMALL, WIDE, dark, es, item, ja } from "../common.mjs";

const look = async (page) => {
  await page.locator(".import-address input").fill("https://github.com/ana-ruiz/escaparates");
  await page.locator(".import-address .btn").click();
  await page.locator(".import-bar, .empty, .content .notice, .has-error").first().waitFor();
};
const files = async (page) => {
  await page.locator(".row-button").first().click();
  await page.locator(".import-bar").waitFor();
};
const read = (which) => async (page) => {
  await files(page);
  await page.locator(".found-row", { hasText: which }).locator(".icon-btn").click();
  await page.locator(".look-text .prose").waitFor();
};
const bring = async (page) => {
  await look(page);
  await page.locator(".import-bar .btn-primary").click();
  await page.locator(".import-after").waitFor();
};
const bottom = (then) => async (page) => {
  await then(page);
  await page.locator(".fold summary").click();
  await page.locator(".page").evaluate((p) => p.scrollTo(0, p.scrollHeight));
};

const VOICE = "community/skills/escribir-con-tu-voz";
const ai = { enabled: true, libraries: ["personal", "community"], write_to: "personal" };
const down = (selector) => async (page) => {
  await page.locator(selector).first().waitFor();
  await page.locator(selector).first().evaluate((e) => e.scrollIntoView({ block: "start" }));
};
const connect = (then) => async (page) => {
  await page.locator(".program", { hasText: "Cursor" }).getByRole("button").first().click();
  await page.locator(".program .notice, .program .badge").nth(then).waitFor();
};

const ready = (page) => page.locator(".install-place .path").waitFor();
const asks = (page) => page.locator(".dialog .notice").first().waitFor();
const install = async (page) => {
  await ready(page);
  await page.locator(".dialog-actions .btn").last().click();
  await page.locator(".dialog .notice.mood-good, .dialog .problem, .dialog [role=alert]").first().waitFor();
};

const rows = (page) => page.locator(".sortable-row, .item-line").first().waitFor();
const adding = async (page) => {
  await rows(page);
  await page.locator(".page-actions .btn-primary").click();
  await page.locator(".tick").first().waitFor();
};
const collection = (id) => `#/collection/${encodeURIComponent(id)}`;
const MINE = collection("personal/lunes");
const TEAM = collection("team/cierre-de-mes");
const THEIRS = collection("community/para-empezar");

// What an AI wrote, what is in the files of a skill, and saving when somebody else did it too.
const BY_AI = "personal/skills/revisar-facturas";
const move = async (page) => {
  await rows(page);
  await page.getByRole("button", { name: /^Bajar/ }).first().click();
  await page.locator(".toast, .content .notice, .empty").first().waitFor();
};
const rename = (name) => async (page) => {
  await rows(page);
  await page.locator(".page-actions .icon-btn").click();
  await page.getByRole("menuitem").first().click();
  await page.locator("dialog input").fill(name);
  await page.locator("dialog .btn-primary").click();
  await page.locator("dialog .notice").waitFor();
};
const translate = async (page) => {
  await page.locator(".editor-head button", { hasText: "Español" }).click();
  await page.getByRole("menuitem", { name: /English/ }).click();
  await page.locator("#editor-original").waitFor();
  await page.locator('[data-field="title"] input').fill("Answer a complaint");
  await page.locator('[data-field="body"] textarea').fill("Write a calm reply.");
  await page.keyboard.press("Control+s");
  await page.locator("dialog[open]").waitFor();
};
const changes = async (page) => {
  await page.getByRole("button", { name: /Ver qué ha cambiado|変更点を見る|Ver o que mudou/ }).click();
  await page.locator(".dialog .diff").waitFor();
};
const readFile = (name) => async (page) => {
  // Some of them are folded.
  if (!(await page.locator(".support-file", { hasText: name }).first().isVisible())) {
    await page.locator(".support-files + .fold summary").click();
  }
  await page.locator(".support-file", { hasText: name }).first().click();
  await page.locator(".dialog :is(.support-text, .notice, .muted)").first().waitFor();
};
/** Deletes a skill of the person that is in an AI program: the question, and what is left there. */
const deleted = (whole) => async (page) => {
  const go = (hash) => page.evaluate((hash) => { location.hash = hash; }, hash);
  await page.locator("dialog .btn-primary").click();
  await page.waitForFunction(() => decodeURIComponent(location.hash).includes("personal/skills/"));
  const mine = await page.evaluate(() => /personal\/skills\/[^&?]+/.exec(decodeURIComponent(location.hash))[0]);
  await go(`${item(mine)}&sheet=install`);
  await install(page);
  await go(`${item(mine)}&sheet=delete`);
  await page.locator("dialog .btn-danger").waitFor();
  await page.locator("dialog .dialog-body p").nth(1).waitFor();
  if (!whole) return;
  await page.locator("dialog .btn-danger").click();
  await page.locator("dialog").waitFor({ state: "detached" });
  await go("#/ai");
  await down(".installed")(page);
};

export default [
  ["in-out-ai-wrote-es-light", item(LETTER), WIDE, es, null, "by_ai=1"],
  ["in-out-ai-wrote-es-dark", item(LETTER), BIG, { ...es, look: dark }, null, "by_ai=1"],
  ["in-out-ai-wrote-ja", item(LETTER), BIG, ja, null, "by_ai=1"],
  ["in-out-ai-wrote-small", item(LETTER), SMALL, es, null, "by_ai=1"],
  ["in-out-ai-wrote-big-text", item(LETTER), SMALL, { ...es, look: { text_size: 160 } }, null, "by_ai=1"],
  ["in-out-ai-wrote-new", item(BY_AI), BIG, { language: "pt-BR" }, null, "by_ai=1"],
  ["in-out-ai-changes-es-light", item(LETTER), BIG, es, changes, "by_ai=1"],
  ["in-out-ai-changes-ja-dark", item(LETTER), SMALL, { ...ja, look: dark }, changes, "by_ai=1"],
  ["in-out-ai-versions", `#/versions/${LETTER}`, BIG, es, null, "by_ai=1"],
  ["in-out-ai-editor", `#/edit/${LETTER}`, BIG, es, null, "by_ai=1"],
  ["in-out-files-es-light", item(VOICE), WIDE, es, null, "files=many"],
  ["in-out-files-es-dark", item(VOICE), BIG, { ...es, look: dark }, null, "files=many"],
  ["in-out-files-ja", item(VOICE), SMALL, ja, null, "files=many"],
  ["in-out-file-orders", item(VOICE), BIG, es, readFile("antes-de-empezar"), "files=many"],
  ["in-out-file-hidden-dark", item(VOICE), BIG, { ...es, look: dark }, readFile("tono-de-la-casa"), "files=many"],
  ["in-out-file-long-small", item(VOICE), SMALL, es, readFile("manual-completo"), "files=many"],
  ["in-out-file-not-text-ja", item(VOICE), BIG, ja, readFile("plantilla.docx"), "files=many"],
  ["in-out-file-big-text", item(VOICE), SMALL, { ...es, look: { text_size: 160 } }, readFile("antes-de-empezar"), "files=many"],
  ["in-out-files-editor", `#/edit/${BY_AI}`, WIDE, es, null, "files=many&by_ai=1"],
  ["in-out-files-editor-ja", `#/edit/${BY_AI}`, BIG, { ...ja, look: dark }, null, "files=many&by_ai=1"],
  ["in-out-install-by-ai", `${item(BY_AI)}&sheet=install`, BIG, es, asks, "by_ai=1"],
  ["in-out-install-by-ai-ja", `${item(BY_AI)}&sheet=install`, SMALL, { ...ja, look: dark }, asks, "by_ai=1"],
  ["in-out-install-same-name", `${item(VOICE)}&sheet=install`, BIG, es, install, "ai=same"],
  ["in-out-ai-same-name", "#/ai", BIG, { ...es, ai }, down(".installed"), "ai=same"],
  ["in-out-ai-busy", "#/ai", BIG, { ...es, ai }, connect(0), "ai=busy"],
  ["in-out-ai-copies", "#/ai", BIG, { ...es, ai }, async (page) => {
    const program = page.locator(".program", { hasText: "Claude Desktop" });
    await program.locator(".fold summary").click();
    await program.scrollIntoViewIfNeeded();
  }],
  ["in-out-ai-deleted", `${item(VOICE)}&sheet=my-version`, BIG, { ...es, ai }, deleted(false)],
  ["in-out-ai-deleted-ja-small", `${item(VOICE)}&sheet=my-version`, SMALL, { ...ja, ai, look: dark }, deleted(false)],
  ["in-out-ai-gone", `${item(VOICE)}&sheet=my-version`, BIG, { ...es, ai }, deleted(true)],
  ["in-out-ai-gone-ja-small", `${item(VOICE)}&sheet=my-version`, SMALL, { ...ja, ai, look: dark }, deleted(true)],
  ["in-out-ai-shared-since", "#/ai", BIG, { ...es, ai: { enabled: true, libraries: ["personal", "team"], write_to: "team" } }],
  ["in-out-ai-remove", "#/ai", BIG, { language: "pt-BR", ai }, async (page) => {
    await down(".installed")(page);
    await page.locator(".installed-item .icon-btn").last().click();
    await page.locator("dialog[open]").waitFor();
  }],
  ["in-out-language-taken", `#/edit/${LETTER}`, BIG, es, translate, "meanwhile=changed"],
  ["in-out-language-gone", `#/edit/${LETTER}`, BIG, es, async (page) => {
    await page.locator('[data-field="title"] input').fill("Otro título");
    await page.keyboard.press("Control+s");
    await page.locator("dialog[open]").waitFor();
  }, "meanwhile=language"],
  ["in-out-collection-joined", TEAM, BIG, es, move, "meanwhile=collection"],
  ["in-out-collection-both-ordered", TEAM, BIG, { ...es, look: dark }, move, "meanwhile=collection-order"],
  ["in-out-collection-both-named", MINE, BIG, es, rename("Los lunes, sin prisa"), "meanwhile=collection-name"],
  ["in-out-collection-both-named-ja", MINE, SMALL, ja, rename("月曜の朝"), "meanwhile=collection-name"],
  ["in-out-collection-deleted", MINE, BIG, es, move, "meanwhile=collection-gone"],
  ["in-out-collection-not-saved", MINE, BIG, es, move, "fail=save_collection"],
  ["in-out-found-library", "#/import", BIG, es, files, "import=library"],
  ["in-out-found-library-ja", "#/import", SMALL, { ...ja, look: dark }, files, "import=library"],
  ["in-out-found-only-collections", "#/import", BIG, es, async (page) => {
    await page.locator(".row-button").first().click();
    await page.locator(".empty").waitFor();
  }, "import=collections"],
  ["in-out-reviewed", item("community/guides/ia-local-ollama-primeros-pasos"), WIDE, es, (page) => page.getByText("Revisado por una persona").scrollIntoViewIfNeeded()],
  ["in-out-import-es-light", "#/import", BIG, es],
  ["in-out-import-es-dark", "#/import", BIG, { ...es, look: dark }],
  ["in-out-import-ja", "#/import", BIG, ja],
  ["in-out-import-small", "#/import", SMALL, es],
  ["in-out-import-big-text", "#/import", SMALL, { ...es, look: { text_size: 160 } }],
  ["in-out-import-shared", "#/import?library=team", BIG, es],
  ["in-out-import-offline", "#/import", BIG, { ...es, privacy: { offline: true } }],
  ["in-out-import-bad-address", "#/import", BIG, es, look, "import=bad_address"],
  ["in-out-import-private", "#/import", BIG, es, look, "import=no_access"],
  ["in-out-import-no-connection", "#/import", BIG, { ...es, look: dark }, look, "import=no_connection"],
  ["in-out-import-looking", "#/import", BIG, es, async (page) => {
    await page.locator(".import-address input").fill("https://github.com/ana-ruiz/escaparates");
    await page.locator(".import-address .btn").click();
    await page.locator(".import-looking .spinner").waitFor();
  }, "slow=1500"],
  ["in-out-found-es-light", "#/import", BIG, es, look],
  ["in-out-found-es-dark", "#/import", BIG, { ...es, look: dark }, look],
  ["in-out-found-ja", "#/import", BIG, ja, look],
  ["in-out-found-small", "#/import", SMALL, es, files],
  ["in-out-found-big-text", "#/import", SMALL, { ...es, look: { text_size: 160 } }, files],
  ["in-out-found-many", "#/import", BIG, es, files, "import=many"],
  ["in-out-found-end", "#/import", BIG, es, bottom(look)],
  ["in-out-found-empty", "#/import", BIG, es, async (page) => {
    await page.locator(".row-button").nth(1).click();
    await page.locator(".empty").waitFor();
    await page.locator(".fold summary").click();
  }, "import=empty"],
  ["in-out-found-read", "#/import", BIG, es, read("Ayudante de correo")],
  ["in-out-found-read-license", "#/import", BIG, es, read("declaración trimestral")],
  ["in-out-found-read-blocked", "#/import", SMALL, { ...es, look: dark }, read("que no se acaba")],
  ["in-out-done-es-light", "#/import", BIG, es, bring],
  ["in-out-done-pt-dark", "#/import", BIG, { language: "pt-BR", look: dark }, bring],
  ["in-out-export-es-light", `${item(LETTER)}&sheet=export`, BIG, es],
  ["in-out-export-skill-dark", `${item(VOICE)}&sheet=export`, BIG, { ...es, look: dark }],
  ["in-out-export-saved", `${item(VOICE)}&sheet=export`, BIG, es, async (page) => {
    await page.locator(".dialog .row-button").first().click();
    await page.locator(".dialog .notice").waitFor();
  }],
  ["in-out-export-ja-small", `${item("team/prompts/weekly-report")}&sheet=export`, SMALL, ja],
  ["in-out-ai-off", "#/ai", BIG, es],
  ["in-out-ai-es-light", "#/ai", BIG, { ...es, ai }],
  ["in-out-ai-es-dark", "#/ai", BIG, { ...es, look: dark, ai }],
  ["in-out-ai-ja", "#/ai", BIG, { ...ja, ai }],
  ["in-out-ai-small", "#/ai", SMALL, { ...es, ai }],
  ["in-out-ai-big-text", "#/ai", SMALL, { ...es, ai, look: { text_size: 160 } }, down(".program")],
  ["in-out-ai-programs", "#/ai", BIG, { ...es, ai }, down(".program")],
  ["in-out-ai-programs-dark", "#/ai", BIG, { ...es, ai, look: dark }, down(".program")],
  ["in-out-ai-connected", "#/ai", BIG, { ...es, ai }, connect(1)],
  ["in-out-ai-by-hand", "#/ai", BIG, { ...es, ai }, async (page) => {
    await page.locator(".program", { hasText: "Claude Code" }).locator("summary").click();
    await page.locator(".fold", { hasText: "Otros programas" }).locator("summary").click();
    await down(".program")(page);
  }],
  ["in-out-ai-strange", "#/ai", BIG, { ...es, ai }, connect(0), "ai=strange"],
  ["in-out-ai-none", "#/ai", BIG, { ...es, ai }, down(".program, .empty"), "ai=none"],
  ["in-out-ai-nothing-to-read", "#/ai", BIG, { ...es, ai: { enabled: true } }],
  ["in-out-ai-installed", "#/ai", BIG, { ...es, ai }, down(".installed")],
  ["in-out-ai-installed-ja-dark", "#/ai", BIG, { ...ja, ai, look: dark }, down(".installed")],
  ["in-out-ai-replace", "#/ai", BIG, { ...es, ai }, async (page) => {
    await down(".installed")(page);
    await page.locator(".installed-item .btn").last().click();
    await page.locator("dialog[open]").waitFor();
  }],
  ["in-out-install-es-light", `${item(VOICE)}&sheet=install`, BIG, es, ready],
  ["in-out-install-es-dark", `${item("community/agents/tutor-personal")}&sheet=install`, BIG, { ...es, look: dark }, ready],
  ["in-out-install-ja-small", `${item(VOICE)}&sheet=install`, SMALL, ja, ready],
  ["in-out-install-untrusted", `${item("team/agents/revisor-de-propuestas")}&sheet=install`, BIG, es, ready],
  ["in-out-install-serious", `${item("team/agents/revisor-de-propuestas")}&sheet=install`, BIG, es, async (page) => {
    await ready(page);
    await page.locator(".dialog-actions .btn-primary").click();
    await page.locator(".dialog-actions .btn-danger").waitFor();
  }],
  ["in-out-install-changed", `${item(VOICE)}&sheet=install`, BIG, es, async (page) => {
    await ready(page);
    await page.locator(".radio", { hasText: "Codex" }).click();
    await page.locator(".dialog .notice").last().scrollIntoViewIfNeeded();
  }],
  ["in-out-install-name-taken", `${item("community/agents/agente-depurador")}&sheet=install`, BIG, es, async (page) => {
    await install(page);
    await page.locator(".dialog .mood-bad").last().scrollIntoViewIfNeeded();
  }],
  ["in-out-install-done", `${item(VOICE)}&sheet=install`, BIG, es, async (page) => {
    await ready(page);
    await page.locator(".radio", { hasText: "Cursor" }).click();
    await install(page);
  }],
  ["in-out-install-no-program", `${item(VOICE)}&sheet=install`, BIG, es, (page) => page.locator(".dialog .notice").waitFor(), "ai=none"],
  ["in-out-collections-es-light", "#/collections", BIG, es],
  ["in-out-collections-es-dark", "#/collections", BIG, { ...es, look: dark }],
  ["in-out-collections-ja", "#/collections", SMALL, ja],
  ["in-out-collections-empty", "#/collections", BIG, es, undefined, "start=empty"],
  ["in-out-collections-new", "#/collections", BIG, es, async (page) => {
    await page.locator(".page-actions .btn-primary").click();
    await page.locator("dialog[open]").waitFor();
  }],
  ["in-out-collection-es-light", MINE, BIG, es, rows],
  ["in-out-collection-es-dark", TEAM, BIG, { ...es, look: dark }, rows],
  ["in-out-collection-ja-small", MINE, SMALL, ja, rows],
  ["in-out-collection-big-text", MINE, SMALL, { ...es, look: { text_size: 160 } }, rows],
  ["in-out-collection-read-only", THEIRS, BIG, es, rows],
  ["in-out-collection-failure", MINE, BIG, es, (page) => page.locator(".content .notice").first().waitFor(), "fail=list_items"],
  ["in-out-collections-failure", "#/collections", BIG, { ...es, look: dark }, (page) => page.locator(".content .notice").first().waitFor(), "fail=list_collections"],
  ["in-out-collection-gone", collection("personal/no-esta"), BIG, es, (page) => page.locator(".empty").waitFor()],
  ["in-out-collection-add", MINE, BIG, es, adding],
  ["in-out-collection-add-dark-small", MINE, SMALL, { ...es, look: dark }, adding],
  ["in-out-put-es-light", `${item(LETTER)}&sheet=add-to-collection`, BIG, es],
  ["in-out-put-es-dark-small", `${item(LETTER)}&sheet=add-to-collection`, SMALL, { ...es, look: dark }],
  ["in-out-put-none", MINE, BIG, es, async (page) => {
    await rows(page);
    await page.locator(".page-actions .icon-btn").click();
    await page.getByRole("menuitem").last().click();
    await page.evaluate((hash) => { location.hash = hash; }, `${item(LETTER)}&sheet=add-to-collection`);
    await page.locator(".new-collection").waitFor();
  }],
  ["in-out-put-read-only", `${item(VOICE)}&sheet=add-to-collection`, BIG, ja],
];
