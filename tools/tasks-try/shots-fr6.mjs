#!/usr/bin/env node
// The pictures of FR6 (docs/29-tasks/build/06, *FR6, written out*): the kinds, on `pnpm tasks:try`'s Miniblog (which `vnoc init` gave the seven kinds), in the development build, driven with tools/media's harness.
//
//   pnpm tasks:try && node tools/tasks-try/shots-fr6.mjs
//
// It first plans two more parts by you under the project's task (a `bug` with a branch, and a `spike`), so that a kind that brings lines and an instruction is on screen, then writes
// `../vnoc-tasks-try/shots/fr6-*.png`: the TASKS tree with the kinds' icons · the List with them · the Overview focused on *Add likes* (the part cards: the name, the bar, `meets N` and `⌖`) · the panel of a leaf under the bug
// (its Fields, and where each line comes from) · the panel of a leaf under the spike. Needs `pnpm build` (the webview too), the debug core, the release Python driver and `tools/media`'s `npm ci`.
import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { launch, runCommand, webviewWith } from "../media/lib/vscode.mjs";
import { programs } from "./run.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const out = resolve(root, "..", "vnoc-tasks-try");
const workspace = join(out, "miniblog");
const shots = join(out, "shots");
mkdirSync(shots, { recursive: true });
const p = programs();

/** `vnoc task <args>` in the workspace, as you. */
function task(args, input = "", as = ["--as", "you"]) {
  const env = { ...process.env, VNOC_DRIVER: "", VNOC_DRIVERS: "" };
  for (const name of ["CLAUDECODE", "CLAUDE_CODE_SESSION_ID", "AI_AGENT", "VNOC_AGENT"]) delete env[name];
  const run = spawnSync(p.core, ["--driver", p.driver, "task", ...args, ...as], { cwd: workspace, input, encoding: "utf8", env });
  if (run.status !== 0) throw new Error(`vnoc task ${args.join(" ")}: ${run.stderr}${run.stdout}`);
  return run.stdout;
}

const likes = JSON.parse(task(["list", "--json"], "", [])).tasks.find((t) => t.title === "Add likes")?.id;
const top = likes && JSON.parse(task(["show", likes, "--json"], "", [])).under.path[0].id;
if (!top) throw new Error("no plan: run `pnpm tasks:try` first");
const part = (key, title, kind, extra, leaf, node, line) =>
  `[[task]]\nkey = "${key}"\nunder = "${top}"\ntitle = "${title}"\ndescription = "${line}"\nkind = "${kind}"\n${extra}\n[[task]]\nkey = "${key}-leaf"\nunder = "${key}"\nchanges = "${node}"\ndescription = "${leaf}"\n\n`;
task(["plan", "--file", "-"], part("fix", "Fix the post count", "bug", 'branch = "fix-count"\n', "count each user once, not once per like", "blog/store/posts.py::get_post", "a post's count is wrong when a user likes it twice"));
task(["plan", "--file", "-"], part("try", "Try caching the count", "spike", "", "keep the count in memory and see whether the feed is faster", "blog/api/posts.py::update_post", "find out whether a cached count is worth it"));

const { app, page } = await launch({ workspace, dev: true, settings: { "vnoc.drivers": [p.driver], "workbench.sideBar.location": "left" } });
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1500, 1100));
const snap = async (name, target = page) => {
  await page.waitForTimeout(900);
  await target.screenshot({ path: join(shots, `fr6-${name}.png`) });
  console.log(`fr6-${name}.png`);
};
try {
  await page.waitForTimeout(4000);
  // 1. the TASKS tree, in the sidebar
  await runCommand(page, "V-NOC: Focus on Structure View");
  const sidebar = await webviewWith(page, '[data-section="tasks"]');
  await sidebar.locator("[data-task]").first().waitFor({ timeout: 60_000 });
  await snap("1-tasks-tree-kinds", sidebar.locator('[data-section="tasks"]'));
  // the page
  await runCommand(page, "V-NOC: Open Tasks");
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  await frame.locator('[data-part="overview"]').waitFor({ timeout: 60_000 });
  await frame.locator('[data-part="task-card"]').first().waitFor({ timeout: 60_000 });
  // 2. the Overview focused on Add likes: the part cards, with `meets N` and `⌖`
  const likes = frame.locator('[data-part="task-card"]', { hasText: "Add likes" }).first();
  await likes.hover();
  await likes.locator('[data-part="focus"]').click();
  await frame.locator("[data-crumb]").nth(1).waitFor();
  await snap("3-overview-focused-on-likes");
  // 3. the List, every level unfolded: the icons of the kinds
  await frame.locator('[data-part="up"]').click();
  await frame.locator('[data-view="list"]').click();
  for (let level = 0; level < 3; level++) {
    for (const chevron of await frame.locator('[data-part="chevron"]:not(:has(.rotate-90))').all()) await chevron.click().catch(() => {});
    await page.waitForTimeout(300);
  }
  await snap("2-list-kinds");
  // 4. the panel of the leaf under the bug: its Fields, and where each line comes from
  await frame.locator('[data-task]', { hasText: "get_post" }).first().click();
  await frame.locator('[data-part="task-panel"]').waitFor({ timeout: 30_000 });
  await frame.locator('[data-block="fields"]').first().waitFor({ timeout: 30_000 });
  await snap("4-panel-leaf-under-a-bug");
  // 5. the panel of the leaf under the spike
  await frame.locator('[data-task]', { hasText: "update_post" }).first().click();
  await frame.locator('[data-block="fields"]').first().waitFor({ timeout: 30_000 });
  await snap("5-panel-leaf-under-a-spike");
} finally {
  await app.close();
}
