import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import * as fs from "node:fs";
import { type AddressInfo, createServer } from "node:net";
import * as os from "node:os";
import * as path from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";

import { type Browser, type BrowserContext, type Frame, type FrameLocator, type Locator, type Page, chromium } from "playwright-core";

import { LONG_NAME, NAMING_STOP, NAMING_TOUR, NOTE_TEXT, NOTE_TITLE, NOTE_WORD, NO_STORAGE_TEXT, PAGE_TITLE, PAGE_WORD, SCRIPT_TEXT, TOUR_TITLE, makeNamingProject, makeOtherProject, makeProject, makeRustProject } from "./fixture.ts";
import { nameAndButton } from "./inPage.mjs";

// The pages in a real browser: `vnoc ui` on a small project, and what a person does with it, then more projects, who is refused, the list, trust, a core
// that stays down and a stop, one picture for each (in `out/`). It needs what was built: `pnpm -r build`, `node ide/scripts/programs.mjs`, and Chrome. It
// waits for things, never for a time. The home folder is one of its own (`VNOC_HOME`), so the server, which is in the background, is this test's: it is
// stopped at the end, and the run fails if a process of ours is left.

// what runs in the page, declared here: the DOM's types would otherwise be there for the server's code too
declare const window: { parent: { postMessage(message: unknown, origin: string): void } };
declare const location: { origin: string };
declare const document: { querySelectorAll(selector: string): Iterable<{ style: { transform: string } }> };
declare const requestAnimationFrame: (run: () => void) => void;
declare const getComputedStyle: (element: unknown) => { color: string };
declare const localStorage: { getItem(key: string): string | null; setItem(key: string, value: string): void };

const ide = fileURLToPath(new URL("../..", import.meta.url));
const out = path.join(ide, "test", "e2e", "out");
const programs = path.resolve(process.env.VNOC_PROGRAMS ?? path.join(ide, ".programs"));

const USES = "bend/main.bend::uses_lib";
const CALLS = 'call:["bend/main.bend::uses_lib",';

let tmp: string;
let home: string;
let project: string;
let other: string;
let rust: string;
let naming: string;
/** the file the program that `naming`'s git settings name writes to */
let namedRan: string;
let browser: Browser;
let context: BrowserContext;
let page: Page;
let started = 0;
/** the first address: its ticket is used by the first visit */
let first = "";
/** the last address that was printed: its ticket is one of the secrets */
let last = "";
/** every process that was seen below a server of ours, and the servers */
const seen = new Set<number>();
/** every error the browsers' consoles had */
const errors: string[] = [];

const launcher = path.join(ide, "dist", "vnoc.js");
const environment = () => ({ ...process.env, VNOC_PROGRAMS: programs, VNOC_HOME: home });

const rows = () =>
  execFileSync("ps", ["-A", "-ww", "-o", "pid=,ppid=,args="], { encoding: "utf8" })
    .split("\n")
    .map((row) => /^\s*(\d+)\s+(\d+)\s+(.*)$/.exec(row))
    .filter((row) => row !== null)
    .map(([, pid, parent, args]) => ({ pid: Number(pid), parent: Number(parent), args }));

/** Every process below this one. */
function below(pid: number): number[] {
  const all = rows();
  const found = [pid];
  for (let at = 0; at < found.length; at++) found.push(...all.filter((row) => row.parent === found[at]).map((row) => row.pid));
  return found.slice(1);
}

const alive = (pid: number) => {
  try {
    return process.kill(pid, 0);
  } catch {
    return false;
  }
};

/** What of ours runs: a server's command line names the home folder, and a core's or a driver's names the programs of this repository. */
const left = () => rows().filter((row) => row.args.includes(tmp) || (seen.has(row.pid) && row.args.includes(programs)));

const serverFile = () => JSON.parse(fs.readFileSync(path.join(home, "server.json"), "utf8")) as { port: number; pid: number; token: string };
const projectRows = () => (JSON.parse(fs.readFileSync(path.join(home, "projects.json"), "utf8")) as { projects: { path: string; trusted: boolean }[] }).projects;
const idOf = (folder: string) => createHash("sha256").update(folder).digest("hex").slice(0, 12);

/** Notes the server and what is below it, so that the end can see that none of them is left. */
function remember(): void {
  if (process.platform === "win32" || !fs.existsSync(path.join(home, "server.json"))) return;
  const { pid } = serverFile();
  for (const one of [pid, ...below(pid)]) seen.add(one);
}

