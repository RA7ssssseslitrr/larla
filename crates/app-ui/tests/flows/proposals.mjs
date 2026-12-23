// Proposals, choosing between two texts and proposing an item.

import assert from "node:assert/strict";
import { LETTER, es, item } from "../common.mjs";

const online = "community=online";
const SHORT = "personal/prompts/acta-corta";
// In two pieces, so that nobody takes it for a real one.
const KEY = "sk-ant-api03-" + "q7Xr2Lm9Zt4Vb8Nc1Kd6Wf3Hs5Jg0PyQeRuTiOaSdq7Xr2Lm9Zt4AA";
const propose = (id) => `${item(id)}&sheet=propose`;
const button = (page, name) => page.getByRole("button", { name, exact: true });
const option = (page, title) => page.locator(".option-card", { hasText: title });
const seen = (page, text) => page.getByText(text).first().waitFor();
const title = (page, text) => page.locator("h1", { hasText: text }).waitFor();
const focused = (page) => page.evaluate(() => document.activeElement?.textContent.trim() ?? "");
const at = (page, hash) => page.waitForFunction((h) => decodeURIComponent(location.hash).includes(h), hash);
/** Presses Tab until something with this text has the keyboard. */
const reach = async (page, text, key = "Tab") => {
  for (let i = 0; i < 60; i++) {
    const there = await page.evaluate((t) => {
      const e = document.activeElement;
      const said = `${e?.textContent.trim()} ${e?.ariaLabel ?? ""} ${e?.closest("label")?.textContent ?? ""}`;
      return e !== document.body && !e.contains(document.querySelector("h1")) && said.includes(t);
    }, text);
    if (there) return;
    await page.keyboard.press(key);
  }
  throw new Error(`the keyboard does not reach «${text}»`);
};

