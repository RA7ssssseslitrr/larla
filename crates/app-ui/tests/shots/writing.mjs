// Writing something new, changing it, its versions and making it one's own.

import { BIG, LETTER, SMALL, WIDE, dark, es, item, ja } from "../common.mjs";

const edit = (id, lang) => `#/edit/${id}${lang ? `?lang=${lang}` : ""}`;
const versions = (id) => `#/versions/${id}`;
const mine = (id) => `${item(id)}&sheet=my-version`;
const COMMUNITY = "community/prompts/invitacion-evento";
const AGENT = "team/agents/revisor-de-propuestas";
const PROCESS = "personal/processes/preparar-una-reunion";

const field = (page, name) => page.locator(`[data-field="${name}"] :is(input, textarea)`).first();
const pane = (page, at) => page.locator(".editor-panes .segment").nth(at).click();
const checked = (page) => page.waitForTimeout(700);
/** Adds some help at the end, which is not copied. */
const helped = (heading) => async (page) => {
  const text = await field(page, "body").inputValue();
  await field(page, "body").fill(`${text}\n\n## ${heading}\n\n1, 2, 3.`);
  await checked(page);
};

const PROMPT = `Eres quien escribe los correos de {{nombre de la tienda}}.

Escribe un correo para {{cliente}} que diga que su pedido ya ha salido:

- Saluda por su nombre.
- Di **cuándo llega** y qué hacer si no está en casa.

Como mucho 80 palabras.`;
const LONG = "Una manera muy larga de explicar algo que se podría decir en cuatro palabras, pero que alguien ha escrito así ".repeat(3).trim();

async function prompt(page) {
  await field(page, "title").fill("Avisar de que el pedido ha salido");
  await field(page, "description").fill("Un correo corto con el día de entrega.");
  await field(page, "body").fill(PROMPT);
  await checked(page);
}
async function change(page) {
  await field(page, "title").fill("Responder a un cliente enfadado");
  await field(page, "body").fill((await field(page, "body").inputValue()).replace("sin exagerar", "sin pasarse"));
  await checked(page);
}
const save = (page) => page.keyboard.press("Control+s");
const versionsSeen = (page) => page.locator(".version-open .diff, .versions-main .empty").first().waitFor();

