// The demo served with the content policy of the program, and a page that writes down everything that goes wrong.
// Playwright is looked for in PLAYWRIGHT or as an installed package, and the build in DIST.

import { createReadStream, existsSync } from "node:fs";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { dirname, extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

const { chromium } = createRequire(import.meta.url)(process.env.PLAYWRIGHT ?? "playwright");
const dist = process.env.DIST ?? join(dirname(fileURLToPath(import.meta.url)), "..", "dist");

const POLICY = [
  "default-src 'none'",
  "script-src 'self' 'wasm-unsafe-eval'",
  "style-src 'self'",
  "img-src 'self' data:",
  // 'self' is for the .wasm file, which the browser asks for with `fetch`.
  "connect-src 'self' ipc: http://ipc.localhost",
  "font-src 'self'",
  "base-uri 'none'",
  "form-action 'none'",
  "frame-ancestors 'none'",
].join("; ");
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm" };

export async function site() {
  if (!existsSync(join(dist, "index.html"))) throw new Error("There is no dist: run `trunk build --features demo` first.");
  const server = createServer((request, response) => {
    const path = normalize(decodeURIComponent(new URL(request.url, "http://x").pathname)).replace(/^\/$/, "/index.html");
    const file = join(dist, path);
    if (!file.startsWith(dist) || !existsSync(file)) return response.writeHead(404).end();
    response.writeHead(200, { "Content-Type": TYPES[extname(file)] ?? "text/plain", "Content-Security-Policy": POLICY });
    createReadStream(file).pipe(response);
  });
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  const base = `http://127.0.0.1:${server.address().port}/`;
  const browser = await chromium.launch();

  /** Opens a screen and waits until it is drawn. `said` fills up with what the console says and what is asked outside. */
  async function open({ hash = "", size = { width: 1280, height: 800 }, settings = { language: "en" }, extra = "" } = {}) {
    const page = await browser.newPage({ viewport: size, deviceScaleFactor: Number(process.env.SCALE ?? 1) });
    const said = [];
    page.on("console", (m) => ["error", "warning"].includes(m.type()) && said.push(m.text().trim().split("\n")[0]));
    page.on("pageerror", (e) => said.push(String(e)));
    page.on("request", (r) => r.url().startsWith(base) || r.url().startsWith("data:") || said.push(`asked for ${r.url()}`));
    await page.goto(`${base}?settings=${encodeURIComponent(JSON.stringify(settings))}&${extra}${hash}`);
    await page.locator(".content, .quick").first().waitFor();
    // The gallery shows one on purpose.
    await page.waitForFunction(() => location.hash === "#/gallery" || !document.querySelector(".skeleton"));
    return { page, said };
  }
  return { open, close: async () => { await browser.close(); server.close(); } };
}
