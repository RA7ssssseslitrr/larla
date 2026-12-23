// Proposals, choosing between two texts and proposing an item.

import { BIG, LETTER, SMALL, WIDE, dark, es, item, ja } from "../common.mjs";

const list = (library) => `#/proposals/${library}`;
const one = (library, number) => `#/proposal/${library}/${number}`;
const choose = "#/conflicts/team";
const propose = (id) => `${item(id)}&sheet=propose`;
const online = "community=online";
const SHORT = "personal/prompts/acta-corta";
const BY_AI = "personal/skills/preparar-una-oferta";
const MAILBOX = "personal/prompts/avisar-de-un-pago";
// In two pieces, so that nobody takes it for a real one.
const KEY = "sk-ant-api03-" + "q7Xr2Lm9Zt4Vb8Nc1Kd6Wf3Hs5Jg0PyQeRuTiOaSdq7Xr2Lm9Zt4AA";

const press = (name) => (page) => page.getByRole("button", { name, exact: true }).click();
/** Marks the option with this title. */
const pick = (page, title) => page.locator(".option-card", { hasText: title }).first().click();
const bottom = (page) => page.locator(".proposal-scroll").evaluate((e) => e.scrollTo(0, e.scrollHeight));
/** Accepts it, or whatever the main button of the question does. */
const accept = async (page) => {
  await press("Aceptar")(page);
  await page.locator("dialog .btn-primary").click();
};
/** Opens every file that goes with the skill. */
const unfoldAll = async (page) => {
  for (const line of await page.locator(".proposed-file summary").all()) await line.click();
};
const recipes = (page) => page.locator("dialog select").selectOption({ label: "marcos-gil / Recetas de la abuela" });
/** Sends it and waits for what is said when it cannot be. */
const refused = async (page) => {
  await press("Enviar propuesta")(page);
  await page.locator("dialog .notice[role=alert]").last().scrollIntoViewIfNeeded();
};
const all = async (page) => {
  await pick(page, "Quedarme con las dos");
  await press("Siguiente")(page);
  await pick(page, "Dejar que se borre");
  await press("Siguiente")(page);
  await pick(page, "Recuperar el texto");
  await press("Siguiente")(page);
};

