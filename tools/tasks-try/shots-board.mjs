#!/usr/bin/env node
// The pictures of TK35 (docs/29-tasks/build/05, the Board, read only): the Board of the Tasks page on `pnpm tasks:try --big --worked`'s Miniblog, in the development build, driven with tools/media's helpers
// (Playwright on a real VS Code).
//
//   pnpm tasks:try --big --worked && node tools/tasks-try/shots-board.mjs      (then `pnpm tasks:try --big --worked` again: this approves the rename, so that two cards meet)
//
// It approves the rename (by you, the command), and writes `../vnoc-tasks-try/shots/tk35-*.png`: the Board at the top · focused on likes with `leaves` · at the top with `leaves`, a card hovered by a real pointer
// and the card it meets lit. Needs `pnpm build` (the webview too), the debug core and the release Python driver, and `tools/media`'s `npm ci`.
import { spawnSync } from "node:child_process";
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
const workspace = join(out, "miniblog");

/** `vnoc task <args>` in the workspace, by you. */
function task(args) {
  const env = { ...process.env, VNOC_DRIVER: "", VNOC_DRIVERS: "" };
  for (const name of ["CLAUDECODE", "CLAUDE_CODE_SESSION_ID", "AI_AGENT", "VNOC_AGENT"]) delete env[name];
  const run = spawnSync(p.core, ["--driver", p.driver, "task", ...args], { cwd: workspace, encoding: "utf8", env });
  if (run.status !== 0) throw new Error(`vnoc task ${args.join(" ")}: ${run.stderr}${run.stdout}`);
  return run.stdout;
}

// the rename approved: its leaf's ripple changes `rank_posts`, which Add likes' last leaf changes
const rename = JSON.parse(task(["list", "--all", "--json"])).tasks.find((t) => t.number === "3").id;
task(["approve", rename, "--as", "you"]);

const { app, page } = await launch({ workspace, dev: true, settings: { "vnoc.drivers": [p.driver], "workbench.sideBar.location": "left" } });
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1500, 1000));
const snap = async (name, clip) => {
  await page.waitForTimeout(900);
  await page.screenshot({ path: join(shots, `tk35-${name}.png`), ...(clip ? { clip } : {}) });
  console.log(`tk35-${name}.png`);
};
try {
  await page.waitForTimeout(4000);
  await runCommand(page, "V-NOC: Open Tasks");
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  await frame.locator('[data-view="board"]').waitFor({ timeout: 60_000 });
  // 1. the Board at the top: one card for each unit, in the column its leaves roll up to; the proposed line under the columns
  await frame.locator('[data-view="board"]').click();
  await frame.locator('[data-part="board"] [data-card]').first().waitFor({ timeout: 60_000 });
  await snap("1-board-top");
  // 2. focused on likes, with leaves: each leaf in its column, in rows by the unit's parts
  await frame.locator('[data-card]', { hasText: "Add likes" }).first().dblclick();
  await frame.locator('[data-crumb]').nth(1).waitFor();
  await frame.locator('[data-show-button="leaves"]').click();
  await frame.locator('[data-part="board"][data-show="leaves"] [data-lane]').first().waitFor({ timeout: 60_000 });
  await frame.locator('[data-card]', { hasText: "rank_posts" }).first().waitFor({ timeout: 30_000 });
  await snap("2-board-likes-leaves");
  // 3. at the top with leaves, a card hovered: the cards that write a node it writes are lit
  await frame.locator('[data-part="up"]').click();
  await frame.locator('[data-lane]', { hasText: "Rename Post.body to text" }).first().waitFor({ timeout: 60_000 });
  const rank = frame.locator('[data-card]', { hasText: "rank_posts" }).first();
  await rank.scrollIntoViewIfNeeded();
  await rank.hover({ position: { x: 40, y: 10 } });
  await frame.locator("[data-lit]").first().waitFor({ timeout: 30_000 });
  const lit = frame.locator("[data-lit]").first();
  await lit.scrollIntoViewIfNeeded();
  await rank.hover({ position: { x: 40, y: 10 } });
  await page.waitForTimeout(600);
  await snap("3-board-top-leaves-hover-meets");
} finally {
  await app.close();
}
