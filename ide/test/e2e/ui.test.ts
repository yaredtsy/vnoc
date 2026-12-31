import assert from "node:assert/strict";
import { type ChildProcess, execFileSync, spawn } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";

import { type Browser, type Frame, type FrameLocator, type Locator, type Page, chromium } from "playwright-core";

import { NOTE_TEXT, NOTE_TITLE, NOTE_WORD, PAGE_TITLE, PAGE_WORD, SCRIPT_TEXT, TOUR_TITLE, makeProject } from "./fixture.ts";

// The pages in a real browser: `vnoc ui` on a small project, and what a person does with it, one picture for each (in `out/`). It needs what was built:
// `pnpm -r build`, `node ide/scripts/programs.mjs`, and Chrome. It waits for things, never for a time.

// what runs in the page, declared here: the DOM's types would otherwise be there for the server's code too
declare const document: { querySelectorAll(selector: string): Iterable<{ style: { transform: string } }> };
declare const requestAnimationFrame: (run: () => void) => void;
declare const getComputedStyle: (element: unknown) => { color: string };

const ide = fileURLToPath(new URL("../..", import.meta.url));
const out = path.join(ide, "test", "e2e", "out");
const programs = path.resolve(process.env.VNOC_PROGRAMS ?? path.join(ide, ".programs"));

const USES = "bend/main.bend::uses_lib";
const CALLS = 'call:["bend/main.bend::uses_lib",';

let tmp: string;
let server: ChildProcess;
let browser: Browser;
let page: Page;
let started = 0;
let url = "";
let log = "";
/** every error the browser's console had */
const errors: string[] = [];

before(async () => {
  fs.rmSync(out, { recursive: true, force: true });
  fs.mkdirSync(out, { recursive: true });
  tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-e2e-")));
  const project = path.join(tmp, "project");
  makeProject(project, programs);
  // Chrome first: the time from the command to the canvas is not to hold the browser's own start
  browser = await chromium.launch({ channel: "chrome", headless: true });
  const context = await browser.newContext({ viewport: { width: 1500, height: 900 }, reducedMotion: "reduce" });
  page = await context.newPage();
  page.on("console", (message) => void (message.type() === "error" && errors.push(`${message.text()} (${message.location().url})`)));
  page.on("pageerror", (error) => errors.push(error.stack ?? error.message));

  started = Date.now();
  // a group of its own, so that Ctrl+C can be sent to it as a terminal sends it
  server = spawn(process.execPath, [path.join(ide, "dist", "vnoc.js"), "ui", project, "--no-open"], { env: { ...process.env, VNOC_PROGRAMS: programs }, detached: process.platform !== "win32", stdio: ["ignore", "pipe", "pipe"] });
  server.stderr!.on("data", (chunk) => (log += chunk));
  url = await new Promise<string>((resolve, reject) => {
    let text = "";
    server.stdout!.on("data", (chunk) => {
      text += chunk;
      const address = /http:\/\/\S+/.exec(text);
      if (address) resolve(address[0]);
    });
    server.once("exit", (code) => reject(new Error(`vnoc ui ended with code ${code}: ${log}`)));
  });
});

after(async () => {
  await browser?.close();
  if (server && server.exitCode === null && server.signalCode === null) server.kill("SIGKILL");
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true, maxRetries: 5 });
});

const sidebar = () => page.frameLocator("iframe.sidebar");
const canvas = () => page.frameLocator("iframe.canvas");
const docs = () => page.frameLocator("iframe.docs");
const card = (id: string) => canvas().locator(`.react-flow__node[data-id="${id}"]`);
const calls = () => canvas().locator(`.react-flow__node[data-id^='${CALLS}']`);
const stage = () => canvas().locator("[data-stage]");

async function until(what: string, check: () => Promise<boolean>): Promise<void> {
  for (const end = Date.now() + 30_000; !(await check()); await new Promise((resolve) => setTimeout(resolve, 20))) {
    assert.ok(Date.now() < end, `timed out waiting for ${what}`);
  }
}

/** The canvas has stopped moving: the same place for a run of drawn frames. */
async function still(): Promise<void> {
  const frame: Frame = (await (await page.locator("iframe.canvas").elementHandle())!.contentFrame())!;
  await frame.evaluate(
    () =>
      new Promise<void>((resolve) => {
        let last = "";
        let same = 0;
        const look = () => {
          const now = [...document.querySelectorAll(".react-flow__viewport, .react-flow__node")].map((e) => e.style.transform).join();
          same = now === last ? same + 1 : 0;
          last = now;
          if (same >= 20) resolve();
          else requestAnimationFrame(look);
        };
        look();
      }),
  );
}

async function picture(name: string): Promise<void> {
  await still();
  await page.screenshot({ path: path.join(out, `${name}.png`) });
  assert.deepEqual(errors, [], "no error in the browser's console");
}

/** Types into the sidebar's box and waits for a row. */
async function search(query: string, row: string): Promise<Locator> {
  const box = sidebar().getByRole("combobox", { name: "Search nodes" });
  await box.fill(query);
  const found = sidebar().getByRole("option").filter({ hasText: row });
  await found.first().waitFor();
  return found.first();
}

const read = async (frame: FrameLocator | Locator, text: string) => frame.getByText(text).waitFor();