export default [
  // The list.
  ["proposals-list-es-light", list("team"), BIG, es],
  ["proposals-list-es-dark", list("team"), BIG, { ...es, look: dark }],
  ["proposals-list-ja", list("team"), BIG, ja],
  ["proposals-list-small", list("team"), SMALL, es],
  ["proposals-list-reader", list("community"), BIG, es, null, online],
  ["proposals-list-no-account", list("community"), BIG, es, null, `${online}&account=none`],
  ["proposals-list-sign-in", list("team"), BIG, es, null, "account=none"],
  ["proposals-list-empty", list("recetas"), BIG, es, null, online],
  ["proposals-list-offline", list("team"), BIG, { ...es, privacy: { offline: true } }],
  ["proposals-list-failure", list("team"), BIG, es, null, "fail=list_proposals:no_connection"],
  ["proposals-list-gone", list("nothing"), BIG, es],
  // One.
  ["proposals-one-es-light", one("team", 12), BIG, es],
  ["proposals-one-es-dark", one("team", 12), BIG, { ...es, look: dark }],
  ["proposals-one-ja", one("team", 12), BIG, ja],
  ["proposals-one-small", one("team", 12), SMALL, es],
  ["proposals-one-end", one("team", 12), BIG, es, bottom],
  ["proposals-one-whole", one("team", 12), BIG, es, (page) => page.locator(".change .segment").last().click()],
  ["proposals-one-serious", one("team", 13), BIG, es],
  ["proposals-one-serious-dark", one("team", 13), WIDE, { ...es, look: dark }],
  ["proposals-one-serious-end", one("team", 13), BIG, es, bottom],
  ["proposals-one-serious-ja", one("team", 13), SMALL, ja],
  ["proposals-one-serious-accept", one("team", 13), BIG, es, press("Aceptar")],
  ["proposals-one-files", one("team", 14), BIG, es],
  ["proposals-one-files-ja", one("team", 14), SMALL, ja],
  ["proposals-one-skill-files", one("team", 17), BIG, es],
  ["proposals-one-skill-files-page", one("team", 17), { width: 1280, height: 1900 }, es, unfoldAll],
  ["proposals-one-skill-files-dark", one("team", 17), WIDE, { ...es, look: dark }, unfoldAll],
  ["proposals-one-skill-files-accept", one("team", 17), BIG, es, press("Aceptar")],
  ["proposals-one-skill-only-files", one("team", 19), BIG, es],
  ["proposals-one-skill-only-files-look", one("team", 19), BIG, { language: "pt-BR", look: dark }, (page) => page.locator(".proposal-danger .link-btn").first().click()],
  ["proposals-one-skill-only-files-ja", one("team", 19), { width: 900, height: 1500 }, ja, unfoldAll],
  ["proposals-one-skill-only-files-accept-ja", one("team", 19), SMALL, { ...ja, look: dark }, async (page) => {
    await page.locator(".decision-bar .btn").last().click();
    await page.locator("dialog .other-files").scrollIntoViewIfNeeded();
  }],
  ["proposals-one-skill-not-seen", one("team", 20), { width: 1280, height: 1300 }, es],
  ["proposals-one-skill-not-seen-ja", one("team", 20), SMALL, { ...ja, look: dark }, (page) => page.locator(".proposed-files").scrollIntoViewIfNeeded()],
  ["proposals-one-hidden", one("team", 18), BIG, es],
  ["proposals-one-hidden-page", one("team", 18), { width: 1280, height: 2600 }, es],
  ["proposals-one-hidden-look", one("team", 18), BIG, es, (page) => page.locator(".proposal-danger .link-btn").first().click()],
  ["proposals-one-hidden-look-dark", one("team", 18), WIDE, { ...es, look: dark }, (page) => page.locator(".proposal-danger .link-btn").first().click()],
  ["proposals-one-hidden-look-ja", one("team", 18), SMALL, ja, (page) => page.locator(".proposal-danger .link-btn").first().click()],
  ["proposals-one-hidden-accept", one("team", 18), BIG, es, press("Aceptar")],
  ["proposals-one-hidden-accept-small", one("team", 18), SMALL, es, press("Aceptar")],
  ["proposals-one-serious-look", one("team", 13), BIG, es, (page) => page.locator(".proposal-danger .link-btn").first().click()],
  ["proposals-one-many", one("team", 15), BIG, es],
  ["proposals-one-many-page", one("team", 15), { width: 1280, height: 3600 }, es],
  ["proposals-one-new", one("team", 16), BIG, es],
  ["proposals-one-accept", one("team", 12), BIG, es, press("Aceptar")],
  ["proposals-one-decline", one("team", 12), BIG, { ...es, look: dark }, press("No aceptar")],
  ["proposals-one-not-fit", one("team", 12), BIG, es, async (page) => {
    await press("Aceptar")(page);
    await page.locator("dialog .btn-primary").click();
    await page.locator("dialog .notice").waitFor();
  }, "fail=decide_proposal:not_allowed:proposal"],
  ["proposals-one-now-public", one("team", 12), BIG, es, async (page) => {
    await accept(page);
    await page.locator("dialog .notice").waitFor();
  }, "team=now-public,later"],
  ["proposals-one-now-organization-ja", one("team", 12), SMALL, { ...ja, look: dark }, async (page) => {
    await page.locator(".decision-bar .btn-primary").click();
    await page.locator("dialog .btn-primary").click();
    await page.locator("dialog .notice").scrollIntoViewIfNeeded();
  }, "team=now-organization,later"],
  ["proposals-one-withdraw", one("community", 48), BIG, es, press("Retirar la propuesta"), online],
  ["proposals-one-cut", one("team", 12), BIG, es, async (page) => {
    await accept(page);
    await page.locator("dialog .notice").waitFor();
  }, "fail=decide_proposal:no_connection"],
  ["proposals-one-cut-unknown", one("team", 12), BIG, { ...es, look: dark }, async (page) => {
    await press("Aceptar")(page);
    await page.evaluate(() => history.replaceState(null, "", location.href.replace("?", "?fail=get_proposal:no_connection,decide_proposal:no_connection&")));
    await page.locator("dialog .btn-primary").click();
    await page.locator("dialog .notice").waitFor();
  }],
  ["proposals-one-key-in-words", one("team", 12), BIG, es, async (page) => {
    await press("Aceptar")(page);
    await page.locator("dialog textarea").fill(`Gracias. Usa ${KEY}`);
    await page.locator("dialog .btn-primary").click();
    await page.locator("dialog [aria-invalid=true]").waitFor();
  }],
  ["proposals-one-words-lost", one("team", 12), BIG, es, async (page) => {
    await accept(page);
    await page.locator(".proposal .mood-warn").waitFor();
  }, "decide=without_words"],
  ["proposals-one-words-lost-ja", one("team", 12), SMALL, ja, async (page) => {
    await page.locator(".decision-bar .btn-primary").click();
    await page.locator("dialog .btn-primary").click();
    await page.locator(".proposal .mood-warn").waitFor();
  }, "decide=without_words"],
  ["proposals-one-offline", one("team", 12), BIG, { ...es, privacy: { offline: true } }],
  ["proposals-one-redo", one("team", 12), BIG, es, null, "decide=redo"],
  ["proposals-one-redo-ja", one("team", 12), SMALL, { ...ja, look: dark }, null, "decide=redo"],
  ["proposals-one-no-account", one("team", 12), BIG, es, null, "account=none"],
  ["proposals-one-accepted", one("team", 9), BIG, es],
  ["proposals-one-declined", one("team", 7), BIG, es],
  ["proposals-one-nothing", one("team", 5), BIG, es],
  ["proposals-one-accepted-community", one("community", 41), BIG, es, null, online],
  ["proposals-one-mine", one("community", 48), BIG, es, null, online],
  ["proposals-one-reader", one("community", 47), BIG, es, null, online],
  ["proposals-one-160", one("team", 13), SMALL, { ...es, look: { text_size: 160 } }],
  // Choosing.
  ["proposals-choose-es-light", choose, BIG, es],
  ["proposals-choose-es-dark", choose, BIG, { ...es, look: dark }],
  ["proposals-choose-ja", choose, BIG, ja, null, "conflicts=5"],
  ["proposals-choose-small", choose, SMALL, es, null, "conflicts=5"],
  ["proposals-choose-first", choose, BIG, es, (page) => pick(page, "Quedarme con la mía"), "conflicts=5"],
  ["proposals-choose-both", choose, WIDE, es, (page) => page.locator(".comparing .segment").last().click(), "conflicts=5"],
  ["proposals-choose-both-small", choose, SMALL, es, (page) => page.locator(".comparing .segment").last().click()],
  ["proposals-choose-they-deleted", choose, BIG, es, async (page) => {
    await pick(page, "Quedarme con las dos");
    await press("Siguiente")(page);
  }, "conflicts=5"],
  ["proposals-choose-i-deleted", choose, BIG, { ...es, look: dark }, async (page) => {
    await pick(page, "Quedarme con las dos");
    await press("Siguiente")(page);
    await pick(page, "Conservar el texto");
    await press("Siguiente")(page);
  }, "conflicts=5"],
  ["proposals-choose-details", choose, BIG, es, all, "conflicts=5"],
  ["proposals-choose-review", choose, BIG, es, async (page) => {
    await all(page);
    await pick(page, "Quedarme con la mía");
    await press("Siguiente")(page);
    await pick(page, "Quedarme con la mía");
    await press("Siguiente")(page);
  }, "conflicts=5"],
  ["proposals-choose-more", choose, BIG, es, async (page) => {
    await pick(page, "Quedarme con la mía");
    await press("Aplicarlo")(page);
    await page.locator(".proposal .notice").waitFor();
  }, "conflicts=1%2B2"],
  ["proposals-choose-keys", choose, BIG, es, async (page) => {
    await pick(page, "Quedarme con la mía");
    await press("Aplicarlo")(page);
    await page.locator(".blocked").waitFor();
  }, "blocked=1"],
  ["proposals-choose-done", choose, BIG, es, async (page) => {
    await pick(page, "Quedarme con la mía");
    await press("Aplicarlo")(page);
    await page.locator(".empty").waitFor();
  }],
  ["proposals-choose-nothing", choose, BIG, es, null, "conflicts=0"],
  ["proposals-choose-failure", choose, BIG, es, null, "fail=sync_library:no_connection"],
  ["proposals-choose-160", choose, SMALL, { ...es, look: { text_size: 160 } }, null, "conflicts=5"],
  // Proposing.
  ["proposals-send-es-light", propose(SHORT), BIG, es, null, online],
  ["proposals-send-es-dark", propose(SHORT), BIG, { ...es, look: dark }, null, online],
  ["proposals-send-ja", propose(SHORT), BIG, ja, null, online],
  ["proposals-send-small", propose(SHORT), SMALL, es, null, online],
  ["proposals-send-missing", propose(LETTER), BIG, es, null, online],
  ["proposals-send-advice", propose(LETTER), BIG, es, recipes, online],
  ["proposals-send-key", propose("personal/prompts/leer-facturas"), BIG, es, null, online],
  ["proposals-send-personal", propose(MAILBOX), BIG, es, null, online],
  ["proposals-send-personal-pt", propose(MAILBOX), BIG, { language: "pt-BR", look: dark }, null, online],
  ["proposals-send-by-ai", propose(BY_AI), WIDE, es, recipes, online],
  ["proposals-send-by-ai-dark", propose(BY_AI), BIG, { ...es, look: dark }, recipes, online],
  ["proposals-send-by-ai-ja", propose(BY_AI), SMALL, ja, recipes, online],
  ["proposals-send-by-ai-160", propose(BY_AI), SMALL, { ...es, look: { text_size: 160 } }, recipes, online],
  ["proposals-send-warnings", propose("team/agents/revisor-de-propuestas"), BIG, es, null, online],
  ["proposals-send-sign-in", propose(SHORT), BIG, es, null, `${online}&account=none`],
  ["proposals-send-offline", propose(SHORT), BIG, { ...es, privacy: { offline: true } }, null, online],
  ["proposals-send-direct", propose(LETTER), BIG, es],
  ["proposals-send-nowhere", propose("team/prompts/resumen-semanal"), BIG, es],
  ["proposals-send-sent", propose(SHORT), BIG, es, async (page) => {
    await press("Enviar propuesta")(page);
    await page.locator(".propose-sent").waitFor();
  }, online],
  ["proposals-send-already", propose(SHORT), BIG, es, refused, `${online}&fail=propose:already_exists:proposal`],
  ["proposals-send-turned-off", propose(SHORT), BIG, es, refused, `${online}&fail=propose:not_allowed:no_proposals`],
  ["proposals-send-now-public", propose(SHORT), BIG, { ...es, look: dark }, refused, `${online}&fail=propose:not_allowed:now_public`],
  ["proposals-send-original-gone", propose(SHORT), BIG, es, refused, `${online}&fail=propose:not_found:original`],
  ["proposals-send-left-behind", propose(SHORT), BIG, es, refused, `${online}&fail=propose:remote_failed:left_behind`],
  ["proposals-send-left-behind-ja", propose(SHORT), SMALL, ja, async (page) => {
    await page.locator("dialog .btn-primary").click();
    await page.locator("dialog .notice[role=alert]").last().scrollIntoViewIfNeeded();
  }, `${online}&fail=propose:remote_failed:left_behind`],
  ["proposals-send-cut", propose(SHORT), BIG, es, refused, `${online}&fail=propose:no_connection`],
  ["proposals-send-key-in-message", propose(SHORT), BIG, es, async (page) => {
    await page.locator("dialog textarea").fill(`Funciona con ${KEY}`);
    await press("Enviar propuesta")(page);
    await page.locator("dialog [aria-invalid=true]").waitFor();
  }, online],
  ["proposals-send-key-in-message-ja", propose(SHORT), SMALL, { ...ja, look: dark }, async (page) => {
    await page.locator("dialog textarea").fill(`${KEY}`);
    await page.locator("dialog .btn-primary").click();
    await page.locator("dialog .check").last().scrollIntoViewIfNeeded();
  }, online],
  ["proposals-send-key-in-name", propose(SHORT), BIG, es, null, `${online}&propose=name`],
  ["proposals-send-credit", propose(SHORT), BIG, es, recipes, `${online}&propose=credit`],
  ["proposals-send-gone-pt", propose(SHORT), SMALL, { language: "pt-BR", look: dark }, async (page) => {
    await recipes(page);
    await page.locator(".propose-note").nth(1).scrollIntoViewIfNeeded();
  }, `${online}&propose=gone`],
  ["proposals-send-direct-by-ai", propose(BY_AI), BIG, es, (page) => page.locator("dialog select").selectOption({ label: "panaderia-sol / Ventas · Panadería Sol" }), online],
  ["proposals-send-direct-key", propose("personal/prompts/leer-facturas"), BIG, es, (page) => page.locator("dialog select").selectOption({ label: "panaderia-sol / Ventas · Panadería Sol" }), online],
  ["proposals-send-now-organization", propose(SHORT), BIG, es, refused, `${online}&fail=propose:not_allowed:now_organization`],
  ["proposals-send-again", propose(SHORT), BIG, es, async (page) => {
    await press("Enviar propuesta")(page);
    await page.locator(".propose-sent").waitFor();
    await page.locator("dialog").getByRole("button", { name: "Cerrar", exact: true }).last().click();
    await page.evaluate((to) => { location.hash = to; }, propose(SHORT));
    await page.locator("dialog .notice").first().waitFor();
  }, online],
];
