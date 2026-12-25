// What the window does while it waits, when somebody leaves in the middle, and when it breaks.

import assert from "node:assert/strict";
import { LETTER, SMALL, button, dialog, es, item, more, toast, inLines } from "../common.mjs";

const field = (page, name) => page.locator(`[data-field="${name}"] :is(input, textarea)`).first();
const go = (page, hash) => page.evaluate((hash) => (location.hash = hash), hash);
const rest = (page) => page.waitForTimeout(1_600);
/** Waits for what the redraw takes, and says what has the keyboard. */
const keyboard = async (page) => {
  await page.waitForTimeout(400);
  return page.evaluate(() => (document.activeElement?.ariaLabel || document.activeElement?.innerText || "").trim());
};
const broken = (page) => page.locator("dialog.broken");

/** Opens the window again and writes down everything that is read in it, also what is there only for a moment. */
async function readAll(page) {
  await page.addInitScript(() => {
    globalThis.read = new Set();
    const look = () => {
      const links = [...document.querySelectorAll(".side-link")].map((link) => link.innerText.replace(/\s+/g, " ").trim());
      for (const line of [...links, ...(document.body?.innerText.split("\n") ?? [])]) globalThis.read.add(line.trim());
      requestAnimationFrame(look);
    };
    look();
  });
  await page.reload();
}

