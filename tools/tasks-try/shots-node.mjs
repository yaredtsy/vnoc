#!/usr/bin/env node
// The pictures of docs/29-tasks/build/05 TK25b (from a node to its tasks), on `pnpm tasks:try`'s Miniblog, in the development build, driven with tools/media's helpers (Playwright on a real VS Code).
//
//   pnpm tasks:try && node tools/tasks-try/shots-node.mjs
//
// It writes `../vnoc-tasks-try/shots/tk25b-*.png`: TASKS filtered on blog/store · TASKS filtered on rank_posts (after a click on its `▣ 2`) · the Tasks page's `code ▾` on a node · New Task Here's quick pick.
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
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1500, 900));
const snap = async (name) => {
  await page.waitForTimeout(900);
  await page.screenshot({ path: join(shots, `tk25b-${name}.png`) });
  console.log(`tk25b-${name}.png`);
};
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
  // TASKS: unfolded, with a plan to read
  const tasks = side.locator('[data-section="tasks"]');
  await tasks.waitFor({ timeout: 30_000 });
  if ((await tasks.locator('[data-part="header"]').getAttribute("aria-expanded")) === "false") await tasks.locator('[data-part="header"]').click();

  // 1. blog/store selected (a click on its row), TASKS on the selected node
  await row("folder", "store").click();
  await tasks.locator('[data-filter="node"]').click();
  await tasks.locator('[data-part="touch"]').first().waitFor({ timeout: 30_000 });
  await snap("1-tasks-on-blog-store");

  // 2. a click on rank_posts's ▣ 2: the node is selected and the filter follows it
  await row("function", "rank_posts").locator('[data-part="marks-chip"]').click({ force: true });
  await tasks.locator('[data-part="on-words"]').filter({ hasText: "rank_posts" }).waitFor({ timeout: 30_000 });
  await page.waitForTimeout(600);
  await snap("2-tasks-on-rank_posts");

  // 3. the Tasks page: `code ▾` on the selected node
  await runCommand(page, "V-NOC: Open Tasks");
  const pageFrame = await webviewWith(page, '[data-part="tasks-page"]', { timeout: 60_000 });
  await pageFrame.locator('[data-part="code-menu"]').click();
  await pageFrame.locator('[data-code="node"]').click();
  await pageFrame.locator('[data-part="on-code"]').waitFor({ timeout: 30_000 });
  await page.waitForTimeout(800);
  await pageFrame.locator('[data-part="code-menu"]').click();
  await snap("3-page-code-on-the-selected-node");
  await page.keyboard.press("Escape");

  // 4. New Task Here… on a node: the quick pick that asks first
  await runCommand(page, "V-NOC: Focus on Structure View");
  const again = await webviewWith(page, TREE, { timeout: 30_000 });
  await again.getByRole("treeitem", { name: /^function build_feed[ ,]/ }).first().click({ button: "right" });
  await page.getByText("New Task Here…", { exact: true }).last().click();
  await page.locator(".quick-input-widget").waitFor({ timeout: 15_000 });
  await snap("4-new-task-here-quick-pick");
  await page.keyboard.press("Escape");
} finally {
  await app.close();
}
