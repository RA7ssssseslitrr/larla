// Uses the program with the keyboard and the mouse, as a person would, and fails if something does not answer.
//
//   trunk build --features demo          (in crates/app-ui)
//   node tests/flows.mjs [only the names that contain this]
//
// Each file of tests/flows has the flows of some screens: `async "what the person does"({ open })`, which opens a page
// with `open`, uses it and returns `{ page, said }`.

import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { site } from "./site.mjs";

const only = process.argv[2] ?? "";
const { open, close } = await site();
const files = readdirSync(new URL("flows/", import.meta.url)).filter((f) => f.endsWith(".mjs")).sort();

let failed = 0;
for (const file of files) {
  const { default: flows } = await import(`./flows/${file}`);
  for (const [name, flow] of Object.entries(flows)) {
    if (!`${file} ${name}`.includes(only)) continue;
    try {
      const { page, said } = await flow({ open });
      await page.close();
      assert.deepEqual(said, []);
      console.log(`✓ ${name}`);
    } catch (error) {
      failed += 1;
      console.log(`✗ ${name}\n    ${String(error.message).split("\n").slice(0, 12).join("\n    ")}`);
    }
  }
}
await close();
process.exit(failed ? 1 : 0);
