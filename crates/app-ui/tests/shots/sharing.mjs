// Libraries, the page of each one, sharing it and the account.

import { BIG, SMALL, WIDE, dark, es, item, ja, more } from "../common.mjs";

const pt = { language: "pt-BR" };
const team = "#/library/team";
const recipes = "#/library/recetas";
const link = async (page, text) => {
  await page.locator(".way").nth(1).click();
  await page.locator("dialog input").fill(text);
};
const press = (name) => (page) => page.getByRole("button", { name, exact: true }).last().click();
const look = (share, open) => async (page) => {
  await press(share)(page);
  if (open) await page.locator(".option-card input").last().check();
  await page.locator("dialog .btn-long").click();
  await page.locator("dialog .to-look").first().waitFor();
};
/** Shares it, only with some people, in an organization where everybody sees what is kept. */
const whole = (share) => async (page) => {
  await press(share)(page);
  await page.locator("dialog select").selectOption({ label: "casa-abierta" });
  await page.locator("dialog .btn-long").click();
  await page.locator("dialog .mood-bad").waitFor();
};
const tall = { width: 1280, height: 1500 };

export default [
  ["sharing-libraries", "#/libraries", BIG, es],
  ["sharing-libraries-dark", "#/libraries", BIG, { ...es, look: dark }],
  ["sharing-libraries-ja", "#/libraries", BIG, ja],
  ["sharing-libraries-small", "#/libraries", SMALL, es],
  ["sharing-libraries-wide", "#/libraries", WIDE, es],
  ["sharing-libraries-text-160", "#/libraries", SMALL, { ...es, look: { text_size: 160 } }],
  ["sharing-libraries-empty", "#/libraries", BIG, es, null, "start=empty"],
  ["sharing-libraries-many", "#/libraries", SMALL, es, null, "libraries=many,broken&team=failed"],
  ["sharing-new", "#/libraries", BIG, es, (page) => page.locator(".way").first().click()],
  ["sharing-new-wrong", "#/libraries", BIG, es, async (page) => {
    await page.locator(".way").first().click();
    await page.locator("dialog .dialog-actions .btn-primary").click();
    await page.locator(".has-error").waitFor();
  }],
  ["sharing-link", "#/libraries", BIG, es, (page) => link(page, "Mira esto: github.com/lucia-vega/plantillas-de-clase/tree/main")],
  ["sharing-link-private", "#/libraries", BIG, es, async (page) => {
    await link(page, "github.com/lucia-vega/private");
    await page.keyboard.press("Enter");
    await page.locator("dialog .sign-in").waitFor();
  }, "account=none"],
  ["sharing-link-invited", "#/libraries", BIG, { ...es, look: dark }, async (page) => {
    await link(page, "https://github.com/marcos-gil/recetas");
    await page.keyboard.press("Enter");
    await page.locator("dialog .notice").waitFor();
  }],
  ["sharing-link-not-library", "#/libraries", BIG, ja, async (page) => {
    await link(page, "https://github.com/lucia-vega/not-a-library");
    await page.keyboard.press("Enter");
    await page.locator("dialog .notice").waitFor();
  }],
  ["sharing-mine", "#/library/personal", BIG, es],
  ["sharing-community", "#/library/community", BIG, es],
  ["sharing-community-online", "#/library/community", BIG, { ...es, look: dark }, null, "libraries=online"],
  ["sharing-local", "#/library/recetas", BIG, es, null, "libraries=local"],
  ["sharing-broken", "#/library/rota", BIG, es, null, "libraries=broken"],
  ["sharing-gone", "#/library/nothing", BIG, es],
  ["sharing-team", team, tall, es],
  ["sharing-team-dark", team, tall, { ...es, look: dark }],
  ["sharing-team-ja", team, tall, ja],
  ["sharing-team-small", team, SMALL, es],
  ["sharing-team-text-160", team, { width: 900, height: 2200 }, { ...es, look: { text_size: 160 } }],
  ["sharing-team-organization", team, tall, es, null, "team=organization,up-to-date,public"],
  ["sharing-team-crowd", team, tall, es, null, "team=crowd,guest,up-to-date"],
  ["sharing-team-reader", team, BIG, es, null, "team=reader"],
  ["sharing-team-elsewhere", team, BIG, es, null, "team=elsewhere,up-to-date"],
  ["sharing-team-failed", team, BIG, es, null, "team=failed"],
  ["sharing-team-signed-out", team, BIG, es, null, "team=signed-out,unsent"],
  ["sharing-team-decide", team, BIG, es, press("Actualizar ahora")],
  ["sharing-team-blocked", team, tall, es, null, "team=blocked"],
  ["sharing-team-ignored", team, tall, es, async (page) => {
    await press("Actualizar ahora")(page);
    await page.locator(".sync-row + .row summary").click();
  }, "team=ignored"],
  ["sharing-team-offline", team, BIG, { ...es, privacy: { offline: true } }],
  ["sharing-team-edit", team, BIG, es, (page) => page.locator(".library-edit").click()],
  ["sharing-team-invited", team, tall, es, async (page) => {
    await page.locator(".invite input").fill("@lucia-vega");
    await page.keyboard.press("Enter");
    await page.locator(".invite .mood-good").waitFor();
  }],
  ["sharing-more", team, { width: 1280, height: 1900 }, es, more, "team=deleted"],
  ["sharing-stop", team, BIG, es, async (page) => {
    await more(page);
    await press("Dejar de compartir")(page);
  }],
  ["sharing-remove-unsent", team, BIG, es, async (page) => {
    await more(page);
    await press("Quitar")(page);
  }],
  ["sharing-remove-only-here", "#/library/recetas", BIG, es, async (page) => {
    await more(page);
    await press("Quitar")(page);
  }, "libraries=local"],
  ["sharing-remove-nothing", team, BIG, { ...es, look: dark }, async (page) => {
    await more(page);
    await press("Quitar")(page);
  }, "team=up-to-date"],
  ["sharing-remove-apart", team, BIG, es, async (page) => {
    await more(page);
    await press("Quitar")(page);
    await press("Guardar como…")(page);
  }, "team=up-to-date,apart-stays"],
  ["sharing-remove-apart-ja", team, SMALL, { ...ja, look: dark }, async (page) => {
    await more(page);
    await page.locator(".btn-danger").last().click();
  }, "team=up-to-date,apart"],
  ["sharing-share", "#/library/recetas", BIG, es, press("Compartir"), "libraries=local"],
  ["sharing-share-public", "#/library/recetas", BIG, { ...es, look: dark }, async (page) => {
    await press("Compartir")(page);
    await page.locator(".option-card input").last().check();
  }, "libraries=local"],
  ["sharing-share-ja", "#/library/recetas", BIG, ja, press("共有"), "libraries=local"],
  ["sharing-share-small", "#/library/recetas", SMALL, { ...es, look: { text_size: 130 } }, press("Compartir"), "libraries=local,keys"],
  ["sharing-share-no-account", "#/library/recetas", BIG, es, press("Compartir"), "libraries=local&account=none"],
  ["sharing-share-done", "#/library/recetas", BIG, es, async (page) => {
    await press("Compartir")(page);
    await page.locator("dialog .btn-long").click();
    await page.locator("dialog .invite").waitFor();
  }, "libraries=local"],
  // The program stops to ask.
  ["sharing-ask-public", team, tall, es, null, "team=now-public"],
  ["sharing-ask-public-member", team, BIG, { ...es, look: dark }, null, "team=now-public,member"],
  ["sharing-ask-public-ja", team, BIG, ja, null, "team=now-public,member"],
  ["sharing-ask-again", team, BIG, es, null, "team=again,member"],
  ["sharing-ask-replaced", team, BIG, pt, null, "team=replaced,member"],
  ["sharing-ask-emptied-reader", team, BIG, es, null, "team=emptied,reader"],
  ["sharing-ask-missing", team, BIG, es, null, "team=missing,member"],
  ["sharing-ask-missing-small", team, SMALL, es, null, "team=missing"],
  ["sharing-ask-text-160", team, { width: 900, height: 1200 }, { ...es, look: { text_size: 160 } }, null, "team=again,member"],
  ["sharing-ask-wide", team, WIDE, es, null, "team=replaced,member"],
  ["sharing-ask-changed", team, BIG, es, async (page) => {
    await press("Borrarlos también aquí")(page);
    await page.locator(".question-again").waitFor();
  }, "team=emptied,moving"],
  ["sharing-ask-later", team, BIG, es, press("Ahora no"), "team=again"],
  ["sharing-ask-offline", team, BIG, { ...es, privacy: { offline: true } }, null, "team=again"],
  ["sharing-libraries-ask", "#/libraries", BIG, es, null, "team=now-public&libraries=broken"],
  ["sharing-libraries-offline", "#/libraries", BIG, { ...es, privacy: { offline: true } }],
  // The library that is seen by more people than the invited ones, and the one that cannot be opened.
  ["sharing-team-whole", team, BIG, es, null, "team=whole,organization,up-to-date"],
  ["sharing-team-closed", team, BIG, es, null, "team=closed"],
  ["sharing-team-closed-list", "#/browse?library=team", BIG, es, null, "team=closed"],
  ["sharing-team-closed-list-ja", "#/browse?library=team", SMALL, { ...ja, look: dark }, null, "team=closed"],
  ["sharing-team-closed-dark", team, SMALL, { ...es, look: dark }, press("Traerla de nuevo"), "team=closed"],
  ["sharing-team-repaired", team, BIG, es, null, "team=repaired"],
  ["sharing-team-clock", team, BIG, es, null, "team=clock"],
  ["sharing-team-unsent-reader", team, BIG, es, null, "team=reader,unsent"],
  ["sharing-delete-text", `${item("team/prompts/resumen-semanal")}&sheet=delete`, BIG, es],
  // The library that does not open any more.
  ["sharing-door-write", "#/edit/team/prompts/resumen-semanal", BIG, es, null, "team=whole,out"],
  ["sharing-door-write-ja", "#/edit/team/prompts/resumen-semanal", SMALL, { ...ja, look: dark }, null, "team=whole,out"],
  ["sharing-door-write-pt", "#/edit/team/prompts/resumen-semanal", SMALL, pt, null, "team=out"],
  ["sharing-door-out", team, BIG, es, null, "team=out,unsent"],
  ["sharing-door-out-ja", team, SMALL, { ...ja, look: dark }, null, "team=out"],
  ["sharing-door-gone", team, BIG, { ...es, look: dark }, null, "team=gone"],
  ["sharing-door-remove", team, BIG, es, async (page) => {
    await more(page);
    await press("Quitar")(page);
  }, "team=out"],
  ["sharing-door-remove-signed-out", team, BIG, es, async (page) => {
    await more(page);
    await press("Quitar")(page);
  }, "team=signed-out,unsent"],
  ["sharing-door-stop", team, BIG, es, async (page) => {
    await more(page);
    await press("Dejar de compartir")(page);
  }, "team=gone"],
  ["sharing-door-invited", "#/libraries", BIG, es, async (page) => {
    await link(page, "https://github.com/panaderia-sol/ventas");
    await page.locator("dialog .notice", { hasText: "marcos-gil" }).waitFor();
  }, "team=out,invited"],
  ["sharing-door-withdrawn", "#/libraries", BIG, es, async (page) => {
    await link(page, "https://github.com/panaderia-sol/ventas");
    await page.locator("dialog .notice", { hasText: "marcos-gil" }).waitFor();
    await press("Aceptar y abrir")(page);
  }, "team=out,invited,withdrawn"],
  ["sharing-door-visitor", team, BIG, es, null, "account=none&team=public,reader,out"],
  ["sharing-door-visitor-ja", team, SMALL, { ...ja, look: dark }, null, "account=none&team=public,reader,out"],
  // Opening one with a link that is not from a site that everybody knows.
  ["sharing-link-site", "#/libraries", BIG, es, (page) => link(page, "https://git.asociacion-de-panaderos.example/cocina/recetas")],
  ["sharing-link-like", "#/libraries", BIG, { ...es, look: dark }, (page) => link(page, "https://github.com.entrada-segura.example/panaderia-sol/ventas")],
  ["sharing-link-site-ja", "#/libraries", SMALL, ja, (page) => link(page, "https://g1thub.com/panaderia-sol/ventas")],
  ["sharing-link-huge", "#/libraries", BIG, es, async (page) => {
    await link(page, "github.com/lucia-vega/huge");
    await page.keyboard.press("Enter");
    await page.locator("dialog .mood-bad").waitFor();
  }],
  ["sharing-link-offline", "#/libraries", BIG, { ...es, privacy: { offline: true } }, (page) => link(page, "github.com/lucia-vega/recetas")],
  // What deserves a look before sharing.
  ["sharing-look", "#/library/recetas", BIG, es, look("Compartir"), "libraries=local,data"],
  ["sharing-look-public", "#/library/recetas", SMALL, { ...es, look: dark }, look("Compartir", true), "libraries=local,data,ai"],
  ["sharing-look-ja", "#/library/recetas", BIG, ja, look("共有", true), "libraries=local,data,ai"],
  ["sharing-look-wide", "#/library/recetas", WIDE, es, look("Compartir"), "libraries=local,data,origins"],
  // A place that more people see than was asked: nothing is sent.
  ["sharing-share-whole", recipes, BIG, es, whole("Compartir"), "libraries=local"],
  ["sharing-share-whole-ja", recipes, SMALL, { ...ja, look: dark }, whole("共有"), "libraries=local"],
  ["sharing-share-sending", recipes, SMALL, es, async (page) => {
    await press("Compartir")(page);
    await page.locator("dialog .btn-long:not([disabled])").click();
    await page.locator("dialog .sending").waitFor();
  }, "libraries=local&slow=900"],
  ["sharing-look-sending", recipes, BIG, { ...pt, look: dark }, async (page) => {
    await look("Compartilhar")(page);
    await page.locator("dialog .btn-long").click();
    await page.locator("dialog .sending").waitFor();
  }, "libraries=local,data&slow=900"],
  ["sharing-share-opened", "#/library/recetas", BIG, es, async (page) => {
    await press("Compartir")(page);
    await page.getByRole("button", { name: "Cambiar", exact: true }).click();
    await page.locator("dialog .field input[type=text]").fill("opened");
    await page.locator("dialog .btn-long").click();
    await page.locator("dialog .mood-bad").waitFor();
  }, "libraries=local"],
  // The texts of an AI that nobody has read: the list, one of them, and many.
  ["sharing-ai", recipes, BIG, es, look("Compartir"), "libraries=local,ai"],
  ["sharing-ai-one", recipes, BIG, pt, async (page) => {
    await look("Compartilhar")(page);
    await page.locator("dialog .ai-look-line input").first().check();
  }, "libraries=local,ai"],
  ["sharing-ai-many", recipes, SMALL, es, look("Compartir"), "libraries=local,ai-many"],
  ["sharing-ai-many-ja", recipes, SMALL, { ...ja, look: dark }, look("共有"), "libraries=local,ai-many"],
  ["sharing-ai-marked", recipes, BIG, es, async (page) => {
    await look("Compartir")(page);
    await press("Dar por buenos los 40 sin leerlos")(page);
  }, "libraries=local,ai-many"],
  ["sharing-ai-turns", recipes, BIG, pt, async (page) => {
    await look("Compartilhar")(page);
    await press("Aceitar os 25 sem ler")(page);
    await page.locator("dialog .btn-long").click();
    await page.locator("dialog .dialog-body > .notice").waitFor();
  }, "libraries=local,ai-many,ai-turns"],
  ["sharing-ai-all-kinds", recipes, { width: 1280, height: 1100 }, es, look("Compartir"), "libraries=local,ai,origins,data"],
  ["sharing-ai-read", recipes, BIG, es, async (page) => {
    await look("Compartir")(page);
    await press("Leer los 40 que faltan")(page);
    await page.locator("dialog .reading-sheet").waitFor();
  }, "libraries=local,ai-many"],
  ["sharing-ai-read-skill", recipes, { width: 1280, height: 1100 }, { ...es, look: dark }, async (page) => {
    await look("Compartir")(page);
    await press("Leer los 3 que faltan")(page);
    await page.locator("dialog .btn-primary").click();
    await page.getByText("Texto 2 de 3").waitFor();
    await page.locator("dialog .btn-primary").click();
    await page.locator("dialog .support-files").first().waitFor();
  }, "libraries=local,ai,ai-skill&files=many"],
  ["sharing-ai-read-ja", recipes, SMALL, ja, async (page) => {
    await look("共有")(page);
    await press("残りの40件を読む")(page);
    await page.locator("dialog .reading-sheet").waitFor();
  }, "libraries=local,ai-many"],
  // The first sharing, while it goes on and after it was cut.
  ["sharing-first-going", recipes, BIG, es, null, "libraries=local,sharing"],
  ["sharing-first-cut", recipes, BIG, es, null, "libraries=local,cut"],
  ["sharing-first-cut-dark", recipes, SMALL, { ...ja, look: dark }, null, "libraries=local,cut"],
  ["sharing-first-cut-offline", recipes, BIG, { ...pt, privacy: { offline: true } }, null, "libraries=local,cut"],
  ["sharing-first-cut-unknown", recipes, BIG, es, async (page) => {
    await press("Reintentar")(page);
    await page.locator(".question .notice").waitFor();
  }, "libraries=local,cut-unknown"],
  ["sharing-first-cut-long", recipes, SMALL, ja, async (page) => {
    await page.locator(".library-edit").click();
    await page.locator(".library-form input").first().fill("家族みんなで使うレシピと買い物と献立のためのとても長い名前のライブラリ".repeat(2));
    await page.keyboard.press("Enter");
    await page.locator(".library-form").waitFor({ state: "detached" });
  }, "libraries=local,cut"],
  ["sharing-first-looking", recipes, BIG, es, press("Reintentar"), "libraries=local,cut&slow=900"],
  ["sharing-first-again", recipes, SMALL, pt, async (page) => {
    await press("Tentar de novo")(page);
    await page.locator("dialog .btn-long").waitFor();
  }, "libraries=local,cut"],
  ["sharing-remove-cut", recipes, BIG, es, async (page) => {
    await more(page);
    await press("Quitar")(page);
  }, "libraries=local,cut"],
  ["sharing-remove-cut-ja", recipes, SMALL, { ...ja, look: dark }, async (page) => {
    await more(page);
    await press("取り除く")(page);
  }, "libraries=local,cut"],
  ["sharing-first-arrived", recipes, BIG, es, async (page) => {
    await press("Reintentar")(page);
    await page.locator("dialog .invite").waitFor();
  }, "libraries=local,cut-late"],
  ["sharing-first-earlier", recipes, BIG, es, async (page) => {
    await press("Compartir")(page);
    await page.locator(".option-card input").last().check();
    await page.locator("dialog .btn-long").click();
    await page.locator("dialog .invite").waitFor();
  }, "libraries=local,arrived"],
  ["sharing-libraries-cut", "#/libraries", BIG, es, null, "libraries=local,cut"],
  // More people see it than before, or it is another: nobody is invited or taken out until the person answers.
  ["sharing-ask-organization", team, BIG, es, null, "team=now-organization,member"],
  ["sharing-ask-organization-ja", team, SMALL, { ...ja, look: dark }, null, "team=now-organization,member"],
  ["sharing-people-stopped", team, tall, es, async (page) => {
    await page.locator(".person [aria-label='Quitar a Marcos Gil']").click();
    await page.locator("dialog .btn-danger").click();
    await page.locator(".row-below .notice").waitFor();
  }, "team=replaced,later"],
  ["sharing-invite-stopped", team, tall, { ...es, look: dark }, async (page) => {
    await page.locator(".invite input").fill("lucia-vega");
    await page.keyboard.press("Enter");
    await page.locator(".invite .notice").waitFor();
  }, "team=now-organization,later"],
  ["sharing-team-edit-name", team, BIG, es, async (page) => {
    await page.locator(".library-edit").click();
    await page.locator(".library-form input").first().fill("Ventas");
  }],
  // Leaving it with something halfway.
  ["sharing-stop-decide", team, BIG, es, async (page) => {
    await more(page);
    await press("Dejar de compartir")(page);
  }, "team=decide"],
  ["sharing-stop-asked", team, BIG, pt, async (page) => {
    await more(page);
    await press("Parar de compartilhar")(page);
  }, "team=again"],
  ["sharing-remove-decide", team, BIG, es, async (page) => {
    await more(page);
    await press("Quitar")(page);
  }, "team=decide"],
  ["sharing-remove-asked", team, BIG, es, async (page) => {
    await more(page);
    await press("Quitar")(page);
  }, "team=emptied"],
  ["sharing-remove-offline", team, BIG, { ...es, privacy: { offline: true } }, async (page) => {
    await more(page);
    await press("Quitar")(page);
  }],
  // Choosing between two texts.
  ["sharing-conflict-files", "#/conflicts/team", BIG, es, null, "conflicts=1"],
  ["sharing-conflict-files-wide", "#/conflicts/team", WIDE, es, null, "conflicts=1"],
  ["sharing-conflict-files-ja", "#/conflicts/team", SMALL, { ...ja, look: dark }, null, "conflicts=1"],
  ["sharing-conflict-again", "#/conflicts/team", BIG, es, async (page) => {
    await page.locator(".option-card, .choice-card").first().waitFor();
    await page.locator(".choices input").first().check();
    await press("Aplicarlo")(page);
    await page.locator(".proposal-scroll .notice").waitFor();
  }, "conflicts=1&again=1"],
  ["sharing-conflict-asks", "#/conflicts/team", BIG, es, null, "team=now-public"],
  ["sharing-conflict-offline", "#/conflicts/team", BIG, { ...es, privacy: { offline: true } }],
  ["sharing-account", "#/account", BIG, es],
  ["sharing-account-dark", "#/account", BIG, { ...es, look: dark }],
  ["sharing-account-ja", "#/account", BIG, ja],
  ["sharing-account-small", "#/account", SMALL, es, null, "account=community,forgotten"],
  ["sharing-account-none", "#/account", BIG, es, null, "account=none"],
  ["sharing-account-none-dark", "#/account", BIG, { ...es, look: dark }, null, "account=none"],
  ["sharing-account-none-ja", "#/account", SMALL, ja, null, "account=none"],
  ["sharing-account-expired", "#/account", BIG, es, null, "account=expired"],
  ["sharing-account-expired-ja", "#/account", SMALL, { ...ja, look: dark }, null, "account=expired"],
  ["sharing-account-key", "#/account", BIG, es, null, "account=none,key,forgotten"],
  ["sharing-account-code", "#/account", BIG, es, async (page) => {
    await press("Entrar con GitHub")(page);
    await page.locator(".sign-in-code").waitFor();
  }, "account=none&slow=300"],
  ["sharing-account-offline", "#/account", BIG, { ...es, privacy: { offline: true } }, null, "account=none"],
];
