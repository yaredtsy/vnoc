#!/usr/bin/env node
// The pictures of TK38b (docs/29-tasks/build/05): the task panel as blocks (layout A of docs/29-tasks/screens/mockups/panel-layouts.html), on `pnpm tasks:try --big`'s Miniblog, in the development build, driven with
// tools/media's helpers (Playwright on a real VS Code).
//
//   pnpm tasks:try --big && node tools/tasks-try/shots-blocks.mjs
//
// It writes `../vnoc-tasks-try/shots/tk38b-*.png`: the panel of 1.1.2 save_like in the dock and on the page, of 1.1 Store likes and of 3 Rename Post.body to text on the page, the rules' editor tab, and the page's head at
// the top and focused. Needs `pnpm build` (the webview too), the debug core, the release Python driver, and `tools/media`'s `npm ci`.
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
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1500, 1400));
const name = (n) => join(shots, `tk38b-${n}.png`);
/** The panel as it stands, and again with what scrolls in it scrolled to the end: a panel is taller than the window. */
const both = async (panel, n) => {
  await panel.evaluate((el) => el.querySelectorAll("*").forEach((x) => { if (x.scrollTop !== undefined) x.scrollTop = 0; }));
  await panel.screenshot({ path: name(n) });
  const moved = await panel.evaluate((el) => {
    let any = false;
    el.querySelectorAll("*").forEach((x) => {
      if (x.scrollHeight > x.clientHeight + 2 && ["auto", "scroll"].includes(getComputedStyle(x).overflowY)) { x.scrollTop = x.scrollHeight; any = true; }
    });
    return any;
  });
  if (moved) {
    await panel.page().waitForTimeout(300);
    await panel.screenshot({ path: name(`${n}-bottom`) });
  }
};
try {
  await page.waitForTimeout(4000);
  await runCommand(page, "V-NOC: Open Tasks");
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  await frame.locator("[data-task]").first().waitFor({ timeout: 60_000 });
  await page.waitForTimeout(600);
  await frame.locator('[data-part="nav"]').screenshot({ path: name("head-top") });
  // focus on likes, everything under it open
  const likes = frame.locator('[data-task][data-kind="unit"]', { hasText: "Add likes" }).first();
  await likes.hover();
  await likes.locator('[data-part="zoom"]').click();
  await frame.locator("[data-crumb]").nth(1).waitFor();
  for (const row of await frame.locator('[data-part="chevron"]').all()) await row.click().catch(() => {});
  await page.waitForTimeout(500);
  await frame.locator('[data-part="nav"]').screenshot({ path: name("head-focused") });
  // 1.1.2 save_like on the page
  await frame.locator("[data-task]", { hasText: "save_like" }).first().click();
  const panel = frame.locator('[data-part="task-panel"]');
  await panel.locator('[data-block="touches"]').waitFor();
  await page.waitForTimeout(700);
  await both(panel, "page-save_like");
  // 1.1 Store likes
  await frame.locator("[data-task]", { hasText: "Store likes" }).first().click();
  await page.waitForTimeout(900);
  await both(panel, "page-store_likes");
  // 3 Rename Post.body to text: at the top
  await frame.locator('[data-crumb="all"]').click();
  await frame.locator("[data-task]", { hasText: "Rename Post.body to text" }).first().click();
  await page.waitForTimeout(900);
  await both(panel, "page-rename");
  // a document's editor tab: the ✎ of a file of 1.1 Store likes, in its Documents block
  await frame.locator('[data-crumb="all"]').click().catch(() => {});
  await likes.hover();
  await likes.locator('[data-part="zoom"]').click();
  await frame.locator("[data-task]", { hasText: "Store likes" }).first().click();
  await panel.locator('[data-block="documents"]').waitFor();
  await panel.locator('[data-part="edit-document"]').first().click();
  await page.waitForTimeout(1500);
  await page.screenshot({ path: name("document-tab") });
  // the dock: the canvas under the page's selected task
  await runCommand(page, "V-NOC: Open Canvas");
  const dock = await (async () => {
    for (let i = 0; i < 60; i++) {
      const frames = (await framesWith(page, '[data-part="task-panel"]')).filter((f) => f !== frame);
      if (frames.length) return frames[0];
      await page.waitForTimeout(500);
    }
    throw new Error("no dock panel");
  })();
  const dockPanel = dock.locator('[data-part="task-panel"]');
  await dockPanel.locator('[data-block="touches"]').waitFor({ timeout: 30_000 }).catch(() => {});
  await page.waitForTimeout(1000);
  console.log("dock panel head:", await dockPanel.locator('[data-part="line"]').first().innerText());
  await both(dockPanel, "dock-save_like");
  await page.screenshot({ path: name("dock-window") });
  // a click on the rule's source in the dock selects that task
  const source = dockPanel.locator('[data-part="rule-source"]', { hasText: "Add likes" }).first();
  await source.click();
  await page.waitForTimeout(1500);
  console.log("after the click on the rule's source, the dock's head:", await dockPanel.locator('[data-part="line"]').first().innerText());
} finally {
  await app.close();
}
