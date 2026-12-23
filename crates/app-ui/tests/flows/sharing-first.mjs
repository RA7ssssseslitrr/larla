// The first time that a library leaves the computer: who will see it, what deserves a look, the texts of an AI that nobody
// has read, and a sharing that is cut.

import assert from "node:assert/strict";
import { at, button, dialog, es, more, toast } from "../common.mjs";

const recipes = "#/library/recetas";
const share = (page) => button(page, "Compartir").click();
const next = (page) => dialog(page).locator(".btn-long:not([disabled])").click();
const done = (page) => dialog(page).getByText("«Recetas de casa» ya está compartida").waitFor();
const facts = (page, text) => page.locator(".library-facts", { hasText: text }).waitFor();
const TO_INVITED = "Compartir «Recetas de casa» con quien yo invite";
const TO_ALL = "Publicar «Recetas de casa» para todo el mundo";
/** Shares with that short name, which decides how the demo ends. */
async function shareAs(page, name) {
  await share(page);
  await button(dialog(page), "Cambiar").click();
  await dialog(page).getByLabel("Nombre corto").fill(name);
  await next(page);
}

export default {
  async "the texts of an AI are read one after another before sharing, only with the keyboard"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,ai" });
    const go = async (name) => {
      await button(page, name).last().focus();
      await page.keyboard.press("Enter");
    };
    await go("Compartir");
    await dialog(page).waitFor();
    await go("Siguiente");
    await dialog(page).getByText("2 textos que escribió una IA esperan tu visto bueno").waitFor();
    // Nothing is shared from here until there is a decision about each one.
    assert.equal(await button(dialog(page), TO_INVITED).count(), 0);
    await go("Leer los 2 que faltan");
    await at(page, "Texto 1 de 2");
    await dialog(page).locator(".reading-sheet").waitFor();
    await go("Lo he leído y está bien");
    await at(page, "Texto 2 de 2");
    // It is the last one: there is no other to go to meanwhile.
    assert.equal(await button(dialog(page), "Dejarlo para luego").count(), 0);
    await go("Lo he leído y está bien");
    await dialog(page).getByText("No queda ningún texto de una IA pendiente").waitFor();
    assert.equal(await dialog(page).locator(".ai-look-read").count(), 2);
    await go(TO_INVITED);
    await done(page);
    await page.waitForFunction(() => document.activeElement?.closest(".invite"));
    return { page, said };
  },

  async "many texts of an AI can be left for later, marked or taken for good, and more can come"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,ai-many,ai-turns,renames" });
    await share(page);
    await next(page);
    await dialog(page).getByText("25 textos que escribió una IA esperan tu visto bueno").waitFor();
    await button(dialog(page), "Mostrar 19 más").click();
    assert.equal(await dialog(page).locator(".ai-look-line").count(), 25);
    // The keyboard goes on in the first one that was not there.
    await at(page, "Resumir la carta del menú");
    await dialog(page).getByLabel("Me parece bien Escribir un correo a un proveedor").check();
    await button(dialog(page), "Leer los 24 que faltan").click();
    await dialog(page).getByText("Texto 2 de 25").waitFor();
    await button(dialog(page), "Dejarlo para luego").click();
    await dialog(page).getByText("Texto 3 de 25").waitFor();
    // The list is as it was, and the keyboard in the text that was open.
    await button(dialog(page), "Volver a la lista").click();
    await at(page, "Resumir un correo a un proveedor");
    assert.equal(await dialog(page).locator(".ai-look-line").count(), 25);
    // The button says exactly what it does, and it can be undone.
    await button(dialog(page), "Dar por buenos los 24 sin leerlos").click();
    await button(dialog(page), "Quitar las marcas").click();
    await button(dialog(page), "Dar por buenos los 25 sin leerlos").click();
    await button(dialog(page), TO_INVITED).click();
    // The rest comes then, and is asked for too.
    const news = dialog(page).getByRole("alert");
    await news.getByText("«Recetas de casa» todavía no se ha compartido").waitFor();
    await news.getByText("Hay más textos de una IA que no has leído.").waitFor();
    // Looking for them again gave another name to one of them: it opens with the one of now.
    await button(dialog(page), "Traducir la lista de alérgenos").click();
    await dialog(page).locator(".reading-sheet").waitFor();
    await button(dialog(page), "Lo he leído y está bien").click();
    await dialog(page).getByText("Texto 1 de 15").waitFor();
    await button(dialog(page), "Volver a la lista").click();
    await button(dialog(page), "Dar por buenos los 14 sin leerlos").click();
    await button(dialog(page), TO_INVITED).click();
    await done(page);
    return { page, said };
  },

  async "a text that the AI wrote again meanwhile is read again"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,ai&meanwhile=changed" });
    await share(page);
    await next(page);
    await button(dialog(page), "Responder a un cliente que se queja").click();
    await button(dialog(page), "Lo he leído y está bien").click();
    await dialog(page).getByText("Ha cambiado mientras lo mirabas").waitFor();
    await at(page, "Texto 1 de 2");
    await button(dialog(page), "Lo he leído y está bien").click();
    await dialog(page).getByText("Texto 2 de 2").waitFor();
    return { page, said };
  },

  async "going to change a text of an AI keeps what was chosen"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,ai" });
    await share(page);
    await dialog(page).getByRole("radio", { name: /Cualquiera/ }).check();
    await next(page);
    await dialog(page).getByLabel(/Me parece bien Preparar una reunión/).check();
    await button(dialog(page), "Responder a un cliente que se queja").click();
    await dialog(page).getByRole("link", { name: "Abrirlo para cambiarlo o borrarlo" }).click();
    await page.waitForFunction(() => location.hash.includes("item="));
    await page.goBack();
    await share(page);
    assert.ok(await dialog(page).getByRole("radio", { name: /Cualquiera/ }).isChecked());
    await next(page);
    await button(dialog(page), "Leer el que falta").waitFor();
    await dialog(page).getByText("Nadie lo ha leído").waitFor();
    return { page, said };
  },

  async "a sharing that was cut and did not arrive is done again"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local" });
    await shareAs(page, "cut");
    await dialog(page).waitFor({ state: "detached" });
    await at(page, "No se terminó de compartir");
    await page.locator(".sidebar .mood-warn", { hasText: "No se terminó de compartir" }).waitFor();
    await page.getByText("github.com/ana-ruiz/cut").waitFor();
    await button(page, "Reintentar").click();
    // The window is there again, with what was chosen then.
    await dialog(page).getByText("No había llegado nada. Puedes compartirla otra vez.").waitFor();
    await dialog(page).getByText("github.com/ana-ruiz/cut").waitFor();
    await button(dialog(page), "Cambiar").click();
    await dialog(page).getByLabel("Nombre corto").fill("recetas-de-casa");
    await next(page);
    await done(page);
    return { page, said };
  },

  async "one that did arrive says where it is and who sees it"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local&slow=80" });
    await share(page);
    await dialog(page).getByRole("radio", { name: /Cualquiera/ }).check();
    await button(dialog(page), "Cambiar").click();
    await dialog(page).getByLabel("Nombre corto").fill("cut-late");
    await next(page);
    await button(page, "Reintentar").click();
    await done(page);
    await dialog(page).getByText("github.com/ana-ruiz/cut-late").waitFor();
    await dialog(page).getByText("Cualquiera puede verla").waitFor();
    await button(dialog(page), "Listo").click();
    await facts(page, "Cualquiera puede verla");
    // If it is shared again another day, nobody finds chosen that anybody will see it.
    await more(page);
    await button(page, "Dejar de compartir").click();
    await button(dialog(page), "Dejar de compartir").click();
    await share(page);
    assert.ok(await dialog(page).getByRole("radio", { name: /Solo las personas/ }).isChecked());
    return { page, said };
  },

  async "one that was cut can be looked at, or left only here"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,cut" });
    // There is nothing to share again until it is known how that one ended.
    assert.equal(await button(page, "Compartir").count(), 0);
    await button(page, "Abrir su página").click();
    await dialog(page).getByText("https://github.com/ana-ruiz/recetas-de-casa").waitFor();
    await page.keyboard.press("Escape");
    await dialog(page).waitFor({ state: "detached" });
    await button(page, "Dejarla solo aquí").click();
    await toast(page, "«Recetas de casa» se queda solo en este ordenador");
    await at(page, "Compartir");
    await facts(page, "Solo en este ordenador");
    return { page, said };
  },

  async "with another account it is still not known, and that is said"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,cut-unknown" });
    await button(page, "Reintentar").click();
    await page.getByText("Todavía no se sabe si llegó").waitFor();
    await page.locator(".question").getByRole("link", { name: "Tu cuenta" }).click();
    await page.waitForFunction(() => location.hash === "#/account");
    return { page, said };
  },

  async "the earlier try that had arrived is not taken for the new one"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,arrived" });
    await share(page);
    await dialog(page).getByRole("radio", { name: /Cualquiera/ }).check();
    await next(page);
    await dialog(page).getByText("El primer envío sí había llegado").waitFor();
    // It was private then: it is that one, and it says so.
    await dialog(page).getByText("Solo personas invitadas").waitFor();
    await dialog(page).locator(".invite").waitFor();
    return { page, said };
  },

  async "closing the window does not stop the sending, and its end is said"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local&slow=500" });
    await share(page);
    await button(dialog(page), "Cancelar").waitFor();
    await button(dialog(page), "Cambiar").click();
    await dialog(page).locator(".btn-long:not([disabled])").waitFor();
    await dialog(page).getByLabel("Nombre corto").press("Enter");
    await dialog(page).getByText("Mientras tanto puedes seguir usando el programa").waitFor();
    // What was chosen cannot change any more, and the keyboard is where it goes on.
    assert.ok(await dialog(page).locator(".share-fields").evaluate((e) => e.inert));
    await at(page, TO_INVITED);
    await button(dialog(page).locator("footer"), "Cerrar").click();
    await dialog(page).waitFor({ state: "detached" });
    await toast(page, "«Recetas de casa» ya está compartida");
    await facts(page, "Solo personas invitadas");
    return { page, said };
  },

  async "if it fails with the window closed, it is said of which library and what was chosen is kept"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local&slow=500" });
    await share(page);
    await dialog(page).locator("select option", { hasText: "casa-abierta" }).waitFor({ state: "attached" });
    await dialog(page).locator("select").selectOption({ label: "casa-abierta" });
    await next(page);
    await dialog(page).getByText("Enviando la biblioteca…").waitFor();
    await page.keyboard.press("Escape");
    await toast(page, "«Recetas de casa» no se ha compartido. Pediste que solo la vieran");
    await button(page.locator(".toast"), "Abrir esa página").click();
    await dialog(page).getByText("https://github.com/casa-abierta/recetas-de-casa/settings").waitFor();
    await page.keyboard.press("Escape");
    await dialog(page).waitFor({ state: "detached" });
    await share(page);
    await dialog(page).getByText("github.com/casa-abierta/recetas-de-casa").waitFor();
    return { page, said };
  },

  async "a place that the whole organization sees is told, and another one is chosen"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,data" });
    await share(page);
    await dialog(page).locator("select").selectOption({ label: "casa-abierta" });
    await next(page);
    await button(dialog(page), TO_INVITED).click();
    // Where it is kept is chosen in the first step: it goes back there to say it.
    await dialog(page).getByText("GitHub la ha creado a la vista de toda la organización").waitFor();
    await dialog(page).getByText("no se ha enviado nada").waitFor();
    await dialog(page).locator("select").selectOption({ label: "panaderia-sol" });
    await next(page);
    await button(dialog(page), TO_INVITED).click();
    await done(page);
    await dialog(page).getByText("github.com/panaderia-sol/recetas-de-casa").waitFor();
    return { page, said };
  },

  async "closing the window forgets who was going to see it, and not what was approved"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,ai-many" });
    await share(page);
    await dialog(page).getByRole("radio", { name: /Cualquiera/ }).check();
    await next(page);
    await dialog(page).getByLabel("Me parece bien Escribir un correo a un proveedor").check();
    await page.keyboard.press("Escape");
    await dialog(page).waitFor({ state: "detached" });
    await share(page);
    assert.ok(await dialog(page).getByRole("radio", { name: /Solo las personas/ }).isChecked());
    await next(page);
    await button(dialog(page), "Leer los 39 que faltan").waitFor();
    return { page, said };
  },

  async "a key that somebody writes at the last moment is shown where it is solved"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,data,keys-late" });
    await share(page);
    await next(page);
    await button(dialog(page), TO_INVITED).click();
    await dialog(page).locator(".blocked").waitFor();
    assert.ok(await dialog(page).locator(".btn-long").isDisabled());
    await dialog(page).locator(".blocked .check input").check();
    await next(page);
    await button(dialog(page), TO_INVITED).click();
    await done(page);
    return { page, said };
  },

  async "one that is on its way is not said to be only here, and is not removed"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,sharing" });
    await page.getByText("Compartiendo…").first().waitFor();
    assert.equal(await page.locator(".library-facts").innerText(), "2 textos");
    await more(page);
    await button(page, "Guardar como…").waitFor();
    assert.equal(await button(page, "Quitar").count(), 0);
    return { page, said };
  },

  async "removing one that was cut says that it may be the only copy"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,cut" });
    await more(page);
    await button(page, "Quitar").click();
    await dialog(page).getByText("esta copia puede ser la única").waitFor();
    assert.ok(await button(dialog(page), "Quitar").isDisabled());
    await button(dialog(page), "Abrir su página").waitFor();
    await button(dialog(page), "Guardar como…").click();
    await dialog(page).getByText("Ya está guardada").waitFor();
    await button(dialog(page), "Quitar").click();
    await toast(page, "Biblioteca quitada de este ordenador");
    return { page, said };
  },

  async "what deserves a look is seen before sharing, and a text can be opened in the middle"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,data,origins" });
    await button(page, "Compartir").click();
    await dialog(page).getByRole("radio", { name: /Cualquiera/ }).check();
    await dialog(page).locator(".btn-long").click();
    await dialog(page).getByText("Puede que haya datos personales").waitFor();
    await dialog(page).getByText("lo que alguien copie ya no se puede recoger").waitFor();
    // Nothing was made yet, and going to one of them keeps what was chosen.
    await dialog(page).locator(".to-look a").first().click();
    await page.waitForFunction(() => location.hash.includes("item="));
    await page.goBack();
    await button(page, "Compartir").click();
    assert.ok(await dialog(page).getByRole("radio", { name: /Cualquiera/ }).isChecked());
    await dialog(page).locator(".btn-long").click();
    await dialog(page).getByText("Puede que haya datos personales").waitFor();
    // Where the texts come from is said too, and it stops nothing.
    await dialog(page).getByText("No dirá que viene de «Correo a un proveedor»").waitFor();
    await button(dialog(page), TO_ALL).click();
    await done(page);
    await button(dialog(page), "Listo").click();
    await facts(page, "Cualquiera puede verla");
    return { page, said };
  },

  async "a library that GitHub made public by itself is told, and it is shared in another place"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local" });
    await button(page, "Compartir").click();
    await button(dialog(page), "Cambiar").click();
    await dialog(page).getByLabel("Nombre corto").fill("opened");
    await dialog(page).locator(".btn-long").click();
    await dialog(page).getByText("GitHub la ha creado a la vista de todos").waitFor();
    await dialog(page).getByText("no se ha enviado nada").waitFor();
    await dialog(page).getByLabel("Nombre corto").fill("recetas-de-casa");
    await dialog(page).locator(".btn-long").click();
    await done(page);
    return { page, said };
  },
};
