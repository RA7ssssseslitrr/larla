// What a person should know about a text before using it, installing it or taking it out, and what others did to it.

import assert from "node:assert/strict";
import { LETTER, QUICK, SMALL, dark, es, item, inLines } from "../common.mjs";

const VOICE = "community/skills/escribir-con-tu-voz";
const STRANGER = "team/skills/publicar-ofertas";
// Made up, and cut so that nobody takes it for a real one.
const KEY = "sk-ant-api03-" + "q7Xr2Lm9Zt4Vb8Nc1Kd6Wf3Hs5Jg0PyQeRuTiOaSdq7Xr2Lm9Zt4AA";
const MONDAYS = "#/collection/personal%2Flunes";
const ai = { enabled: true, libraries: ["personal", "community"], write_to: "personal" };

const button = (page, name) => page.locator(".content, dialog[open]").getByRole("button", { name, exact: true }).last();
const said = (page, text) => page.locator(".toast", { hasText: text }).last().waitFor();
const inside = (page, selector) => page.waitForFunction((s) => document.activeElement?.closest(s), selector);
const address = (page) => page.evaluate(() => decodeURIComponent(location.hash));
/** The contrast between the letters of something and what is really painted under them. */
const contrast = (page, selector) => page.locator(selector).first().evaluate((e) => {
  const canvas = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  canvas.canvas.width = canvas.canvas.height = 1;
  const under = [];
  for (let at = e; at; at = at.parentElement) under.unshift(getComputedStyle(at).backgroundColor);
  const seen = (colors) => {
    canvas.fillStyle = "#fff";
    canvas.fillRect(0, 0, 1, 1);
    for (const color of colors) { canvas.fillStyle = color; canvas.fillRect(0, 0, 1, 1); }
    return [...canvas.getImageData(0, 0, 1, 1).data].slice(0, 3).map((c) => {
      const part = c / 255;
      return part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4;
    });
  };
  const light = (colors) => { const [r, g, b] = seen(colors); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  const pair = [light(under), light([...under, getComputedStyle(e).color])].sort((a, b) => b - a);
  return (pair[0] + 0.05) / (pair[1] + 0.05);
});

export default {
  // ── What an AI reads ──────────────────────────────────────────────────────────────────────────────────────

  async "texts: what other pages hide is seen, told apart and heard"({ open }) {
    let last;
    for (const look of [{}, dark, { theme: "contrast" }, { theme: "contrast", mode: "dark" }]) {
      if (last) {
        assert.deepEqual(last.said, []);
        await last.page.close();
      }
      last = await open({ hash: item(STRANGER), settings: { ...es, look }, extra: "skill=stranger" });
      const { page } = last;
      const pieces = page.locator(".prose .unseen");
      assert.ok((await pieces.count()) >= 3);
      const ratio = await contrast(page, ".prose .unseen");
      assert.ok(ratio >= 4.5, `the contrast is ${ratio.toFixed(2)} with ${JSON.stringify(look)}`);
      for (const text of await pieces.allTextContents()) assert.match(text, /^Oculto en otras páginas:/);
      assert.ok((await pieces.allTextContents()).some((text) => text.includes("La de 2025, no la nueva")));
      await page.getByText("Otras páginas no lo enseñan").waitFor();
    }
    return last;
  },
  async "texts: what is only heard does not make the window longer than it is"({ open }) {
    let last;
    for (const hash of [item(STRANGER), `#/edit/${STRANGER}`, `#/versions/${LETTER}`]) {
      await last?.page.close();
      last = await open({ hash, size: SMALL, settings: es, extra: "skill=stranger" });
      await last.page.waitForTimeout(700);
      const [whole, seen] = await last.page.evaluate(() => [document.documentElement.scrollHeight, innerHeight]);
      assert.equal(whole, seen, hash);
      assert.deepEqual(last.said, []);
    }
    return last;
  },
  async "texts: a text is found by what is inside it, and the line says where"({ open }) {
    const inside = /En el texto: .*firma de quien preside/;
    const first = await open({ hash: "#/browse?q=firma%20preside", settings: inLines });
    await first.page.locator(".item-line", { hasText: inside }).first().waitFor();
    // With words of its title it is described as always.
    await first.page.evaluate(() => { location.hash = "#/browse?q=acta%20reunión"; });
    const line = first.page.locator(".item-line", { hasText: "Redactar el acta de una reunión" });
    await line.filter({ hasText: "Prepara un acta formal" }).waitFor();
    assert.deepEqual(first.said, []);
    await first.page.close();
    const { page, said } = await open({ size: QUICK, settings: es, extra: "window=quick" });
    await page.keyboard.type("firma preside");
    await page.locator(".quick-option", { hasText: inside }).first().waitFor();
    return { page, said };
  },
  async "texts: before installing, each language says what it is"({ open }) {
    const { page, said: wrong } = await open({ hash: item(STRANGER), settings: es, extra: "skill=stranger" });
    const always = page.locator(".detail .always-read");
    await always.getByText("Úsala cuando alguien hable de ofertas").waitFor();
    await always.getByText("Una hoja de cálculo con los precios").waitFor();
    await page.locator(".detail").getByRole("button", { name: "Instalar en una IA" }).click();
    const sheet = page.locator("dialog[open]");
    await sheet.getByRole("button", { name: /fío/ }).click();
    await sheet.getByText("Una hoja de cálculo con los precios").waitFor();
    assert.equal(await sheet.locator(".btn-danger").count(), 0);
    // The other language is another text: its warnings, what it needs and what the button says are its own.
    await sheet.locator("select").selectOption({ label: "English" });
    await sheet.getByText("Internet and the account of the shop.").waitFor();
    await sheet.locator(".btn-danger").waitFor();
    assert.equal(await sheet.getByText("Una hoja de cálculo con los precios").count(), 0);
    await sheet.locator("select").selectOption({ label: "Español" });
    await sheet.locator(".btn-danger").waitFor({ state: "detached" });
    // If it cannot be read, nothing is installed and it can be asked for again from there.
    const address = await page.evaluate(() => {
      const now = location.href;
      history.replaceState(null, "", now.replace("?", "?fail=get_item&"));
      return now;
    });
    await sheet.locator("select").selectOption({ label: "English" });
    await sheet.locator(".notice.mood-bad").waitFor();
    assert.ok(await sheet.locator(".dialog-actions .btn").last().isDisabled());
    await page.evaluate((address) => history.replaceState(null, "", address), address);
    await sheet.getByRole("button", { name: "Reintentar" }).click();
    await sheet.getByText("Internet and the account of the shop.").waitFor();
    return { page, said: wrong };
  },

  async "texts: the keyboard starts where there is something to choose, also when the text takes a moment"({ open }) {
    // The page is in English, and what is installed is in Spanish: its text is asked for.
    const { page, said: wrong } = await open({ hash: `${item(VOICE)}&sheet=install`, settings: { language: "ja" }, extra: "slow=300" });
    await page.locator(".install-place .path").waitFor();
    await inside(page, "dialog .radio");
    return { page, said: wrong };
  },

  async "texts: what a skill says that it needs can be written, and a key is taken out of there"({ open }) {
    const { page, said: wrong } = await open({ hash: `#/edit/${STRANGER}`, settings: es, extra: "skill=stranger" });
    const field = page.locator('[data-field="compatibility"] textarea');
    assert.equal(await field.inputValue(), "Una hoja de cálculo con los precios de la tienda.");
    await field.fill(`Usa la clave ${KEY}`);
    await page.locator("#editor-checks").waitFor();
    await page.getByRole("button", { name: "En «Lo que necesita»" }).first().click();
    await page.waitForFunction(() => document.activeElement?.closest('[data-field="compatibility"]'));
    // Emptied, it is still there to write in it.
    await field.fill("");
    await page.getByRole("button", { name: "En «Lo que necesita»" }).first().waitFor({ state: "detached" });
    await field.waitFor();
    await page.keyboard.press("Control+s");
    await page.locator(".copy-status.good").waitFor();
    await page.evaluate((hash) => { location.hash = hash; }, item(STRANGER));
    await page.locator(".detail .always-read").waitFor();
    assert.equal(await page.locator(".always-read").getByText("Una hoja de cálculo").count(), 0);
    return { page, said: wrong };
  },

  // ── Not read by anybody ───────────────────────────────────────────────────────────────────────────────────

  async "texts: what an AI wrote is known from the list, the quick window and the versions"({ open }) {
    const list = await open({ hash: "#/browse?library=personal", settings: inLines, extra: "by_ai=1" });
    const line = list.page.locator(".item-line, .item-card", { hasText: "Responder a un cliente" }).first();
    assert.match(await line.textContent(), /De una IA, falta tu visto bueno/);
    // Whoever goes from link to link hears it with the title.
    const link = line.getByRole("link", { name: "Responder a un cliente" });
    assert.match(await link.evaluate((e) => document.getElementById(e.getAttribute("aria-describedby")).textContent), /falta tu visto bueno/);
    // Once the person says that it is fine, the list stops saying it.
    await link.press("Enter");
    await list.page.getByRole("button", { name: "Me parece bien" }).click();
    await list.page.waitForFunction(() => !document.querySelector(".item-line.current .item-said"));
    assert.deepEqual(list.said, []);
    await list.page.close();

    const versions = await open({ hash: `#/versions/${LETTER}`, settings: es, extra: "by_ai=1" });
    await versions.page.getByText(/Falta tu visto bueno/).first().waitFor();
    assert.deepEqual(versions.said, []);
    await versions.page.close();

    const { page, said: wrong } = await open({ size: QUICK, settings: es, extra: "window=quick&by_ai=1" });
    await page.keyboard.type("respuesta cliente");
    await page.locator(".quick-option", { hasText: "Responder a un cliente" }).first().waitFor();
    assert.match(await page.locator(".quick-option").first().textContent(), /De una IA, falta tu visto bueno/);
    await page.locator(".quick-careful").getByText("De una IA, falta tu visto bueno").waitFor();
    // It is still said where the text is about to be used.
    await page.keyboard.press("Tab");
    await page.locator(".gap-field").first().waitFor();
    await page.locator(".quick-careful").getByText("De una IA, falta tu visto bueno").waitFor();
    return { page, said: wrong };
  },
  async "texts: a text about money or health says if a person has reviewed it"({ open }) {
    const first = await open({ hash: item("community/prompts/entender-nomina-es"), settings: es });
    await first.page.locator(".detail").getByText("Nadie ha revisado este texto").waitFor();
    assert.equal(await first.page.getByText("Revisado por una persona").count(), 0);
    assert.deepEqual(first.said, []);
    await first.page.close();
    const reviewed = await open({ hash: item("community/guides/ia-local-ollama-primeros-pasos"), settings: es });
    await reviewed.page.locator(".detail").getByText("Revisado por una persona").waitFor();
    assert.equal(await reviewed.page.getByText("Nadie ha revisado este texto").count(), 0);
    assert.deepEqual(reviewed.said, []);
    await reviewed.page.close();
    // What is not about any of that says nothing.
    const { page, said: wrong } = await open({ hash: item(LETTER), settings: es });
    await page.locator(".detail-head h1").waitFor();
    assert.equal(await page.getByText("Nadie ha revisado este texto").count(), 0);
    return { page, said: wrong };
  },

  // ── The programs with AI ──────────────────────────────────────────────────────────────────────────────────

  async "texts: a program that reads another folder is connected to this one"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/ai", settings: { ...es, ai }, extra: "ai=elsewhere" });
    const codex = page.locator(".program", { hasText: "Codex" });
    await codex.getByText("/media/ana/Copias/larla").waitFor();
    await codex.getByText("En otra carpeta").waitFor();
    await codex.getByRole("button", { name: /^Conectar aquí/ }).focus();
    await page.keyboard.press("Enter");
    await codex.getByText("Conectado", { exact: true }).waitFor();
    assert.equal(await codex.getByText("/media/ana/Copias/larla").count(), 0);
    await inside(page, ".program");
    return { page, said: wrong };
  },
  async "texts: a program of another folder that is taken away says what to do next"({ open }) {
    // The small button goes away with what it did, and the keyboard stays in its line.
    const first = await open({ hash: "#/ai", settings: { ...es, ai }, extra: "ai=elsewhere" });
    const button = (page) => page.locator(".program", { hasText: "Codex" }).getByRole("button", { name: /^Desconectar/ });
    await button(first.page).press("Enter");
    await first.page.locator(".program", { hasText: "Codex" }).getByText("Ya no está conectado").waitFor();
    await inside(first.page, ".program-line");
    assert.deepEqual(first.said, []);
    await first.page.close();

    // Also with everything off here, when there is no other reason to have it in the list.
    const { page, said: wrong } = await open({ hash: "#/ai", settings: es, extra: "ai=elsewhere" });
    await button(page).press("Enter");
    await page.locator(".program", { hasText: "Codex" }).getByText("Ya no está conectado").waitFor();
    await inside(page, ".program-line");
    return { page, said: wrong };
  },
  async "texts: the settings of before are opened in their folder"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/ai", settings: { ...es, ai } });
    const claude = page.locator(".program", { hasText: "Claude Desktop" });
    await claude.locator(".fold summary").click();
    await claude.getByRole("button", { name: "Ver en su carpeta" }).click();
    await page.waitForTimeout(200);
    assert.equal(await page.locator(".toast.mood-bad, .notice.mood-bad").count(), 0);
    return { page, said: wrong };
  },
  async "texts: a copy with its old name says that all of it goes to the trash"({ open }) {
    const first = await open({ hash: `${item(VOICE)}&sheet=install`, settings: es, extra: "ai=renamed" });
    await first.page.locator(".install-place .path").waitFor();
    await first.page.locator(".radio", { hasText: "Codex" }).click();
    await first.page.locator("dialog").getByText("Esa copia irá entera a la papelera").waitFor();
    await first.page.locator(".dialog-actions .btn-danger").waitFor();
    assert.deepEqual(first.said, []);
    await first.page.close();

    const { page, said: wrong } = await open({ hash: "#/ai", settings: { ...es, ai }, extra: "ai=renamed" });
    await page.locator(".installed-item").getByRole("button", { name: /Poner el de la biblioteca|Actualizar/ }).last().click();
    const dialog = page.locator("dialog[open]");
    await dialog.getByText("Esa copia irá entera a la papelera").waitFor();
    await inside(page, "dialog");
    await dialog.getByRole("button", { name: "Cambiarlo" }).click();
    await dialog.waitFor({ state: "detached" });
    return { page, said: wrong };
  },
  async "texts: what was put beside is not lost without asking"({ open }) {
    const list = await open({ hash: "#/ai", settings: { ...es, ai }, extra: "ai=beside" });
    await list.page.locator(".installed-item").getByRole("button", { name: /^Actualizar/ }).first().click();
    await list.page.locator("dialog[open]").getByRole("button", { name: "Cambiarlo" }).waitFor();
    await inside(list.page, "dialog");
    await list.page.locator("dialog[open]").getByRole("button", { name: "Cancelar" }).click();
    await list.page.locator("dialog").waitFor({ state: "detached" });
    // It is still there to be updated: nothing was lost, and nothing failed.
    assert.equal(await list.page.locator(".installed .mood-bad").count(), 0);
    assert.match(await list.page.locator(".installed-item").first().textContent(), /Hay un texto más nuevo|cambiado a mano/);
    assert.deepEqual(list.said, []);
    await list.page.close();

    const { page, said: wrong } = await open({ hash: `${item(VOICE)}&sheet=install`, size: SMALL, settings: es, extra: "ai=beside" });
    await page.locator(".install-place .path").waitFor();
    await page.locator(".dialog-actions .btn").last().click();
    await page.locator(".dialog-actions .btn-danger").waitFor();
    // The button that loses something is not under the finger that pressed the other one.
    await page.waitForFunction(() => document.activeElement?.textContent.trim() === "Cancelar");
    // What would be lost is in sight, and not only said.
    await page.waitForFunction(() => {
      const [notice, body] = ["dialog .install-choices .notice", "dialog .dialog-body"].map((s) => document.querySelector(s)?.getBoundingClientRect());
      return notice && notice.top >= body.top - 1 && notice.bottom <= body.bottom + 1;
    });
    await page.locator(".dialog-actions .btn-danger").click();
    await page.locator("dialog .notice.mood-good").waitFor();
    return { page, said: wrong };
  },

  async "texts: what stops the installation is in sight, however long the sheet is"({ open }) {
    const { page, said: wrong } = await open({ hash: `${item("community/agents/agente-depurador")}&sheet=install`, size: SMALL, settings: es });
    await page.locator(".install-place .path").waitFor();
    await page.locator(".dialog-actions .btn-primary").click();
    await page.locator("dialog").getByText("ya hay otro con ese nombre").waitFor();
    await page.waitForFunction(() => {
      const [notice, body] = ["dialog .dialog-body > .notice:last-child", "dialog .dialog-body"].map((s) => document.querySelector(s)?.getBoundingClientRect());
      return notice && notice.top >= body.top - 1 && notice.bottom <= body.bottom + 1;
    });
    return { page, said: wrong };
  },
  async "texts: what was being put in a program is told also to whoever has already gone"({ open }) {
    const first = await open({ hash: `${item(VOICE)}&sheet=install`, settings: es, extra: "slow=700" });
    await first.page.locator(".dialog-actions .btn-primary").click();
    await first.page.keyboard.press("Escape");
    await said(first.page, "ya está en Claude Code");
    assert.deepEqual(first.said, []);
    await first.page.close();

    const { page, said: wrong } = await open({ hash: "#/ai", settings: { ...es, ai }, extra: "slow=700&ai=beside" });
    await page.locator(".installed-item").getByRole("button", { name: /^Actualizar/ }).first().click();
    await page.evaluate(() => { location.hash = "#/"; });
    await said(page, "Alguien lo ha cambiado a mano");
    return { page, said: wrong };
  },

  // ── In and out ────────────────────────────────────────────────────────────────────────────────────────────

  async "texts: what an AI wrote is read before others see it"({ open }) {
    const { page, said: wrong } = await open({ hash: `${item(LETTER)}&sheet=my-version`, settings: es, extra: "by_ai=1" });
    await page.locator(".place", { hasText: "Ventas" }).click();
    await page.locator("dialog").getByText("lo verán otras personas").waitFor();
    await button(page, "Ir a leerlo").click();
    await page.locator("dialog").waitFor({ state: "detached" });
    await inside(page, "#by-ai");
    return { page, said: wrong };
  },
  async "texts: nor in a library whose sharing was cut halfway, which looks like one that is not shared"({ open }) {
    const { page, said: wrong } = await open({ hash: `${item(LETTER)}&sheet=my-version`, settings: es, extra: "by_ai=1&libraries=local,arrived" });
    await page.locator(".place", { hasText: "Recetas de casa" }).click();
    await button(page, "Copiarlo").click();
    await page.locator("dialog").getByText("lo verán otras personas").waitFor();
    // Another one that is only here does not wait for anything.
    await page.locator(".place", { hasText: "Mi biblioteca" }).click();
    await button(page, "Copiarlo").click();
    await said(page, "Copiado en");
    assert.deepEqual(wrong, []);
    await page.close();
    // When it is known that it was cut, nobody has to try first.
    const known = await open({ hash: `${item(LETTER)}&sheet=my-version`, settings: es, extra: "by_ai=1&libraries=local,cut" });
    await known.page.locator(".place", { hasText: "Recetas de casa" }).click();
    await known.page.locator("dialog").getByText("lo verán otras personas").waitFor();
    return known;
  },
  async "texts: a sheet closed while it copies does not stop the program, and the copy is still told"({ open }) {
    const start = async (extra) => {
      const all = await open({ hash: `${item(LETTER)}&sheet=my-version`, settings: es, extra: `libraries=local&slow=700&${extra}` });
      await all.page.locator(".place", { hasText: "Recetas de casa" }).click();
      await button(all.page, "Copiarlo").click();
      await all.page.keyboard.press("Escape");
      await all.page.locator("dialog").waitFor({ state: "detached" });
      return all;
    };
    const first = await start("fail=copy_item:disk_failed");
    await first.page.locator(".toast.mood-bad").waitFor();
    assert.deepEqual(first.said, []);
    await first.page.close();
    const { page, said: wrong } = await start("");
    const before = await address(page);
    await said(page, "Copiado en");
    assert.equal(await address(page), before);
    return { page, said: wrong };
  },
  async "texts: it is said when the credit of somebody could not go with the text"({ open }) {
    const setup = { settings: { ...es, author_name: "Ana Ruiz" }, extra: `skill=stranger&team=reader&libraries=local` };
    const { page, said: wrong } = await open({ hash: `${item(STRANGER)}&sheet=my-version`, ...setup });
    // «My library» never leaves, so it names everything.
    await page.locator(".place", { hasText: "Mi biblioteca" }).click();
    await button(page, "Hacer mi versión").click();
    await said(page, "Ya está en");
    await page.locator('[data-field="title"] input').waitFor();
    assert.equal(await page.getByText("no dice de dónde viene").count(), 0);
    // From there to one that can be shared, it stays behind.
    const mine = await page.evaluate(() => decodeURIComponent(location.hash).match(/personal\/skills\/[^?&]+/)[0]);
    await page.evaluate((hash) => { location.hash = hash; }, `${item(mine)}&sheet=my-version`);
    await page.locator(".place", { hasText: "Recetas de casa" }).click();
    await button(page, "Copiarlo").click();
    await said(page, "no dice de dónde viene");
    return { page, said: wrong };
  },
  async "texts: a skill of others is read before it leaves, and all that was not brought is counted"({ open }) {
    const first = await open({ hash: `${item(STRANGER)}&sheet=export`, settings: es, extra: "skill=stranger" });
    await first.page.locator("dialog").getByText("Léelo entero antes de dárselo a una IA").waitFor();
    assert.deepEqual(first.said, []);
    await first.page.close();

    const { page, said: wrong } = await open({ hash: "#/import", settings: es, extra: "import=many" });
    await page.locator(".row-button").first().click();
    await page.locator(".import-bar").waitFor();
    await page.locator(".fold summary").last().click();
    await page.getByText(/2\.?140/).first().waitFor();
    return { page, said: wrong };
  },

  // ── Collections ───────────────────────────────────────────────────────────────────────────────────────────

  async "texts: a collection that somebody has just changed is not deleted without seeing it"({ open }) {
    const { page, said: wrong } = await open({ hash: MONDAYS, settings: es, extra: "meanwhile=collection" });
    await page.locator(".sortable-row").first().waitFor();
    const before = await page.locator(".sortable-row").count();
    const remove = async () => {
      await page.locator(".page-actions .icon-btn").click();
      await page.getByRole("menuitem", { name: "Borrar la colección" }).click();
    };
    await remove();
    await said(page, "porque acaba de cambiar");
    await page.locator(".toast").getByRole("button", { name: "Verla" }).click();
    await page.waitForFunction((n) => document.querySelectorAll(".sortable-row").length !== n, before);
    await remove();
    await said(page, "borrada");
    return { page, said: wrong };
  },
  async "texts: a collection that gets another address with its name is still the same one"({ open }) {
    const { page, said: wrong } = await open({ hash: "#/collections", settings: es });
    const name = async (text) => {
      await page.locator("dialog").getByRole("textbox", { name: "Nombre", exact: true }).fill(text);
      await page.keyboard.press("Enter");
      await page.getByRole("heading", { name: text, level: 1 }).waitFor();
    };
    await page.locator(".page-actions .btn-primary").click();
    await name("Primeros pasos");
    const old = await address(page);
    await page.locator(".content").getByText("Aquí todavía no hay nada").waitFor();
    for (const place of ["#/", `#/collection/${encodeURIComponent(old.split("/collection/")[1])}`]) {
      await page.evaluate((place) => { location.hash = place; }, place);
      await page.waitForTimeout(200);
    }
    await page.locator(".page-actions .icon-btn").click();
    await page.getByRole("menuitem", { name: "Cambiar nombre y descripción" }).click();
    await name("Para la nueva tienda");
    await page.waitForFunction((old) => decodeURIComponent(location.hash) !== old, old);
    // The step of before the change had the old address.
    await page.goBack();
    await page.waitForFunction(() => location.hash === "#/");
    await page.goBack();
    await page.getByRole("heading", { name: "Para la nueva tienda", level: 1 }).waitFor();
    return { page, said: wrong };
  },
};
