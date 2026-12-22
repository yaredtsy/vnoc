#!/usr/bin/env node
// The pictures of FR9 (docs/29-tasks/build/06, *FR9, written out*): a page for people on a task, on `pnpm tasks:try --big`'s Miniblog, in the development build, driven with tools/media's harness.
//
//   pnpm tasks:try --big && node tools/tasks-try/shots-fr9.mjs
//
// It writes `../vnoc-tasks-try/shots/fr9-*.png`: the panel's Documents of *Add likes* (the viewer on `likes-flow.html`, the page live in it) · the page open in its tab after its button was clicked (its script ran: the step it drew is
// said under the button, and the script of the page is the only thing that can write it) · its source, opened by ✎. The page runs in the docs' sandboxed frame (`<iframe sandbox="allow-scripts">`); what it says
// is read through the frame. Needs `pnpm build` (the webview too), the debug core, the release Python driver and `tools/media`'s `npm ci`.
import { mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { launch, runCommand, webviewWith } from "../media/lib/vscode.mjs";
import { programs } from "./run.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const out = resolve(root, "..", "vnoc-tasks-try");
const shots = join(out, "shots");
// the window is opened on a copy when `VNOC_TRY_COPY` names one (so that what `tasks:try` made is left as it made it)
const workspace = process.env.VNOC_TRY_COPY ? resolve(process.env.VNOC_TRY_COPY) : join(out, "miniblog");
mkdirSync(shots, { recursive: true });
const p = programs();

const { app, page } = await launch({ workspace, dev: true, settings: { "vnoc.drivers": [p.driver], "workbench.sideBar.location": "left" } });
await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1500, 1000));
const snap = async (name, target = page, options = {}) => {
  await page.waitForTimeout(900);
  await target.screenshot({ path: join(shots, `fr9-${name}.png`), ...options });
  console.log(`fr9-${name}.png`);
};
try {
  await page.waitForTimeout(4000);
  // 1. the panel's Documents of Add likes: the page is a row with Open, and none of its words
  await runCommand(page, "V-NOC: Open Tasks");
  const frame = await webviewWith(page, '[data-part="tasks-page"]');
  await frame.locator('[data-part="overview"]').waitFor({ timeout: 60_000 });
  await frame.locator('[data-view="list"]').click();
  await frame.locator('[role="row"][data-task]').first().waitFor({ timeout: 60_000 });
  await frame.locator('[role="row"][data-task]', { hasText: "Add likes" }).first().click();
  const panel = frame.locator('[data-part="task-panel"]');
  await panel.locator('[data-block="documents"]').waitFor({ timeout: 30_000 });
  await page.waitForTimeout(900);
  /** Chooses the page in the viewer's dropdown: its actions (⤢, ✎) are of the document that is shown. */
  const pickPage = async () => {
    await panel.locator('[data-part="document-picker"]').click();
    await panel.locator('[data-part="document-option"][data-file="likes-flow.html"]').click();
    await panel.locator('[data-part="document-viewer"][data-file="likes-flow.html"]').waitFor({ timeout: 30_000 });
  };
  await pickPage();
  console.log(`the viewer's head: ${(await panel.locator('[data-part="document-head"]').textContent())?.replace(/\s+/g, " ").trim()}`);
  console.log(`its words drawn in the panel: ${await panel.locator('[data-part="document-text"]').count()} (none: a page is never drawn as words)`);
  await snap("1-documents-of-add-likes", panel.locator('[data-block="documents"]'));
  // 2. ⤢: the page in a tab of its own, in the sandboxed viewer; its button is clicked, and its script writes the step it drew
  await panel.locator('[data-part="expand-document"]').click();
  const tab = await webviewWith(page, '#root[data-mode="page"]', { timeout: 60_000 });
  let inside;
  for (let i = 0; i < 60 && !inside; i++) {
    inside = tab.childFrames().find((f) => f.url() === "about:srcdoc");
    if (!inside) await page.waitForTimeout(250);
  }
  if (!inside) throw new Error("the page's frame is not there");
  await inside.locator("#draw").waitFor({ timeout: 30_000 });
  console.log(`the frame: sandbox="${await tab.locator("iframe").first().getAttribute("sandbox")}"`);
  console.log(`before the click: "${(await inside.locator("#said").textContent()) ?? ""}"`);
  await inside.locator("#draw").click();
  await inside.locator("#draw").click();
  await page.waitForTimeout(400);
  console.log(`after two clicks: "${await inside.locator("#said").textContent()}" · steps drawn: ${await inside.locator("#path li.on").count()}`);
  await snap("2-the-page-open-after-its-button");
  // 3. ✎: its source, opened as text in the editor
  await page.locator(".tab", { hasText: "Tasks" }).first().click().catch(() => {});
  await frame.locator('[role="row"][data-task]', { hasText: "Add likes" }).first().click();
  await panel.locator('[data-part="document-viewer"]').waitFor({ timeout: 30_000 });
  await pickPage();
  await panel.locator('[data-part="edit-document"]').click();
  await page.locator(".monaco-editor").first().waitFor({ timeout: 30_000 });
  await page.waitForTimeout(1500);
  console.log(`the editor tab: ${(await page.locator(".tab.active").first().textContent())?.trim()}`);
  await snap("3-its-source");
} finally {
  await app.close();
}
