#!/usr/bin/env node
// The pictures of FR5 (docs/29-tasks/build/06, *FR5, written out*): the screens by the children of the focus, on `pnpm tasks:try --big`'s Miniblog, in the development build, driven with tools/media's harness.
//
//   pnpm tasks:try --big && node tools/tasks-try/shots-fr5.mjs
//
// It writes `../vnoc-tasks-try/shots/fr5-*.png` and changes nothing in the store: the TASKS tree from the top · the Overview at the top and focused on *Add likes* · the Order focused on *Add likes* (needs only) ·
// the Board focused on *Add likes* · the List, with the panel of `rank_posts` (its MEETS) · the Order at the top. Needs `pnpm build` (the webview too), the debug core, the release Python driver and `tools/media`'s `npm ci`.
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
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1500, 1100));
const snap = async (name, target = page) => {
  await page.waitForTimeout(900);
  await target.screenshot({ path: join(shots, `fr5-${name}.png`) });
  console.log(`fr5-${name}.png`);
};
try {
  await page.waitForTimeout(4000);
  // 1. the TASKS tree from the top, in the sidebar
  await runCommand(page, "V-NOC: Focus on Structure View");
  const sidebar = await webviewWith(page, '[data-section="tasks"]');
  await sidebar.locator("[data-task]").first().waitFor({ timeout: 60_000 });
  await snap("1-tasks-tree-top", sidebar.locator('[data-section="tasks"]'));
  // the page
  await runCommand(page, "V-NOC: Open Tasks");
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  await frame.locator('[data-part="overview"]').waitFor({ timeout: 60_000 });
  await frame.locator('[data-part="task-card"]').first().waitFor({ timeout: 60_000 });
  // 2. the Overview at the top
  await snap("2-overview-top");
  // 3. focused on Add likes
  const likes = frame.locator('[data-part="task-card"]', { hasText: "Add likes" }).first();
  await likes.hover();
  await likes.locator('[data-part="focus"]').click();
  await frame.locator("[data-crumb]").nth(1).waitFor();
  await snap("3-overview-focused-on-likes");
  // 4. the Order focused on Add likes: needs only
  await frame.locator('[data-view="order"]').click();
  await frame.locator('[data-part="order"] [data-leaf]').first().waitFor({ timeout: 60_000 });
  await snap("4-order-focused-on-likes");
  // 5. the Board focused on Add likes: its two parts are the cards
  await frame.locator('[data-view="board"]').click();
  // the plans of this Miniblog are nobody's yes yet: the two parts are the Board's proposed lines, and the columns wait for a plan that is approved (`--worked` approves likes: two cards)
  await frame.locator('[data-part="board"]').waitFor({ timeout: 60_000 });
  await snap("5-board-focused-on-likes");
  // 6. the List, rank_posts selected: its panel, with MEETS
  await frame.locator('[data-view="list"]').click();
  // unfold level by level: a folded row shows a chevron pointing right
  for (let level = 0; level < 3; level++) {
    for (const chevron of await frame.locator('[data-part="chevron"]:not(:has(.rotate-90))').all()) await chevron.click().catch(() => {});
    await page.waitForTimeout(300);
  }
  await frame.locator('[data-task]', { hasText: "rank_posts" }).first().click();
  await frame.locator('[data-part="task-panel"]').waitFor({ timeout: 30_000 });
  await frame.locator('[data-block="meets"]').first().waitFor({ timeout: 30_000 });
  await snap("6-list-rank_posts-panel-meets");
  // 7. the Order at the top of --big
  await frame.locator('[data-part="up"]').click();
  await frame.locator('[data-view="order"]').click();
  await frame.locator('[data-part="order"] [data-leaf]').first().waitFor({ timeout: 60_000 });
  await snap("7-order-top");
} finally {
  await app.close();
}