/** `vnoc ui …` to its end. It is a group of its own, as a shell gives each command. */
function vnoc(words: string[]): Promise<{ code: number | null; out: string; err: string; pid: number }> {
  return new Promise((resolve) => {
    const child = spawn(process.execPath, [launcher, "ui", ...words], { env: environment(), detached: process.platform !== "win32", stdio: ["ignore", "pipe", "pipe"] });
    let out = "";
    let err = "";
    child.stdout!.on("data", (chunk) => (out += chunk));
    child.stderr!.on("data", (chunk) => (err += chunk));
    child.once("close", (code) => resolve({ code, out, err, pid: child.pid! }));
  });
}

/** `vnoc ui <folder> --no-open`: the address it printed, and nothing else. */
async function vnocUi(folder: string): Promise<{ url: string; pid: number; ms: number }> {
  const asked = Date.now();
  const { code, out: said, err, pid } = await vnoc([folder, "--no-open"]);
  assert.deepEqual([code, err], [0, ""]);
  const address = /^V-NOC is at (\S+\/enter\/\S+)\n$/.exec(said);
  assert.ok(address, said);
  remember();
  return { url: (last = address[1]), pid, ms: Date.now() - asked };
}

async function vnocStop(): Promise<void> {
  remember();
  const { code, out: said, err } = await vnoc(["stop"]);
  assert.deepEqual([code, said, err], [0, "V-NOC stopped.\n", ""]);
}

function watch(tab: Page): Page {
  tab.on("console", (message) => void (message.type() === "error" && errors.push(`${message.text()} (${message.location().url})`)));
  tab.on("pageerror", (error) => errors.push(error.stack ?? error.message));
  return tab;
}

const newContext = () => browser.newContext({ viewport: { width: 1500, height: 900 }, reducedMotion: "reduce" });

before(async () => {
  fs.mkdirSync(out, { recursive: true });
  // its own pictures only: those of the other tests are below
  for (const file of fs.readdirSync(out)) if (file.endsWith(".png")) fs.rmSync(path.join(out, file));
  tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-e2e-")));
  project = path.join(tmp, "project");
  other = path.join(tmp, "other");
  rust = path.join(tmp, "calls");
  home = path.join(tmp, "home");
  naming = path.join(tmp, "named");
  makeProject(project, programs);
  makeOtherProject(other);
  makeRustProject(rust);
  namedRan = makeNamingProject(naming, programs);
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
  const server = await vnocUi(project);
  first = server.url;
  console.log(`# vnoc ui with no server: ${server.ms} ms`);
});

