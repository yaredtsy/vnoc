#!/usr/bin/env node
// The pictures of DOC1 (docs/29-tasks/build/06, *DOC1, written out*): the documents viewer of a task's panel, and the panel that resizes, on `pnpm tasks:try --big`'s Miniblog, in the development build, driven with tools/media's harness.
//
//   pnpm tasks:try --big && VNOC_TRY_COPY=<a copy of ../vnoc-tasks-try/miniblog> node tools/tasks-try/shots-doc1.mjs
//
// It writes `../vnoc-tasks-try/shots/doc1-*.png`: the panel of *Add likes* with the viewer and its dropdown open · the page previewed · a document of 200 lines scrolling inside the viewer, with TOUCHES in reach below it · a document from
// above (no handle, *Go to*) · the panel widened with the List beside it · the page expanded in its tab by ⤢. It changes the task files of the copy it is given (a spec, a document of 200 lines): run it on a copy, never on
// `../vnoc-tasks-try/miniblog`. Needs `pnpm build` (the webview too), the debug core, the release Python driver and `tools/media`'s `npm ci`.
import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { launch, runCommand, webviewWith } from "../media/lib/vscode.mjs";
import { programs } from "./run.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const out = resolve(root, "..", "vnoc-tasks-try");
const shots = join(out, "shots");
if (!process.env.VNOC_TRY_COPY) throw new Error("VNOC_TRY_COPY names the copy of the Miniblog this changes: it is never run on ../vnoc-tasks-try/miniblog itself");
const workspace = resolve(process.env.VNOC_TRY_COPY);
mkdirSync(shots, { recursive: true });
const p = programs();

/** `vnoc task …` by you, in the copy, with the text on standard input when there is one. */
const vnoc = (args, input, as = true) => {
  const env = { ...process.env, VNOC_DRIVER: p.driver };
  for (const name of ["CLAUDECODE", "CLAUDE_CODE_SESSION_ID", "AI_AGENT", "VNOC_AGENT"]) delete env[name];
  const run = spawnSync(p.core, ["--driver", p.driver, "task", ...args, ...(as ? ["--as", "you"] : [])], { cwd: workspace, input, encoding: "utf8", env });
  if (run.status !== 0) throw new Error(`vnoc task ${args.join(" ")}: ${run.stderr}${run.stdout}`);
  return run.stdout;
};
/** The id of the task with this number (`1.1.2`), as `list --all` has it. */
const idOf = (number) => JSON.parse(vnoc(["list", "--all", "--json"], undefined, false)).tasks.find((t) => t.number === number)?.id;

// what the pictures need that the fixture does not have: a spec on Add likes, and a document of 200 lines on the leaf `save_like` (1.1.2), which has touches
vnoc(["edit", idOf("1"), "--doc", "spec.md", "--file", "-"], "# The spec of likes\n\nA like is one user's one mark on one post.\n\n- saving it twice is one like\n- a post's author cannot unlike it for them\n");
const long = Array.from({ length: 200 }, (_, i) => `Line ${i + 1} of a long document: what the like store keeps, and why.`).join("\n\n") + "\n";
vnoc(["edit", idOf("1.1.2"), "--doc", "long.md", "--file", "-"], long);

