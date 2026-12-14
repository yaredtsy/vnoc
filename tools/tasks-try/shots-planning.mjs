#!/usr/bin/env node
// The pictures of TK34 (docs/29-tasks/build/05, increment 8): the Order and the Backlog of the Tasks page on `pnpm tasks:try --big`'s Miniblog, in the development build, driven with tools/media's helpers
// (Playwright on a real VS Code).
//
//   pnpm tasks:try --big && node tools/tasks-try/shots-planning.mjs      (then `pnpm tasks:try --big` again: this adds three ideas to the workspace)
//
// It adds three ideas under the project's task (drafts, two of them about a node), and writes `../vnoc-tasks-try/shots/tk34-*.png`: the Order at the top · the Order focused on likes, an arrow clicked and its reason
// said · the Backlog with the three ideas · the third dragged to the top.
// Needs `pnpm build` (the webview too), the debug core and the release Python driver, and `tools/media`'s `npm ci`.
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
function task(args, input = "", write = false) {
  const env = { ...process.env, VNOC_DRIVER: "", VNOC_DRIVERS: "" };
  for (const name of ["CLAUDECODE", "CLAUDE_CODE_SESSION_ID", "AI_AGENT", "VNOC_AGENT"]) delete env[name];
  const run = spawnSync(p.core, ["--driver", p.driver, "task", ...args, ...(write ? ["--as", "you"] : [])], { cwd: workspace, input, encoding: "utf8", env });
  if (run.status !== 0) throw new Error(`vnoc task ${args.join(" ")}: ${run.stderr}${run.stdout}`);
  return run.stdout;
}

// three ideas under the project's task: the first task with no number
const top = JSON.parse(task(["list", "--all", "--json"])).tasks.find((t) => t.number === null).id;
const idea = (key, title, about) => `[[task]]\nkey = "${key}"\nunder = "${top}"\ntitle = "${title}"\n${about ? `about = ["${about}"]\n` : ""}`;
task(["plan", "--file", "-"], [idea("comments", "Comments can be edited"), idea("tags", "Tags on a post", "blog/models/tag.py"), idea("sqlite", "Move the store to SQLite", "blog/store")].join("\n"), true);

const { app, page } = await launch({ workspace, dev: true, settings: { "vnoc.drivers": [p.driver], "workbench.sideBar.location": "left" } });
const size = (w, h) => app.evaluate(({ BrowserWindow }, [w, h]) => BrowserWindow.getAllWindows()[0].setContentSize(w, h), [w, h]);
await size(1500, 1000);
const snap = async (name) => {
  await page.waitForTimeout(900);
  await page.screenshot({ path: join(shots, `tk34-${name}.png`) });
  console.log(`tk34-${name}.png`);
};
try {
  await page.waitForTimeout(4000);
  await runCommand(page, "V-NOC: Open Tasks");
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  await frame.locator('[data-view="order"]').waitFor({ timeout: 60_000 });
  // the Order at the top
  await frame.locator('[data-view="order"]').click();
  await frame.locator('[data-part="order"] [data-leaf]').first().waitFor({ timeout: 60_000 });
  await snap("1-order-top");
  // focused on likes: a double click on its lane
  await frame.locator('[data-lane]', { hasText: "Add likes" }).first().locator('[data-part="lane-head"]').dblclick();
  await frame.locator('[data-crumb]').nth(1).waitFor();
  await frame.locator('[data-part="order"] [data-leaf][data-column="3"]').first().waitFor({ timeout: 30_000 });
  // an arrow, and its reason: the one into the ranking
  const arrow = frame.locator('[data-arrow]').filter({ has: frame.locator("title", { hasText: "reads `count_likes`" }) }).first();
  await arrow.locator("path").last().click({ force: true });
  await frame.locator('[data-part="order-picked"]', { hasText: "count_likes" }).waitFor();
  await snap("2-order-likes-arrow");
  // the Backlog, with the three ideas
  await frame.locator('[data-part="up"]').click();
  await frame.locator('[data-view="backlog"]').click();
  await frame.locator('[data-backlog="next"] [data-idea="true"]').nth(2).waitFor({ timeout: 60_000 });
  await snap("3-backlog-three-ideas");
  // the third dragged to the top
  const rows = frame.locator('[data-backlog="next"] [data-idea="true"]');
  await rows.nth(2).locator('[draggable="true"]').dragTo(rows.nth(0).locator('[draggable="true"]'), { targetPosition: { x: 80, y: 2 } });
  await frame.locator('[data-backlog="next"] [data-idea="true"]').first().getByText("Move the store to SQLite").waitFor({ timeout: 30_000 });
  await snap("4-backlog-dragged");
} finally {
  await app.close();
}
