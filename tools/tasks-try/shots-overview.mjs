#!/usr/bin/env node
// The pictures of TK33d (docs/29-tasks/build/05, increment 6): the Overview of the Tasks page on `pnpm tasks:try --big`'s Miniblog, in the development build, driven with tools/media's helpers (Playwright on a real VS Code).
//
//   pnpm tasks:try --big && node tools/tasks-try/shots-overview.mjs
//
// It writes `../vnoc-tasks-try/shots/tk33d-*.png`: the Overview at the top · focused on likes · the window narrow.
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
await size(1500, 1100);
const snap = async (name) => {
  await page.waitForTimeout(800);
  await page.screenshot({ path: join(shots, `tk33d-${name}.png`) });
  console.log(`tk33d-${name}.png`);
};
try {
  await page.waitForTimeout(4000);
  await runCommand(page, "V-NOC: Open Tasks");
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  await frame.locator('[data-part="overview"]').waitFor({ timeout: 60_000 });
  await frame.locator('[data-part="task-card"]').first().waitFor({ timeout: 60_000 });
  await snap("1-overview-top");
  // focus on likes: the ⌖ of its card
  const likes = frame.locator('[data-part="task-card"]', { hasText: "Add likes" }).first();
  await likes.hover();
  await likes.locator('[data-part="focus"]').click();
  await frame.locator('[data-crumb]').nth(1).waitFor();
  await frame.locator('[data-part="head-title"]', { hasText: "Add likes" }).waitFor();
  await snap("2-overview-focused-on-likes");
  // narrow: one column
  await size(700, 1100);
  await page.waitForTimeout(800);
  await snap("3-overview-narrow");
  await size(1500, 1100);
  await frame.locator('[data-part="up"]').click();
} finally {
  await app.close();
}
