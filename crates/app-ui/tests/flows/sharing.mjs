// Libraries: making one, opening one with a link, sharing it, its people and leaving it.

import assert from "node:assert/strict";
import { LETTER, button, copied, dialog, es, item, more, tab, toast } from "../common.mjs";

const team = "#/library/team";
const recipes = "#/library/recetas";
const title = (page, text) => page.locator(".library-head h1", { hasText: text }).waitFor();

export default {
  async "a library is made and shared with somebody, only with the keyboard"({ open }) {
    const { page, said } = await open({ hash: "#/libraries", settings: es });
    await page.locator(".way").first().waitFor();
    await tab(page, "Nueva biblioteca");
    await page.keyboard.press("Enter");
    await dialog(page).waitFor();
    // Without a name it says so, and what was written stays.
    await page.keyboard.press("Tab");
    await page.keyboard.type("Lo que uso en clase");
    await page.keyboard.press("Enter");
    await dialog(page).locator(".has-error").waitFor();
    assert.equal(await dialog(page).locator("input").nth(1).inputValue(), "Lo que uso en clase");
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.type("Clases de música");
    await page.keyboard.press("Enter");
    await title(page, "Clases de música");
    await dialog(page).waitFor({ state: "detached" });
    await tab(page, "Compartir");
    await page.keyboard.press("Enter");
    await dialog(page).waitFor();
    await dialog(page).getByText("github.com/ana-ruiz/clases-de-musica").waitFor();
    await tab(page, "Compartir «Clases de música» con quien yo invite");
    await page.keyboard.press("Enter");
    // Afterwards the keyboard is where the person who will be invited is written.
    await dialog(page).locator(".invite").waitFor();
    await page.waitForFunction(() => document.activeElement?.matches(".invite input"));
    await page.keyboard.type("@lucia-vega");
    await page.keyboard.press("Enter");
    await dialog(page).getByText("lucia-vega ya tiene la invitación").waitFor();
    await tab(page, "Copiar un mensaje para enviar");
    await page.keyboard.press("Enter");
    await toast(page, "Mensaje copiado");
    assert.match(await copied(page), /«Clases de música»[^]*https:\/\/github\.com\/ana-ruiz\/clases-de-musica$/);
    await tab(page, "Listo");
    await page.keyboard.press("Enter");
    await dialog(page).waitFor({ state: "detached" });
    await page.locator(".waiting", { hasText: "@lucia-vega" }).waitFor();
    await page.locator(".library-facts", { hasText: "Solo personas invitadas" }).waitFor();
    return { page, said };
  },

  async "the message that somebody sent opens the library"({ open }) {
    const { page, said } = await open({ hash: "#/libraries", settings: es });
    await page.locator(".way").nth(1).click();
    const field = dialog(page).locator("input");
    await page.keyboard.press("Enter");
    await dialog(page).getByText("Pega primero el enlace.").waitFor();
    await field.fill("https://github.com/lucia-vega");
    await dialog(page).getByText("Esa es la página de lucia-vega").waitFor();
    // As it arrives: a greeting, no https and the address of an inner page.
    await field.fill("Hola, mira: github.com/lucia-vega/plantillas-de-clase/tree/main ¡Un abrazo!");
    await dialog(page).getByText("«plantillas-de-clase», de lucia-vega").waitFor();
    await dialog(page).getByText("Tendrás una copia en este ordenador").waitFor();
    await page.keyboard.press("Enter");
    await title(page, "Plantillas de clase");
    // It is only read: nothing offers to change it.
    assert.equal(await page.locator(".library-edit, .invite").count(), 0);
    // The same link again leads to the one that is here.
    await page.goto(`${page.url().split("#")[0]}#/libraries`);
    await page.locator(".way").nth(1).click();
    await field.fill("github.com/lucia-vega/plantillas-de-clase");
    await dialog(page).getByText(/Ya tienes «.+ \/ Plantillas de clase»/).waitFor();
    await button(dialog(page), "Ir a ella").click();
    await title(page, "Plantillas de clase");
    return { page, said };
  },

  async "a link that does not open says why and what to do"({ open }) {
    const { page, said } = await open({ hash: "#/libraries", settings: es, extra: "account=none" });
    await page.locator(".way").nth(1).click();
    const field = dialog(page).locator(".dialog-body > .field input");
    await field.fill("github.com/lucia-vega/nowhere");
    await page.keyboard.press("Enter");
    await dialog(page).getByText("No hay conexión a internet").waitFor();
    assert.equal(await field.inputValue(), "github.com/lucia-vega/nowhere");
    await field.fill("github.com/lucia-vega/not-a-library");
    await page.keyboard.press("Enter");
    await dialog(page).getByText("no es una biblioteca").waitFor();
    // The invitation is found with the link, once it is known who asks.
    await field.fill("github.com/marcos-gil/recetas");
    await page.keyboard.press("Enter");
    await dialog(page).getByText("Solo la abren las personas invitadas").waitFor();
    await button(dialog(page), "Entrar con GitHub").click();
    await dialog(page).getByText("marcos-gil te ha invitado").waitFor({ timeout: 15_000 });
    await button(dialog(page), "Aceptar y abrir").click();
    await title(page, "Recetas de la abuela");
    return { page, said };
  },

  async "an invitation is accepted, or declined after asking"({ open }) {
    const { page, said } = await open({ hash: "#/libraries", settings: es });
    const row = page.locator(".invited");
    await row.getByText("marcos-gil te invita a «recetas»").waitFor();
    await button(row, "Rechazar").click();
    await button(dialog(page), "Cancelar").click();
    await dialog(page).waitFor({ state: "detached" });
    await button(row, "Aceptar").click();
    await title(page, "Recetas de la abuela");
    await page.goto(`${page.url().split("#")[0]}#/libraries`);
    await page.locator(".library-row", { hasText: "Recetas de la abuela" }).waitFor();
    assert.equal(await row.count(), 0);
    await page.close();

    const other = await open({ hash: "#/libraries", settings: es });
    await button(other.page.locator(".invited"), "Rechazar").click();
    await button(dialog(other.page), "Rechazar").click();
    await toast(other.page, "Invitación rechazada");
    await other.page.locator(".invited").waitFor({ state: "detached" });
    return { page: other.page, said: [...said, ...other.said] };
  },

  async "the name and the colour change in their place, and it can be undone"({ open }) {
    const { page, said } = await open({ hash: team, settings: es });
    await button(page, "Cambiar nombre y color").click();
    await page.waitForFunction(() => document.activeElement?.matches(".library-form input"));
    await page.keyboard.press("Control+a");
    await page.keyboard.type("Ventas de verano");
    await page.locator(".library-form .swatch").first().click();
    await button(page, "Guardar").click();
    await title(page, "Ventas de verano");
    await page.waitForFunction(() => document.activeElement?.matches(".library-edit"));
    await button(page.locator(".toast"), "Deshacer").click();
    await title(page, "Ventas · Panadería Sol");
    // Esc leaves it as it was.
    await button(page, "Cambiar nombre y color").click();
    await page.waitForFunction(() => document.activeElement?.matches(".library-form input"));
    await page.keyboard.type("x");
    await page.keyboard.press("Escape");
    await title(page, "Ventas · Panadería Sol");
    return { page, said };
  },

  async "another name says that what was already sent keeps the old one"({ open }) {
    const { page, said } = await open({ hash: team, settings: es });
    await page.locator(".library-edit").click();
    const note = page.locator(".library-form [role=status]");
    assert.equal(await note.innerText(), "Los demás también verán el cambio.");
    await page.locator(".library-form input").first().fill("Ventas");
    await note.getByText("Lo que ya enviaste conserva el nombre y la descripción de antes.").waitFor();
    await page.locator(".library-form input").first().fill("Ventas · Panadería Sol");
    await page.waitForFunction(() => !document.querySelector(".library-form [role=status]").innerText.includes("conserva"));
    return { page, said };
  },

  async "updating says what moved, and leads to choosing"({ open }) {
    const { page, said } = await open({ hash: team, settings: es });
    await button(page, "Actualizar ahora").focus();
    await page.keyboard.press("Enter");
    await page.locator(".sync-row", { hasText: "1 texto cambió en dos sitios" }).waitFor();
    await page.locator(".sync-row", { hasText: "Ha llegado 1 cambio" }).waitFor();
    // The button that was pressed is now another one, and the keyboard is on it.
    await page.waitForFunction(() => document.activeElement?.textContent.trim() === "Elegir");
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => location.hash.startsWith("#/conflicts/team"));
    return { page, said };
  },

  async "a key does not leave until somebody says that it is an example"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=blocked" });
    const send = button(page, "Enviar de todos modos lo que he marcado");
    await page.locator(".blocked-title", { hasText: "Resumen semanal" }).waitFor();
    await button(page, "Actualizar ahora").click();
    await page.locator(".sync-row", { hasText: "2 cambios tuyos sin enviar" }).waitFor();
    assert.ok(await send.isDisabled());
    await page.locator(".blocked .check input").check();
    await send.click();
    await page.locator(".sync-row", { hasText: "Se han enviado 2 tuyos" }).waitFor();
    assert.equal(await page.locator(".blocked").count(), 0);
    return { page, said };
  },

  async "people are invited, change what they can do and leave"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=organization,up-to-date" });
    const field = page.locator(".invite input");
    const invite = async (text) => {
      await field.fill(text);
      await page.keyboard.press("Enter");
    };
    await invite("lucia@example.com");
    await page.getByText("Eso es un correo").waitFor();
    await invite("nobody");
    await page.getByText("No hay ninguna cuenta con ese nombre").waitFor();
    assert.equal(await field.inputValue(), "nobody");
    await page.locator(".invite select").selectOption({ label: "Puede leer" });
    await page.getByText("Podrá leer y usar todo, pero no cambiarlo.").waitFor();
    await invite("https://github.com/pablo-rey");
    const waiting = page.locator(".waiting", { hasText: "@pablo-rey" });
    await waiting.getByText("Puede leer").waitFor();
    await waiting.getByRole("button").click();
    await waiting.waitFor({ state: "detached" });
    await button(page.locator(".toast"), "Volver a invitar").click();
    await waiting.waitFor();
    const marcos = page.locator(".person", { hasText: "Marcos Gil" });
    await marcos.locator("select").selectOption({ label: "La administra" });
    await toast(page, "Marcos Gil: La administra");
    await button(page.locator(".toast", { hasText: "Marcos Gil" }), "Deshacer").click();
    await page.waitForFunction(() => [...document.querySelectorAll(".person select")][0]?.selectedOptions[0].textContent.trim() === "Puede cambiarla");
    // It can also be undone from another page.
    await marcos.locator("select").selectOption({ label: "Puede leer" });
    await toast(page, "Marcos Gil: Puede leer");
    await page.evaluate(() => { location.hash = "#/libraries"; });
    await page.locator(".way").first().waitFor();
    await button(page.locator(".toast", { hasText: "Marcos Gil" }), "Deshacer").click();
    await page.evaluate(() => { location.hash = "#/library/team"; });
    await marcos.waitFor();
    assert.equal(await marcos.locator("select").evaluate((s) => s.selectedOptions[0].textContent.trim()), "Puede cambiarla");
    await button(marcos, "Quitar a Marcos Gil").click();
    await dialog(page).getByText("Lo que ya tenga en su ordenador seguirá ahí").waitFor();
    await button(dialog(page), "Quitar").click();
    await marcos.waitFor({ state: "detached" });
    return { page, said };
  },

  async "who cannot decide about people only looks"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=guest,crowd" });
    await page.locator(".person").first().waitFor();
    assert.equal(await page.locator(".invite, .person button, .person select").count(), 0);
    const before = await page.locator(".person").count();
    await button(page, "Mostrar 17 más").click();
    assert.equal(await page.locator(".person").count(), before + 17);
    return { page, said };
  },

  async "a public library is explained before, and what fails is said in its place"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local,keys" });
    await button(page, "Compartir").click();
    const last = dialog(page).locator(".btn-long");
    await dialog(page).locator(".blocked").waitFor();
    assert.ok(await last.isDisabled());
    await dialog(page).locator(".blocked .check input").check();
    await dialog(page).getByRole("radio", { name: /Cualquiera/ }).check();
    await dialog(page).getByText("Cualquier persona en internet podrá leerla").waitFor();
    await button(dialog(page), "Cambiar").click();
    await dialog(page).getByLabel("Nombre corto").fill("taken");
    await last.click();
    await dialog(page).getByText("Ahí ya hay algo con ese nombre").waitFor();
    await page.waitForFunction(() => document.activeElement?.value === "taken");
    await dialog(page).getByLabel("Nombre corto").fill("Mis recetas");
    await dialog(page).locator("select").selectOption("1");
    await dialog(page).getByText("github.com/panaderia-sol/Mis-recetas").waitFor();
    assert.equal((await last.textContent()).trim(), "Publicar «Recetas de casa» para todo el mundo");
    await last.click();
    await dialog(page).getByText("«Recetas de casa» ya está compartida").waitFor();
    await button(dialog(page), "Copiar un mensaje para enviar").click();
    assert.match(await copied(page), /github\.com\/panaderia-sol\/Mis-recetas/);
    await button(dialog(page), "Listo").click();
    await page.locator(".library-facts", { hasText: "Cualquiera puede verla" }).waitFor();
    return { page, said };
  },

  async "a library that is nowhere else is not removed by chance"({ open }) {
    const { page, said } = await open({ hash: recipes, settings: es, extra: "libraries=local" });
    await more(page);
    await button(page, "Quitar").click();
    const remove = button(dialog(page), "Quitar");
    await dialog(page).getByText("Sus 2 textos no están en ningún otro sitio").waitFor();
    assert.ok(await remove.isDisabled());
    await dialog(page).locator("input").fill("recetas de casa");
    assert.ok(await remove.isEnabled());
    await dialog(page).locator("input").fill("");
    await button(dialog(page), "Guardar como…").click();
    await dialog(page).getByText("Ya está guardada").waitFor();
    await remove.click();
    await page.waitForFunction(() => location.hash === "#/libraries");
    await toast(page, "Biblioteca quitada");
    assert.equal(await page.locator(".library-row", { hasText: "Recetas de casa" }).count(), 0);
    return { page, said };
  },

  async "files that are only in the folder are not called nothing, and go in the file that is saved"({ open }) {
    const ask = async (team_is) => {
      const one = await open({ hash: team, settings: es, extra: `team=${team_is}` });
      await more(one.page);
      await button(one.page, "Quitar").click();
      await dialog(one.page).getByText("2 archivos que solo están en su carpeta").waitFor();
      await dialog(one.page).getByText("irá a la papelera").waitFor();
      assert.equal(await dialog(one.page).getByText(/no se perderá nada|no se pierde nada/i).count(), 0);
      const remove = button(dialog(one.page), "Quitar");
      assert.ok(await remove.isDisabled());
      await button(dialog(one.page), "Guardar como…").click();
      return { ...one, remove };
    };
    // One of them does not fit: it is said, and the name is still asked for.
    const not_all = await ask("up-to-date,apart-stays");
    await dialog(not_all.page).getByText("1 archivo no ha podido entrar").waitFor();
    assert.equal(await dialog(not_all.page).getByText("sin perder nada").count(), 0);
    assert.ok(await not_all.remove.isDisabled());
    await not_all.page.close();
    // The same when what is left to send is the first thing to know.
    const unsent = await ask("apart");
    await unsent.page.close();

    const { page, said, remove } = await ask("up-to-date,apart");
    await dialog(page).getByText("Ya está guardada").waitFor();
    await remove.click();
    await toast(page, "Biblioteca quitada");
    return { page, said: [...not_all.said, ...unsent.said, ...said] };
  },

  async "of a library that cannot be opened only what is true is said when it is taken off the list"({ open }) {
    const bin = async (extra) => {
      const one = await open({ hash: "#/library/rota", settings: es, extra });
      await button(one.page, "Quitarla de la lista").click();
      await dialog(one.page).getByText("no está en ningún otro sitio").waitFor();
      assert.equal(await dialog(one.page).getByText("no se sabe").count(), 0);
      return { ...one, bin: await dialog(one.page).getByText("irá a la papelera").count() };
    };
    const there = await bin("libraries=broken");
    assert.equal(there.bin, 1);
    await there.page.close();
    const { page, said, bin: gone } = await bin("libraries=broken,moved");
    assert.equal(gone, 0);
    return { page, said: [...there.said, ...said] };
  },

  async "sharing stops here, and what was deleted comes back"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=up-to-date,deleted" });
    await more(page);
    await button(page, "Mostrar 2 más").click();
    await page.locator(".row-inside").first().getByRole("button").click();
    await toast(page, "ha vuelto");
    await page.locator(".library-facts", { hasText: "3 textos" }).waitFor();
    await button(page, "Dejar de compartir").click();
    await dialog(page).getByText("No desaparece para los demás").waitFor();
    await button(dialog(page), "Dejar de compartir").click();
    await toast(page, "ya solo está en este ordenador");
    await button(page, "Compartir").waitFor();
    assert.equal(await page.locator(".person").count(), 0);
    return { page, said };
  },

  async "deleting a text of a shared library says that it goes for everybody"({ open }) {
    const { page, said } = await open({ hash: `${item("team/prompts/resumen-semanal")}&sheet=delete`, settings: es });
    await dialog(page).getByText("Desaparecerá también para las demás personas").waitFor();
    await button(dialog(page), "Borrar para todos").click();
    await toast(page, "Borrado");
    const mine = await open({ hash: `${item(LETTER)}&sheet=delete`, settings: es });
    await button(dialog(mine.page), "Borrar").waitFor();
    await mine.page.close();
    return { page, said: [...said, ...mine.said] };
  },

  async "a site that nobody knows opens only when the person says so"({ open }) {
    const { page, said } = await open({ hash: "#/libraries", settings: es });
    await page.locator(".way").nth(1).click();
    const field = dialog(page).locator(".dialog-body > .field input");
    await field.fill("https://github.com.entrada-segura.example/panaderia-sol/recetas");
    await dialog(page).getByText("El programa no conoce este sitio").waitFor();
    assert.equal((await dialog(page).locator(".site-alone").textContent()).trim(), "github.com.entrada-segura.example");
    await dialog(page).getByText("Se parece a github.com, pero no es ese.").waitFor();
    // Enter in the field is not a yes.
    await field.press("Enter");
    await page.waitForTimeout(300);
    assert.ok(await dialog(page).isVisible());
    // With a known one the warning goes away.
    await field.fill("https://gitlab.com/lucia-vega/recetas");
    await dialog(page).getByText("El programa no conoce este sitio").waitFor({ state: "detached" });
    await field.fill("https://git.panaderos.example/lucia-vega/recetas");
    await tab(page, "Sé quién lo lleva: abrirla");
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => location.hash.startsWith("#/library/"));
    await page.locator(".library-facts", { hasText: "git.panaderos.example" }).waitFor();
    return { page, said };
  },

  async "each failure of a link has its own way out"({ open }) {
    const { page, said } = await open({ hash: "#/libraries", settings: es });
    await page.locator(".way").nth(1).click();
    const field = dialog(page).locator(".dialog-body > .field input");
    const says = {
      slow: "El otro sitio va demasiado lento",
      clock: "la fecha o la hora de este ordenador están mal",
      newer: "Está hecha con una versión más nueva",
      huge: "puede ocupar 200 MB como mucho",
    };
    for (const [name, text] of Object.entries(says)) {
      await field.fill(`github.com/lucia-vega/${name}`);
      await page.keyboard.press("Enter");
      await dialog(page).locator(".mood-bad", { hasText: text }).waitFor();
      assert.equal(await field.inputValue(), `github.com/lucia-vega/${name}`);
    }
    return { page, said };
  },

  async "one that cannot be opened is brought again"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=closed" });
    await page.getByText("No se puede abrir esta biblioteca").first().waitFor();
    assert.equal(await page.locator(".library-edit, .invite, .sync-row").count(), 0);
    await button(page, "Traerla de nuevo").click();
    await dialog(page).getByText("irá a la papelera").waitFor();
    await button(dialog(page), "Traerla de nuevo").click();
    await page.waitForFunction(() => location.hash.startsWith("#/library/") && !location.hash.endsWith("/team"));
    await page.locator(".library-head h1").waitFor();
    await dialog(page).waitFor({ state: "detached" });
    return { page, said };
  },

  async "the community speaks the language of the person, and whoever only reads is told"({ open }) {
    const { page, said } = await open({ hash: "#/library/community", settings: es });
    await page.locator(".library-head", { hasText: "para todo el mundo, en español y en inglés" }).waitFor();
    await page.goto(page.url().replace("#/library/community", team).replace("?", "?team=reader&"));
    await page.locator(".library-facts", { hasText: "Solo puedes leerla" }).waitFor();
    return { page, said };
  },

  async "many files that were not brought are gathered by reason"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=ignored" });
    await button(page, "Actualizar ahora").click();
    const row = page.locator(".sync-row + .row");
    await row.locator("summary").click();
    const text = await row.innerText();
    assert.doesNotMatch(text, /^\s*\d+\s*$/m, "how many more there are is not the name of a file");
    await row.getByText(/más, que no se nombra/).waitFor();
    return { page, said };
  },

  async "working offline is said in each place, and turned off there"({ open }) {
    const offline = { ...es, privacy: { offline: true } };
    const { page, said } = await open({ hash: "#/libraries", settings: offline });
    await page.getByText("Puedes usar y cambiar tus bibliotecas.").waitFor();
    await page.locator(".way").nth(1).click();
    await dialog(page).locator("input").fill("github.com/lucia-vega/plantillas-de-clase");
    await dialog(page).getByText("Para traer una biblioteca hace falta internet.").waitFor();
    await button(dialog(page), "Volver a conectar").click();
    await dialog(page).getByText("Para traer una biblioteca hace falta internet.").waitFor({ state: "detached" });
    assert.equal(await dialog(page).locator("input").inputValue(), "github.com/lucia-vega/plantillas-de-clase");
    await toast(page, "El programa vuelve a usar internet");
    // Behind a dialog nothing can be pressed: it does not offer what cannot be done.
    assert.equal(await button(page.locator(".toast"), "Deshacer").count(), 0);
    await page.keyboard.press("Escape");
    await page.evaluate(() => { location.hash = "#/library/team"; });
    await button(page, "Actualizar ahora").waitFor();
    await page.close();
    const other = await open({ hash: team, settings: offline });
    assert.equal(await button(other.page, "Actualizar ahora").count(), 0);
    await button(other.page.locator(".sync-row"), "Volver a conectar").click();
    await button(other.page, "Actualizar ahora").waitFor();
    await button(other.page.locator(".toast"), "Deshacer").click();
    await button(other.page.locator(".sync-row"), "Volver a conectar").waitFor();
    return { page: other.page, said: [...said, ...other.said] };
  },
};
