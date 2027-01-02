import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import * as fs from "node:fs";
import { type AddressInfo, createServer } from "node:net";
import * as os from "node:os";
import * as path from "node:path";
import { after, afterEach, before, test } from "node:test";
import { fileURLToPath } from "node:url";

import { type Browser, type Frame, type Locator, type Page, chromium } from "playwright-core";

import { menusOf } from "../../scripts/menus.mjs";
import { MENU } from "../../server/notYet.ts";

// The menus, the messages and questions, Needs Attention, the foot and the dividers in a real browser: every entry the browser draws is chosen once, and
// what it did is looked at, on the disk where it writes. A picture for each part is in `out/menus/`. It needs what `ui.test.ts` needs, and waits for
// things, never for a time. After a file is changed by hand, *Refresh Structure* is chosen here: what the watcher does alone is `files.test.ts`.

declare const document: {
  querySelectorAll(selector: string): Iterable<{ style: { transform: string } }>;
  querySelector(selector: string): { style: { transform: string } } | null;
};
declare const requestAnimationFrame: (run: () => void) => void;
declare const navigator: { clipboard: { readText(): Promise<string> } };

const ide = fileURLToPath(new URL("../..", import.meta.url));
const out = path.join(ide, "test", "e2e", "out", "menus");
const programs = path.resolve(process.env.VNOC_PROGRAMS ?? path.join(ide, ".programs"));
const launcher = path.join(ide, "dist", "vnoc.js");

const APP = `from lib import inc


def uses(x):
    return helper(inc(x))


def helper(y):
    return y


def lonely():
    return 0


class Box:
    def open(self):
        return uses(1)
`;

let tmp: string;
let home: string;
let project: string;
let browser: Browser;
let page: Page;
/** every entry that was chosen from a menu or a button of it */
const used = new Set<string>();
/** the entry that was chosen last and has no picture yet */
let chosen: string | null = null;
/** every error the browser's console had */
const errors: string[] = [];

const environment = () => ({ ...process.env, VNOC_PROGRAMS: programs, VNOC_HOME: home });
const git = (...args: string[]) => execFileSync("git", args, { cwd: project, encoding: "utf8" });
const cli = (args: string[], input?: string) =>
  execFileSync(path.join(programs, process.platform === "win32" ? "vnoc.exe" : "vnoc"), args, { cwd: project, input, encoding: "utf8", env: { ...process.env, VNOC_DRIVERS: "", VNOC_DRIVER: "" } });
const app = () => fs.readFileSync(path.join(project, "app.py"), "utf8");
const write = (text: string) => fs.writeFileSync(path.join(project, "app.py"), text);
/** the ID line V-NOC wrote in a function of `app.py`: a docstring under its `def` */
const idOf = (name: string) => new RegExp(`def ${name}\\([^)]*\\):\\r\\n( +"""ID: [0-9A-Z]+"""\\r\\n)`).exec(app())?.[1];
const dropId = (name: string) => write(app().replace(idOf(name)!, ""));
const onlyCrlf = (text: string) => assert.doesNotMatch(text, /(?<!\r)\n/, "every line ends with \\r\\n");

/** The server and what is below it. */
function processes(): number[] {
  if (process.platform === "win32") return [];
  const rows = execFileSync("ps", ["-A", "-o", "pid=,ppid="], { encoding: "utf8" })
    .split("\n")
    .flatMap((row) => (row.trim() ? [row.trim().split(/\s+/).map(Number)] : []));
  const found = [(JSON.parse(fs.readFileSync(path.join(home, "server.json"), "utf8")) as { pid: number }).pid];
  for (let at = 0; at < found.length; at++) found.push(...rows.filter(([, parent]) => parent === found[at]).map(([pid]) => pid));
  return found;
}

const alive = (pid: number) => {
  try {
    return process.kill(pid, 0);
  } catch {
    return false;
  }
};

function vnocUi(words: string[]): Promise<string> {
  return new Promise((resolve, reject) => {
    const child = spawn(process.execPath, [launcher, "ui", ...words], { env: environment(), stdio: ["ignore", "pipe", "pipe"] });
    let said = "";
    child.stdout!.on("data", (chunk) => (said += chunk));
    child.stderr!.on("data", (chunk) => (said += chunk));
    child.once("close", (code) => (code === 0 ? resolve(said) : reject(new Error(said))));
  });
}

