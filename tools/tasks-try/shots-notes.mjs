#!/usr/bin/env node
// The pictures of TK34c, TK38c and TK33f (docs/29-tasks/build/05, increment 8's by-hand notes): on `pnpm tasks:try --big`'s Miniblog, in the development build, driven with tools/media's helpers (Playwright on a real VS Code).
//
//   pnpm tasks:try --big && node tools/tasks-try/shots-notes.mjs
//
// It writes `../vnoc-tasks-try/shots/notes-*.png`: the Order at the top with one leaf of a busy part selected · the Order focused on likes with 1.1.2 save_like selected · TASKS at about 460 px with `2 Follow users`
// hovered · the Overview at the top with the Stuck card open · the Overview focused on likes with Next up open.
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
const size = (w, h) => app.evaluate(({ BrowserWindow }, [w, h]) => BrowserWindow.getAllWindows()[0].setContentSize(w, h), [w, h]);
await size(1500, 1000);
const snap = async (name, clip) => {
  await page.waitForTimeout(1200);
  await page.screenshot({ path: join(shots, `notes-${name}.png`), ...(clip ? { clip } : {}) });
  console.log(`notes-${name}.png`);
};
try {
  await page.waitForTimeout(4000);

  // TASKS at about 460 px, `2 Follow users` hovered: the sidebar's edge is dragged to 460 px, and the row is hovered by the pointer
  await runCommand(page, "V-NOC: Focus on Structure View");
  const sidebar = await webviewWith(page, '[data-section="tasks"]');
  await sidebar.locator("[data-task]").first().waitFor({ timeout: 60_000 });
  const part = await page.locator(".part.sidebar").boundingBox();
  const sash = await page.locator(".monaco-sash.vertical").evaluateAll((els, edge) => els.map((e) => e.getBoundingClientRect()).filter((r) => Math.abs(r.x + r.width / 2 - edge) < 12).map((r) => ({ x: r.x + r.width / 2, y: r.y + r.height / 2 }))[0] ?? null, part.x + part.width);
  if (sash) {
    await page.mouse.move(sash.x, sash.y);
    await page.mouse.down();
    await page.mouse.move(part.x + 460, sash.y, { steps: 10 });
    await page.mouse.up();
  }
  await page.waitForTimeout(1000);
  console.log("sidebar width", Math.round((await page.locator(".part.sidebar").boundingBox()).width));
  await sidebar.locator('[data-task]', { hasText: "Follow users" }).first().hover();
  await page.waitForTimeout(800);
  await sidebar.locator('[data-section="tasks"]').screenshot({ path: join(shots, "notes-3-tasks-460-hover.png") });
  console.log("notes-3-tasks-460-hover.png");
  // the sidebar back to a narrow one, for the page's pictures
  const wide = await page.locator(".part.sidebar").boundingBox();
  await page.mouse.move(wide.x + wide.width, sash?.y ?? 400);
  await page.mouse.down();
  await page.mouse.move(wide.x + 220, sash?.y ?? 400, { steps: 10 });
  await page.mouse.up();
  await page.waitForTimeout(800);

  await runCommand(page, "V-NOC: Open Tasks");
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  await frame.locator('[data-part="overview"]').waitFor({ timeout: 60_000 });
  await frame.locator('[data-part="task-card"]').first().waitFor({ timeout: 60_000 });

  // the Overview at the top, the Stuck card open
  await frame.locator('[data-overview="stuck"] [data-part="box-help"]').click();
  await frame.locator('[data-part="box-help-card"]').waitFor();
  await snap("4-overview-top-stuck-card");
  await page.keyboard.press("Escape");

  // the Order at the top: one leaf of a busy part selected (the third leaf of `4 Search the blog`)
  await frame.locator('[data-view="order"]').click();
  await frame.locator('[data-part="order"] [data-leaf]').first().waitFor({ timeout: 60_000 });
  await frame.locator('[data-leaf]', { hasText: "4.1.1" }).first().locator('[data-part="line"]').click();
  await frame.locator('[data-leaf][data-picked="true"]').first().waitFor({ timeout: 30_000 });
  await snap("1-order-top-leaf-selected");

  // focused on likes: a double click on its lane, then 1.1.2 save_like
  await frame.locator('[data-lane]', { hasText: "Add likes" }).first().locator('[data-part="lane-head"]').dblclick();
  await frame.locator('[data-crumb]').nth(1).waitFor();
  await frame.locator('[data-part="order"] [data-leaf][data-column="3"]').first().waitFor({ timeout: 30_000 });
  await frame.locator('[data-leaf]', { hasText: "1.1.2" }).first().locator('[data-part="line"]').click();
  await frame.locator('[data-leaf][data-picked="true"]').first().waitFor({ timeout: 30_000 });
  await snap("2-order-likes-save_like-selected");

  // the Overview focused on likes, Next up open
  await frame.locator('[data-view="overview"]').click();
  await frame.locator('[data-overview="next-up"] [data-part="box-help"]').click();
  await frame.locator('[data-part="box-help-card"]').waitFor();
  await snap("5-overview-likes-next-up-card");
} finally {
  await app.close();
}
