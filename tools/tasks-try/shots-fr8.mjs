#!/usr/bin/env node
// The pictures of FR8 (docs/29-tasks/build/06, *FR8, written out*): the quiet count of a parent outside its limit of children, and a document's line breaks, on `pnpm tasks:try --big`'s Miniblog, in the
// development build, driven with tools/media's harness.
//
//   pnpm tasks:try --big && node tools/tasks-try/shots-fr8.mjs
//
// It writes `../vnoc-tasks-try/shots/fr8-*.png`: the TASKS tree at the top (the count after *Search the blog* and the others) · the List at the top, with the count after the project's name in its head ·
// the panel's Documents block of *Search the blog*, whose `spec.md` has two lines. A tooltip is the browser's own and is not in a picture: the script prints each mark's `title`. Needs `pnpm build`
// (the webview too), the debug core, the release Python driver and `tools/media`'s `npm ci`.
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
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1500, 1000));
const snap = async (name, target = page, options = {}) => {
  await page.waitForTimeout(900);
  await target.screenshot({ path: join(shots, `fr8-${name}.png`), ...options });
  console.log(`fr8-${name}.png`);
};
const marks = async (frame, what) => {
  const found = await frame.locator('[data-part="children"]').evaluateAll((els) =>
    els.map((el) => `${el.parentElement?.textContent?.replace(/\s+/g, " ").trim().slice(0, 40)} → "${el.textContent}" [${el.getAttribute("data-situation")}] title "${el.getAttribute("title")}"`),
  );
  console.log(`${what}: ${found.length} marks`);
  for (const line of found.slice(0, 6)) console.log(`  ${line}`);
};
try {
  await page.waitForTimeout(4000);
  // 1. the TASKS section of the sidebar, at the top
  await runCommand(page, "V-NOC: Focus on Structure View");
  const side = await webviewWith(page, '[data-part="header"]', { timeout: 60_000 });
  await side.locator('[data-task]').first().waitFor({ timeout: 60_000 });
  await page.waitForTimeout(1500);
  await marks(side, "the TASKS tree");
  await snap("1-tasks-tree", page, { clip: { x: 0, y: 0, width: 640, height: 1000 } });
  // 2. the List at the top: the count after the project's name in its head, and after the units
  await runCommand(page, "V-NOC: Open Tasks");
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  await frame.locator('[data-part="overview"]').waitFor({ timeout: 60_000 });
  await frame.locator('[data-view="list"]').click();
  await frame.locator('[role="row"][data-task]').first().waitFor({ timeout: 60_000 });
  await page.waitForTimeout(1200);
  await marks(frame, "the List");
  console.log(`the head: ${await frame.locator('[data-part="nav"]').evaluate((el) => el.textContent?.replace(/\s+/g, " ").trim())}`);
  await snap("2-list-at-the-top");
  // 3. a task's panel: its Documents block, a document of two lines with its line break kept
  await frame.locator('[role="row"][data-task]', { hasText: "Search the blog" }).first().click();
  const panel = frame.locator('[data-part="task-panel"]');
  await panel.locator('[data-block="documents"]').waitFor({ timeout: 30_000 });
  await page.waitForTimeout(900);
  const breaks = await panel.locator('[data-part="document-text"][data-file="spec.md"] br').count();
  console.log(`spec.md: ${breaks} line break(s) drawn in its paragraph`);
  await snap("3-document-with-two-lines", panel.locator('[data-block="documents"]'));
} finally {
  await app.close();
}