export default {
  async "in and out of the main screens while they load"({ open }) {
    const { page, said } = await open({ settings: es, extra: "slow=700&conflicts=2&notices=list" });
    const screens = [
      "#/browse", item(LETTER), `${item(LETTER)}&sheet=propose`, `${item(LETTER)}&sheet=export`, `${item(LETTER)}&sheet=my-version`,
      `#/versions/${LETTER}`, `#/edit/${LETTER}`, "#/new?kind=skill", "#/libraries", "#/library/team", "#/library/personal", "#/proposals/team",
      "#/proposal/team/12", "#/conflicts/team", "#/collections", "#/collection/team%2Fcierre-de-mes", "#/import", "#/ai", "#/account",
      "#/settings/privacy", "#/settings/about", "#/settings/shortcuts", "#/settings/backup", "#/settings/look", "#/",
    ];
    // Before its answer and in the middle of drawing it.
    for (const wait of [60, 760]) {
      for (const screen of screens) {
        await go(page, screen);
        await page.waitForTimeout(wait);
      }
    }
    await rest(page);
    assert.ok(await page.locator(".wish input").isVisible());
    return { page, said };
  },
  async "leaving while something is being done"({ open }) {
    const { page, said } = await open({ hash: "#/library/team", settings: es, extra: "slow=700&team=organization" });
    await button(page, "Actualizar ahora").click();
    await go(page, "#/");
    await rest(page);
    // The access of a person.
    await go(page, "#/library/team");
    await page.locator(".person", { hasText: "Marcos Gil" }).locator("select").selectOption({ label: "La administra" });
    await go(page, "#/");
    await rest(page);
    // An invitation.
    await go(page, "#/library/team");
    await page.locator(".waiting", { hasText: "@misaki-t" }).getByRole("button").click();
    await go(page, "#/collections");
    await rest(page);
    // With the keyboard on something that listens to losing it, which it does as it goes away.
    await go(page, "#/settings/shortcuts");
    await page.locator(".shortcut-keys").first().focus();
    await page.keyboard.press("Enter");
    await go(page, "#/");
    await rest(page);
    // What was being deleted goes, and nobody is taken away from where they are.
    await go(page, `${item(LETTER)}&sheet=delete`);
    await dialog(page).locator(".dialog-actions button").last().click();
    await go(page, "#/ai");
    await rest(page);
    assert.equal(await page.evaluate(() => location.hash), "#/ai");
    return { page, said };
  },
  async "what fails once somebody left is said where they are"({ open }) {
    const { page, said } = await open({ hash: "#/libraries?new=1", settings: es, extra: "slow=300&fail=create_library:disk_failed,update_library:disk_failed,stop_sharing:disk_failed" });
    const leave = async (again) => {
      await go(page, "#/ai");
      await toast(page, "El disco no ha dejado");
      await button(page.locator(".toast"), "Cerrar").click();
      await go(page, again);
    };
    await dialog(page).getByLabel("Nombre").fill("Recetas");
    await button(dialog(page), "Crear biblioteca").click();
    await leave("#/library/team");
    await button(page, "Cambiar nombre y color").click();
    await page.locator(".library-form").getByLabel("Nombre").fill("Ventas");
    await button(page, "Guardar").click();
    await leave("#/library/team");
    await more(page);
    await button(page, "Dejar de compartir").click();
    await dialog(page).locator(".dialog-actions button").last().click();
    await leave("#/");
    return { page, said };
  },
  async "saving and leaving at once goes where it was asked, with everything saved"({ open }) {
    const { page, said } = await open({ hash: "#/new?kind=prompt", settings: es, extra: "slow=700" });
    const save = () => page.keyboard.press("Control+s");
    const seen = async (title) => {
      await page.locator(".detail h1", { hasText: title }).waitFor();
      assert.equal(await dialog(page).count(), 0);
    };
    const edit = async (title) => {
      await go(page, item(LETTER));
      await seen(title);
      await button(page, "Editar").click();
      await field(page, "title").waitFor();
    };
    // Every way of leaving while it is being saved.
    await field(page, "title").fill("Avisar de un retraso");
    await field(page, "body").fill("Escribe un mensaje corto.");
    await save();
    await button(page.locator(".editor-foot"), "Cerrar").click();
    await seen("Avisar de un retraso");
    await edit("Responder a un cliente");
    await field(page, "title").fill("Contestar con calma");
    await save();
    await button(page, "Guardar y cerrar").click();
    await seen("Contestar con calma");
    await edit("Contestar con calma");
    await field(page, "title").fill("Contestar a un cliente");
    await save();
    await page.locator(".side-link", { hasText: "Inicio" }).click();
    await page.locator(".item-line", { hasText: "Contestar a un cliente" }).first().waitFor();
    // What is written while it is being saved is not in what was saved, so it is asked.
    await edit("Contestar a un cliente");
    await field(page, "title").fill("Contestar");
    await save();
    await field(page, "title").fill("Contestar sin prisa");
    await page.locator(".side-link", { hasText: "Inicio" }).click();
    await button(dialog(page), "Guardar").click();
    await page.locator(".item-line", { hasText: "Contestar sin prisa" }).first().waitFor();
    return { page, said };
  },
  async "while it loads, nothing is said to be missing"({ open }) {
    const { page, said } = await open({ settings: inLines, extra: "slow=300" });
    await readAll(page);
    await page.locator(".side-link", { hasText: "Cierre de mes" }).waitFor();
    await page.locator(".home-block").first().waitFor();
    const read = await page.evaluate(() => [...globalThis.read]);
    assert.ok(read.includes("Prompts 12"));
    // Of flows there are none, and that is only known at the end.
    assert.ok(read.includes("Flujos") && read.includes("Flujos 0"));
    for (const line of ["Prompts 0", "Crear una colección", "Entrar en GitHub"]) assert.ok(!read.includes(line), `it said «${line}»`);
    // Nobody is asked to choose from a list with nothing in it, neither before knowing it nor after.
    await go(page, "#/browse?kind=flow");
    await readAll(page);
    await page.locator(".list-pane .empty").waitFor();
    assert.ok(!(await page.evaluate(() => [...globalThis.read])).includes("Elige uno de la lista"));
    // Who wrote no words is not told to try others.
    assert.ok(!(await page.locator(".list-pane").innerText()).includes("otras palabras"));
    await go(page, "#/browse");
    await page.getByText("Elige uno de la lista").waitFor();
    return { page, said };
  },
  async "the keyboard goes on when what it pressed goes away"({ open }) {
    const { page, said } = await open({ settings: es });
    // The star of a favorite, which leaves the list: the next one.
    const favorites = page.locator(".home-block", { hasText: "Favoritos" });
    const lines = await favorites.locator(".item-tile").count();
    await favorites.getByRole("button", { name: "Favorito" }).first().focus();
    await page.keyboard.press("Enter");
    await favorites.locator(".item-tile").nth(lines - 1).waitFor({ state: "detached" });
    assert.equal(await keyboard(page), "Favorito");
    // A filter that is taken off: the one beside it.
    await go(page, "#/browse?kind=prompt&category=work&tag=correo");
    await button(page, "Quitar correo").focus();
    await page.keyboard.press("Enter");
    assert.match(await keyboard(page), /^Quitar/);
    // A person who is taken out, after saying yes in a dialog that opened from their line.
    await go(page, "#/library/team");
    await page.locator(".person", { hasText: "Marcos Gil" }).getByRole("button").focus();
    await page.keyboard.press("Enter");
    await dialog(page).locator(".dialog-actions button").last().focus();
    await page.keyboard.press("Enter");
    await page.locator(".person", { hasText: "Marcos Gil" }).waitFor({ state: "detached" });
    assert.match(await keyboard(page), /misaki-t/);
    // The equal lines of two versions, once they are unfolded: the first of them.
    await go(page, `#/versions/${LETTER}`);
    await button(page, "Mostrar 10 líneas iguales").focus();
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => document.activeElement?.classList.contains("diff-line"));
    // To another screen: it begins there, not at the side bar.
    await go(page, "#/library/team");
    await button(page, "Ver lo que tiene").focus();
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => document.activeElement?.id === "content");
    return { page, said };
  },
  async "the keyboard is not lost with what is switched off under it"({ open }) {
    const { page, said } = await open({ settings: es, extra: "slow=300" });
    // The arrow that goes back, when there is nothing more behind: the screen that it opened.
    await go(page, "#/ai");
    await button(page, "Atrás").focus();
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => document.activeElement?.id === "content");
    assert.ok(await button(page, "Atrás").isDisabled());
    // What is switched off only while it is saved: it comes back to it.
    await go(page, `${item(LETTER)}&sheet=add-to-collection`);
    const tick = dialog(page).getByRole("checkbox").first();
    const was = await tick.isChecked();
    await tick.focus();
    await page.keyboard.press("Space");
    await page.waitForFunction(() => document.activeElement === document.body);
    await page.waitForFunction(() => document.activeElement?.type === "checkbox");
    assert.equal(await tick.isChecked(), !was);
    return { page, said };
  },
  async "a notice covers no button of the bar below"({ open }) {
    const { page, said } = await open({ hash: `#/edit/${LETTER}`, size: SMALL, settings: es, extra: "conflicts=2&meanwhile=changed" });
    const over = (page) => page.evaluate(() => {
      const notice = document.querySelector(".toast").getBoundingClientRect();
      const buttons = [...document.querySelectorAll(":is(.copy-bar, .decision-bar, .dialog-actions, .sidebar) :is(button, a, input)")];
      return buttons.filter((b) => b.checkVisibility()).filter((b) => {
        const box = b.getBoundingClientRect();
        return box.top < notice.bottom && box.bottom > notice.top && box.left < notice.right && box.right > notice.left;
      }).map((b) => b.innerText);
    });
    // The editor.
    await field(page, "title").fill("Contestar con calma");
    await page.keyboard.press("Control+s");
    await button(dialog(page), "Dejar el otro").click();
    await toast(page, "");
    assert.deepEqual(await over(page), []);
    // The bar of the item, and the tall one of choosing between two texts.
    await field(page, "title").fill("Contestar con calma");
    await button(page, "Guardar y cerrar").click();
    await page.locator(".copy-button").waitFor();
    assert.deepEqual(await over(page), []);
    await go(page, "#/conflicts/team");
    await page.locator(".decision-bar").waitFor();
    assert.deepEqual(await over(page), []);
    return { page, said };
  },
  async "a quick window that could not start says it in the language of the system, and tries again when it is shown"({ open }) {
    const { page, said } = await open({ settings: es, extra: "window=quick&fail=app_info:disk_failed:1" });
    // The program could not say which language it is, but the webview knows it.
    await page.addInitScript(() => Object.defineProperty(Navigator.prototype, "language", { get: () => "es-ES" }));
    await page.reload();
    await page.getByRole("heading", { name: "El programa no ha podido abrirse" }).waitFor();
    await page.evaluate(() => dispatchEvent(new Event("focus")));
    await page.locator(".quick input").first().waitFor();
    return { page, said };
  },
  async "a window that breaks says it, and nothing that was written is lost"({ open }) {
    const { page, said } = await open({ hash: "#/new?kind=prompt", settings: es, extra: "panic=save_item" });
    await field(page, "title").fill("Avisar de un retraso");
    await field(page, "body").fill("Escribe un mensaje corto para {{cliente}}.");
    await page.waitForFunction(() => localStorage.getItem("draft new prompt")?.includes("mensaje corto"));
    await page.keyboard.press("Control+s");
    await broken(page).getByText("Tus textos están a salvo.").waitFor();
    assert.equal(await page.getByRole("alertdialog", { name: "Esta ventana ha dejado de funcionar" }).count(), 1);
    // The keyboard is already in the only thing that can be done, and stays there.
    await page.keyboard.press("Escape");
    await page.waitForFunction(() => document.activeElement?.closest("dialog.broken:modal"));
    await page.keyboard.press("Enter");
    await page.getByText("Tenías cambios sin guardar").waitFor();
    assert.equal(await field(page, "body").inputValue(), "Escribe un mensaje corto para {{cliente}}.");
    // Again in the same place: it begins at home, so that nobody stays shut in.
    await page.keyboard.press("Control+s");
    await button(broken(page), "Cargar de nuevo").click();
    await page.locator(".wish input").waitFor();
    assert.equal(said.length, 4, "the program wrote why it stopped, and nothing else");
    return { page, said: [] };
  },
};