before(async () => {
  fs.rmSync(out, { recursive: true, force: true });
  fs.mkdirSync(path.join(out, "did"), { recursive: true });
  tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-menus-")));
  project = path.join(tmp, "shop");
  home = path.join(tmp, "home");
  fs.mkdirSync(project);
  fs.mkdirSync(home);
  write(APP.replaceAll("\n", "\r\n"));
  fs.writeFileSync(path.join(project, "lib.py"), "def inc(n):\n    return n + 1\n");
  git("init", "-q");
  git("config", "user.name", "V-NOC test");
  git("config", "user.email", "test@vnoc.invalid");
  git("config", "commit.gpgsign", "false");
  git("config", "core.autocrlf", "false");
  git("add", "-A");
  git("commit", "-q", "-m", "fixture");

  const probe = createServer();
  await new Promise<void>((resolve) => probe.listen(0, "127.0.0.1", resolve));
  fs.writeFileSync(path.join(home, "settings.json"), JSON.stringify({ port: (probe.address() as AddressInfo).port }));
  await new Promise((resolve) => probe.close(resolve));

  const address = /V-NOC is at (\S+)/.exec(await vnocUi([project, "--no-open"]))![1];
  browser = await chromium.launch({ channel: "chrome", headless: true });
  const context = await browser.newContext({ viewport: { width: 1500, height: 900 }, reducedMotion: "reduce" });
  await context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: new URL(address).origin });
  page = await context.newPage();
  page.on("console", (message) => void (message.type() === "error" && errors.push(`${message.text()} (${message.location().url})`)));
  page.on("pageerror", (error) => errors.push(error.stack ?? error.message));
  await page.goto(address);
});

after(async () => {
  await browser?.close();
  if (!tmp) return;
  const ours = fs.existsSync(path.join(home, "server.json")) ? processes() : [];
  await vnocUi(["stop"]);
  for (const end = Date.now() + 5000; ours.some(alive) && Date.now() < end; ) await new Promise((resolve) => setTimeout(resolve, 100));
  const stayed = ours.filter(alive);
  for (const pid of stayed) process.kill(pid, "SIGKILL");
  fs.rmSync(tmp, { recursive: true, force: true, maxRetries: 5 });
  assert.deepEqual(stayed, [], "no process of ours is left");
});

// the last entry of a test
afterEach(() => seen());

const sidebar = () => page.frameLocator("iframe.sidebar");
const canvas = () => page.frameLocator("iframe.canvas");
const docs = () => page.frameLocator("iframe.docs");
const card = (id: string) => canvas().locator(`.react-flow__node[data-id="${id}"]`);
/** a call card, by its callee's name */
const call = (name: string) => canvas().locator(`.react-flow__node[data-id^='call:']`).filter({ hasText: name });
/** a row of the sidebar's tree */
const row = (kind: string, name: string) => sidebar().getByRole("treeitem", { name: new RegExp(`^${kind} ${name.replaceAll(".", "\\.")},`) });
const attention = () => page.locator(".attention");
const attentionRow = (name: string) => attention().getByRole("treeitem").filter({ hasText: name });
const message = (text: string | RegExp) => page.locator(".notices .message").filter({ hasText: text });
const modal = () => page.locator('[aria-modal="true"]');
const stage = () => canvas().locator("[data-stage]");

async function until(what: string, check: () => unknown): Promise<void> {
  for (const end = Date.now() + 30_000; !(await check()); await new Promise((resolve) => setTimeout(resolve, 20))) {
    assert.ok(Date.now() < end, `timed out waiting for ${what}`);
  }
}
const shown = async (locator: Locator) => (await locator.count()) > 0 && (await locator.first().isVisible());
const gone = (locator: Locator) => until("it to go", async () => (await locator.count()) === 0);

const frameOf = async (name: string): Promise<Frame> => (await (await page.locator(`iframe.${name}`).elementHandle())!.contentFrame())!;

