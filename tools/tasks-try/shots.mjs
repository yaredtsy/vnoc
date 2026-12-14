#!/usr/bin/env node
// The pictures of a screen step (docs/29-tasks/build/01 §2): the Tasks page on `pnpm tasks:try --big`'s Miniblog, in the development build, driven with tools/media's helpers (Playwright on a real VS Code).
//
//   pnpm tasks:try --big && node tools/tasks-try/shots.mjs
//
// It writes `../vnoc-tasks-try/shots/tk33-*.png`: the List at All tasks · focused on likes · grouped by file · a task selected and its panel · the window narrow, the panel under the List.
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
// a window wide enough for the page and its panel side by side
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1500, 900));
const snap = async (name) => {
  await page.waitForTimeout(600);
  await page.screenshot({ path: join(shots, `tk33-${name}.png`) });
  console.log(`tk33-${name}.png`);
};
try {
  await page.waitForTimeout(4000);
  await runCommand(page, "V-NOC: Open Tasks");
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  const view = frame.locator('[data-part="tasks-page"]');
  await view.waitFor();
  await frame.locator('[data-task]').first().waitFor({ timeout: 60_000 });
  await snap("1-all-tasks");
  // focus on likes: the ⌖ of its row, then a click on a leaf
  const likes = frame.locator('[data-task][data-kind="unit"]', { hasText: "Add likes" }).first();
  await likes.hover();
  await likes.locator('[data-part="zoom"]').click();
  await frame.locator('[data-crumb]').nth(1).waitFor();
  for (const row of await frame.locator('[data-part="chevron"]').all()) await row.click().catch(() => {});
  await snap("2-focused-on-likes");
  await frame.locator('[data-part="group-menu"]').click();
  await frame.locator('[data-group="file"]').click();
  await frame.locator('[data-part="group-head"]').first().waitFor();
  await snap("3-grouped-by-file");
  await frame.locator('[data-task]', { hasText: "save_like" }).first().click();
  await frame.locator('[data-part="task-panel"]').waitFor();
  await snap("4-selected-with-panel");
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(820, 900));
  await page.waitForTimeout(800);
  await snap("5-narrow-panel-under");
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1500, 900));
  await page.waitForTimeout(800);
  await frame.locator('[data-part="group-menu"]').click();
  await frame.locator('[data-group="plan"]').click();
  await frame.locator('[data-part="turn-button"]').click();
  await frame.locator('[data-part="your-turn"]').waitFor();
  await snap("6-your-turn");
} finally {
  await app.close();
}
