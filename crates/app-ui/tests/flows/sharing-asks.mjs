// What a shared library asks before going on, and what waits until somebody answers or chooses.

import assert from "node:assert/strict";
import { button, copied, dialog, es, more, tab, toast } from "../common.mjs";

const team = "#/library/team";

export default {
  async "a library that anybody can see now asks first, only with the keyboard"({ open }) {
    const { page, said } = await open({ hash: "#/libraries", settings: es, extra: "team=now-public,later" });
    await page.evaluate(() => { location.hash = "#/library/team"; });
    await tab(page, "Actualizar ahora");
    await page.keyboard.press("Enter");
    // The keyboard is at the question, and the first answer is the prudent one.
    const question = page.locator(".question");
    await question.getByText("Ahora cualquiera puede ver «panaderia-sol / Ventas · Panadería Sol»").waitFor();
    await question.getByText("No se ha enviado ni traído nada.").waitFor();
    await page.waitForFunction(() => document.activeElement?.id === "library-question");
    await page.keyboard.press("Tab");
    assert.equal(await page.evaluate(() => document.activeElement.textContent.trim()), "Ahora no");
    await page.keyboard.press("Enter");
    await question.waitFor({ state: "detached" });
    await page.waitForFunction(() => document.activeElement?.textContent.trim() === "Ver la pregunta");
    await page.locator(".sync-row", { hasText: "En pausa hasta que contestes" }).waitFor();
    // The list says it too, and the question is there again when coming back.
    await page.evaluate(() => { location.hash = "#/libraries"; });
    await page.locator(".library-row", { hasText: "Tiene una pregunta para ti" }).waitFor();
    await page.evaluate(() => { location.hash = "#/library/team"; });
    await question.waitFor();
    await tab(page, "Seguir, aunque sea pública");
    await page.keyboard.press("Enter");
    await question.waitFor({ state: "detached" });
    await page.locator(".library-facts", { hasText: "Cualquiera puede verla" }).waitFor();
    return { page, said };
  },

  async "a question that changed is asked again, and what goes away is in the deleted ones"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=emptied,moving" });
    const question = page.locator(".question");
    await question.getByText("Han borrado 12 de los 20 textos").waitFor();
    assert.equal(await page.locator(".question-again").count(), 0);
    await button(question, "Borrarlos también aquí").click();
    await question.getByText("Ha cambiado mientras lo leías").waitFor();
    await question.getByText("Han borrado 14 de los 20 textos").waitFor();
    await page.waitForFunction(() => document.activeElement?.id === "library-question");
    await button(question, "Borrarlos también aquí").click();
    await question.waitFor({ state: "detached" });
    await toast(page, "14 textos están ahora en «Borrados»");
    await button(page.locator(".toast"), "Ver los borrados").click();
    await page.waitForFunction(() => document.activeElement?.closest(".fold"));
    await page.locator(".row-inside").first().waitFor();
    return { page, said };
  },

  async "before answering there are other ways out"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=replaced,member" });
    const question = page.locator(".question");
    await question.getByText("hay ahora otra biblioteca").waitFor();
    await button(question, "Preguntar a quien la lleva").click();
    await toast(page, "Mensaje copiado");
    assert.match(await copied(page), /«panaderia-sol \/ Ventas · Panadería Sol» ya no es la misma[^]*https:\/\/github\.com\//);
    // Keeping what is here says what would not arrive any more.
    await button(question, "Quedármela como está").click();
    await dialog(page).getByText("Lo último que enviaron los demás no ha llegado").waitFor();
    await button(dialog(page), "Dejar de compartir").click();
    await toast(page, "ya solo está en este ordenador");
    await question.waitFor({ state: "detached" });
    await page.locator(".library-facts", { hasText: "3 textos" }).waitFor();
    return { page, said };
  },

  async "nobody is invited or taken out of another library until the person answers"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=replaced,later" });
    await button(page, "Quitar a Marcos Gil").click();
    await button(dialog(page), "Quitar").click();
    await dialog(page).waitFor({ state: "detached" });
    const why = page.locator(".person .notice", { hasText: "En esa dirección hay ahora otra biblioteca" });
    await why.getByText("No se ha cambiado nada").waitFor();
    assert.equal(await page.locator(".toast").count(), 0);
    // The invitation says the same in its place, and what was written is not lost.
    await page.locator(".invite input").fill("lucia-vega");
    await page.keyboard.press("Enter");
    const invited = page.locator(".invite .notice", { hasText: "En esa dirección hay ahora otra biblioteca" });
    await button(invited, "Actualizar ahora").click();
    await page.waitForFunction(() => document.activeElement?.id === "library-question");
    await page.getByText("Donde estaba «panaderia-sol / Ventas · Panadería Sol» hay ahora otra biblioteca").waitFor();
    assert.equal(await page.locator(".invite .notice").count(), 0);
    await button(page, "Cambiarla por la de ahora").click();
    await page.locator(".question").waitFor({ state: "detached" });
    assert.equal(await page.locator(".invite input").inputValue(), "lucia-vega");
    await button(page, "Invitar").click();
    await page.locator(".invite .mood-good", { hasText: "lucia-vega ya tiene la invitación" }).waitFor();
    return { page, said };
  },

  async "a library that the whole organization sees now asks first, and can be put off"({ open }) {
    const { page, said } = await open({ hash: "#/libraries", settings: es, extra: "team=now-organization,member" });
    await page.locator(".library-row", { hasText: "Ahora puede verla toda la organización" }).click();
    await page.getByText("Ahora toda la organización puede ver «panaderia-sol / Ventas · Panadería Sol»").waitFor();
    await button(page, "Preguntar a quien la lleva").click();
    await toast(page, "Mensaje copiado");
    assert.match(await copied(page), /ahora toda la organización puede ver nuestra biblioteca/);
    await button(page, "Ahora no").click();
    await page.locator(".question").waitFor({ state: "detached" });
    await more(page);
    await button(page, "Dejar de compartir").click();
    await dialog(page).getByText("Lo último que enviaron los demás no ha llegado").waitFor();
    await button(dialog(page), "Ver la pregunta").click();
    await button(page, "Seguir, aunque la vea toda la organización").click();
    await page.locator(".question").waitFor({ state: "detached" });
    await page.locator(".library-facts", { hasText: "Toda la organización panaderia-sol puede verla" }).waitFor();
    return { page, said };
  },

  async "leaving a library with something to decide offers to decide first"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=decide" });
    await more(page);
    await button(page, "Dejar de compartir").click();
    await dialog(page).getByText("hay un cambio de otra persona que aún no has mirado").waitFor();
    await page.keyboard.press("Escape");
    await dialog(page).waitFor({ state: "detached" });
    await button(page, "Quitar").click();
    await dialog(page).getByText("cambió en dos sitios y aún no has elegido").waitFor();
    assert.ok(await button(dialog(page), "Quitar").isDisabled());
    await dialog(page).getByRole("link", { name: "Elegir primero" }).click();
    await page.waitForFunction(() => location.hash.startsWith("#/conflicts/team"));
    await page.locator(".choices input").first().waitFor();
    assert.equal(await dialog(page).count(), 0);
    return { page, said };
  },

  async "removing one that waits for an answer leads to the question"({ open }) {
    const { page, said } = await open({ hash: team, settings: es, extra: "team=again" });
    await button(page.locator(".question"), "Ahora no").click();
    await more(page);
    await button(page, "Quitar").click();
    await dialog(page).getByText("Mientras no contestes no se envía nada").waitFor();
    assert.ok(await button(dialog(page), "Quitar").isDisabled());
    await button(dialog(page), "Ver la pregunta").click();
    await dialog(page).waitFor({ state: "detached" });
    await page.locator(".question").waitFor();
    await page.waitForFunction(() => document.activeElement?.id === "library-question");
    return { page, said };
  },

  async "a text that changed again is asked again, and only that one"({ open }) {
    const { page, said } = await open({ hash: "#/conflicts/team", settings: es, extra: "conflicts=3&again=1" });
    const mine = page.locator(".choices input").first();
    const next = button(page, "Siguiente");
    await mine.check();
    await next.click();
    // Leaving in the middle and coming back: it goes on where it was.
    await page.evaluate(() => { location.hash = "#/library/team"; });
    await page.locator(".library-head h1").waitFor();
    await page.evaluate(() => { location.hash = "#/conflicts/team"; });
    await page.getByText("2 de 3").waitFor();
    await mine.check();
    await next.click();
    await page.getByText("3 de 3").waitFor();
    await mine.check();
    await next.click();
    await button(page, "Aplicar").click();
    const news = page.locator(".proposal-scroll .notice", { hasText: "ha vuelto a cambiarlo mientras elegías" });
    await news.waitFor();
    await news.getByText("Lo demás ya está hecho.").waitFor();
    assert.equal(await page.getByText("1 de 1").count(), 0);
    assert.equal(await page.locator(".choices input:checked").count(), 0, "it has to be chosen again");
    await mine.check();
    await button(page, "Aplicarlo").click();
    await page.getByText("está al día, con lo que has elegido").waitFor();
    return { page, said };
  },

  async "choosing waits when the library has a question"({ open }) {
    const { page, said } = await open({ hash: "#/conflicts/team", settings: es, extra: "team=now-public" });
    await page.getByText("tiene antes una pregunta para ti").first().waitFor();
    await button(page, "Ver la pregunta").click();
    await page.locator(".question").waitFor();
    return { page, said };
  },
};
