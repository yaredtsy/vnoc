import assert from "node:assert/strict";
import { type ChildProcess, execFileSync, spawn, spawnSync } from "node:child_process";
import * as fs from "node:fs";
import { type AddressInfo, createServer } from "node:net";
import * as os from "node:os";
import * as path from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";

import { type Browser, type BrowserContext, type Frame, type FrameLocator, type Locator, type Page, chromium } from "playwright-core";

import { NOTE_TEXT, NOTE_TITLE, NOTE_WORD, NO_STORAGE_TEXT, PAGE_TITLE, PAGE_WORD, SCRIPT_TEXT, TOUR_TITLE, makeOtherProject, makeProject } from "./fixture.ts";

// The pages in a real browser: `vnoc ui` on a small project, and what a person does with it, then a second project and who is refused, one picture for each
// (in `out/`). It needs what was built: `pnpm -r build`, `node ide/scripts/programs.mjs`, and Chrome. It waits for things, never for a time. The home
// folder is one of its own (`VNOC_HOME`).

// what runs in the page, declared here: the DOM's types would otherwise be there for the server's code too
declare const document: { querySelectorAll(selector: string): Iterable<{ style: { transform: string } }> };
declare const requestAnimationFrame: (run: () => void) => void;
declare const getComputedStyle: (element: unknown) => { color: string };
declare const localStorage: { getItem(key: string): string | null; setItem(key: string, value: string): void };

const ide = fileURLToPath(new URL("../..", import.meta.url));
const out = path.join(ide, "test", "e2e", "out");
const programs = path.resolve(process.env.VNOC_PROGRAMS ?? path.join(ide, ".programs"));

const USES = "bend/main.bend::uses_lib";
const CALLS = 'call:["bend/main.bend::uses_lib",';

/** A `vnoc ui` that is the server. `url`: the address it printed. */
interface Run {
  child: ChildProcess;
  url: string;
  err(): string;
}

let tmp: string;
let home: string;
let other: string;
let server: Run;
let browser: Browser;
let context: BrowserContext;
let page: Page;
let started = 0;
/** the first address: its ticket is used by the first visit */
let first = "";
const runs: ChildProcess[] = [];
/** every error the browsers' consoles had */
const errors: string[] = [];

const launcher = path.join(ide, "dist", "vnoc.js");
const environment = () => ({ ...process.env, VNOC_PROGRAMS: programs, VNOC_HOME: home });

async function vnocUi(folder: string): Promise<Run> {
  // a group of its own, so that Ctrl+C can be sent to it as a terminal sends it
  const child = spawn(process.execPath, [launcher, "ui", folder, "--no-open"], { env: environment(), detached: process.platform !== "win32", stdio: ["ignore", "pipe", "pipe"] });
  runs.push(child);
  let err = "";
  child.stderr!.on("data", (chunk) => (err += chunk));
  const url = await new Promise<string>((resolve, reject) => {
    let text = "";
    child.stdout!.on("data", (chunk) => {
      text += chunk;
      const address = /(http:\/\/\S+)\n/.exec(text);
      if (address) resolve(address[1]);
    });
    child.once("exit", (code) => reject(new Error(`vnoc ui ended with code ${code}: ${err}`)));
  });
  return { child, url, err: () => err };
}

/** Ctrl+C, and how it ended. */
function interrupt(run: Run): Promise<{ code: number | null; signal: string | null }> {
  const ended = new Promise<{ code: number | null; signal: string | null }>((resolve) => run.child.once("exit", (code, signal) => resolve({ code, signal })));
  if (process.platform === "win32") run.child.kill();
  else process.kill(-run.child.pid!, "SIGINT");
  return ended;
}

function watch(tab: Page): Page {
  tab.on("console", (message) => void (message.type() === "error" && errors.push(`${message.text()} (${message.location().url})`)));
  tab.on("pageerror", (error) => errors.push(error.stack ?? error.message));
  return tab;
}

const newContext = () => browser.newContext({ viewport: { width: 1500, height: 900 }, reducedMotion: "reduce" });