test("the tree and the canvas are drawn", async (t) => {
  await page.goto(url);
  await card("nested.py").waitFor();
  t.diagnostic(`from the command to the drawn canvas: ${Date.now() - started} ms`);
  await sidebar().getByRole("treeitem", { name: /file nested\.py/ }).waitFor();
  await picture("01-tree-and-canvas");
});

test("a search, and Enter shows its node", async () => {
  await search("uses_lib", "uses_lib");
  await picture("02-search");
  await sidebar().getByRole("combobox", { name: "Search nodes" }).press("Enter");
  await card(USES).locator('[aria-selected="true"]').waitFor();
  await picture("03-the-node");
});

test("a function's calls open", async () => {
  await card(USES).getByRole("button", { name: "Expand uses_lib" }).click();
  await until("two call cards", async () => (await calls().count()) === 2);
  await picture("04-calls");
});

test("a card shows its code in colour", async () => {
  await card(USES).getByRole("button", { name: "Code in Card" }).click();
  await card(USES).locator(".view-line").filter({ hasText: "helper" }).waitFor();
  const colours = () => card(USES).locator(".view-line span span").evaluateAll((spans) => new Set(spans.map((s) => getComputedStyle(s).color)).size);
  await until("colours in the code", async () => (await colours()) >= 3);
  await picture("05-code");
});

test("a note is read", async () => {
  await (await search(NOTE_WORD, NOTE_TITLE)).click();
  await read(docs(), NOTE_TEXT);
  await picture("06-note");
});

test("the HTML doc is read, and its script ran", async () => {
  await docs().getByRole("combobox", { name: "Doc" }).click();
  await docs().getByRole("option", { name: PAGE_TITLE }).click();
  const inside = docs().frameLocator('iframe[title^="Page"]');
  await read(inside, PAGE_WORD);
  await read(inside, SCRIPT_TEXT);
  await picture("07-html-doc");
});

test("the tour is played from its cover to its end", async () => {
  const section = sidebar().locator('[data-section="tours"]');
  await section.locator("button[aria-expanded]").first().click();
  await section.locator("[data-tour]").filter({ hasText: TOUR_TITLE }).click();
  await canvas().locator('[data-stage="cover"]').waitFor();
  await picture("08-tour-cover");
  await stage().getByRole("button", { name: /Start/ }).click();
  await read(stage(), "It takes a number and hands it on.");
  await picture("09-tour-first-stop");
  await stage().getByRole("button", { name: /Next/ }).click();
  await read(stage(), "The helper keeps the number as it is.");
  await stage().getByRole("button", { name: /Next/ }).click();
  await read(stage(), "And inc comes from lib.bend.");
  await picture("10-tour-last-stop");
  await stage().getByRole("button", { name: /Finish/ }).click();
  await canvas().locator('[data-part="end"]').waitFor();
  await picture("11-tour-end");
  await stage().getByRole("button", { name: "Close Tour" }).click();
  await card(USES).waitFor();
});

test("a reload is where it was, and the docs page closes", async () => {
  await page.reload();
  // what was selected and open comes back; pan and zoom do not (the page keeps them for itself only, webview/src/state/viewports.ts)
  await card(USES).locator('[aria-selected="true"]').waitFor();
  await card(USES).locator(".view-line").filter({ hasText: "helper" }).waitFor();
  await until("the calls again", async () => (await calls().count()) === 2);
  await sidebar().locator('[role="treeitem"][aria-selected="true"]').filter({ hasText: "uses_lib" }).waitFor();
  // the docs page is there again, on the same node
  await docs().getByRole("button", { name: "Close the doc panel" }).waitFor();
  await docs().getByRole("combobox", { name: "Doc" }).waitFor();
  await picture("12-reload");
  await docs().getByRole("button", { name: "Close the doc panel" }).click();
  await page.locator("iframe.docs").waitFor({ state: "detached" });
});

/** Every process below this one. */
function below(pid: number): number[] {
  const rows = execFileSync("ps", ["-A", "-o", "pid=,ppid="], { encoding: "utf8" }).trim().split("\n").map((row) => row.trim().split(/\s+/).map(Number));
  const found = [pid];
  for (let at = 0; at < found.length; at++) found.push(...rows.filter(([, parent]) => parent === found[at]).map(([child]) => child));
  return found.slice(1);
}

const alive = (pid: number) => {
  try {
    return process.kill(pid, 0);
  } catch {
    return false;
  }
};

test("Ctrl+C ends the server and its core, and no process is left", { skip: process.platform === "win32" && "no process group to send it to" }, async (t) => {
  const processes = below(server.pid!);
  assert.ok(processes.length >= 2, `a core and its drivers run: ${processes.length}`);
  // the browser leaves first: a page that loses its server says so in the console
  await page.goto("about:blank");
  const ended = new Promise((resolve) => server.once("exit", (code, signal) => resolve({ code, signal })));
  const asked = Date.now();
  process.kill(-server.pid!, "SIGINT");
  assert.deepEqual(await ended, { code: 0, signal: null });
  t.diagnostic(`the server ended ${Date.now() - asked} ms after Ctrl+C, with ${processes.length} processes under it`);
  await until("every process to end", async () => !processes.some(alive));
  for (const line of new Set(log.split("\n").filter((l) => l.startsWith("not in the browser yet:") || l.startsWith("refused")))) t.diagnostic(line);
});
