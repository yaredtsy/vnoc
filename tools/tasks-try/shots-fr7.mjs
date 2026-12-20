#!/usr/bin/env node
// The pictures of FR7 (docs/29-tasks/build/06, *FR7, written out*): documents with any names, and the List's names that keep 12 characters, on `pnpm tasks:try`'s Miniblog, in the development build, driven with
// tools/media's harness.
//
//   pnpm tasks:try && node tools/tasks-try/shots-fr7.mjs
//
// It writes `../vnoc-tasks-try/shots/fr7-*.png`: the List with the task panel open (and the width of each name it measured, in the words it prints) · the panel's Documents block of *Store likes* (its own
// `plan.md`, `notes.md` and `spec.md`, and the `rules.md` of the two tasks above it, each with its source) · the same block of a leaf (only what comes from above) · the **+ document** input. Needs `pnpm build`
// (the webview too), the debug core, the release Python driver and `tools/media`'s `npm ci`.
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

const { app, page } = await launch({ workspace, dev: true, settings: { "vnoc.drivers": [p.driver], "workbench.sideBar.location": "left" } });
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1500, 1100));
const snap = async (name, target = page) => {
  await page.waitForTimeout(900);
  await target.screenshot({ path: join(shots, `fr7-${name}.png`) });
  console.log(`fr7-${name}.png`);
};
try {
  await page.waitForTimeout(4000);
  await runCommand(page, "V-NOC: Open Tasks");
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  await frame.locator('[data-part="overview"]').waitFor({ timeout: 60_000 });
  await frame.locator('[data-view="list"]').click();
  await frame.locator('[role="row"][data-task]').first().waitFor({ timeout: 60_000 });
  // every level unfolded, then the panel of Store likes opened beside the List
  for (let level = 0; level < 3; level++) {
    for (const chevron of await frame.locator('[data-part="chevron"]:not(:has(.rotate-90))').all()) await chevron.click().catch(() => {});
    await page.waitForTimeout(300);
  }
  await frame.locator('[role="row"][data-task]', { hasText: "Store likes" }).first().click();
  const panel = frame.locator('[data-part="task-panel"]');
  await panel.locator('[data-block="documents"]').waitFor({ timeout: 30_000 });
  await page.waitForTimeout(900);
  // 1. the List with its panel open: what each name keeps (its width in px, and what 12 characters are in the row's font)
  const widths = await frame.locator('[role="row"][data-task] [data-part="line"]').evaluateAll((els) =>
    els.map((el) => {
      const probe = document.createElement("span");
      probe.style.cssText = "position:absolute;visibility:hidden;white-space:pre;font:inherit";
      probe.textContent = "0".repeat(12);
      el.parentElement.appendChild(probe);
      const twelve = probe.getBoundingClientRect().width;
      probe.remove();
      return { text: el.textContent.trim(), width: Math.round(el.getBoundingClientRect().width), twelve: Math.round(twelve), cut: el.scrollWidth > el.clientWidth + 1 };
    }),
  );
  const shortest = widths.reduce((a, b) => (b.width < a.width ? b : a));
  console.log(`names measured: ${widths.length}; the narrowest is "${shortest.text}" at ${shortest.width}px (12 characters are ${shortest.twelve}px)`);
  console.log(`names narrower than 12 characters: ${widths.filter((w) => w.width + 1 < w.twelve).map((w) => `"${w.text}" ${w.width}px`).join(", ") || "none"}`);
  await snap("1-list-with-panel");
  // 2. the panel's Documents block of Store likes: its own files, then the ones above it that are marked always, each with its source
  await snap("2-documents-own-and-above", panel.locator('[data-block="documents"]'));
  // 3. a leaf under it: only what comes from above
  await frame.locator('[role="row"][data-task]', { hasText: "save_like" }).first().click();
  await panel.locator('[data-block="documents"]').waitFor({ timeout: 30_000 });
  await snap("3-documents-of-a-leaf", panel.locator('[data-block="documents"]'));
  // 4. + document: the input box that asks the name
  await frame.locator('[role="row"][data-task]', { hasText: "Store likes" }).first().click();
  await panel.locator('[data-part="add-document"]').click();
  await page.waitForTimeout(900);
  await snap("4-add-document-input");
  await page.keyboard.press("Escape");
} finally {
  await app.close();
}