const { app, page } = await launch({ workspace, dev: true, settings: { "vnoc.drivers": [p.driver], "workbench.sideBar.location": "left" } });
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1700, 1000));
const snap = async (name, target = page, options = {}) => {
  await page.waitForTimeout(900);
  await target.screenshot({ path: join(shots, `doc1-${name}.png`), ...options });
  console.log(`doc1-${name}.png`);
};
try {
  await page.waitForTimeout(4000);
  await runCommand(page, "V-NOC: Open Tasks");
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  await frame.locator('[data-part="overview"]').waitFor({ timeout: 60_000 });
  await frame.locator('[data-view="list"]').click();
  await frame.locator('[role="row"][data-task]').first().waitFor({ timeout: 60_000 });
  const panel = frame.locator('[data-part="task-panel"]');
  const viewer = panel.locator('[data-part="document-viewer"]');

  // 1. Add likes: the viewer, the first document chosen, the dropdown open
  await frame.locator('[role="row"][data-task]', { hasText: "Add likes" }).first().click();
  await viewer.waitFor({ timeout: 30_000 });
  console.log(`opens on: ${await viewer.getAttribute("data-file")}`);
  await panel.locator('[data-part="document-picker"]').click();
  const options = await panel.locator('[data-part="document-option"]').evaluateAll((els) => els.map((e) => `${e.getAttribute("data-n") || "-"} ${e.getAttribute("data-file")}${e.getAttribute("data-from") ? " (above)" : ""}`));
  console.log(`the dropdown: ${options.join(" | ")}`);
  await snap("1-the-viewer-and-its-dropdown", page);

  // a drag in the dropdown: the last of its own is dropped on the first
  const own = panel.locator('[data-part="document-option"]:not([data-n=""])');
  const count = await own.count();
  const last = own.nth(count - 1);
  const first = own.nth(0);
  const before = await own.evaluateAll((els) => els.map((e) => e.getAttribute("data-file")));
  await last.dragTo(first);
  await page.waitForTimeout(1500);
  const after = await panel.locator('[data-part="document-option"]:not([data-n=""])').evaluateAll((els) => els.map((e) => e.getAttribute("data-file")));
  console.log(`order before the drag: ${before.join(", ")}`);
  console.log(`order after dropping the last on the first: ${after.join(", ")}`);
  await snap("1b-after-the-drop", page);
  await panel.locator('[data-part="document-picker"]').click();

  // 2. the page, previewed live: its button is clicked and its own script says what it drew
  await panel.locator('[data-part="document-picker"]').click();
  await panel.locator('[data-part="document-option"][data-file="likes-flow.html"]').click();
  await panel.locator('[data-part="document-page"]').waitFor({ timeout: 30_000 });
  let inside;
  for (let i = 0; i < 60 && !inside; i++) {
    inside = frame.childFrames().find((f) => f.url() === "about:srcdoc") ?? frame.page().frames().find((f) => f.url() === "about:srcdoc");
    if (!inside) await page.waitForTimeout(250);
  }
  if (!inside) throw new Error("the page's frame is not there");
  await inside.locator("#draw").waitFor({ timeout: 30_000 });
  await inside.locator("#draw").click();
  await inside.locator("#draw").click();
  await page.waitForTimeout(400);
  console.log(`the page in the viewer says: "${await inside.locator("#said").textContent()}"; frame sandbox="${await panel.locator("iframe").first().getAttribute("sandbox")}"`);
  await snap("2-the-page-previewed", panel);

  // 3. ⤢: the page in a tab of its own
  await panel.locator('[data-part="expand-document"]').click();
  await webviewWith(page, '#root[data-mode="page"]', { timeout: 60_000 });
  await snap("6-the-page-expanded-in-its-tab", page);
  await page.locator(".tab", { hasText: "Tasks" }).first().click().catch(() => {});

  // 4. a document of 200 lines on a leaf with touches: it scrolls inside the viewer and TOUCHES is in reach
  await frame.locator('[data-part="search"]').fill("save_like");
  await frame.locator('[role="row"][data-task]', { hasText: "save_like" }).first().waitFor({ timeout: 30_000 });
  await frame.locator('[role="row"][data-task]', { hasText: "save_like" }).first().click();
  await panel.locator('[data-block="documents"]').waitFor({ timeout: 30_000 });
  await panel.locator('[data-part="document-picker"]').click();
  await panel.locator('[data-part="document-option"][data-file="long.md"]').click();
  await panel.locator('[data-part="document-text"][data-file="long.md"]').waitFor({ timeout: 30_000 });
  const measure = await panel.evaluate((el) => {
    const v = el.querySelector('[data-part="document-text"]');
    const scroller = el.querySelector('[data-part="brief"] > div');
    const touches = el.querySelector('[data-block="touches"]');
    return {
      body: Math.round(v.getBoundingClientRect().height),
      scrolls: v.scrollHeight > v.clientHeight,
      scrollHeight: v.scrollHeight,
      visible: scroller.clientHeight,
      touchesTop: touches ? Math.round(touches.getBoundingClientRect().top - scroller.getBoundingClientRect().top) : null,
      touchesInPanel: !!touches,
    };
  });
  console.log(`200 lines: ${JSON.stringify(measure)}`);
  await snap("3-two-hundred-lines-scrolling-inside", panel);
  await panel.locator('[data-part="document-text"]').evaluate((el) => (el.scrollTop = 600));
  await panel.locator('[data-block="touches"]').scrollIntoViewIfNeeded();
  console.log(`TOUCHES reached by scrolling outside the viewer: ${await panel.locator('[data-block="touches"]').isVisible()}`);
  await snap("3b-touches-in-reach", panel);

  // 5. a document from above: no handle, *Go to*
  await panel.locator('[data-part="document-picker"]').click();
  const above = panel.locator('[data-part="document-option"]:not([data-from=""])').first();
  console.log(`handle on a document from above: ${await above.locator('[data-part="document-handle"].cursor-grab').count()} (0: none)`);
  await above.click();
  await page.waitForTimeout(600);
  console.log(`from above: Always ${await panel.locator('[data-part="document-always-toggle"]').count()}, delete ${await panel.locator('[data-part="delete-document"]').count()}, Go to ${await panel.locator('[data-part="document-from"]').count()}`);
  await snap("4-a-document-from-above", panel);

  // 6. the panel widened, the List beside it
  const bar = frame.locator('[data-part="panel-resize"]');
  const box = await bar.boundingBox();
  const narrowAt = (await panel.boundingBox()).width;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x - 700, box.y + box.height / 2, { steps: 12 });
  await page.mouse.up();
  await page.waitForTimeout(1200);
  const widest = (await panel.boundingBox()).width;
  const names = await frame.locator('[data-part="list"] [data-part="line"]').evaluateAll((els) => els.slice(0, 6).map((e) => e.textContent));
  console.log(`panel width: ${Math.round(narrowAt)} → ${Math.round(widest)}; List beside it shows: ${names.join(" | ")}`);
  await snap("5-the-panel-widened", page);
} finally {
  await app.close();
}