// also when a test failed: the server is stopped, and what is left after that is ended here and fails the run
after(async () => {
  await browser?.close();
  if (!tmp) return;
  remember();
  await vnoc(["stop"]);
  let stayed: ReturnType<typeof left> = [];
  for (const end = Date.now() + 5000; (stayed = left()).length > 0 && Date.now() < end; ) await new Promise((resolve) => setTimeout(resolve, 100));
  for (const { pid } of stayed) if (alive(pid)) process.kill(pid, "SIGKILL");
  fs.rmSync(tmp, { recursive: true, force: true, maxRetries: 5 });
  assert.deepEqual(stayed, [], "no process of ours is left");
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

/** The mark above the sidebar. */
const toList = (tab = page) => tab.getByRole("link", { name: "V-NOC" });
const read = async (frame: FrameLocator | Locator, text: string) => frame.getByText(text).waitFor();

test("the tree and the canvas are drawn", async (t) => {
  await page.goto(first);
  await card("nested.py").waitFor();
  assert.match(page.url(), /\/p\/[0-9a-f]{12}\/$/, "the ticket is not the address any more");
  t.diagnostic(`from the command to the drawn canvas: ${Date.now() - started} ms`);
  assert.equal(await toList().getAttribute("href"), "/", "the mark leads to the list");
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
  // what was selected and open comes back; that pan and zoom do too is looked at in menus.test.ts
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

test("a second `vnoc ui` in another folder asks the server that runs, and both projects work in two tabs", async (t) => {
  const running = serverFile();
  const second = await vnocUi(other);
  t.diagnostic(`vnoc ui with a server that runs: ${second.ms} ms`);
  assert.equal(serverFile().pid, running.pid);

  const tab = watch(await context.newPage());
  await tab.goto(second.url);
  await canvas(tab).locator('.react-flow__node[data-id="other.py"]').waitFor();
  await sidebar(tab).getByRole("treeitem", { name: /file other\.py/ }).waitFor();
  assert.equal(await tab.title(), "other · V-NOC");
  // a long name ends before the first button of its row, when it is pointed at
  const file = sidebar(tab).getByRole("treeitem", { name: /file other\.py/ });
  if ((await file.getAttribute("aria-expanded")) !== "true") await file.locator("button").first().click();
  const long = sidebar(tab).getByRole("treeitem", { name: new RegExp(` ${LONG_NAME},`) });
  await long.hover();
  const drawn = await long.evaluate(nameAndButton, LONG_NAME);
  assert.ok(drawn.cut && drawn.button < Infinity && drawn.end <= drawn.button, `the name ends before the buttons: ${JSON.stringify(drawn)}`);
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
    await tab.getByRole("alert").filter({ hasText: "Run vnoc ui in your project to open this page." }).waitFor();
    assert.equal(await tab.locator("code").textContent(), "vnoc ui", "a command is drawn as code");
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
  await read(tab.locator("body"), "This address was used or is too old. Run vnoc ui again.");
  assert.equal(await tab.locator("code").textContent(), "vnoc ui", "a command is drawn as code");
  assert.equal(await tab.evaluate(() => localStorage.getItem("vnoc:key")), null);
  await picture("16-used-ticket", tab);
  await stranger.close();
});

test("after a stop and a start the canvas is back, and a tab that was left open comes back by itself", async (t) => {
  const before = errors.length;
  /** only the tries at a server that is not there may be errors */
  const forgetTries = () => {
    for (const error of errors.splice(before)) assert.match(error, /WebSocket connection to .* failed/);
  };
  const key = await page.evaluate(() => localStorage.getItem("vnoc:key"));
  await vnocStop();
  await page.getByRole("alert").filter({ hasText: "V-NOC stopped. Run vnoc ui to start it again." }).waitFor();
  forgetTries(); // the sentence comes after two of them have failed
  await still(page);
  await page.screenshot({ path: path.join(out, "17-the-server-stopped.png") });

  // run again, in the other folder: the first project's tab is not the one it opens
  const again = await vnocUi(other);
  const back = Date.now();
  const tab = watch(await context.newPage());
  await tab.goto(again.url);
  await canvas(tab).locator('.react-flow__node[data-id="other.py"]').waitFor();
  await page.getByRole("alert").waitFor({ state: "detached" });
  await card(USES).locator('[aria-selected="true"]').waitFor();
  await card(USES).locator(".view-line").filter({ hasText: "helper" }).waitFor();
  await until("the calls again", async () => (await calls().count()) === 2);
  t.diagnostic(`the tab was back ${Date.now() - back} ms after the new address was opened`);
  assert.notEqual(await page.evaluate(() => localStorage.getItem("vnoc:key")), key, "a new key at each start");
  forgetTries();
  await picture("18-back-after-a-start");
  await tab.close();
});

const taken = (tab: Page) => tab.getByRole("alert").filter({ hasText: "This project is open in another tab." });

test("a second tab takes the project, and *Use Here* takes it back, each way", async () => {
  const tab = watch(await context.newPage());
  await tab.goto(page.url());
  await canvas(tab).locator(`.react-flow__node[data-id="${USES}"]`).waitFor();
  await taken(page).waitFor();
  await picture("19-taken");

  await taken(page).getByRole("button", { name: "Use Here" }).click();
  await card(USES).locator('[aria-selected="true"]').waitFor();
  await taken(tab).waitFor();
  assert.equal(await page.getByRole("alert").count(), 0);
  await picture("20-used-here");
  await picture("21-the-other-tab-after-that", tab);

  await taken(tab).getByRole("button", { name: "Use Here" }).click();
  await canvas(tab).locator(`.react-flow__node[data-id="${USES}"]`).waitFor();
  await taken(page).waitFor();
  await picture("22-and-used-there-again", tab);
  await tab.close();
  await taken(page).getByRole("button", { name: "Use Here" }).click();
  await card(USES).locator('[aria-selected="true"]').waitFor();
});

test("`vnoc ui` in a folder inside a project opens the project", async () => {
  const rowsBefore = projectRows().length;
  const { url } = await vnocUi(path.join(project, "bend"));
  const stranger = await newContext();
  const tab = watch(await stranger.newPage());
  await tab.goto(url);
  assert.equal(new URL(tab.url()).pathname, `/p/${idOf(project)}/`);
  await canvas(tab).locator('.react-flow__node[data-id="nested.py"]').waitFor();
  assert.equal(projectRows().length, rowsBefore, "no row for the folder inside");
  await stranger.close();
  await taken(page).getByRole("button", { name: "Use Here" }).click();
  await card(USES).waitFor();
});

test("the list: from a project to it and back, a folder that is gone, and *Remove*", async () => {
  const gone = path.join(tmp, "old-shop");
  makeOtherProject(gone);
  await vnocUi(gone);
  fs.rmSync(gone, { recursive: true });

  await toList().click();
  const row = (name: string) => page.getByRole("listitem").filter({ hasText: name });
  await row("old-shop").getByText("not found").waitFor();
  await row("other").getByText("opened today").waitFor();
  assert.equal(await page.title(), "V-NOC");
  assert.equal(await page.getByRole("listitem").count(), 3);
  assert.equal(await page.getByRole("button", { name: "Remove" }).count(), 1, "only on the row that is not found");
  await picture("23-the-list");

  // to a project, in this tab, and back
  await row("other").getByRole("link").click();
  await canvas().locator('.react-flow__node[data-id="other.py"]').waitFor();
  assert.equal(await page.title(), "other · V-NOC");
  await picture("24-a-project-from-the-list");
  await toList().click();
  await row("old-shop").waitFor();

  await row("old-shop").getByRole("button", { name: "Remove" }).click();
  await row("old-shop").waitFor({ state: "detached" });
  assert.equal(await page.getByRole("listitem").count(), 2);
  assert.ok(!projectRows().some((r) => r.path === gone));
  await picture("25-removed");

  await row("project").getByRole("link").click();
  await card(USES).locator('[aria-selected="true"]').waitFor();
});

const TOP = "src/lib.rs::top";

test("a Rust call tree is refused in a folder that is not trusted; no page can trust it; *Trust This Folder*, and the tree", async (t) => {
  await page.goto("about:blank");
  const { url } = await vnocUi(rust);
  await page.goto(url);
  await (await search("top", "top")).click();
  await card(TOP).getByRole("button", { name: "Expand top" }).click();
  const notice = page.locator('[data-notice="untrusted"]');
  await notice.getByText("This needs programs that the folder can choose, such as Rust build scripts.").waitFor();
  const tree = () => canvas().locator(`.react-flow__node[data-id^='call:["${TOP}",']`);
  assert.equal(await tree().count(), 0);
  await picture("26-not-trusted");

  // what a page posts is not a button of the shell
  for (const frame of page.frames().filter((f) => f !== page.mainFrame())) {
    await frame.evaluate(() => {
      for (const message of [{ trust: true }, { tryAgain: true }]) window.parent.postMessage(message, location.origin);
    });
  }
  // an answer to something asked after that: what was posted has been read
  await search("below", "below");
  await sidebar().getByRole("combobox", { name: "Search nodes" }).fill("");
  assert.equal(projectRows().find((r) => r.path === rust)!.trusted, false);
  assert.equal(await notice.count(), 1);

  // a tab that connects later is told what still holds
  await page.reload();
  await notice.waitFor();

  const asked = Date.now();
  await notice.getByRole("button", { name: "Trust This Folder" }).click();
  await until("the call tree, with no other click", async () => (await tree().count()) === 1);
  t.diagnostic(`from the click to the call tree: ${Date.now() - asked} ms`);
  assert.equal(projectRows().find((r) => r.path === rust)!.trusted, true);
  assert.equal(await notice.count(), 0);
  await canvas().getByRole("button", { name: /fit view/i }).click();
  await picture("27-trusted-the-tree");
});

test("a folder whose git settings name a program: not trusted, nothing runs it and the tour says why; trusted, the tour's page works", async () => {
  await page.goto("about:blank");
  const { url } = await vnocUi(naming);
  await page.goto(url);
  await canvas().locator(".react-flow__node").first().waitFor();

  const openTour = async () => {
    const section = sidebar().locator('[data-section="tours"]');
    const header = section.locator("button[aria-expanded]").first();
    if ((await header.getAttribute("aria-expanded")) === "false") await header.click();
    await section.locator("[data-tour]").filter({ hasText: NAMING_TOUR }).click();
    await canvas().locator('[data-stage="cover"]').waitFor();
  };
  const closeTour = () => canvas().getByRole("button", { name: new RegExp(`^Close .*${NAMING_TOUR}$`) }).click();
  assert.equal(fs.existsSync(namedRan), false, "opened, with nothing clicked: no git was started");
  await openTour();
  await read(stage(), "this folder is not trusted, and git can run programs the folder chooses");
  assert.equal(await stage().getByRole("button", { name: "Commit and Pin…" }).count(), 0);
  await picture("28-a-tour-not-trusted");
  assert.equal(fs.existsSync(namedRan), false, "no git was started for the tour's page");
  await closeTour();

  await (await search("top", "top")).click();
  await card(TOP).getByRole("button", { name: "Expand top" }).click();
  await page.locator('[data-notice="untrusted"]').getByRole("button", { name: "Trust This Folder" }).click();
  await until("the call tree", async () => (await canvas().locator(`.react-flow__node[data-id^='call:["${TOP}",']`).count()) === 1);

  await openTour();
  await stage().getByRole("button", { name: "Commit and Pin…" }).waitFor();
  // the reason that was held is shown until the core has answered again (webview/src/tour/stage/useDryPin.ts)
  await stage().getByText("this folder is not trusted").waitFor({ state: "detached" });
  // and the program was there to be run: git runs it now that the person trusts the folder
  await until("git runs it", async () => fs.existsSync(namedRan));
  await picture("29-a-tour-trusted");
  await stage().getByRole("button", { name: /Start/ }).click();
  await read(stage(), NAMING_STOP);
  await closeTour();
});

/** The cores of the server: its own children. With one project open there is one. */
const cores = () => {
  const { pid } = serverFile();
  return rows().filter((row) => row.parent === pid && row.args.includes("--stdio"));
};

test("a core that was killed is started again; one that stays down is said, and *Try Again* brings it back", async () => {
  // one project open, so that the core is known
  await page.goto("about:blank");
  await vnocStop();
  const { url } = await vnocUi(project);
  await page.goto(url);
  await card(USES).waitFor();
  await until("its core", async () => cores().length === 1);
  remember();

  const [{ pid: killed }] = cores();
  process.kill(killed, "SIGKILL");
  await until("another core", async () => cores().some((core) => core.pid !== killed));
  // the search is the new core's answer. The canvas draws a call card for this node, so the pick selects that one
  await (await search("helper", "helper")).click();
  await calls().filter({ hasText: "helper" }).locator('[aria-selected="true"]').waitFor();
  const notice = page.locator('[data-notice="coreStopped"]');
  assert.equal(await notice.count(), 0, "one death says nothing");

  await until("the core is given up", async () => {
    for (const core of cores()) {
      seen.add(core.pid);
      try {
        process.kill(core.pid, "SIGKILL");
      } catch {
        // it has just ended
      }
    }
    return (await notice.count()) === 1;
  });
  await notice.getByText("stopped 5 times in the last 3 minutes").waitFor();
  assert.deepEqual(cores(), []);
  await picture("30-the-core-stays-down");

  await notice.getByRole("button", { name: "Try Again" }).click();
  await until("a core again", async () => cores().length === 1);
  await notice.waitFor({ state: "detached" });
  await (await search("uses_lib", "uses_lib")).click();
  await card(USES).locator('[aria-selected="true"]').waitFor();
  await picture("31-tried-again");
});

test("Ctrl+C in the terminal ends nothing; `vnoc ui stop` ends the server and its cores, no process is left, and no secret is in the log", { skip: process.platform === "win32" && "no `ps` and no process group" }, async (t) => {
  const asked = await vnocUi(project);
  const { pid, token } = serverFile();
  // the terminal's Ctrl+C, and its closing, reach the processes of the command that was typed there
  for (const signal of ["SIGINT", "SIGHUP"] as const) assert.throws(() => process.kill(-asked.pid, signal), /ESRCH/);
  assert.ok(alive(pid));

  remember();
  const processes = [pid, ...below(pid)];
  assert.ok(processes.length >= 3, `the server, a core and its drivers run: ${processes.length}`);
  const secrets = [token, (await page.evaluate(() => localStorage.getItem("vnoc:key")))!, last.split("/").pop()!];
  // the browser leaves first: a page that loses its server says so in the console
  await page.goto("about:blank");
  const before = Date.now();
  await vnocStop();
  t.diagnostic(`vnoc ui stop took ${Date.now() - before} ms, with ${processes.length} processes`);
  await until("every process to end", async () => !processes.some(alive) && left().length === 0);
  assert.ok(!fs.existsSync(path.join(home, "server.json")), "server.json goes with the server");
  const log = fs.readFileSync(path.join(home, "server.log"), "utf8");
  const said = fs.readFileSync(path.join(home, "start.log"), "utf8");
  for (const secret of secrets) assert.ok(!`${log}${said}`.includes(secret));
  for (const line of new Set(log.split("\n").map((l) => l.slice(l.indexOf(" ") + 1)).filter((l) => l.includes("not in the browser yet:") || l.includes("refused")))) t.diagnostic(line);
});
