// Makes the pictures of the icon from the drawings: `node crates/app-desktop/icons/render.mjs`.
// It needs `cargo tauri` and Playwright with Chromium (`NODE_PATH` if it is installed for the whole computer).
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const { chromium } = createRequire(import.meta.url)('playwright');
const here = import.meta.dirname;
const work = mkdtempSync(join(tmpdir(), 'icon-'));
const browser = await chromium.launch();

async function draw(name, size, to) {
  const page = await browser.newPage({ viewport: { width: size, height: size } });
  const picture = `data:image/svg+xml;base64,${readFileSync(join(here, name)).toString('base64')}`;
  await page.setContent(`<style>*{margin:0}img{display:block;width:100vw}</style><img src="${picture}">`);
  await page.waitForFunction(() => document.images[0].complete && document.images[0].naturalWidth > 0);
  await page.screenshot({ path: to, omitBackground: true });
}

function icons(from, to) {
  execFileSync('cargo', ['tauri', 'icon', join(work, from), '-o', join(work, to)], { stdio: 'inherit' });
}

await draw('app.svg', 1024, join(work, 'app.png'));
await draw('app-macos.svg', 1024, join(work, 'macos.png'));
await draw('tray-macos.svg', 44, join(here, 'tray-macos.png'));
await browser.close();
icons('app.png', 'all');
icons('macos.png', 'macos');
for (const name of ['32x32.png', '128x128.png', '128x128@2x.png', 'icon.png', 'icon.ico']) {
  copyFileSync(join(work, 'all', name), join(here, name));
}
copyFileSync(join(work, 'macos', 'icon.icns'), join(here, 'icon.icns'));
rmSync(work, { recursive: true });
