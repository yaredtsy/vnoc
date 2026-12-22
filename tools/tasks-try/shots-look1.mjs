#!/usr/bin/env node
// The pictures of LOOK1 (docs/29-tasks/build/06, *LOOK1, written out*): a leaf's WRITE and READS, planned nodes off by default with a switch that shows its state, and one selection shown in the TASKS tree. On
// `pnpm tasks:try --big`'s Miniblog, in the development build, driven with tools/media's harness.
//
//   pnpm tasks:try --big && VNOC_TRY_COPY=<a copy of it> node tools/tasks-try/shots-look1.mjs
//
// It writes `../vnoc-tasks-try/shots/look1-*.png` and changes nothing in the store. The draft's picture needs a draft named *Like a comment* under *Add likes* (a plan file of one task with `about`), so the window is
// opened on a copy. Needs `pnpm build` (the webview too), the debug core, the release Python driver and `tools/media`'s `npm ci`.
import { mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { launch, runCommand, webviewWith } from "../media/lib/vscode.mjs";
import { programs } from "./run.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const out = resolve(root, "..", "vnoc-tasks-try");
const shots = join(out, "shots");
const workspace = process.env.VNOC_TRY_COPY ? resolve(process.env.VNOC_TRY_COPY) : join(out, "miniblog");
mkdirSync(shots, { recursive: true });
const p = programs();

const COUNT = "blog/store/likes.py::count_likes";
const STRUCTURE = '[role=tree][aria-label="Structure"]';
const TASKS = '[data-section="tasks"]';

const { app, page } = await launch({ workspace, dev: true, settings: { "vnoc.drivers": [p.driver], "workbench.sideBar.location": "left" } });
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1600, 1000));
const snap = async (name, target = page) => {
  await page.waitForTimeout(900);
  await target.screenshot({ path: join(shots, `look1-${name}.png`) });
  console.log(`look1-${name}.png`);
};
const sidebarFrame = () => webviewWith(page, TASKS, { timeout: 60_000 });
const canvasFrame = () => webviewWith(page, ".react-flow__viewport", { timeout: 60_000 });
const text = async (locator) => (await locator.allTextContents()).map((t) => t.replace(/\s+/g, " ").trim());

