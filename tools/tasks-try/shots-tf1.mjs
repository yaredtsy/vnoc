#!/usr/bin/env node
// The pictures of TF1 (docs/29-tasks/build/06, *TF1, written out*): one focus for the TASKS tree and the Tasks page, on `pnpm tasks:try --big`'s Miniblog, in the development build, driven with tools/media's harness.
//
//   pnpm tasks:try --big && node tools/tasks-try/shots-tf1.mjs
//
// It writes `../vnoc-tasks-try/shots/tf1-*.png` and changes nothing in the store: the TASKS tree focused on *Add likes* · the page open beside it on the same focus · *Your turn* under that focus · the tree and the
// page after ✕ · both again after a reload of the webviews. Needs `pnpm build` (the webview too), the debug core, the release Python driver and `tools/media`'s `npm ci`.
import { mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { launch, runCommand, webviewWith } from "../media/lib/vscode.mjs";
import { programs } from "./run.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const out = resolve(root, "..", "vnoc-tasks-try");
const shots = join(out, "shots");
// the window is opened on a copy when `VNOC_TRY_COPY` names one
const workspace = process.env.VNOC_TRY_COPY ? resolve(process.env.VNOC_TRY_COPY) : join(out, "miniblog");
mkdirSync(shots, { recursive: true });
const p = programs();

const { app, page } = await launch({ workspace, dev: true, settings: { "vnoc.drivers": [p.driver], "workbench.sideBar.location": "left" } });
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1600, 1000));
const snap = async (name, target = page) => {
  await page.waitForTimeout(900);
  await target.screenshot({ path: join(shots, `tf1-${name}.png`) });
  console.log(`tf1-${name}.png`);
};
const text = async (locator) => (await locator.allTextContents()).map((t) => t.replace(/\s+/g, " ").trim());
const said = async (what, sidebar, frame) => {
  const bar = await text(sidebar.locator('[data-part="focus-bar"] [data-crumb]'));
  const tops = await text(sidebar.locator('[data-section="tasks"] [role="treeitem"][aria-level="1"] [data-part="line"]'));
  const head = frame ? await text(frame.locator('[data-part="crumbs"] :is([data-crumb], [data-part="title"])')) : [];
  console.log(`${what}: the tree's bar [${bar.join(" › ")}] · its top rows [${tops.join(", ")}]${frame ? ` · the page [${head.join(" › ")}]` : ""}`);
};
try {
  await page.waitForTimeout(4000);
  await runCommand(page, "V-NOC: Focus on Structure View");
  let sidebar = await webviewWith(page, '[data-section="tasks"]');
  await sidebar.locator('[role="treeitem"][data-task]').first().waitFor({ timeout: 60_000 });
  // the section taller, so that the bar and the rows are all in the picture: its splitter dragged up
  const header = await sidebar.locator('[data-section="tasks"] [data-part="header"]').boundingBox();
  await page.mouse.move(header.x + header.width / 2, header.y - 3);
  await page.mouse.down();
  await page.mouse.move(header.x + header.width / 2, header.y - 330, { steps: 10 });
  await page.mouse.up();
  await said("at the start", sidebar);

  // 1. ⌖ on Add likes: the tree focused
  const likes = sidebar.locator('[role="treeitem"][data-task]', { hasText: "Add likes" }).first();
  await likes.hover();
  await likes.locator('[data-part="focus"]').click();
  await sidebar.locator('[data-part="focus-bar"]').waitFor({ timeout: 30_000 });
  await page.waitForTimeout(600);
  await said("after ⌖", sidebar);
  await snap("1-tree-focused-on-likes", sidebar.locator('[data-section="tasks"]'));

  // 2. ⊞: the page beside it, on the same focus
  await sidebar.locator('[data-section="tasks"] [data-part="open-page"]').click();
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  await frame.locator('[data-part="overview"]').waitFor({ timeout: 60_000 });
  await said("after ⊞", sidebar, frame);
  await snap("2-tree-and-page");

  // 3. Your turn, under the focus
  await sidebar.locator('[data-filter="turn"]').click();
  await sidebar.locator('[aria-label="Your turn"]').waitFor({ timeout: 30_000 });
  console.log(`Your turn under the focus: [${(await text(sidebar.locator('[aria-label="Your turn"] [data-task] [data-part="line"]'))).join(", ")}] · the number on the title ${(await sidebar.locator('[data-part="count-turn"]').textContent())?.trim()}`);
  await snap("3-your-turn-focused", sidebar.locator('[data-section="tasks"]'));
  await sidebar.locator('[data-filter="all"]').click();

  // 4. ✕: both at All tasks
  await sidebar.locator('[data-part="focus-clear"]').click();
  await sidebar.locator('[data-part="focus-bar"]').waitFor({ state: "detached", timeout: 30_000 });
  await page.waitForTimeout(600);
  await said("after ✕", sidebar, frame);
  await snap("4-after-clear");

  // 5. focused again, then every webview reloaded: the focus is kept
  const again = sidebar.locator('[role="treeitem"][data-task]', { hasText: "Add likes" }).first();
  await again.hover();
  await again.locator('[data-part="focus"]').click();
  await sidebar.locator('[data-part="focus-bar"]').waitFor({ timeout: 30_000 });
  await runCommand(page, "Developer: Reload Webviews");
  await page.waitForTimeout(3000);
  sidebar = await webviewWith(page, '[data-part="focus-bar"]', { timeout: 60_000 });
  const reloaded = await webviewWith(page, '[data-part="tasks-page"]', { timeout: 60_000 });
  await reloaded.locator("[data-crumb]").first().waitFor({ timeout: 60_000 });
  await said("after a reload", sidebar, reloaded);
  await snap("5-after-a-reload");
} finally {
  await app.close();
}