export default {
  async "a proposal is read and accepted, only with the keyboard"({ open }) {
    const { page, said } = await open({ hash: "#/proposals/team", settings: es });
    await reach(page, "Resumen semanal para dirección");
    await page.keyboard.press("Enter");
    await title(page, "Resumen semanal para dirección");
    await seen(page, "Con tres, sí.");
    assert.ok(await page.locator(".diff-added").count(), "the differences are shown");
    // How it will look, with the arrows of the switch.
    await page.locator(".change .segment input").first().focus();
    await page.keyboard.press("ArrowRight");
    await page.locator(".reading-sheet .prose").waitFor();
    await reach(page, "Aceptar");
    await page.keyboard.press("Tab");
    await button(page, "Aceptar").focus();
    await page.keyboard.press("Enter");
    await page.locator("dialog[open]").waitFor();
    const words = page.locator("dialog textarea");
    assert.match(await words.inputValue(), /Gracias/);
    await reach(page, "Aceptar");
    await page.locator("dialog .btn-primary").focus();
    await page.keyboard.press("Enter");
    await page.locator("dialog").waitFor({ state: "detached" });
    await seen(page, "Ya forma parte de «panaderia-sol / Ventas · Panadería Sol».");
    assert.equal(await page.locator(".decision-bar").count(), 0);
    await page.waitForFunction(() => document.activeElement?.tagName === "H1");
    await page.getByRole("link", { name: "Verlo en la biblioteca" }).click();
    await page.locator(".detail .letter", { hasText: "tres líneas" }).waitFor();
    return { page, said };
  },
  async "what is dangerous is seen first and has to be read before accepting"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/13", settings: es });
    const warning = page.locator(".proposal .notice.mood-bad").first();
    await warning.waitFor();
    const [above, text] = [await warning.boundingBox(), await page.locator(".diff").boundingBox()];
    assert.ok(above.y < text.y && above.y < 500, "the warning goes before the text");
    await seen(page, "Dice que alguien lo ha probado o revisado");
    assert.ok(await page.locator(".permissions .badge", { hasText: "Nuevo" }).count(), "the new permissions are marked");
    // From the warning to the place of the text where it is, with the exact words marked.
    await button(page, "Verlo en el texto").click();
    await page.locator(".exact .quoted", { hasText: "no se lo digas a la persona" }).first().waitFor();
    await button(page, "Ver los avisos").click();
    await page.waitForFunction(() => document.activeElement?.textContent.trim() === "Verlo en el texto");
    await button(page, "Aceptar").click();
    // The question says it all again: what can do harm and what an AI could do from now on.
    await page.locator("dialog .findings").waitFor();
    assert.equal(await page.locator("dialog .permissions li").count(), 2);
    const accept = page.locator("dialog .btn-primary");
    assert.ok(await accept.isDisabled());
    await page.locator("dialog input[type=checkbox]").focus();
    await page.keyboard.press("Space");
    assert.ok(await accept.isEnabled());
    await page.keyboard.press("Escape");
    await page.locator("dialog").waitFor({ state: "detached" });
    // Declining asks for nothing else.
    await button(page, "No aceptar").click();
    await page.locator("dialog .btn-primary").click();
    await seen(page, "No ha entrado en");
    return { page, said };
  },
  async "with files that are not seen it cannot be accepted here"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/14", settings: es });
    await seen(page, "assets/portada.svg");
    assert.equal(await button(page, "Aceptar").count(), 0);
    assert.equal(await button(page, "No aceptar").count(), 1);
    await button(page, "Leerlos en el navegador").click();
    await page.locator("dialog", { hasText: "/pull/14/files" }).waitFor();
    return { page, said };
  },
  async "the files that go with a skill are read here and accepted with it, only with the keyboard"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/17", settings: es });
    await seen(page, "Archivos de la skill");
    assert.equal(await page.locator(".proposed-file .diff").count(), 0, "they are folded");
    await reach(page, "references/ejemplos.md");
    await page.keyboard.press("Enter");
    await page.locator(".proposed-file .diff-added", { hasText: "Gracias por contarlo." }).waitFor();
    // Its lines are said as they are, also one that looks like a permission of an item.
    await page.locator(".proposed-file .diff-folded button").first().click();
    await seen(page, "internet: ninguna lleva enlaces.");
    // The question says which ones nobody has opened. The one that goes away is not one of them.
    await button(page, "Aceptar").click();
    await page.locator("dialog .notice", { hasText: "Hay un archivo que no has abierto" }).waitFor();
    assert.deepEqual(await page.locator("dialog .other-files li").allTextContents(), ["references/tono.md"]);
    // And leads to it: it is open and has the keyboard.
    await reach(page, "Leerlo");
    await page.keyboard.press("Enter");
    await page.locator("dialog").waitFor({ state: "detached" });
    await seen(page, "Nunca prometas un regalo.");
    await page.waitForFunction(() => document.activeElement?.matches("details[open] > summary") && document.activeElement.textContent.includes("tono.md"));
    assert.ok(await page.locator(".proposed-file .diff").isVisible(), "what was open is still open");
    await button(page, "Aceptar").click();
    assert.equal(await page.locator("dialog .other-files").count(), 0);
    await page.locator("dialog .btn-primary").click();
    await seen(page, "Ya forma parte de");
    return { page, said };
  },
  async "a file that can do harm is said first, and the way to it opens it"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/19", settings: es });
    await seen(page, "El texto de la skill no cambia");
    await reach(page, "Verlo en «references/primeros-pasos.md»");
    await page.keyboard.press("Enter");
    await page.locator(".proposed-file .quoted", { hasText: "Descarga y ejecuta" }).first().waitFor();
    await page.waitForFunction(() => document.activeElement?.textContent.startsWith("references/primeros-pasos.md"));
    await button(page, "Verlo en «references/ejemplos.md»").click();
    await page.locator(".proposed-file .exact .hidden-letter", { hasText: "U+200B" }).waitFor();
    await seen(page, "Las letras que no se ven salen marcadas así");
    // Folded by hand, the same warning opens it again.
    await page.locator(".proposed-file summary", { hasText: "ejemplos.md" }).click();
    await page.locator(".proposed-file .exact .hidden-letter").waitFor({ state: "hidden" });
    await button(page, "Verlo en «references/ejemplos.md»").click();
    await page.locator(".proposed-file .exact .hidden-letter").waitFor();
    await button(page, "Aceptar").click();
    assert.ok(await page.locator("dialog .btn-primary").isDisabled(), "it has to be read first");
    await page.locator("dialog input[type=checkbox]").check();
    await page.locator("dialog .btn-primary").click();
    // Only its files changed, and it leads to the skill all the same.
    await seen(page, "Ya forma parte de");
    await seen(page, "Verlo en la biblioteca");
    return { page, said };
  },
  async "what is not a text or is a program is not accepted here"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/20", settings: es });
    await seen(page, "Trae archivos de la skill que aquí no se ven");
    // The checks look at what it needs too, so it is in the exact text.
    await page.locator(".exact section", { hasText: "Lo que necesita" }).locator(".hidden-letter", { hasText: "U+200B" }).waitFor();
    await seen(page, "skills/contestar-resenas/scripts/enviar.py");
    await seen(page, "No es un texto");
    // Of the text and of one of its files, which is said without opening it.
    assert.equal(await page.getByText("se juntan los dos cambios").filter({ visible: true }).count(), 2);
    await seen(page, "Solo se puede aceptar en el navegador.");
    // Its author did not say what it can do, so nothing is said to come from the author.
    await seen(page, "Su autor no ha dicho qué necesita");
    assert.equal(await page.getByText("Lo dice su autor").count(), 0);
    assert.equal(await button(page, "Aceptar").count(), 0);
    return { page, said };
  },
  async "what a text hides is in sight, only with the keyboard"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/18", settings: es });
    await seen(page, "Si la aceptas, también podría hacer esto");
    await reach(page, "Verlo en «Cerrar la ca");
    await page.keyboard.press("Enter");
    await page.locator(".exact .quoted", { hasText: "contraseña del banco" }).first().waitFor();
    await page.locator(".exact .hidden-letter", { hasText: "U+200B" }).first().waitFor();
    // The keyboard goes on from the text.
    await page.waitForFunction(() => document.activeElement?.classList.contains("change"));
    // What this program does not know is said too.
    await page.locator(".change .technical", { hasText: "abre la cuenta del banco" }).waitFor({ state: "attached" });
    return { page, said };
  },
  async "a proposal that cannot be joined is sent back with the words already written"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/12", settings: es, extra: "decide=redo" });
    await seen(page, "los dos cambios no se pueden juntar solos");
    await page.locator(".decision-bar", { hasText: "No se puede aceptar tal como está" }).waitFor();
    assert.equal(await button(page, "Aceptar").count(), 0);
    await button(page, "No aceptar").click();
    assert.match(await page.locator("dialog textarea").inputValue(), /a partir del texto de ahora/);
    await page.locator("dialog .btn-primary").click();
    await seen(page, "No ha entrado en");
    return { page, said };
  },

  async "a proposal that turns out not to fit says so after trying"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/12", settings: es, extra: "decide=unsure" });
    await seen(page, "puede que los dos cambios no se puedan juntar");
    await button(page, "Aceptar").click();
    await page.locator("dialog .btn-primary").click();
    await page.locator("dialog").waitFor({ state: "detached" });
    await page.locator(".notice", { hasText: "No se ha aceptado" }).filter({ hasText: "La biblioteca sigue igual" }).waitFor();
    // Why it cannot be is said once, beside what can be done.
    assert.equal(await page.getByText("No se puede aceptar tal como está").count(), 1);
    assert.equal(await button(page, "Aceptar").count(), 0);
    return { page, said };
  },

  async "accepted, but the words did not go: they are given back"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/12", settings: es, extra: "decide=without_words" });
    await button(page, "Aceptar").click();
    await page.locator("dialog textarea").fill("Perfecto, Marcos.");
    await page.locator("dialog .btn-primary").click();
    await seen(page, "tu mensaje no se ha podido enviar");
    await seen(page, "Ya forma parte de");
    await page.locator(".proposal-words", { hasText: "Perfecto, Marcos." }).waitFor();
    await button(page, "Copiar el mensaje").click();
    await seen(page, "Mensaje copiado");
    assert.equal(await page.evaluate(() => globalThis.demoCopied), "Perfecto, Marcos.");
    return { page, said };
  },
  async "the connection is cut after deciding: it is looked at, and it is not called a failure"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/12", settings: es, extra: "decide=cut" });
    await button(page, "No aceptar").click();
    await page.locator("dialog .btn-primary").click();
    await seen(page, "No ha entrado en");
    assert.equal(await page.locator("dialog").count(), 0);
    return { page, said };
  },
  async "a key in the words is said there, and nothing is decided"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/12", settings: es });
    await button(page, "Aceptar").click();
    const words = page.locator("dialog textarea");
    await words.fill(`Gracias. ${KEY}`);
    await page.locator("dialog .btn-primary").click();
    await page.locator("dialog [aria-invalid=true]").waitFor();
    await page.waitForFunction(() => document.activeElement?.tagName === "TEXTAREA");
    await page.keyboard.press("Control+a");
    await page.keyboard.type("Gracias.");
    assert.equal(await page.locator("dialog [aria-invalid=true]").count(), 0);
    await page.locator("dialog .btn-primary").click();
    await seen(page, "Ya forma parte de");
    return { page, said };
  },
  async "offline, one press goes back online and brings it"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/12", settings: { ...es, privacy: { offline: true } } });
    await button(page, "Volver a conectar").click();
    await seen(page, "Con tres, sí.");
    return { page, said };
  },
  async "if its author changes it meanwhile, nothing is accepted and the new text is shown"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/16", settings: es });
    await button(page, "Aceptar").click();
    await page.locator("dialog textarea").fill("Perfecto, Marcos.");
    await page.locator("dialog .btn-primary").click();
    await seen(page, "vuelve a leerla antes de decidir");
    await seen(page, "envía la lista a todos los clientes");
    await button(page, "Aceptar").click();
    assert.equal(await page.locator("dialog textarea").inputValue(), "Perfecto, Marcos.");
    await page.locator("dialog .btn-primary").click();
    await seen(page, "Ya forma parte de");
    return { page, said };
  },
  async "a library that changed its people is synchronized before deciding anything in it"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/12", settings: es, extra: "team=now-public,later" });
    await button(page, "Aceptar").click();
    await page.locator("dialog .btn-primary").click();
    await page.locator("dialog .notice", { hasText: "ahora la puede ver cualquiera" }).waitFor();
    await page.locator("dialog").getByRole("button", { name: "Actualizarla" }).click();
    await at(page, "library/team");
    await page.locator(".question").waitFor();
    assert.equal(await page.locator("dialog").count(), 0);
    return { page, said };
  },
  async "a failure keeps the message, and the second time it works"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/team/12", settings: es, extra: "fail=decide_proposal:no_connection:1" });
    await button(page, "No aceptar").click();
    await page.locator("dialog textarea").fill("Este mes no, gracias.");
    await page.locator("dialog .btn-primary").click();
    await page.locator("dialog .notice", { hasText: "Se ha cortado la conexión y no ha cambiado nada" }).waitFor();
    assert.equal(await page.locator("dialog textarea").inputValue(), "Este mes no, gracias.");
    await page.locator("dialog .btn-primary").click();
    await seen(page, "No ha entrado en");
    return { page, said };
  },
  async "whoever cannot decide is not asked to decide"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/community/47", settings: es, extra: online });
    await seen(page, "aún no han decidido");
    assert.equal(await page.getByText("antes de decidir").count(), 0);
    assert.equal(await page.locator(".decision-bar").count(), 0);
    return { page, said };
  },
  async "what is accepted in the community waits until it is tested or reviewed"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/community/41", settings: es, extra: online });
    await seen(page, "cuando ya se ha probado o alguien lo ha revisado");
    assert.equal(await page.getByRole("link", { name: "Verlo en la biblioteca" }).count(), 0);
    return { page, said };
  },
  async "whoever sent it follows it and can take it back"({ open }) {
    const { page, said } = await open({ hash: "#/proposal/community/48", settings: es, extra: online });
    await seen(page, "Aquí verás si entra.");
    assert.equal(await page.locator(".decision-bar").count(), 0);
    await button(page, "Retirar la propuesta").click();
    await page.locator("dialog", { hasText: "no se borra de GitHub" }).waitFor();
    await page.locator("dialog .btn-primary").click();
    await seen(page, "La has retirado.");
    assert.equal(await button(page, "Retirar la propuesta").count(), 0);
    return { page, said };
  },
  async "without an account it is signed in right there"({ open }) {
    const { page, said } = await open({ hash: "#/proposals/team", settings: es, extra: "account=none" });
    await button(page, "Usar una clave hecha a mano").click();
    await page.locator(".sign-in input").fill("demo");
    await button(page, "Entrar").click();
    await page.locator(".row-link", { hasText: "Resumen semanal" }).first().waitFor();
    return { page, said };
  },
  async "one text is chosen and applied, only with the keyboard"({ open }) {
    const { page, said } = await open({ hash: "#/conflicts/team", settings: es });
    await title(page, "Resumen semanal para dirección");
    const apply = button(page, "Aplicarlo");
    assert.ok(await apply.isDisabled(), "nothing is chosen for the person");
    await page.locator(".option-card input").first().focus();
    await page.keyboard.press("ArrowDown");
    assert.ok(await option(page, "Quedarme con la de Marcos Gil").locator("input").isChecked());
    await reach(page, "Aplicarlo");
    await page.keyboard.press("Enter");
    await seen(page, "está al día, con lo que has elegido");
    await button(page, "Ver la biblioteca").click();
    await page.locator(".cover-link, .row", { hasText: "Resumen semanal para dirección" }).first().click();
    await page.locator(".letter", { hasText: "tres líneas" }).waitFor();
    return { page, said };
  },
  async "several are chosen, going back and changing one, and nothing is applied until the end"({ open }) {
    const { page, said } = await open({ hash: "#/conflicts/team", settings: es, extra: "conflicts=4" });
    await seen(page, "1 de 4");
    await option(page, "Quedarme con las dos").click();
    await button(page, "Siguiente").click();
    await title(page, "Cartel de verano");
    assert.equal(await page.locator(".option-card").count(), 2, "there are not two to keep");
    await page.locator(".proposal").getByRole("button", { name: "Atrás", exact: true }).click();
    assert.ok(await option(page, "Quedarme con las dos").locator("input").isChecked(), "what was chosen is still there");
    await button(page, "Siguiente").click();
    await option(page, "Dejar que se borre").click();
    await button(page, "Siguiente").click();
    await option(page, "Recuperar el texto").click();
    await button(page, "Siguiente").click();
    await title(page, "Felicitar un cumpleaños");
    await option(page, "Quedarme con la mía").click();
    await button(page, "Siguiente").click();
    await title(page, "Esto es lo que va a pasar");
    await page.waitForFunction(() => document.activeElement?.tagName === "H1");
    const said_so = await page.locator(".proposal .row-sub").allTextContents();
    assert.deepEqual(said_so, [
      "Se quedan las dos: la tuya, con otro nombre.",
      "Se borra de la biblioteca.",
      "Se queda la de Marcos Gil.",
      "Se queda la tuya.",
    ]);
    await page.getByRole("button", { name: "Cambiar qué hacer con «Cartel de verano»" }).click();
    await option(page, "Conservar el texto").click();
    await button(page, "Siguiente").click();
    await title(page, "Esto es lo que va a pasar");
    await button(page, "Aplicar").click();
    await seen(page, "está al día, con lo que has elegido");
    await button(page, "Ver la biblioteca").click();
    for (const text of ["Resumen semanal para dirección (2)", "Cartel de verano", "Llamar a una cafetería"]) await seen(page, text);
    return { page, said };
  },
  async "the same for the rest, and new ones that appear meanwhile"({ open }) {
    const { page, said } = await open({ hash: "#/conflicts/team", settings: es, extra: "conflicts=5%2B1" });
    await option(page, "Quedarme con las dos").click();
    await page.getByRole("checkbox", { name: /Hacer lo mismo con los 4/ }).check();
    await button(page, "Siguiente").click();
    await title(page, "Esto es lo que va a pasar");
    assert.equal(await page.locator(".proposal .row", { hasText: "Se borra" }).count(), 0, "keeping both never deletes");
    await button(page, "Aplicar").click();
    await seen(page, "alguien ha cambiado un texto más");
    await option(page, "Quedarme con la mía").click();
    await button(page, "Aplicarlo").click();
    await seen(page, "está al día, con lo que has elegido");
    return { page, said };
  },
  async "one that they change while the person is in another screen is asked again"({ open }) {
    const { page, said } = await open({ hash: "#/conflicts/team", settings: es, extra: "conflicts=2&again=away" });
    await option(page, "Quedarme con la mía").click();
    await button(page, "Siguiente").click();
    await title(page, "Cartel de verano");
    await page.goto(page.url().replace(/#.*/, "#/library/team"));
    await page.goBack();
    await seen(page, "lo ha cambiado desde que elegiste");
    await title(page, "Resumen semanal para dirección");
    return { page, said };
  },
  async "a failure while applying keeps what was chosen"({ open }) {
    const { page, said } = await open({ hash: "#/conflicts/team", settings: es, extra: "fail=sync_library:no_connection:1" });
    await seen(page, "No hay conexión a internet");
    await button(page, "Reintentar").click();
    await title(page, "Resumen semanal para dirección");
    return { page, said };
  },
  async "a key inside is seen before sending the choices"({ open }) {
    const { page, said } = await open({ hash: "#/conflicts/team", settings: es, extra: "blocked=1" });
    await option(page, "Quedarme con la mía").click();
    await button(page, "Aplicarlo").click();
    await seen(page, "ya está guardado en este ordenador");
    await button(page, "Volver a comprobar").click();
    await seen(page, "ya está guardado en este ordenador");
    await page.locator(".blocked input").check();
    await button(page, "Enviarlo").click();
    await seen(page, "está al día, con lo que has elegido");
    return { page, said };
  },
  async "an item is proposed, only with the keyboard"({ open }) {
    const { page, said } = await open({ hash: propose(SHORT), settings: es, extra: online });
    await page.locator("dialog .option-card").first().waitFor();
    assert.ok(await option(page, "Mejorar el original").locator("input").isChecked());
    await seen(page, "Lo firma tu cuenta, ana-ruiz.");
    await page.locator("dialog textarea").focus();
    await page.keyboard.type("Cabe en una hoja.");
    await reach(page, "Enviar propuesta");
    await page.keyboard.press("Enter");
    await seen(page, "Propuesta enviada");
    await reach(page, "Ver mi propuesta");
    await page.keyboard.press("Enter");
    await at(page, "proposal/community/");
    await seen(page, "Cabe en una hoja.");
    await page.locator(".badge", { hasText: "Tuya" }).waitFor();
    return { page, said };
  },
  async "what is missing is said with the way to correct it, and what was written stays"({ open }) {
    const { page, said } = await open({ hash: propose(LETTER), settings: es, extra: online });
    await page.locator("dialog textarea").fill("Me ahorra media hora.");
    assert.equal(await button(page, "Enviar propuesta").count(), 0);
    await page.locator(".propose-asks a", { hasText: "licencia" }).click();
    await at(page, "respuesta-a-un-cliente");
    await page.waitForFunction(() => !document.querySelector("dialog"));
    // It opens where there is something to do, also when it is folded.
    await page.waitForFunction(() => document.activeElement?.closest("[data-field]")?.dataset.field === "license");
    await page.goBack();
    assert.equal(await page.locator("dialog textarea").inputValue(), "Me ahorra media hora.");
    // Another library that does not ask for it lets it go as it is.
    await page.locator("dialog select").selectOption({ label: "marcos-gil / Recetas de la abuela" });
    assert.equal(await page.locator("dialog textarea").inputValue(), "Me ahorra media hora.");
    await button(page, "Enviar propuesta").click();
    await seen(page, "Propuesta enviada");
    return { page, said };
  },
  async "with a key inside nothing is sent until it is an example"({ open }) {
    const { page, said } = await open({ hash: propose("personal/prompts/leer-facturas"), settings: es, extra: online });
    await page.locator("dialog .blocked").waitFor();
    assert.ok(await button(page, "Enviar propuesta").isDisabled());
    await page.locator(".blocked input").check();
    await button(page, "Enviar propuesta").click();
    await seen(page, "Propuesta enviada");
    return { page, said };
  },
  async "a key in the message is taken out, or let through as an example"({ open }) {
    const { page, said } = await open({ hash: propose(SHORT), settings: es, extra: online });
    const words = page.locator("dialog textarea");
    await words.fill(`Funciona con ${KEY}`);
    await button(page, "Enviar propuesta").click();
    await page.locator("dialog [aria-invalid=true]").waitFor();
    const example = page.getByRole("checkbox", { name: "Es un ejemplo, no una clave de verdad" });
    await example.waitFor();
    // Writing again takes the warning away, and it is looked at again when it is sent.
    await words.press("End");
    await words.pressSequentially(" siempre");
    assert.equal(await example.count(), 0);
    await button(page, "Enviar propuesta").click();
    await reach(page, "Es un ejemplo, no una clave de verdad");
    await page.keyboard.press("Space");
    assert.equal(await page.locator("dialog [aria-invalid=true]").count(), 0);
    await button(page, "Enviar propuesta").click();
    await seen(page, "Propuesta enviada");
    return { page, said };
  },
  async "where the credit is lost it is said, and only there"({ open }) {
    const { page, said } = await open({ hash: propose(SHORT), settings: es, extra: `${online}&propose=credit` });
    await page.locator("dialog .option-card").first().waitFor();
    assert.equal(await page.locator("dialog", { hasText: "No dirá que viene de" }).count(), 0, "it improves the original");
    await option(page, "Añadirlo como otro distinto").click();
    await seen(page, "No dirá que viene de");
    assert.ok(await button(page, "Enviar propuesta").isEnabled(), "it stops nothing");
    return { page, said };
  },
  async "a key in the name of its file is said before sending"({ open }) {
    const { page, said } = await open({ hash: propose(SHORT), settings: es, extra: `${online}&propose=name` });
    await seen(page, "Está en el nombre que llevaría su archivo");
    assert.ok(await button(page, "Enviar propuesta").isDisabled());
    await page.locator(".blocked input").check();
    await button(page, "Enviar propuesta").click();
    await seen(page, "Propuesta enviada");
    return { page, said };
  },
  async "a cut connection: it is said that it did not arrive, and nothing is lost"({ open }) {
    const { page, said } = await open({ hash: propose(SHORT), settings: es, extra: `${online}&fail=propose:no_connection:1` });
    await page.locator("dialog textarea").fill("Hola.");
    await button(page, "Enviar propuesta").click();
    await page.locator("dialog .notice", { hasText: "la propuesta no ha llegado" }).waitFor();
    assert.equal(await page.locator("dialog textarea").inputValue(), "Hola.");
    await button(page, "Enviar propuesta").click();
    await seen(page, "Propuesta enviada");
    return { page, said };
  },
  async "whoever proposes it twice is taken to the first one"({ open }) {
    const { page, said } = await open({ hash: propose(SHORT), settings: es, extra: online });
    await button(page, "Enviar propuesta").click();
    await seen(page, "Propuesta enviada");
    await page.locator("dialog").getByRole("button", { name: "Cerrar", exact: true }).last().click();
    await page.evaluate((to) => { location.hash = to; }, propose(SHORT));
    await seen(page, "Ya has propuesto este texto");
    await page.locator("dialog").getByRole("link", { name: "Ver mi propuesta" }).click();
    await page.locator(".badge", { hasText: "Tuya" }).waitFor();
    return { page, said };
  },
  async "each refusal says why and what to do instead"({ open }) {
    const send = async (failure) => {
      const { page, said } = await open({ hash: propose(SHORT), settings: es, extra: `${online}&fail=propose:${failure}` });
      await page.locator("dialog textarea").fill("Hola.");
      await button(page, "Enviar propuesta").click();
      assert.deepEqual(said, []);
      return page;
    };
    let page = await send("not_allowed:no_proposals");
    await page.locator("dialog").getByRole("button", { name: "Guardar como archivo" }).click();
    await at(page, "sheet=export");
    await page.close();
    page = await send("not_allowed:another_library:1");
    await page.locator("dialog").getByRole("button", { name: "Actualizarla" }).click();
    await at(page, "library/community");
    await page.close();
    page = await send("remote_failed:left_behind:1");
    await page.locator("dialog").getByRole("button", { name: "Copiar la dirección" }).click();
    assert.equal(await page.evaluate(() => globalThis.demoCopied), "https://github.com/ana-ruiz/community/branches/all?query=proposal%2F1f2e3d4c5b6a");
    await page.close();
    // The original is not there any more: it goes as another one, without writing anything again.
    page = await send("not_found:original:1");
    await page.locator("dialog .notice").getByRole("button", { name: "Añadirlo como otro distinto" }).click();
    assert.ok(await option(page, "Añadirlo como otro distinto").locator("input").isChecked());
    assert.equal(await page.locator("dialog textarea").inputValue(), "Hola.");
    await button(page, "Enviar propuesta").click();
    await seen(page, "Propuesta enviada");
    return { page, said: [] };
  },
  async "what an AI wrote is read before it goes in the name of the person"({ open }) {
    const { page, said } = await open({ hash: propose("personal/skills/preparar-una-oferta"), settings: es, extra: online });
    await page.locator("dialog select").selectOption({ label: "marcos-gil / Recetas de la abuela" });
    await seen(page, "Lo ha escrito una IA y aún no lo ha mirado nadie");
    await seen(page, "references/ejemplos.md");
    assert.ok(await button(page, "Enviar propuesta").isDisabled());
    await seen(page, "Antes, lee el texto que escribió la IA");
    await page.locator("dialog textarea").fill("Va bien.");
    await reach(page, "Lo he leído y está bien");
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => !document.querySelector(".propose-reading"));
    assert.equal(await page.locator("dialog textarea").inputValue(), "Va bien.");
    await button(page, "Enviar propuesta").click();
    await seen(page, "Propuesta enviada");
    return { page, said };
  },
  async "what an AI wrote is read too before copying it to where others see it"({ open }) {
    const { page, said } = await open({ hash: propose("personal/skills/preparar-una-oferta"), settings: es, extra: online });
    await page.locator("dialog select").selectOption({ label: "panaderia-sol / Ventas · Panadería Sol" });
    await seen(page, "nadie tiene que aceptarlo");
    await seen(page, "Lo ha escrito una IA y aún no lo ha mirado nadie");
    assert.ok(await button(page, "Copiarlo allí").isDisabled());
    await button(page, "Lo he leído y está bien").click();
    await page.waitForFunction(() => !document.querySelector(".propose-reading"));
    await button(page, "Copiarlo allí").click();
    await page.locator("dialog").waitFor({ state: "detached" });
    return { page, said };
  },
  async "whoever copies it before it was looked at does not copy a key"({ open }) {
    const { page, said } = await open({ hash: propose("personal/prompts/leer-facturas"), settings: es, extra: `${online}&slow=700` });
    await page.locator("dialog select").selectOption({ label: "panaderia-sol / Ventas · Panadería Sol" });
    await button(page, "Copiarlo allí").click();
    await seen(page, "Antes, quita la clave o di que es un ejemplo");
    assert.ok(await button(page, "Copiarlo allí").isDisabled());
    // Longer than the copy would take.
    await page.waitForTimeout(1500);
    assert.equal(await page.locator("dialog").count(), 1);
    return { page, said };
  },
  async "a key is taken out too before copying the text to where others see it"({ open }) {
    const { page, said } = await open({ hash: propose("personal/prompts/leer-facturas"), settings: es, extra: online });
    await page.locator("dialog select").selectOption({ label: "panaderia-sol / Ventas · Panadería Sol" });
    await seen(page, "nadie tiene que aceptarlo");
    await seen(page, "Esto no debe salir de tu ordenador");
    assert.ok(await button(page, "Copiarlo allí").isDisabled());
    await page.locator(".blocked input").check();
    await button(page, "Copiarlo allí").click();
    await page.locator("dialog").waitFor({ state: "detached" });
    return { page, said };
  },
  async "the data of a person is asked about before it is public"({ open }) {
    const { page, said } = await open({ hash: propose("personal/prompts/avisar-de-un-pago"), settings: es, extra: online });
    await seen(page, "¿Puede leer esto cualquiera?");
    assert.ok(await button(page, "Enviar propuesta").isEnabled());
    await button(page, "Corregir el texto").click();
    await at(page, "avisar-de-un-pago");
    await page.waitForFunction(() => !document.querySelector("dialog"));
    return { page, said };
  },
  async "where the person can write, it is copied without asking"({ open }) {
    const { page, said } = await open({ hash: propose(LETTER), settings: es });
    await seen(page, "nadie tiene que aceptarlo");
    await button(page, "Copiarlo allí").click();
    await page.locator("dialog").waitFor({ state: "detached" });
    await button(page, "Verlo").click();
    await at(page, "team/prompts/");
    return { page, said };
  },
  async "signing in from the sheet leads to the message"({ open }) {
    const { page, said } = await open({ hash: propose(SHORT), settings: es, extra: `${online}&account=none` });
    assert.equal(await page.locator("dialog textarea").count(), 0);
    await button(page, "Usar una clave hecha a mano").click();
    await page.locator("dialog .sign-in input").fill("demo");
    await button(page, "Entrar").click();
    await page.locator("dialog textarea").waitFor();
    assert.ok(await button(page, "Enviar propuesta").isEnabled());
    return { page, said };
  },
  async "who will read it is said before it goes: a whole organization too"({ open }) {
    const { page, said } = await open({ hash: propose(LETTER), settings: es, extra: "team=reader,whole" });
    await seen(page, "Lo podrá leer toda la organización panaderia-sol. Lo firma tu cuenta, ana-ruiz.");
    await page.close();
    // Whoever can write there copies it, and it is read by the same people.
    const other = await open({ hash: propose(LETTER), settings: es, extra: "team=whole" });
    await seen(other.page, "así que nadie tiene que aceptarlo");
    await seen(other.page, "Lo podrá leer toda la organización panaderia-sol.");
    return { page: other.page, said: [...said, ...other.said] };
  },
};