before(async () => {
  fs.rmSync(out, { recursive: true, force: true });
  fs.mkdirSync(out, { recursive: true });
  tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-e2e-")));
  const project = path.join(tmp, "project");
  other = path.join(tmp, "other");
  home = path.join(tmp, "home");
  makeProject(project, programs);
  makeOtherProject(other);
  // a port of this run, so that the address is the same after a stop, and the person's own server is not in the way
  const probe = createServer();
  await new Promise<void>((resolve) => probe.listen(0, "127.0.0.1", resolve));
  fs.mkdirSync(home);
  fs.writeFileSync(path.join(home, "settings.json"), JSON.stringify({ port: (probe.address() as AddressInfo).port }));
  await new Promise((resolve) => probe.close(resolve));
  // Chrome first: the time from the command to the canvas is not to hold the browser's own start
  browser = await chromium.launch({ channel: "chrome", headless: true });
  context = await newContext();
  page = watch(await context.newPage());

  started = Date.now();
  server = await vnocUi(project);
  first = server.url;
});

after(async () => {
  await browser?.close();
  for (const child of runs) if (child.exitCode === null && child.signalCode === null) child.kill("SIGKILL");
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true, maxRetries: 5 });
});

const sidebar = (tab = page) => tab.frameLocator("iframe.sidebar");
const canvas = (tab = page) => tab.frameLocator("iframe.canvas");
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
async function still(tab: Page): Promise<void> {
  if ((await tab.locator("iframe.canvas").count()) === 0) return;
  const frame: Frame = (await (await tab.locator("iframe.canvas").elementHandle())!.contentFrame())!;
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

async function picture(name: string, tab = page): Promise<void> {
  await still(tab);
  await tab.screenshot({ path: path.join(out, `${name}.png`) });
  assert.deepEqual(errors, [], "no error in the browser's console");
}

/** Types into the sidebar's box and waits for a row. */
async function search(query: string, row: string, tab = page): Promise<Locator> {
  const box = sidebar(tab).getByRole("combobox", { name: "Search nodes" });
  await box.fill(query);
  const found = sidebar(tab).getByRole("option").filter({ hasText: row });
  await found.first().waitFor();
  return found.first();
}

const read = async (frame: FrameLocator | Locator, text: string) => frame.getByText(text).waitFor();

test("the tree and the canvas are drawn", async (t) => {
  await page.goto(first);
  await card("nested.py").waitFor();
  assert.match(page.url(), /\/p\/[0-9a-f]{12}\/$/, "the ticket is not the address any more");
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

test("the HTML doc is read, its script ran, and it cannot read the key", async () => {
  await docs().getByRole("combobox", { name: "Doc" }).click();
  await docs().getByRole("option", { name: PAGE_TITLE }).click();
  const inside = docs().frameLocator('iframe[title^="Page"]');
  await read(inside, PAGE_WORD);
  await read(inside, SCRIPT_TEXT);
  await read(inside, NO_STORAGE_TEXT);
  assert.match((await page.evaluate(() => localStorage.getItem("vnoc:key")))!, /^[A-Za-z0-9_-]{43}$/, "there is a key to keep from it");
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

test("a second `vnoc ui` in another folder ends by itself, and both projects work in two tabs", async (t) => {
  const asked = Date.now();
  const second = spawnSync(process.execPath, [launcher, "ui", other, "--no-open"], { env: environment(), encoding: "utf8", timeout: 30_000 });
  assert.equal(second.status, 0, second.stderr);
  assert.equal(second.stderr, "");
  const url = /^V-NOC is at (\S+\/enter\/\S+)\n$/.exec(second.stdout)![1];
  t.diagnostic(`the second vnoc ui ended ${Date.now() - asked} ms after it was started`);

  const tab = watch(await context.newPage());
  await tab.goto(url);
  await canvas(tab).locator('.react-flow__node[data-id="other.py"]').waitFor();
  await sidebar(tab).getByRole("treeitem", { name: /file other\.py/ }).waitFor();
  assert.equal(await tab.title(), "other · V-NOC");
  await (await search("lonely", "lonely", tab)).click();
  await canvas(tab).locator('.react-flow__node[data-id="other.py::lonely"] [aria-selected="true"]').waitFor();
  await picture("13-the-other-project", tab);

  // the first tab still has its own
  assert.equal(await page.title(), "project · V-NOC");
  await search("uses_lib", "uses_lib");
  assert.equal(await sidebar().getByRole("option").filter({ hasText: "lonely" }).count(), 0);
  await sidebar().getByRole("combobox", { name: "Search nodes" }).fill("");
  assert.equal(await page.getByRole("alert").count(), 0);
  await picture("14-the-first-project-beside-it");
  await tab.close();
});

test("a tab without the key does not take the project", async () => {
  for (const key of [null, "w".repeat(43)]) {
    const stranger = await newContext();
    if (key !== null) await stranger.addInitScript((wrong) => localStorage.setItem("vnoc:key", wrong), key);
    const tab = watch(await stranger.newPage());
    await tab.goto(page.url());
    await tab.getByRole("alert").filter({ hasText: "Run `vnoc ui` in your project to open this page." }).waitFor();
    assert.equal(await tab.locator("iframe").count(), 0);
    assert.equal(await tab.title(), "V-NOC", "nothing says which project it is");
    if (key === null) await picture("15-no-key", tab);
    await stranger.close();
  }
  await search("uses_lib", "uses_lib");
  await sidebar().getByRole("combobox", { name: "Search nodes" }).fill("");
  assert.equal(await page.getByRole("alert").count(), 0, "the first tab was not told it is taken");
});

test("the address of a ticket that was used", async () => {
  const stranger = await newContext();
  const tab = await stranger.newPage(); // its 410 is an error of the console, as it should be
  const answer = await tab.goto(first);
  assert.equal(answer!.status(), 410);
  await read(tab.locator("body"), "This address was used or is too old. Run `vnoc ui` again.");
  assert.equal(await tab.evaluate(() => localStorage.getItem("vnoc:key")), null);
  await picture("16-used-ticket", tab);
  await stranger.close();
});

test("after a stop and a start the canvas is back, and a tab that was left open comes back by itself", async (t) => {
  const before = errors.length;
  const key = await page.evaluate(() => localStorage.getItem("vnoc:key"));
  await interrupt(server);
  await page.getByRole("alert").filter({ hasText: "V-NOC does not answer" }).waitFor();
  await picture("17-the-server-stopped");

  // run again, in the other folder: the first project's tab is not the one it opens
  server = await vnocUi(other);
  const back = Date.now();
  const tab = watch(await context.newPage());
  await tab.goto(server.url);
  await canvas(tab).locator('.react-flow__node[data-id="other.py"]').waitFor();
  await page.getByRole("alert").waitFor({ state: "detached" });
  await card(USES).locator('[aria-selected="true"]').waitFor();
  await card(USES).locator(".view-line").filter({ hasText: "helper" }).waitFor();
  await until("the calls again", async () => (await calls().count()) === 2);
  t.diagnostic(`the tab was back ${Date.now() - back} ms after the new address was opened`);
  assert.notEqual(await page.evaluate(() => localStorage.getItem("vnoc:key")), key, "a new key at each start");
  // only the tries at a server that was not there may be errors
  for (const error of errors.splice(before)) assert.match(error, /WebSocket connection to .* failed/);
  await picture("18-back-after-a-start");
  await tab.close();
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

test("Ctrl+C ends the server and its cores, no process is left, and no secret is in the log", { skip: process.platform === "win32" && "no process group to send it to" }, async (t) => {
  const processes = below(server.child.pid!);
  assert.ok(processes.length >= 2, `the cores and their drivers run: ${processes.length}`);
  const file = path.join(home, "server.json");
  const secrets = [JSON.parse(fs.readFileSync(file, "utf8")).token as string, (await page.evaluate(() => localStorage.getItem("vnoc:key")))!, server.url.split("/").pop()!];
  // the browser leaves first: a page that loses its server says so in the console
  await page.goto("about:blank");
  const asked = Date.now();
  assert.deepEqual(await interrupt(server), { code: 0, signal: null });
  t.diagnostic(`the server ended ${Date.now() - asked} ms after Ctrl+C, with ${processes.length} processes under it`);
  await until("every process to end", async () => !processes.some(alive));
  assert.ok(!fs.existsSync(file), "server.json goes with the server");
  const log = fs.readFileSync(path.join(home, "server.log"), "utf8");
  for (const secret of secrets) assert.ok(!`${log}${server.err()}`.includes(secret));
  for (const line of new Set(log.split("\n").map((l) => l.slice(l.indexOf(" ") + 1)).filter((l) => l.includes("not in the browser yet:") || l.includes("refused")))) t.diagnostic(line);
});
