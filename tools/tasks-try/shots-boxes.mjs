#!/usr/bin/env node
// The pictures of TK33e (docs/29-tasks/build/05, increment 6): the Overview's parts as boxes, on `pnpm tasks:try --big`'s Miniblog, in the development build, driven with tools/media's helpers (Playwright on a real VS Code).
//
//   pnpm tasks:try --big && node tools/tasks-try/shots-boxes.mjs
//
// It writes `../vnoc-tasks-try/shots/tk33e-*.png`: the Overview at the top in a window of 1 400 × 900, with a long box scrolled half way · the window narrow. It prints what it measured of each box (the same
// numbers the window suite reads: the box's height, its rows' height, how far it is scrolled), and whether the page itself scrolls.
// Needs `pnpm build` (the webview too), the debug core and the release Python driver, and `tools/media`'s `npm ci`.
import { mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { launch, runCommand, webviewWith } from "../media/lib/vscode.mjs";
import { programs } from "./run.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const out = resolve(root, "..", "vnoc-tasks-try");
const shots = join(out, "shots");
mkdirSync(shots, { recursive: true });
const p = programs();

const { app, page } = await launch({ workspace: join(out, "miniblog"), dev: true, settings: { "vnoc.drivers": [p.driver], "workbench.sideBar.location": "left" } });
const size = (w, h) => app.evaluate(({ BrowserWindow }, [w, h]) => BrowserWindow.getAllWindows()[0].setContentSize(w, h), [w, h]);
await size(1400, 900);
const snap = async (name) => {
  await page.waitForTimeout(800);
  await page.screenshot({ path: join(shots, `tk33e-${name}.png`) });
  console.log(`tk33e-${name}.png`);
};
try {
  await page.waitForTimeout(4000);
  await runCommand(page, "V-NOC: Open Tasks");
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  await frame.locator('[data-part="overview"]').waitFor({ timeout: 60_000 });
  await frame.locator('[data-part="task-card"]').first().waitFor({ timeout: 60_000 });
  const measure = () =>
    frame.locator('[data-part="overview"]').evaluate((root) => ({
      page: { height: root.clientHeight, content: root.scrollHeight },
      boxes: Object.fromEntries(
        Array.from(root.querySelectorAll("[data-overview]")).map((part) => {
          const body = part.querySelector('[data-part="box-body"]');
          return [part.getAttribute("data-overview"), { count: part.getAttribute("data-count"), box: Math.round(part.getBoundingClientRect().height), body: body.clientHeight, content: body.scrollHeight, scrolled: Math.round(body.scrollTop) }];
        }),
      ),
    }));
  console.log("top, 1 400 × 900:", JSON.stringify(await measure()));
  // a long box scrolled half way (the first that has more than it shows), by itself: the page stays still
  const long = await frame.locator("[data-overview]").evaluateAll((parts) => parts.map((part) => [part.getAttribute("data-overview"), part.querySelector('[data-part="box-body"]')]).filter(([, body]) => body.scrollHeight > body.clientHeight + 4).map(([name]) => name));
  console.log("boxes that scroll:", long.join(", "));
  const name = long.includes("lately") ? "lately" : long[0];
  await frame.locator(`[data-overview="${name}"] [data-part="box-body"]`).evaluate((body) => (body.scrollTop = (body.scrollHeight - body.clientHeight) / 2));
  console.log(`scrolled half way: ${name}`, JSON.stringify(await measure()));
  await snap("1-overview-top-box-scrolled");
  // narrow: one column, the page scrolls
  await size(700, 900);
  await page.waitForTimeout(800);
  console.log("narrow:", JSON.stringify(await measure()));
  await snap("2-overview-narrow");
  await size(1400, 900);
} finally {
  await app.close();
}
