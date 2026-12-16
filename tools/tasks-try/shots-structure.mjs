#!/usr/bin/env node
// The picture of docs/29-tasks/build/05 TK25c (a hovered structure row's buttons keep their room), on `pnpm tasks:try`'s Miniblog, in the development build, driven with tools/media's helpers (Playwright on a real VS Code).
//
//   pnpm tasks:try && node tools/tasks-try/shots-structure.mjs
//
// It writes `../vnoc-tasks-try/shots/tk25c-*.png`: the structure tree with blog/store unfolded and `count_likes` (a ghost) hovered · `rank_posts` (`▣ 2`) hovered, its buttons beside the mark. The pointer is a real one
// (`hover()`). Needs `pnpm build` (the webview too), the debug core and the release Python driver, and `tools/media`'s `npm ci`.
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
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1100, 800));
const TREE = '[role=tree][aria-label="Structure"]';
try {
  await page.waitForTimeout(4000);
  await runCommand(page, "V-NOC: Focus on Structure View");
  const side = await webviewWith(page, TREE, { timeout: 60_000 });
  const row = (kind, name) => side.getByRole("treeitem", { name: new RegExp(`^${kind} ${name.replace(/[.]/g, "\\.")}[ ,]`) }).first();
  const unfold = async (kind, name) => {
    const r = row(kind, name);
    await r.waitFor({ timeout: 30_000 });
    if ((await r.getAttribute("aria-expanded")) === "false") await r.locator("button").first().click();
    await page.waitForTimeout(300);
  };
  await unfold("folder", "blog");
  await unfold("folder", "store");
  await unfold("file", "feed.py");
  await side.locator("[data-planned]").first().waitFor({ timeout: 60_000 });
  await unfold("file", "likes.py");
  const snap = async (name) => {
    await page.waitForTimeout(900);
    // the sidebar and a little of what is beside it
    await page.screenshot({ path: join(shots, `tk25c-${name}.png`), clip: { x: 0, y: 0, width: 640, height: 560 } });
    console.log(`tk25c-${name}.png`);
  };
  // the sidebar as it opens (under 240 px of the row: the buttons float over its end), then dragged by its edge to about 420 px
  await side.locator('[data-row="blog/feed.py::rank_posts"]').hover({ position: { x: 60, y: 10 }, force: true });
  await snap("3-narrow-rank_posts-hovered-buttons-float");
  await page.mouse.move(290, 400);
  await page.mouse.down();
  await page.mouse.move(420, 400, { steps: 8 });
  await page.mouse.up();
  await page.waitForTimeout(600);
  await side.locator('[data-row="blog/store/likes.py::count_likes"]').hover();
  await snap("1-structure-count_likes-hovered");
  // the row's tooltip stands over the row below: let it go before the next pointer move
  await page.mouse.move(900, 700);
  await page.keyboard.press("Escape");
  await page.waitForTimeout(1500);
  await side.locator('[data-row="blog/feed.py::rank_posts"]').hover({ position: { x: 60, y: 10 }, force: true });
  await snap("2-structure-rank_posts-hovered");
} finally {
  await app.close();
}
