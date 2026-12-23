// A shared library that does not open any more, and the session that ended: what each screen says and the way out.

import assert from "node:assert/strict";
import { LETTER, button, dialog, es, item, more, toast } from "../common.mjs";

const team = "#/library/team";
const open_link = async (page, text) => {
  await page.locator(".way").nth(1).click();
  await dialog(page).locator("input").fill(text);
};

export default {
  async "whoever was taken out does not lose what is only here, and comes back with the invitation"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=out,invited,unsent" });
    await page.getByText("Pregunta a quien la lleva").first().waitFor();
    await page.getByText("Hay 2 cambios tuyos sin enviar").first().waitFor();
    assert.equal(await page.locator(".person, .invite").count(), 0);
    assert.equal(await button(page, "Copiar un mensaje para enviar").count(), 0);
    await more(page);
    await button(page, "Quitar").click();
    await dialog(page).getByText("esta copia puede ser la única").waitFor();
    await dialog(page).getByText("irá a la papelera").waitFor();
    assert.equal(await dialog(page).getByText("No se pierde nada").count(), 0);
    assert.ok(await button(dialog(page), "Quitar").isDisabled());
    await button(dialog(page), "Cancelar").click();

    await page.goto(page.url().replace(team, "#/libraries"));
    await open_link(page, "github.com/panaderia-sol/ventas");
    await dialog(page).getByText("marcos-gil te ha invitado").waitFor();
    await button(dialog(page), "Aceptar y abrir").click();
    await page.waitForFunction((team) => location.hash === team, team);
    await page.locator(".sync-row", { hasText: "Al día" }).waitFor();
    await page.locator(".person").first().waitFor();
    return { page, said };
  },

  async "an invitation that was taken back is not called a deleted library"({ open }) {
    const { page, said } = await open({
      hash: "#/libraries", settings: es, extra: "team=out,invited,withdrawn",
    });
    const one = page.locator(".invited", { hasText: "ventas" });
    await button(one, "Aceptar").click();
    await one.getByText("Esa invitación ya no está").waitFor();
    assert.equal(await button(one, "Reintentar").count(), 0);

    await page.goto(page.url().replace(/(\?|&)team/, "$1again=1&team"));
    await open_link(page, "github.com/panaderia-sol/ventas");
    await dialog(page).getByText("marcos-gil te ha invitado").waitFor();
    await button(dialog(page), "Aceptar y abrir").click();
    await dialog(page).getByText("Esa invitación ya no está").waitFor();
    await button(dialog(page), "Ir a ella").waitFor();
    assert.equal(await dialog(page).getByText("te ha invitado").count(), 0);
    return { page, said };
  },

  async "of one that does not open here nor there, the copy of here is not thrown away to bring another"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=closed,out" });
    await page.getByText("No se puede abrir esta biblioteca").waitFor();
    await page.getByRole("link", { name: "Recuperar una copia" }).waitFor();
    assert.equal(await button(page, "Traerla de nuevo").count(), 0);
    return { page, said };
  },

  async "whoever is not signed in can go in, because somebody may have invited them"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "account=none&team=public,reader,out" });
    await page.getByText("No puedes abrir la compartida").first().waitFor();
    await page.locator(".row", { hasText: "Si te han invitado" }).getByRole("link", { name: "Entrar en tu cuenta" }).click();
    await page.waitForFunction(() => location.hash === "#/account");
    return { page, said };
  },

  async "whoever deleted their library is told so, and shares it again"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=gone" });
    await page.getByText("lo más seguro es que se haya borrado").first().waitFor();
    assert.equal(await page.getByText("Pregunta a").count(), 0);
    await more(page);
    await button(page, "Dejar de compartir").click();
    await dialog(page).getByText("Después podrás volver a compartirla").waitFor();
    await button(dialog(page), "Dejar de compartir").click();
    await toast(page, "ya solo está en este ordenador");
    await button(page, "Compartir").waitFor();
    return { page, said };
  },

  async "only who managed one that does not open is told that they can share it again"({ open }) {
    const stop = async (extra) => {
      const one = await open({ hash: team, settings: es, extra });
      await more(one.page);
      await button(one.page, "Dejar de compartir").click();
      await dialog(one.page).getByText("En este ordenador se queda entera").first().waitFor();
      return { ...one, again: await dialog(one.page).getByText("Después podrás volver a compartirla").count() };
    };
    const member = await stop("team=out,member");
    assert.equal(member.again, 0);
    await member.page.close();
    // In an organization it is not known if it was deleted.
    const { page, said, again } = await stop("team=out");
    assert.equal(again, 1);
    return { page, said: [...member.said, ...said] };
  },

  async "with the session ended nothing is offered that cannot work, and entering again brings it back"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=signed-out,unsent" });
    await more(page);
    await button(page, "Quitar").click();
    await dialog(page).getByText("Hay 2 cambios tuyos sin enviar").waitFor();
    assert.equal(await button(dialog(page), "Enviar ahora").count(), 0);
    await dialog(page).getByRole("link", { name: "Entrar en tu cuenta" }).click();
    await page.waitForFunction(() => location.hash === "#/account");
    await page.getByText("Tu sesión ha caducado").first().waitFor();
    assert.equal(await page.getByText("Tu sesión se recuerda").count(), 0);
    await button(page, "Entrar con GitHub").click();
    await page.getByText("Tu sesión se recuerda").waitFor({ timeout: 15_000 });
    assert.equal(await page.getByText("Tu sesión ha caducado").count(), 0);
    return { page, said };
  },

  async "the list of one that does not open says so, and does not call it empty"({ open }) {
    const { page, said } = await open({ hash: "#/library/team", settings: es, extra: "team=closed" });
    const side = page.locator(".side-link", { hasText: "ventas" });
    await side.first().waitFor();
    assert.equal(await side.locator(".count").count(), 0);
    await page.goto(page.url().replace("#/library/team", "#/browse?library=team"));
    await page.getByText("No se puede abrir esta biblioteca").waitFor();
    assert.equal(await page.getByText("Aquí todavía no hay nada").count(), 0);
    assert.equal((await page.locator(".list-count").innerText()).trim(), "");
    await page.getByRole("link", { name: "Ver la biblioteca" }).click();
    await button(page, "Traerla de nuevo").waitFor();
    return { page, said };
  },

  async "of one that does not open no screen says who can see it, and none that it stays here"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=whole,out" });
    const go = (hash) => page.evaluate((hash) => { location.hash = hash; }, hash);
    await page.getByText("No puedes abrir la compartida").first().waitFor();
    assert.equal(await page.getByText("Toda la organización").count(), 0);
    // What is deleted there is deleted for the others if it opens again.
    await go(`${item("team/prompts/resumen-semanal")}&sheet=delete`);
    await button(dialog(page), "Borrar para todos").waitFor();
    await dialog(page).getByText("también para las demás personas").waitFor();
    await page.keyboard.press("Escape");
    // Nothing is offered to go there.
    await go(`${item(LETTER)}&sheet=propose`);
    await dialog(page).waitFor();
    assert.equal(await dialog(page).getByText("ventas").count(), 0);
    const open_one = await open({ hash: `${item(LETTER)}&sheet=propose`, settings: es, extra: "team=whole,up-to-date" });
    await dialog(open_one.page).getByText("ventas").first().waitFor();
    await open_one.page.close();

    const closed = await open({ hash: "#/libraries", settings: es, extra: "team=whole,closed,out,reader" });
    const row = closed.page.locator(".library-row", { hasText: "ventas" });
    await row.getByText("No se puede abrir").waitFor();
    assert.equal(await row.getByText("Toda la organización").count(), 0);
    await row.click();
    assert.equal((await closed.page.locator(".library-facts").innerText()).trim(), "Solo puedes leerla");
    return { page: closed.page, said: [...said, ...open_one.said, ...closed.said] };
  },
};