/** The button of the Structure view's title, in the window itself: its label says which it is. */
const titleButton = () => page.locator('.sidebar a.action-label[aria-label^="Planned nodes:"]').first();
/** What the switch and the drawings say now, read from the pages. */
const state = async (what) => {
  const side = await sidebarFrame();
  const cv = await canvasFrame();
  const bar = cv.locator('[data-part="planned-toggle"]');
  console.log(
    `${what}: the title's button "${await titleButton().getAttribute("aria-label")}" · the canvas's "${await bar.getAttribute("aria-label")}" pressed=${await bar.getAttribute("aria-pressed")} · ghost rows ${await side.locator(`${STRUCTURE} [data-planned]`).count()} · ghost cards ${await cv.locator(".node-card.ghost").count()} · "+N planned" ${(await text(side.locator(STRUCTURE))).join(" ").match(/\+\d+ planned/g)?.length ?? 0}`,
  );
};
/** The `⋯` menu of the Structure view, pictured, and its Planned Nodes item read. */
const menu = async (name) => {
  await page.locator(".sidebar .composite.title").first().hover();
  await page.locator('.sidebar a.action-label[aria-label^="Views and More Actions"], .sidebar a.action-label[aria-label^="More Actions"]').first().click();
  const view = page.locator(".context-view .monaco-menu").first();
  await view.waitFor({ timeout: 15_000 });
  console.log(`the ⋯ menu: [${(await text(view.locator(".action-label"))).filter((t) => t.includes("Planned")).join(", ")}]`);
  await snap(name);
  await page.keyboard.press("Escape");
  await page.waitForTimeout(400);
};
const fit = async () => {
  await runCommand(page, "V-NOC: Open Canvas");
  const cv = await canvasFrame();
  await cv.locator(".react-flow__pane").click({ position: { x: 8, y: 8 } });
  await page.keyboard.press("f");
  await page.waitForTimeout(900);
};
/** A row of the TASKS tree, by the start of its words. */
const task = (side, words) => side.locator(`${TASKS} [role="treeitem"][data-task]`, { hasText: words }).first();
const unfoldTask = async (side, words) => {
  const r = task(side, words);
  await r.waitFor({ timeout: 30_000 });
  if ((await r.getAttribute("aria-expanded")) === "false") await r.locator("button").first().click();
  await page.waitForTimeout(300);
};
const foldTask = async (side, words) => {
  const r = task(side, words);
  if ((await r.count()) && (await r.getAttribute("aria-expanded")) === "true") await r.locator("button").first().click();
  await page.waitForTimeout(300);
};
const unfoldRow = async (side, id) => {
  const r = side.locator(`${STRUCTURE} [data-row="${id}"]`).first();
  await r.waitFor({ timeout: 30_000 });
  if ((await r.getAttribute("aria-expanded")) === "false") await r.locator("button").first().click();
  await page.waitForTimeout(400);
};
const openCard = async (id) => {
  await fit(); // a card off the screen is not drawn
  const cv = await canvasFrame();
  const card = cv.locator(`.react-flow__node[data-id="${id}"] .node-card`).first();
  await card.waitFor({ timeout: 30_000 });
  if ((await card.getAttribute("aria-label"))?.includes("collapsed")) {
    await card.locator('button[aria-expanded="false"]').first().click();
  }
  await page.waitForTimeout(600);
};
const clickCard = async (id) => {
  await fit();
  const cv = await canvasFrame();
  await cv.locator(`.react-flow__node[data-id="${id}"] .node-meta, .react-flow__node[data-id="${id}"] .node-card`).first().click();
  await page.waitForTimeout(2500);
};
/** The TASKS tree as it shows now: the focus bar, the selected row and whether it is inside the list, and which of its parents are unfolded. */
const tree = async (what) => {
  const side = await sidebarFrame();
  const read = await side.locator(TASKS).evaluate((el) => {
    const list = el.querySelector('[role="tree"], [role="listbox"]')?.getBoundingClientRect();
    const selected = el.querySelector('[role="treeitem"][aria-selected="true"]');
    const r = selected?.getBoundingClientRect();
    return {
      bar: Array.from(el.querySelectorAll('[data-part="focus-bar"] [data-crumb]')).map((c) => c.textContent.trim()),
      selected: selected?.textContent.replace(/\s+/g, " ").trim() ?? null,
      inView: r && list ? r.top >= list.top - 1 && r.bottom <= list.bottom + 1 : null,
      unfolded: Array.from(el.querySelectorAll('[role="treeitem"][aria-expanded="true"] [data-part="line"]')).map((c) => c.textContent.trim()),
    };
  });
  console.log(`${what}: bar [${read.bar.join(" › ")}] · selected "${read.selected}" in view=${read.inView} · unfolded [${read.unfolded.join(", ")}]`);
};
const panelText = async (what) => {
  const cv = await canvasFrame();
  const panel = cv.locator('[data-part="task-panel"]');
  const blocks = await panel.locator("[data-block]").evaluateAll((els) => els.map((el) => el.querySelector("[data-part=block-name]")?.textContent.trim()));
  const touched = await text(panel.locator('[data-block="write"] [data-part="touch"], [data-block="reads"] [data-part="touch"], [data-block="about"] [data-part="touch"]'));
  console.log(`${what}: blocks [${blocks.join(", ")}] · ${touched.join(" | ")}`);
  return panel;
};