export default [
  ["writing-kind-light", "#/new", BIG, es],
  ["writing-kind-dark", "#/new", BIG, { ...es, look: dark }],
  ["writing-kind-ja-small", "#/new", SMALL, ja],

  ["writing-new-empty", "#/new?kind=prompt", BIG, es],
  ["writing-new-light", "#/new?kind=prompt", BIG, es, prompt],
  ["writing-new-dark", "#/new?kind=prompt", BIG, { ...es, look: dark }, prompt],
  ["writing-new-wide", "#/new?kind=prompt", WIDE, es, prompt],
  ["writing-new-small", "#/new?kind=prompt", SMALL, es, prompt],
  ["writing-new-small-look", "#/new?kind=prompt", SMALL, es, async (page) => { await prompt(page); await pane(page, 1); }],
  ["writing-new-small-checks", "#/new?kind=prompt", SMALL, es, async (page) => { await prompt(page); await pane(page, 2); }],
  ["writing-new-ja", "#/new?kind=prompt", BIG, ja],
  ["writing-new-en", "#/new?kind=guide", BIG, { language: "en" }],
  ["writing-new-pt", "#/new?kind=flow", BIG, { language: "pt-BR" }],
  ["writing-new-process", "#/new?kind=process", BIG, es],
  ["writing-new-skill", "#/new?kind=skill", BIG, es],
  ["writing-new-long", "#/new?kind=prompt", BIG, es, async (page) => {
    await field(page, "title").fill(LONG);
    await field(page, "description").fill(LONG);
    await field(page, "body").fill(`${LONG}\n\n`.repeat(12) + "Unapalabralarguísima".repeat(12));
    await checked(page);
  }],
  ["writing-new-invalid", "#/new?kind=prompt", BIG, es, async (page) => {
    await field(page, "body").fill("Escribe a {{cliente");
    await save(page);
    await checked(page);
  }],
  ["writing-new-scale", "#/new?kind=prompt", BIG, { ...es, look: { text_size: 160 } }, prompt],
  ["writing-new-scale-small", "#/new?kind=prompt", SMALL, { ...es, look: { text_size: 160 } }, prompt],
  ["writing-new-first-day", "#/new?kind=prompt", BIG, es, prompt, "start=empty"],

  ["writing-new-public", "#/new?kind=prompt", BIG, es, async (page) => {
    await page.locator('[data-field="title"] input').fill("Avisar a un cliente");
    await page.locator('[data-field="body"] textarea').fill("Llama a Rosa Inventada al 612 345 678 antes de las seis.");
    await page.locator(".editor-place select").selectOption({ index: 1 });
    await page.locator('[data-side="checks"] .notice').waitFor();
  }, "team=public,up-to-date"],
  ["writing-edit-light", edit(LETTER), BIG, es],
  ["writing-edit-dark", edit(LETTER), BIG, { ...es, look: dark }],
  ["writing-edit-details", edit(LETTER), BIG, es, async (page) => {
    await page.locator(".more-details-head").click();
    await page.locator(".details-fields").scrollIntoViewIfNeeded();
    await page.locator(".editor-write").evaluate((e) => e.scrollTo(0, e.scrollHeight));
  }],
  ["writing-edit-blank", edit(LETTER), BIG, es, async (page) => {
    await field(page, "body").click();
    await page.locator(".editor-tools button").first().click();
    await page.keyboard.type("día");
  }],
  ["writing-edit-not-copied", edit(LETTER), BIG, es, helped("Cómo usarlo")],
  ["writing-edit-not-copied-ja-small", edit("team/prompts/weekly-report"), SMALL, { ...ja, look: dark }, async (page) => { await helped("使い方")(page); await pane(page, 2); }],
  ["writing-edit-saved", edit(LETTER), BIG, es, async (page) => { await change(page); await save(page); await page.locator(".copy-status.good").waitFor(); }],
  ["writing-edit-failed", edit(LETTER), BIG, es, async (page) => { await change(page); await save(page); await page.locator(".editor-failure").waitFor(); }, "fail=save_item"],
  ["writing-edit-leave", edit(LETTER), BIG, es, async (page) => { await change(page); await page.locator(".editor-bar .btn").first().click(); }],
  ["writing-edit-changed", edit(LETTER), BIG, es, async (page) => { await change(page); await save(page); await page.locator("dialog .diff").waitFor(); }, "meanwhile=changed"],
  ["writing-edit-changed-dark-small", edit(LETTER), SMALL, { ...es, look: dark }, async (page) => { await change(page); await save(page); await page.locator("dialog .diff").waitFor(); }, "meanwhile=changed"],
  ["writing-edit-gone", edit(LETTER), BIG, es, async (page) => { await change(page); await save(page); await page.locator("dialog[open]").waitFor(); }, "meanwhile=deleted"],
  ["writing-edit-kept", edit(LETTER), BIG, es, async (page) => {
    await change(page);
    await page.reload();
    await page.locator(".editor .notice").first().waitFor();
  }],
  ["writing-edit-agent", edit(AGENT), WIDE, es, checked],
  ["writing-edit-agent-end", edit(AGENT), BIG, es, async (page) => { await checked(page); await page.locator(".can-do").scrollIntoViewIfNeeded(); await page.locator(".editor-write").evaluate((e) => e.scrollTo(0, e.scrollHeight)); }],
  ["writing-edit-process", edit(PROCESS), BIG, es],
  ["writing-edit-ja", edit("team/prompts/weekly-report"), BIG, ja],
  ["writing-edit-ja-small", edit("team/prompts/weekly-report"), SMALL, { ...ja, look: dark }],
  ["writing-edit-translation", edit(LETTER, "en"), BIG, es],
  ["writing-edit-translation-small", edit(LETTER, "en"), SMALL, es, (page) => pane(page, 1)],
  ["writing-edit-skill", mine("community/skills/escribir-con-tu-voz"), BIG, es, async (page) => {
    await page.locator("dialog .btn-primary").click();
    await page.locator(".editor-files").scrollIntoViewIfNeeded();
  }],
  ["writing-edit-only-read", edit(COMMUNITY), BIG, es],
  ["writing-edit-missing", edit("personal/prompts/no-existe"), BIG, es],

  ["writing-versions-light", versions(LETTER), BIG, es, versionsSeen],
  ["writing-versions-dark", versions(LETTER), BIG, { ...es, look: dark }, versionsSeen],
  ["writing-versions-first", versions(LETTER), BIG, es, async (page) => { await page.locator(".version").last().click(); await page.locator(".version-open .diff-names").waitFor(); }],
  ["writing-versions-text", versions(LETTER), BIG, es, async (page) => { await page.locator(".version").nth(2).click(); await page.locator(".version-open .segment").last().click(); await page.locator(".version-whole").waitFor(); }],
  ["writing-versions-back", versions(LETTER), BIG, es, async (page) => { await page.locator(".version").last().click(); await page.locator(".version-open-head .btn").click(); await page.locator(".toast").waitFor(); }],
  ["writing-versions-one", versions(PROCESS), BIG, es, versionsSeen],
  ["writing-versions-ja", versions("team/prompts/weekly-report"), BIG, ja, async (page) => { await page.locator(".version").last().click(); }],
  ["writing-versions-small", versions(LETTER), SMALL, es, async (page) => { await page.locator(".version").nth(5).click(); await page.locator(".version-open .diff-names").waitFor(); }],
  ["writing-versions-only-read", versions(COMMUNITY), BIG, es, async (page) => { await page.locator(".version").last().click(); }],
  ["writing-versions-scale-small", versions(LETTER), SMALL, { ...es, look: { text_size: 160 } }, versionsSeen],
  ["writing-versions-failed", versions(LETTER), BIG, es, null, "fail=list_versions:internal"],

  ["writing-mine-light", mine(COMMUNITY), BIG, es],
  ["writing-mine-dark", mine(COMMUNITY), BIG, { ...es, look: dark }],
  ["writing-mine-ja-small", mine(COMMUNITY), SMALL, ja],
  ["writing-mine-copy", mine(LETTER), BIG, es],
  ["writing-mine-move", mine(LETTER), BIG, es, (page) => page.locator("dialog .segment").last().click()],
  ["writing-mine-failed", mine(COMMUNITY), BIG, es, async (page) => { await page.locator("dialog .btn-primary").click(); await page.locator("dialog .notice").waitFor(); }, "fail=copy_item"],
];
