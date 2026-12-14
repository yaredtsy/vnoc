#!/usr/bin/env node
// The pictures of docs/29-tasks/build/05 TK25 (the plan on the code), on `pnpm tasks:try`'s Miniblog, in the development build, driven with tools/media's helpers (Playwright on a real VS Code).
//
//   pnpm tasks:try && node tools/tasks-try/shots-code.mjs
//
// It writes `../vnoc-tasks-try/shots/tk25-*.png`: the structure tree with blog/store's ghosts unfolded (and `▣ 2` on rank_posts) · the canvas at blog/store with the ghost file · rank_posts's `▣ 2` opened ·
// the lens on 1.1 Store likes · Show Planned Nodes off. Needs `pnpm build` (the webview too), the debug core and the release Python driver, and `tools/media`'s `npm ci`.
import { mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { framesWith, launch, runCommand, webviewWith } from "../media/lib/vscode.mjs";
import { programs } from "./run.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const out = resolve(root, "..", "vnoc-tasks-try");
const shots = join(out, "shots");
mkdirSync(shots, { recursive: true });
const p = programs();

const { app, page } = await launch({ workspace: join(out, "miniblog"), dev: true, settings: { "vnoc.drivers": [p.driver], "workbench.sideBar.location": "left" } });
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1500, 900));
const snap = async (name) => {
  await page.waitForTimeout(900);
  await page.screenshot({ path: join(shots, `tk25-${name}.png`) });
  console.log(`tk25-${name}.png`);
};
/** A picture of the part of the window around some cards: the canvas is drawn small when the whole project is in view. */
const snapAround = async (name, locators, margin = 60) => {
  await page.waitForTimeout(900);
  const boxes = (await Promise.all(locators.map((l) => l.boundingBox()))).filter(Boolean);
  const x = Math.max(0, Math.min(...boxes.map((b) => b.x)) - margin);
  const y = Math.max(0, Math.min(...boxes.map((b) => b.y)) - margin);
  const right = Math.max(...boxes.map((b) => b.x + b.width)) + margin;
  const bottom = Math.max(...boxes.map((b) => b.y + b.height)) + margin;
  await page.screenshot({ path: join(shots, `tk25-${name}.png`), clip: { x, y, width: Math.min(right - x, 1500 - x), height: Math.min(bottom - y, 900 - y) } });
  console.log(`tk25-${name}.png (cropped)`);
};
const TREE = '[role=tree][aria-label="Structure"]';
/** The frame of the canvas page (the other frame that has a React Flow). */
const canvasFrame = async () => webviewWith(page, ".react-flow__viewport", { timeout: 60_000 });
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
  // 1. the structure tree: blog → store → likes.py (a ghost file) with its two ghosts; blog/feed.py with rank_posts's ▣ 2
  await unfold("folder", "blog");
  await unfold("folder", "store");
  await unfold("file", "feed.py");
  await side.locator("[data-planned]").first().waitFor({ timeout: 60_000 });
  await unfold("file", "likes.py");
  await snap("1-structure-with-ghosts");

  // 2. the canvas at blog/store, with the ghost file
  await runCommand(page, "V-NOC: Open Canvas");
  let cv = await canvasFrame();
  await cv.locator(".node-card").first().waitFor({ timeout: 60_000 });
  const card = (kind, name) => cv.locator(`.node-card[aria-label^="${kind} ${name},"], .node-card[aria-label="${kind} ${name}"]`).first();
  const openCard = async (kind, name) => {
    const c = card(kind, name);
    await c.waitFor({ timeout: 30_000 });
    if ((await c.getAttribute("aria-label")).includes("collapsed")) await c.locator('button[aria-expanded="false"]').first().click();
    await page.waitForTimeout(500);
  };
  await openCard("folder", "blog");
  await openCard("folder", "store");
  await cv.locator(".node-card.ghost").first().waitFor({ timeout: 30_000 });
  await openCard("file", "likes.py");
  await page.waitForTimeout(800);
  await snap("2-canvas-store-ghost-file");
  await snapAround("2b-canvas-store-ghost-file-closeup", [card("folder", "store"), cv.locator(".node-card.ghost").first(), cv.locator(".node-card.ghost").last()], 40);

  // 3. rank_posts's ▣ 2, opened to its lines
  await openCard("file", "feed.py");
  const rank = card("function", "rank_posts");
  await rank.waitFor({ timeout: 30_000 });
  await rank.locator('[data-part="marks-chip"]').click();
  await page.waitForTimeout(900);
  await rank.scrollIntoViewIfNeeded().catch(() => {});
  await snap("3-marks-open-on-rank_posts");
  await snapAround("3b-marks-open-closeup", [card("file", "feed.py"), rank, card("function", "build_feed")], 40);

  // 4. the lens: select 1.1 Store likes in TASKS
  const likes = side.getByRole("treeitem", { name: /Add likes/ }).first();
  await likes.locator("button").first().click();
  await side.getByText("Store likes", { exact: true }).first().click();
  await page.waitForTimeout(2500);
  cv = await canvasFrame();
  await snap("4-lens-on-store-likes");

  // 5. Show Planned Nodes off
  await runCommand(page, "V-NOC: Show Planned Nodes");
  await page.waitForTimeout(1500);
  await snap("5-planned-off");
} finally {
  await app.close();
}