try {
  await page.waitForTimeout(4000);
  await runCommand(page, "V-NOC: Focus on Structure View");
  let side = await sidebarFrame();
  await side.locator(`${TASKS} [role="treeitem"][data-task]`).first().waitFor({ timeout: 60_000 });
  // the TASKS section taller: its splitter dragged up
  const header = await side.locator(`${TASKS} [data-part="header"]`).boundingBox();
  await page.mouse.move(header.x + header.width / 2, header.y - 3);
  await page.mouse.down();
  await page.mouse.move(header.x + header.width / 2, header.y - 320, { steps: 10 });
  await page.mouse.up();

  // 1. a new workspace: no ghost in the tree or on the canvas, the button off
  await unfoldRow(side, "blog");
  await unfoldRow(side, "blog/store");
  await runCommand(page, "V-NOC: Open Canvas");
  await (await canvasFrame()).locator(".node-card").first().waitFor({ timeout: 60_000 });
  await openCard("blog");
  await openCard("blog/store");
  await fit();
  await state("a new workspace");
  await snap("1-new-workspace-nothing-planned");
  await menu("1b-the-menu-while-off");

  // 2. the button of the title: the ghosts, the button and the menu's item checked
  await titleButton().click();
  side = await sidebarFrame();
  await side.locator(`${STRUCTURE} [data-planned]`).first().waitFor({ timeout: 60_000 });
  await unfoldRow(side, "blog/store/likes.py");
  await openCard("blog/store/likes.py");
  await fit();
  await state("after the button");
  await snap("2-planned-shown-after-the-button");
  await menu("2b-the-menu-while-on");

  // 3. the panel of like_post: WRITE with its new-file line, READS with save_like
  side = await sidebarFrame();
  await unfoldTask(side, "Add likes");
  await unfoldTask(side, "Show them");
  await task(side, "like_post").click();
  await (await canvasFrame()).locator('[data-part="task-panel"] [data-block="write"]').waitFor({ timeout: 30_000 });
  await snap("3-panel-of-like_post", await panelText("the panel of like_post"));

  // 4. the panel of a draft: no WRITE
  await task(side, "Like a comment").click();
  await (await canvasFrame()).locator('[data-part="task-panel"] [data-block="about"]').waitFor({ timeout: 30_000 });
  await snap("4-panel-of-a-draft", await panelText("the panel of the draft"));

  // 5. planned nodes off, by the canvas's button: the panel of like_post says which of its touches are not shown
  await task(side, "like_post").click();
  let cv = await canvasFrame();
  await cv.locator('[data-part="planned-toggle"]').click();
  await cv.locator('[data-part="task-panel"] [data-part="not-shown"]').first().waitFor({ timeout: 30_000 });
  await page.waitForTimeout(1200);
  await state("off again, by the canvas's button");
  await snap("5-panel-not-shown", await panelText("the panel with planned nodes off"));
  console.log(`the words: [${(await text(cv.locator('[data-part="task-panel"] [data-part="not-shown"]'))).join(" | ")}]`);
  // and its own switch turns them on again
  await cv.locator('[data-part="task-panel"] [data-part="show-planned"]').first().click();
  // VS Code draws a title's buttons again a moment after the context key moves: how long, measured
  const since = Date.now();
  while ((await titleButton().getAttribute("aria-label")) !== "Planned nodes: shown" && Date.now() - since < 10_000) await page.waitForTimeout(20);
  console.log(`the title's button said "${await titleButton().getAttribute("aria-label")}" ${Date.now() - since} ms after the panel's Show`);
  side = await sidebarFrame();
  await side.locator(`${STRUCTURE} [data-planned]`).first().waitFor({ timeout: 60_000 });
  await state("on again, by the panel's Show");
  // 6. the ghost of count_likes clicked on the canvas, at the top
  await unfoldRow(side, "blog/store/likes.py");
  await openCard("blog/store/likes.py");
  await foldTask(side, "Show them");
  await foldTask(side, "Add likes");
  await clickCard(COUNT);
  await tree("the ghost of count_likes clicked, at the top");
  await snap("6-ghost-clicked-selected-in-the-tree");

  // 7. focused on Follow users: the click clears the focus
  side = await sidebarFrame();
  await foldTask(side, "Store likes");
  await foldTask(side, "Add likes");
  const follows = task(side, "Follow users");
  await follows.hover();
  await follows.locator('[data-part="focus"]').click();
  await side.locator('[data-part="focus-bar"]').waitFor({ timeout: 30_000 });
  await page.waitForTimeout(600);
  await tree("focused on Follow users");
  await snap("7-focused-on-follow-users");
  await clickCard(COUNT);
  await tree("the ghost clicked again");
  await snap("7b-the-focus-cleared");

  // 8. a reload of the window: what is kept
  side = await sidebarFrame();
  const likes = task(side, "Add likes");
  await likes.hover();
  await likes.locator('[data-part="focus"]').click();
  await side.locator('[data-part="focus-bar"]').waitFor({ timeout: 30_000 });
  await state("before the reload");
  await tree("before the reload");
  await runCommand(page, "Developer: Reload Window");
  await page.waitForTimeout(8000);
  side = await webviewWith(page, '[data-part="focus-bar"]', { timeout: 90_000 });
  await side.locator(`${STRUCTURE} [data-planned]`).first().waitFor({ timeout: 90_000 });
  await (await canvasFrame()).locator('[data-part="planned-toggle"][aria-pressed="true"]').waitFor({ timeout: 90_000 });
  await page.waitForTimeout(3000);
  await state("after a reload of the window");
  await tree("after a reload of the window");
  await snap("8-after-a-reload");
} finally {
  await app.close();
}
