// Home, the item with its blanks, menus, links, look and the quick window.

import assert from "node:assert/strict";

const letter = "#/browse?item=personal%2Fprompts%2Frespuesta-a-un-cliente";
const focused = (page) => page.evaluate(() => (document.activeElement?.textContent || document.activeElement?.ariaLabel || "").trim());
const button = (page, name) => page.locator(".content").getByRole("button", { name, exact: true });

export default {
  async "from the question to the copied text, only with the keyboard"({ open }) {
    const { page, said } = await open({ settings: { language: "es" } });
    await page.locator(".wish input").focus();
    await page.keyboard.type("queja cliente");
    await page.locator(".cover-link").first().waitFor();
    await page.keyboard.press("Enter");
    await page.locator(".cover-link").first().focus();
    await page.keyboard.press("Enter");
    await page.locator(".letter .gap").first().waitFor();
    await page.locator(".letter .gap").first().focus();
    await page.keyboard.type("Marta");
    await page.keyboard.press("Tab");
    await page.keyboard.type("Llegó roto");
    await page.keyboard.press("Control+Enter");
    await page.locator(".copy-button.copied").waitFor();
    const text = await page.evaluate(() => globalThis.demoCopied);
    assert.match(text, /Marta/);
    assert.match(text, /Llegó roto/);
    return { page, said };
  },
  async "a gap is the same in all its places, and in the form"({ open }) {
    const { page, said } = await open({ hash: letter, settings: { language: "es" } });
    await page.locator(".letter .gap").first().click();
    await page.keyboard.type("Marta");
    assert.equal(await page.locator(".letter .gap", { hasText: "Marta" }).count(), 2);
    await page.locator(".gaps-bar .segment").last().click();
    const field = page.locator(".detail .field :is(input, textarea)").first();
    assert.equal(await field.inputValue(), "Marta");
    await field.fill("Luis");
    assert.equal(await page.locator(".letter .gap", { hasText: "Luis" }).count(), 2);
    return { page, said };
  },
  async "what is pasted in a gap is only text"({ open }) {
    const { page, said } = await open({ hash: letter });
    await page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
    await page.evaluate(() => {
      const part = (type, text) => ({ [type]: new Blob([text], { type }) });
      const item = { ...part("text/html", "<img src=x onerror=alert(1)><b>bold</b>"), ...part("text/plain", "<b>bold</b>") };
      return navigator.clipboard.write([new ClipboardItem(item)]);
    });
    const gap = page.locator(".letter .gap").first();
    await gap.click();
    await page.keyboard.press("Control+v");
    assert.equal(await gap.textContent(), "<b>bold</b>");
    // And in a webview that does not know `plaintext-only`.
    await gap.fill("");
    await gap.evaluate((e) => (e.contentEditable = "true"));
    await gap.click();
    await page.keyboard.press("Control+v");
    assert.equal(await gap.textContent(), "<b>bold</b>");
    assert.equal(await page.locator(".letter :is(img, .gap b)").count(), 0);
    return { page, said };
  },
  async "dialogs keep the keyboard, close with Esc and give the focus back"({ open }) {
    const { page, said } = await open({ hash: "#/gallery" });
    for (const name of ["Dialog", "Wide dialog", "Sheet", "Question"]) {
      await button(page, name).click();
      const dialog = page.locator("dialog[open]");
      await dialog.waitFor();
      for (let i = 0; i < 8; i++) {
        await page.keyboard.press("Tab");
        const out = await page.evaluate(() => document.activeElement !== document.body && !document.activeElement.closest("dialog"));
        assert.ok(!out, `${name}: the focus left the dialog`);
      }
      await page.keyboard.press("Escape");
      await dialog.waitFor({ state: "detached" });
      await page.waitForFunction((n) => document.activeElement?.textContent.trim() === n, name);
    }
    return { page, said };
  },
  async "a menu is used with the arrows"({ open }) {
    const { page, said } = await open({ hash: "#/gallery" });
    await button(page, "Menu").focus();
    await page.keyboard.press("Enter");
    await page.locator(".menu").waitFor();
    const first = await focused(page);
    await page.keyboard.press("ArrowDown");
    assert.notEqual(await focused(page), first);
    await page.keyboard.press("Home");
    assert.equal(await focused(page), first);
    await page.keyboard.press("Escape");
    await page.waitForFunction(() => document.activeElement?.textContent.trim() === "Menu");
    return { page, said };
  },
  async "a list of suggestions, tags and an order, with the keyboard"({ open }) {
    const { page, said } = await open({ hash: "#/gallery" });
    const country = page.getByRole("combobox", { name: "Country" });
    await country.focus();
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    assert.notEqual(await country.inputValue(), "");
    const tags = page.getByRole("combobox", { name: "Tags" });
    await tags.fill("nueva");
    await page.keyboard.press("Enter");
    assert.equal(await page.locator(".tag-field .chip", { hasText: "nueva" }).count(), 1);
    await page.locator(".tag-field .chip", { hasText: "nueva" }).getByRole("button").click();
    assert.equal(await page.locator(".tag-field .chip", { hasText: "nueva" }).count(), 0);
    const row = page.locator(".sortable-row");
    const second = await row.nth(1).locator(".sortable-content").textContent();
    await row.nth(1).getByRole("button").first().click();
    assert.equal(await row.first().locator(".sortable-content").textContent(), second);
    return { page, said };
  },
  async "rows are dragged with the mouse"({ open }) {
    const { page, said } = await open({ hash: "#/gallery" });
    const row = page.locator(".sortable-row");
    const first = await row.first().locator(".sortable-content").textContent();
    await row.first().scrollIntoViewIfNeeded();
    const from = await row.first().locator(".grip").boundingBox();
    const to = await row.nth(2).boundingBox();
    await page.mouse.move(from.x + 5, from.y + 5);
    await page.mouse.down();
    await page.mouse.move(from.x + 5, to.y + to.height / 2, { steps: 8 });
    await page.mouse.move(from.x + 5, to.y + to.height - 3, { steps: 3 });
    await page.mouse.up();
    assert.equal(await row.nth(2).locator(".sortable-content").textContent(), first);
    return { page, said };
  },
  async "the palette goes to any place"({ open }) {
    const { page, said } = await open();
    await page.keyboard.press("Control+k");
    await page.locator(".palette input").fill("privacy");
    const place = page.locator(".palette-option", { hasText: /^Privacy/ });
    await place.waitFor();
    while ((await place.getAttribute("aria-selected")) !== "true") await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => location.hash.includes("settings/privacy"));
    await page.locator(".palette").waitFor({ state: "detached" });
    await page.locator(".toolbar button").nth(1).click();
    await page.locator(".home-title, .home h1").first().waitFor();
    return { page, said };
  },
  async "no link of a text navigates by itself"({ open }) {
    const { page, said } = await open({ hash: letter });
    await page.evaluate(() => {
      const link = document.createElement("a");
      link.href = "https://bank.example.evil.example/x";
      link.textContent = "bank";
      link.id = "test-link";
      document.querySelector(".letter .prose").append(link);
    });
    for (const how of [{}, { button: "middle" }, { modifiers: ["Control"] }]) {
      await page.locator("#test-link").click(how);
      await page.locator("dialog .address strong", { hasText: /^bank\.example\.evil\.example$/ }).waitFor();
      await page.keyboard.press("Escape");
      await page.locator("dialog").waitFor({ state: "detached" });
    }
    // One that looks like a site and goes to another is not even asked about.
    await page.evaluate(() => { document.querySelector("#test-link").href = "https://bank.example@evil.example/x"; });
    await page.locator("#test-link").click();
    await page.locator(".toast", { hasText: "cannot be opened" }).waitFor();
    assert.equal(await page.locator("dialog").count(), 0);
    assert.equal(page.context().pages().length, 1);
    return { page, said };
  },
  async "a card shows how the text begins, and copies it if there is nothing to fill in"({ open }) {
    const { page, said } = await open({ hash: "#/browse", settings: { language: "es" } });
    const card = (title) => page.locator(".item-tile", { hasText: title });
    // With gaps they are drawn, and the page of the text is the one that copies it.
    const letter = card("Responder a un cliente que se queja");
    assert.equal(await letter.locator(".item-beginning mark").first().textContent(), "nombre del negocio");
    assert.equal(await letter.getByRole("button", { name: "Copiar texto" }).count(), 0);
    await card("Agente que busca y arregla fallos").getByRole("button", { name: "Copiar texto" }).click();
    await page.locator(".toast", { hasText: "Copiado" }).waitFor();
    assert.ok(await page.evaluate(() => globalThis.demoCopied?.includes("Reproduce el fallo")));
    // It did not open anything.
    assert.ok(!page.url().includes("item="));
    return { page, said };
  },
  async "the look, the language and the filters change at once"({ open }) {
    const { page, said } = await open({ hash: "#/settings/look" });
    const colour = () => page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--accent"));
    const before = await colour();
    await page.locator(".theme-card").nth(1).click();
    await page.waitForFunction((b) => getComputedStyle(document.documentElement).getPropertyValue("--accent") !== b, before);
    await page.goto(`${page.url().split("#")[0]}#/browse?kind=prompt`);
    await page.locator(".item-tile").first().waitFor();
    const all = await page.locator(".item-tile").count();
    await page.locator(".list-tools .icon-btn").last().click();
    await page.locator(".filter-group").first().waitFor();
    await page.locator(".filter-group .chip:not([aria-pressed=true])", { hasText: /\d/ }).last().click();
    await page.waitForFunction((n) => document.querySelectorAll(".item-tile").length < n, all);
    await page.keyboard.press("Escape");
    return { page, said };
  },
  async "the first time, the welcome lets the person in"({ open }) {
    const { page, said } = await open({ settings: { language: "en", onboarded: false } });
    await page.locator(".welcome-window").waitFor();
    for (const name of ["Next", "Next", "Start"]) await page.getByRole("button", { name, exact: true }).click();
    await page.locator(".sidebar").waitFor();
    return { page, said };
  },
  async "the quick window finds, fills in, copies and closes"({ open }) {
    const { page, said } = await open({ size: { width: 720, height: 460 }, settings: { language: "es" }, extra: "window=quick" });
    await page.keyboard.type("respuesta cliente");
    await page.locator(".quick-option").first().waitFor();
    await page.keyboard.press("Tab");
    // Its cursor arrives one frame later. Nobody writes so fast.
    await page.locator(".gap-field textarea:focus").waitFor();
    await page.keyboard.type("Marta");
    await page.keyboard.press("Control+Enter");
    await page.waitForFunction(() => globalThis.demoCopied?.includes("Marta") && globalThis.demoClosed);
    return { page, said };
  },
};