/** The canvas has stopped moving: the same place for a run of drawn frames. */
async function still(): Promise<void> {
  await (await frameOf("canvas")).evaluate(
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

const viewport = async () => (await frameOf("canvas")).evaluate(() => document.querySelector(".react-flow__viewport")!.style.transform);

async function picture(name: string): Promise<void> {
  await still();
  await page.screenshot({ path: path.join(out, `${name}.png`) });
  assert.deepEqual(errors, [], "no error in the browser's console");
}

/** All the cards in the canvas's view. */
async function fit(): Promise<void> {
  await canvas().getByRole("button", { name: /fit view/i }).click();
  await still();
}

const menu = () => page.locator(".menu");
const entry = (command: string) => page.locator(`.menu [data-command="vnoc.${command}"]`);

/**
 * `out/menus/did/<entry>.png`: what an entry did, the first time it was chosen. It is taken before the next thing changes the window, and by then the test
 * has waited for what the entry does.
 */
async function seen(): Promise<void> {
  const command = chosen;
  chosen = null;
  if (command !== null && !fs.existsSync(path.join(out, "did", `${command}.png`))) await picture(`did/${command}`);
}
const note = (command: string) => {
  used.add(`vnoc.${command}`);
  chosen = command;
};

/** Chooses an entry of the menu that is open. */
async function pick(command: string): Promise<void> {
  await entry(command).click();
  await gone(menu());
  note(command);
}

/** A right-click on it, and the entry. */
async function choose(target: Locator, command: string): Promise<void> {
  await seen();
  await target.click({ button: "right", position: { x: 40, y: 8 } });
  await pick(command);
}

const titleMenu = async (view: "structure" | "attention") => {
  await seen();
  await page.locator(`[data-more="vnoc.${view}"]`).click();
};
const fromTitle = async (view: "structure" | "attention", command: string) => {
  await titleMenu(view);
  await pick(command);
};
/** The empty part of the canvas, at its lower left. */
const pane = async () => {
  await seen();
  const box = (await page.locator("iframe.canvas").boundingBox())!;
  await page.mouse.click(box.x + 20, box.y + box.height - 160, { button: "right" });
  await menu().waitFor();
};
const refresh = () => fromTitle("structure", "refreshStructure");
const closeDocs = async () => {
  await seen();
  await docs().getByRole("button", { name: "Close the doc panel" }).click();
  await page.locator("iframe.docs").waitFor({ state: "detached" });
};
/** a line of the code editor that says this */
const codeLine = (text: string) => page.frameLocator("iframe.code").locator(".view-line").filter({ hasText: text }).first();
const closeCode = async () => {
  await seen();
  await page.getByRole("button", { name: "Close the code editor" }).click();
  await page.locator("iframe.code").waitFor({ state: "detached" });
};
const clipboard = () => page.evaluate(() => navigator.clipboard.readText());
/** All at once: a message may go by itself while another is closed. */
const closeMessages = async () => {
  await seen();
  await page.locator(".notices .message button.close").evaluateAll((buttons) => buttons.forEach((button) => (button as unknown as { click(): void }).click()));
};

/** The title box of *Add Doc*, answered with a title. */
async function title(text?: string, asPage = false): Promise<void> {
  await modal().locator("input").waitFor();
  if (asPage) {
    await modal().locator(".field button").click();
    await modal().getByText(/HTML/).first().waitFor();
  }
  if (text !== undefined) await modal().locator("input").fill(text);
  await modal().locator("input").press("Enter");
}

test("the first *Add Doc*: a question of two buttons; Cancel writes nothing; *Add doc* writes the ID line on disk with `\\r\\n` kept; then a page", async () => {
  await row("file", "app.py").waitFor();
  await page.getByRole("button", { name: "Not trusted" }).waitFor();
  assert.equal(await attention().count(), 0, "no rows, no Needs Attention");

  await row("file", "app.py").click({ button: "right", position: { x: 40, y: 8 } });
  await entry("expand").waitFor();
  await picture("01-menu-of-a-node");
  await pick("expand");
  await row("function", "uses").waitFor();

  await choose(row("function", "uses"), "addDoc");
  await title();
  await modal().getByRole("button", { name: "Add without ID" }).waitFor();
  assert.deepEqual(await modal().getByRole("button").allTextContents(), ["Add doc", "Add without ID", "Cancel"]);
  await picture("02-the-first-add-doc");
  const before = app();
  await modal().getByRole("button", { name: "Cancel" }).click();
  await gone(modal());
  assert.equal(app(), before);
  assert.ok(!fs.existsSync(path.join(project, ".vnoc")), "nothing was written");
  // its picture is the note's, not the one after *Cancel*
  chosen = null;

  await choose(row("function", "uses"), "addDoc");
  await title();
  await modal().getByRole("button", { name: "Add doc", exact: true }).click();
  await docs().getByRole("combobox", { name: "Doc" }).waitFor();
  assert.ok(idOf("uses"), app());
  onlyCrlf(app());
  await docs().getByRole("combobox", { name: "Doc" }).filter({ hasText: "Overview" }).waitFor();
  await picture("03-a-note-added");

  await choose(row("function", "uses"), "addDoc");
  await title("How uses works", true);
  await docs().locator('iframe[title^="Page"]').waitFor();
  const written = execFileSync("git", ["ls-files", "--others", "--", ".vnoc"], { cwd: project, encoding: "utf8" }).split("\n");
  assert.ok(written.some((file) => file.endsWith(".html")), written.join("\n"));
  await picture("04-a-page-added");
  await closeDocs();
  await closeMessages();
});

test("the entries of a node: focus, open and close, reveal, code, docs, path", async () => {
  await choose(row("class", "Box"), "focus");
  await card("app.py").waitFor({ state: "detached" });
  await choose(card("app.py::Box"), "focusBack");
  await card("app.py").waitFor();

  // *Focus Back* went to the file, which Box is in: the focus root does not close
  await choose(row("class", "Box"), "expandAll");
  await row("function", "open").waitFor();
  await choose(row("class", "Box"), "collapse");
  await row("function", "open").waitFor({ state: "detached" });
  await choose(row("class", "Box"), "expand");
  await row("function", "open").waitFor();

  await choose(row("function", "lonely"), "openInCanvas");
  await card("app.py::lonely").locator('[aria-selected="true"]').waitFor();
  await still();
  await fit();
  await choose(card("app.py::helper"), "revealInSidebar");
  await sidebar().locator('[role="treeitem"][aria-selected="true"]').filter({ hasText: "helper" }).waitFor();

  await fit();
  await choose(card("app.py::helper"), "showCodeInCard");
  await card("app.py::helper").locator(".view-line").first().waitFor();
  await still();
  await fit();
  await choose(card("app.py::helper"), "hideCodeInCard");
  await card("app.py::helper").locator(".view-line").first().waitFor({ state: "detached" });
  await still();
  await fit();
  // *Edit in Card*: the code is shown and the keyboard is in its editor, so that what is typed goes there
  await choose(card("app.py::helper"), "editInCard");
  await card("app.py::helper").locator(".view-line").first().waitFor();
  await until(
    "the keyboard in the card's editor",
    async () =>
      (await page.locator("iframe.canvas").evaluate((frame) => frame.ownerDocument.activeElement === frame)) &&
      (await card("app.py::helper").evaluate((element) => !!element.ownerDocument.activeElement?.closest(".monaco-editor") && element.contains(element.ownerDocument.activeElement))),
  );
  await still();
  await fit();
  await choose(card("app.py::helper"), "hideCodeInCard");
  await card("app.py::helper").locator(".view-line").first().waitFor({ state: "detached" });

  await choose(row("function", "helper"), "copyPath");
  const line = app().split("\r\n").indexOf("def helper(y):") + 1;
  await until("the path on the clipboard", async () => (await clipboard()) === `app.py:${line}`);

  await choose(row("function", "uses"), "showDocs");
  await docs().getByRole("combobox", { name: "Doc" }).waitFor();
  await closeDocs();

  // a button of a card opens the code editor, and the entry of its menu does the same
  await fit();
  await card("app.py::helper").getByRole("button", { name: "Go to Code" }).click();
  await codeLine("def helper(y):").waitFor();
  await closeCode();
  await fit();
  await choose(card("app.py::helper"), "goToCode");
  await codeLine("def helper(y):").waitFor();
  await closeCode();
});

test("the entries of a call card, and of a context's header", async () => {
  await choose(row("function", "open"), "showCalls");
  await call("uses").first().waitFor();
  await still();
  await fit();
  await call("uses").click({ button: "right", position: { x: 40, y: 8 } });
  await entry("explore").waitFor();
  await picture("05-menu-of-a-call");
  await pick("expand");
  await call("inc").first().waitFor();
  await still();
  await fit();
  await choose(call("uses"), "collapse");
  await gone(call("inc"));
  await choose(call("uses"), "expand");
  await call("inc").first().waitFor();
  await still();
  await fit();

  await choose(call("helper"), "showCodeInCard");
  await call("helper").locator(".view-line").first().waitFor();
  await still();
  await fit();
  await choose(call("helper"), "hideCodeInCard");
  await call("helper").locator(".view-line").first().waitFor({ state: "detached" });
  await still();
  await fit();
  // one call site: the caller is shown, with the call marked
  await choose(call("helper"), "goToCallSite");
  await codeLine("def uses(x):").waitFor();
  await closeCode();
  await still();
  await fit();
  await choose(call("helper"), "copyPath");
  await until("the path of the callee", async () => /^app\.py:\d+$/.test(await clipboard()));
  await choose(call("uses"), "showDocs");
  await docs().getByRole("combobox", { name: "Doc" }).waitFor();
  await closeDocs();

  await fit();
  await choose(call("inc"), "addDoc");
  await title("What inc adds");
  await until("the ID line in lib.py", () => /"""ID: [0-9A-Z]+"""/.test(fs.readFileSync(path.join(project, "lib.py"), "utf8")));
  await docs().getByRole("combobox", { name: "Doc" }).waitFor();
  await closeDocs();

  const header = (kind: "main" | "explore") => sidebar().locator(`[data-vscode-context*='"contextKind":"${kind}"']`).first();
  await fit();
  await choose(call("uses"), "explore");
  await header("explore").waitFor();
  await choose(header("explore"), "closeContext");
  await gone(header("explore"));
  await choose(row("function", "open"), "showCalls");
  await call("uses").first().waitFor();
  await still();
  await fit();
  await choose(call("uses"), "explore");
  await header("explore").waitFor();
  await choose(header("main"), "closeOtherContexts");
  await gone(header("explore"));
});

test("the entries of the empty space, of the canvas and of the sidebar", async () => {
  await row("function", "helper").click();
  await card("app.py::helper").locator('[aria-selected="true"]').waitFor();
  await pane();
  await entry("fitView").waitFor();
  await picture("06-menu-of-the-empty-space");
  await page.keyboard.press("Escape");
  await gone(menu());

  // panned away, then fitted
  const box = (await page.locator("iframe.canvas").boundingBox())!;
  await page.mouse.move(box.x + 30, box.y + box.height - 200);
  await page.mouse.down();
  await page.mouse.move(box.x + 330, box.y + box.height - 300, { steps: 5 });
  await page.mouse.up();
  await still();
  const panned = await viewport();
  await pane();
  await pick("fitView");
  await until("the canvas to move back", async () => (await viewport()) !== panned);
  await still();

  await pane();
  await pick("clearSelection");
  await gone(sidebar().locator('[role="treeitem"][aria-selected="true"]'));

  await choose(row("class", "Box"), "focus");
  await card("app.py").waitFor({ state: "detached" });
  await pane();
  await pick("focusClear");
  await card("app.py").waitFor();

  await pane();
  await pick("collapseAll");
  await row("function", "uses").waitFor({ state: "detached" });
});

test("the sidebar's title and `⋯`, the keys of the menu and of Search", async () => {
  await choose(row("file", "app.py"), "expand");
  await row("function", "uses").waitFor();
  await seen();
  await page.locator('.head [data-command="vnoc.collapseAll"]').click();
  note("collapseAll");
  await row("function", "uses").waitFor({ state: "detached" });

  await fromTitle("structure", "search");
  const search = sidebar().getByRole("combobox", { name: "Search nodes" });
  const focused = () => search.evaluate((element) => element === element.ownerDocument.activeElement && element.ownerDocument.hasFocus());
  await until("the cursor in the box", focused);

  await row("file", "app.py").click();
  await page.keyboard.press("Shift+F10");
  await entry("expand").waitFor();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Escape");
  await gone(menu());
  assert.equal(await page.evaluate("document.activeElement.className"), "sidebar", "the keyboard is where it was");

  await canvas().locator(".react-flow__pane").click({ position: { x: 20, y: 500 } });
  await page.keyboard.press(process.platform === "darwin" ? "Meta+Alt+KeyN" : "Control+Alt+KeyN");
  await until("the cursor in the box again", focused);
  await search.press("Escape");
});

test("*Write ID*: on a node, on its row's button and in the row's menu", async () => {
  await choose(row("file", "app.py"), "expand");
  await row("function", "uses").waitFor();
  const lose = async () => {
    dropId("uses");
    await refresh();
    await attentionRow("uses").waitFor();
  };
  const back = async () => {
    await until("the ID line", () => idOf("uses") !== undefined);
    onlyCrlf(app());
    await refresh();
    await gone(attention());
    await closeMessages();
  };

  await lose();
  await attention().getByText("ID lost (1)").waitFor();
  await picture("07-id-lost");
  await choose(row("function", "uses"), "writeId");
  await back();

  await lose();
  await attentionRow("uses").getByRole("button", { name: "Write ID" }).click();
  note("writeId");
  await back();

  await lose();
  await choose(attentionRow("uses"), "writeId");
  await back();
});

test("a function renamed without its ID: *Open Docs*, *Relink…*, *Remove…*, *Restore*, *Attach Here*, *Remove All Missing*", async () => {
  await choose(row("function", "lonely"), "addDoc");
  await title("Nothing at all");
  await until("its ID line", () => idOf("lonely") !== undefined);
  await docs().getByRole("combobox", { name: "Doc" }).waitFor();
  await closeDocs();

  /** renames a function by hand and takes its ID line away */
  const rename = async (from: string, to: string) => {
    write(app().replace(idOf(from)!, "").replace(`def ${from}(`, `def ${to}(`));
    await refresh();
    await attentionRow(from).waitFor();
    await row("function", to).waitFor();
  };
  await rename("lonely", "alone");
  await attention().getByText("Missing (1)").waitFor();
  await picture("08-missing");

  await attentionRow("lonely").click();
  await docs().getByText("Nothing at all").first().waitFor();
  await closeDocs();
  await attentionRow("lonely").getByRole("button", { name: "Open Docs" }).click();
  note("openMissingDocs");
  await docs().getByText("Nothing at all").first().waitFor();
  await closeDocs();
  await choose(attentionRow("lonely"), "openMissingDocs");
  await docs().getByText("Nothing at all").first().waitFor();
  await closeDocs();

  await choose(attentionRow("lonely"), "relink");
  await modal().getByRole("combobox").fill("alone");
  await picture("09-relink");
  await modal().getByRole("combobox").press("Enter");
  await message("the docs of lonely are now on alone").waitFor();
  await until("the ID line on the new name", () => idOf("alone") !== undefined);
  onlyCrlf(app());
  await refresh();
  await gone(attention());
  await closeMessages();

  await rename("alone", "solo");
  // a second row, so that the view stays when the first is removed
  dropId("uses");
  await refresh();
  await attentionRow("uses").waitFor();
  await choose(attentionRow("alone"), "removeMissing");
  await modal().getByText("Remove the docs of alone?").waitFor();
  await picture("10-remove");
  await modal().getByRole("button", { name: "Remove" }).click();
  await gone(attentionRow("alone"));
  await closeMessages();

  await titleMenu("attention");
  await entry("restoreRemoved").waitFor();
  await pick("restoreRemoved");
  await modal().getByRole("option").filter({ hasText: "alone" }).click();
  await attentionRow("alone").waitFor();
  await choose(attentionRow("uses"), "writeId");
  await gone(attentionRow("uses"));
  await closeMessages();

  await choose(row("function", "solo"), "attachMissingDocHere");
  await modal().getByRole("option").filter({ hasText: "alone" }).click();
  await until("the ID line on solo", () => idOf("solo") !== undefined);
  await refresh();
  await gone(attention());
  await closeMessages();

  await rename("solo", "last");
  await titleMenu("attention");
  await entry("removeAllMissing").waitFor();
  await picture("11-menu-of-needs-attention");
  await pick("removeAllMissing");
  await modal().getByRole("button", { name: "Remove" }).click();
  await gone(attention());
  await closeMessages();
  await fromTitle("structure", "restoreRemoved");
  await modal().getByRole("option").first().click();
  await attentionRow("solo").waitFor();
  await choose(attentionRow("solo"), "removeMissing");
  await modal().getByRole("button", { name: "Remove" }).click();
  await gone(attention());
  await closeMessages();
});

const TOUR = "How a number is used";
const SECOND = "What helper does";

/** A finished tour, made with the command line. */
function tour(name: string, stops: [key: string, words: string][]): string {
  const id = /started (\S+)/.exec(cli(["tour", "start", "--title", name, "--question", "what happens", "--author", "test"]))![1];
  const line = app().split("\r\n").findIndex((l) => l.includes("helper(inc(x))")) + 1;
  stops.forEach(([key, words], at) => cli(["tour", "add", id, key, ...(at === 0 ? [] : ["--from", "s1", "--line", String(line)]), "--body-file", "-"], `${words}\n`));
  cli(["tour", "finish", id]);
  return id;
}

const tourRows = () => sidebar().locator('[data-section="tours"] [data-tour]');
const tourRow = (name: string) => tourRows().filter({ hasText: name });

/** The list of the tours, whatever the section shows. */
async function tourList(): Promise<void> {
  // the tour that is open closes here: what the last entry did is pictured before
  await seen();
  const section = sidebar().locator('[data-section="tours"]');
  const header = section.locator("button[aria-expanded]").first();
  if ((await header.getAttribute("aria-expanded")) === "false") await header.click();
  const playing = section.locator('[data-part="strip-playing"], [data-part="stop-playing"]');
  if (await shown(section.locator('[data-part="stop-playing"]'))) await section.locator('[data-part="stop-playing"]').click();
  await until("the list", async () => (await tourRows().count()) > 0 || (await playing.count()) === 0);
  // **All**: the rows of one node are not asked for again when only a title changes (the page's own rule, in VS Code too)
  const all = section.getByRole("group", { name: "Which tours" }).getByRole("button", { name: /^All/ });
  if (await shown(all)) await all.click();
}

let first: string;
let second: string;

test("*Show Tours* and *Ask for a Tour…*", async () => {
  await row("function", "uses").waitFor();
  first = tour(TOUR, [["app.py::uses", "It takes a number and hands it on."], ["app.py::helper", "The helper keeps it."], ["lib.py::inc", "And inc comes from lib."]]);
  // made now too: the core lists it when it is started again by the trust below, and it is the one to *Pin* later
  second = tour(SECOND, [["app.py::helper", "It gives back what it is given."]]);
  // a tour that somebody else wrote is counted on the rows when the structure changes
  write(`${app()}\r\n\r\ndef extra():\r\n    return 2\r\n`);
  await refresh();
  await row("function", "extra").waitFor();
  await until("the count on the row", async () => {
    await row("function", "uses").click({ button: "right", position: { x: 40, y: 8 } });
    await menu().waitFor();
    const there = (await entry("showTours").count()) === 1;
    if (!there) {
      await page.keyboard.press("Escape");
      await gone(menu());
    }
    return there;
  });
  await pick("showTours");
  await tourRow(TOUR).waitFor();

  await choose(row("function", "helper"), "tourAsk");
  const ask = canvas().locator('[data-part="ask-dialog"]');
  await ask.locator('[data-part="ask-about"]').filter({ hasText: "helper" }).waitFor();
  await picture("12-ask-for-a-tour");
  await seen();
  await ask.locator('[data-part="ask-cancel"]').click();
  await ask.waitFor({ state: "detached" });
});

test("*Not trusted*: a tour has no offer to commit; the foot trusts the folder, and then it has", async () => {
  await tourList();
  await tourRow(TOUR).click({ button: "right", position: { x: 40, y: 8 } });
  await entry("tourOpen").waitFor();
  await picture("13-menu-of-a-tour");
  await pick("tourOpen");
  await canvas().locator('[data-stage="cover"]').waitFor();
  await stage().getByText("this folder is not trusted").first().waitFor();
  assert.equal(await stage().getByRole("button", { name: "Commit and Pin…" }).count(), 0);
  await picture("14-a-tour-not-trusted");

  await page.getByRole("button", { name: "Not trusted" }).click();
  await modal().getByText("This needs programs that the folder can choose").waitFor();
  await picture("15-trust-this-folder");
  await modal().getByRole("button", { name: "Trust This Folder" }).click();
  await gone(page.getByRole("button", { name: "Not trusted" }));
  await stage().getByRole("button", { name: "Commit and Pin…" }).waitFor();
  await picture("16-a-tour-trusted");
  await seen();

  // the tour's item at the foot
  await page.locator("footer .tour").click();
  await modal().getByRole("option").filter({ hasText: "Stop Playing" }).waitFor();
  await picture("17-the-tour-at-the-foot");
  await modal().getByRole("option").filter({ hasText: "Stop Playing" }).click();
  await gone(page.locator("footer .tour"));
});

test("the entries of a tour's row and of its stops", async () => {
  await tourList();
  await choose(tourRow(TOUR), "tourOpen");
  await stage().getByRole("button", { name: /Start/ }).click();
  await stage().getByText("It takes a number and hands it on.").waitFor();

  const stop = (id: string) => sidebar().locator(`[data-stop="${id}"]`).first();
  await choose(stop("s2"), "tourRevealInMain");
  await sidebar().locator('[role="treeitem"][aria-selected="true"]').filter({ hasText: "helper" }).waitFor();
  await choose(stop("s2"), "tourGoToCode");
  await codeLine("def helper(y):").waitFor();
  await closeCode();
  await choose(stop("s1"), "tourShowDocs");
  await canvas().getByText("How uses works").first().waitFor();

  await tourList();
  await choose(tourRow(TOUR), "tourStartAgain");
  await canvas().locator('[data-stage="cover"]').waitFor();
  await tourList();
  await choose(tourRow(TOUR), "tourRevealRoot");
  await sidebar().locator('[role="treeitem"][aria-selected="true"]').filter({ hasText: "uses" }).waitFor();

  await choose(tourRow(TOUR), "tourRename");
  await modal().getByRole("heading", { name: "Rename the Tour" }).waitFor();
  await modal().locator("input").fill(`${TOUR}, again`);
  await modal().locator("input").press("Enter");
  await tourRow(`${TOUR}, again`).waitFor();

  const inProject = () => fs.existsSync(path.join(project, ".vnoc", "tours")) && fs.readdirSync(path.join(project, ".vnoc", "tours")).some((file) => file.includes(first));
  await closeMessages();
  await choose(tourRow(TOUR), "tourShare");
  await until("the tour's file in the project", inProject);
  await choose(tourRow(TOUR), "tourMakePrivate");
  await until("the tour's file is private again", () => !inProject());
  await closeMessages();

  await choose(tourRow(TOUR), "tourCopyId");
  await until("the id on the clipboard", async () => (await clipboard()) === first);
  await message(`Copied ${first}`).waitFor();
  await closeMessages();

  await choose(tourRow(TOUR), "tourAskAgain");
  const ask = canvas().locator('[data-part="ask-dialog"]');
  await ask.waitFor();
  await seen();
  await ask.locator('[data-part="ask-cancel"]').click();
  await ask.waitFor({ state: "detached" });
});

test("*Write IDs for Its Stops*, *Commit and Pin…*, *Pin* and *Delete*", async () => {
  await tourList();
  assert.equal(idOf("helper"), undefined);
  await choose(tourRow(TOUR), "tourWriteIds");
  await until("the IDs of the stops", () => idOf("helper") !== undefined);
  onlyCrlf(app());
  await page.locator(".notices .message").getByRole("button", { name: "Show Changes" }).click();
  await message("This is not in the browser yet.").waitFor();
  await picture("18-ids-written");
  await closeMessages();
  await refresh();

  const commits = () => git("rev-list", "--count", "HEAD").trim();
  const before = commits();
  await choose(tourRow(TOUR), "tourCommitAndPin");
  const dialog = canvas().locator('[data-part="pin-dialog"]');
  await dialog.locator('[data-part="pin-files"]').waitFor();
  await picture("19-commit-and-pin");
  await dialog.getByRole("button", { name: /Commit and Pin/ }).click();
  await until("the commit", () => commits() === String(Number(before) + 1));
  await dialog.waitFor({ state: "detached" });
  await closeMessages();

  // the files of the second tour's stop are committed with the first's: it can be pinned where it stands
  await tourList();
  await tourRow(SECOND).waitFor();
  await choose(tourRow(SECOND), "tourPin");
  await message(/Pinned at [0-9a-f]{7}/).waitFor();
  await closeMessages();

  await tourList();
  await choose(tourRow(SECOND), "tourDelete");
  await sidebar().locator('[data-part="undo"]').waitFor();
  await picture("20-a-tour-deleted");
  assert.ok(!cli(["tour", "list"]).includes(second));
});

test("the dividers move, and a reload is where it was, with the canvas's pan and zoom", async () => {
  await choose(row("function", "uses"), "showDocs");
  await page.locator("iframe.docs").waitFor();
  const width = async (pane: string) => Math.round((await page.locator(pane).boundingBox())!.width);
  const divider = (pane: "side" | "docs") => page.locator(`.divider[data-pane="${pane}"]`);
  assert.deepEqual([await width(".side"), await width("iframe.docs")], [300, 420]);

  /** drags a divider, over the frames */
  const drag = async (pane: "side" | "docs", by: number) => {
    const box = (await divider(pane).boundingBox())!;
    await page.mouse.move(box.x + box.width / 2, box.y + 300);
    await page.mouse.down();
    await page.mouse.move(box.x + by, box.y + 310, { steps: 8 });
    await page.mouse.up();
  };
  await drag("side", 80);
  assert.ok(Math.abs((await width(".side")) - 380) <= 2, String(await width(".side")));
  await drag("docs", -100);
  assert.ok(Math.abs((await width("iframe.docs")) - 520) <= 2, String(await width("iframe.docs")));
  await divider("docs").dblclick();
  assert.equal(await width("iframe.docs"), 420);
  await divider("docs").focus();
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  assert.equal(await width("iframe.docs"), 452);

  // panned and zoomed
  const box = (await page.locator("iframe.canvas").boundingBox())!;
  await page.mouse.move(box.x + 30, box.y + box.height - 200);
  await page.mouse.down();
  await page.mouse.move(box.x + 90, box.y + box.height - 260, { steps: 5 });
  await page.mouse.up();
  await canvas().getByRole("button", { name: /zoom out/i }).click();
  await still();
  const side = await width(".side");
  const where = await viewport();
  await picture("21-dividers-moved");
  await page.reload();
  await card("app.py").waitFor();
  await page.locator("iframe.docs").waitFor();
  await still();
  assert.deepEqual([await width(".side"), await width("iframe.docs")], [side, 452]);
  await until("the same pan and zoom", async () => (await viewport()) === where);
  await picture("22-after-a-reload");

  // in a window that became small all three are there
  await page.setViewportSize({ width: 800, height: 600 });
  const widths = [await width(".side"), await width("iframe.canvas"), await width("iframe.docs")];
  assert.ok(widths[0] >= 140 && widths[1] >= 200 && widths[2] >= 200 && widths[0] + widths[1] + widths[2] <= 800, String(widths));
  await page.screenshot({ path: path.join(out, "23-a-small-window.png") });
  await page.setViewportSize({ width: 1500, height: 900 });
});

test("every entry that the browser draws was chosen", () => {
  const menus = menusOf(JSON.parse(fs.readFileSync(path.join(ide, "..", "extension", "package.json"), "utf8")));
  const drawn = new Set(Object.values(menus).flat().map((item) => item.command).filter((command) => (MENU as readonly string[]).includes(command)));
  assert.deepEqual([...used].sort(), [...drawn].sort());
});
