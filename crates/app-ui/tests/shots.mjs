// Takes pictures of the screens and fails if the console of the browser says anything.
//
//   trunk build --features demo          (in crates/app-ui)
//   node tests/shots.mjs [folder] [only the names that contain this]
//
// Each file of tests/shots has the pictures of some screens: a list of
//   [name, address, size, settings, what to do before the picture, more parameters of the address]

import { mkdirSync, readdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { site } from "./site.mjs";

const out = process.argv[2] ?? join(tmpdir(), "shots");
const only = process.argv[3] ?? "";
mkdirSync(out, { recursive: true });
const files = readdirSync(new URL("shots/", import.meta.url)).filter((f) => f.endsWith(".mjs")).sort();
const shots = (await Promise.all(files.map((f) => import(`./shots/${f}`)))).flatMap((m) => m.default);

const { open, close } = await site();
let failed = 0;
for (const [name, hash, size, settings, before, extra] of shots) {
  if (!name.includes(only)) continue;
  const { page, said } = await open({ hash, size, settings, extra });
  try {
    await before?.(page);
    await page.waitForTimeout(350);
    // Nothing may be wider than the window: there is no way to see the rest. The wallpaper is, for its blur to have edges.
    const wide = await page.evaluate(() => {
      const inside = (e) => { for (; e; e = e.parentElement) if (/auto|scroll|hidden/.test(getComputedStyle(e).overflowX)) return e !== document.body; return false; };
      return [...document.querySelectorAll("body :not(.wallpaper)")].filter((e) => e.getBoundingClientRect().right > innerWidth + 1 && !inside(e.parentElement)).map((e) => e.className || e.tagName);
    });
    if (wide.length) said.push(`wider than the window: ${wide.join(", ")}`);
  } catch (error) {
    said.push(String(error).split("\n")[0]);
  }
  await page.screenshot({ path: join(out, `${name}.png`) });
  await page.close();
  failed += said.length;
  console.log(said.length ? `✗ ${name}\n    ${said.join("\n    ")}` : `✓ ${name}`);
}
await close();
process.exit(failed ? 1 : 0);
