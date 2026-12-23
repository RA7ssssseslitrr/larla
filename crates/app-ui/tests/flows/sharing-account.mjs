// The account: with a code, with a key made by hand, and what goes wrong with them.

import assert from "node:assert/strict";
import { button, copied, es, tab, toast } from "../common.mjs";


export default {
  async "a code or a key that was given up from another place is no failure"({ open }) {
    const { page, said } = await open({ hash: "#/account", settings: es, extra: "account=none,cancelled&slow=100" });
    await button(page, "Entrar con GitHub").click();
    await page.locator(".sign-in-code").waitFor();
    await button(page, "Entrar con GitHub").waitFor();
    await button(page, "Usar una clave hecha a mano").click();
    await page.getByLabel("Pégala aquí").fill("cancelled");
    await button(page, "Entrar").click();
    await page.locator(".sign-in [aria-busy='true']").waitFor();
    await page.waitForFunction(() => !document.querySelector(".sign-in [aria-busy='true']"));
    assert.equal(await page.locator(".sign-in .notice, .sign-in .has-error, .toast").count(), 0);
    return { page, said };
  },

  async "the account opens with a code, only with the keyboard, and closes"({ open }) {
    const { page, said } = await open({ hash: "#/account", settings: es, extra: "account=none" });
    await page.getByRole("radio").first().focus();
    await page.keyboard.press("ArrowRight");
    await page.getByText("GitHub pedirá permiso solo para lo público").waitFor();
    await tab(page, "Entrar con GitHub");
    await page.keyboard.press("Enter");
    // The next step begins at what has to be done first.
    await page.waitForFunction(() => document.activeElement?.textContent.trim() === "Copiar el código");
    await page.keyboard.press("Enter");
    await toast(page, "Código copiado");
    assert.equal(await copied(page), "WDJB-MJHT");
    await page.locator(".account", { hasText: "github.com/ana-ruiz" }).waitFor({ timeout: 15_000 });
    assert.equal(await page.locator(".ability.off").count(), 2);
    await tab(page, "Añadir el permiso para compartir");
    await page.keyboard.press("Enter");
    await button(page, "Entrar con GitHub").click();
    await page.waitForFunction(() => document.querySelectorAll(".ability").length === 3 && !document.querySelector(".ability.off"), null, { timeout: 15_000 });
    await button(page, "Cerrar sesión").click();
    await page.locator(".account-left", { hasText: "Has cerrado la sesión" }).waitFor();
    await page.getByText("¿Para qué la quieres?").waitFor();
    return { page, said };
  },

  async "a key made by hand that does not work says what is wrong with it"({ open }) {
    const { page, said } = await open({ hash: "#/account", settings: es, extra: "account=none,key,forgotten" });
    const key = page.locator(".sign-in input");
    await key.fill("weak");
    await page.keyboard.press("Enter");
    await page.getByText("A esa clave le faltan permisos").waitFor();
    assert.equal(await key.inputValue(), "weak");
    await key.fill("wrong");
    await page.keyboard.press("Enter");
    await page.locator(".sign-in .has-error").waitFor();
    await key.fill("good");
    await page.keyboard.press("Enter");
    await page.getByText("Tendrás que entrar cada vez").waitFor();
    return { page, said };
  },
};
