import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as path from "node:path";
import { after, before, test } from "node:test";

import type { Frame, Page } from "playwright-core";

import { codePage, still } from "./inPage.mjs";
import { type Served, gitIn, pictures, served, until, vnocIn, write } from "./serve.ts";

// The code editor of the browser, in a real one: what opens it, what it shows of a function, a method, a class and a file in three languages, and what it does
// when the file changes; one picture for each (in `out/code/`). It needs what `ui.test.ts` needs.

// what runs in the page, declared here: the DOM's types would otherwise be there for the server's code too
declare const document: { activeElement: { className: string; closest(selector: string): unknown }; querySelector(selector: string): { dispatchEvent(event: unknown): boolean } | null };
declare const MouseEvent: new (type: string, how: object) => unknown;

const out = pictures("code");

const APP = `from lib import inc


class OrderService:
    """Takes orders."""

    def reserve_stock(self, order):
        """Holds the items."""
        for item in order.items:
            self.hold(item)

    def hold(self, item):
        return inc(item)


def helper(y):
    return inc(y)


def uses(x):
    first = helper(x)
    second = helper(first)
    return helper(second)
`;

const WEB = `export class Tiny { one(): number { return 1; } }

export function twice(n: number): number {
  const a = n + n;
  return a;
}
`;

const RUST = `pub struct Counter {
    n: u32,
}

impl Counter {
    pub fn bump(&mut self) -> u32 {
        self.n += 1;
        self.n
    }
}
`;

/** long enough to be scrolled */
const LONG = `def long():\n${Array.from({ length: 90 }, (_, i) => `    v${i} = ${i}\n`).join("")}    return v0\n`;

const TOUR = "How a number goes round";
const MANY = Array.from({ length: 20 }, (_, i) => `f${String(i).padStart(2, "0")}`);

let run: Served;
let project: string;
let address: string;
let page: Page;
/** every error the browser's console had */
const errors: string[] = [];
/** what the code editor said it shows, newest last */
const drawn: { node: string | null; path: string; firstLine: number; line: number }[] = [];

const at = (...parts: string[]) => path.join(project, ...parts);
/** what the pretend editors were given */
const started = () => path.join(run.tmp, "started");
const app = () => fs.readFileSync(at("app.py"), "utf8");
const sidebar = () => page.frameLocator("iframe.sidebar");
const canvas = () => page.frameLocator("iframe.canvas");
const docs = () => page.frameLocator("iframe.docs");
const code = () => page.frameLocator("iframe.code");
const row = (kind: string, name: string) => sidebar().getByRole("treeitem", { name: new RegExp(`^${kind} ${name.replaceAll(".", "\\.")},`) });
const card = (id: string) => canvas().locator(`.react-flow__node[data-id="${id}"]`);
const tab = (name: "Docs" | "Code") => page.getByRole("tab", { name });

const frameOf = async (name: string): Promise<Frame> => (await (await page.locator(`iframe.${name}`).elementHandle())!.contentFrame())!;
const read = async () => (await frameOf("code")).evaluate(codePage);

/** Waits until the code editor shows these crumbs and, on the screen, these lines of the file: the first number and the first text. */
async function shows(crumbs: string, first: number, text: string): Promise<void> {
  let seen: Awaited<ReturnType<typeof read>> | undefined;
  await until(`${crumbs} from line ${first}`, async () => {
    seen = await read();
    return seen.crumbs === crumbs && seen.sentence === null && seen.numbers[0] === String(first) && seen.lines[0]?.trim() === text.trim();
  }).catch((e) => assert.fail(`${String(e)}: ${JSON.stringify(seen)}`));
}

async function says(words: string): Promise<void> {
  await until(`the sentence ${words}`, async () => (await read()).sentence?.includes(words)).catch(async (e) => assert.fail(`${String(e)}: ${JSON.stringify(await read())} ${JSON.stringify(drawn.slice(-3))}`));
}

async function picture(name: string): Promise<void> {
  await (await frameOf("canvas")).evaluate(still);
  await page.screenshot({ path: path.join(out, `${name}.png`) });
  assert.deepEqual(errors, [], "no error in the browser's console");
}

/** A row's node is opened with ArrowRight. The click of some rows takes the keys to the canvas, as in VS Code; either of the two opens what was chosen. */
async function open(kind: string, name: string): Promise<void> {
  const expanded = async () => (await row(kind, name).getAttribute("aria-expanded")) === "true";
  await row(kind, name).click();
  await until(`${name} to be open`, async () => {
    if (await expanded()) return true;
    await page.waitForTimeout(200);
    await page.keyboard.press("ArrowRight");
    await page.waitForTimeout(200);
    return expanded();
  });
}

/** An entry of a row's menu, as a person picks it. */
async function choose(target: ReturnType<typeof row>, command: string): Promise<void> {
  await target.click({ button: "right", position: { x: 40, y: 8 } });
  await page.locator(`.menu [data-command="vnoc.${command}"]`).click();
}

before(async () => {
  fs.rmSync(out, { recursive: true, force: true });
  fs.mkdirSync(out, { recursive: true });
  run = await served("code");
  project = path.join(run.tmp, "shop");
  write(at("app.py"), APP);
  write(at("lib.py"), "def inc(n):\n    return n + 1\n");
  write(at("many.py"), MANY.map((name, i) => `def ${name}():\n    return ${i}\n`).join("\n\n"));
  write(at("long.py"), LONG);
  write(at("web", "ui", "tiny.ts"), WEB);
  write(at("Cargo.toml"), '[package]\nname = "shop"\nversion = "0.0.0"\nedition = "2021"\n\n[dependencies]\n');
  write(at("src", "lib.rs"), RUST);
  const git = gitIn(project);
  git.start();
  const vnoc = vnocIn(project);
  vnoc(["init"]);
  vnoc(["doc", "new", "app.py::uses", "--title", "Why uses", "--body-file", "-"], "It goes round three times.\n");
  // a link from the note to a file beside the code, by the way from the note's own folder
  write(at("README.md"), "# Shop\n");
  const note = fs.readdirSync(at(".vnoc", "nodes"), { recursive: true, encoding: "utf8" }).find((file) => file.endsWith(".md"))!;
  fs.appendFileSync(at(".vnoc", "nodes", note), `\nSee [the readme](${path.relative(path.dirname(at(".vnoc", "nodes", note)), at("README.md")).split(path.sep).join("/")}).\n`);
  const id = /started (\S+)/.exec(vnoc(["tour", "start", "--title", TOUR, "--question", "how a number goes round", "--author", "test"]))![1];
  vnoc(["tour", "add", id, "app.py::uses", "--body-file", "-"], "Three calls.\n");
  vnoc(["tour", "add", id, "app.py::helper", "--from", "s1", "--line", String(APP.split("\n").indexOf("    second = helper(first)") + 1), "--body-file", "-"], "The second one.\n");
  vnoc(["tour", "finish", id]);
  git.all("fixture");

  // pretend editors, before the real ones on the PATH: they write down what they are given
  for (const name of ["code", "cursor"]) {
    write(path.join(run.tmp, "bin", name), `#!/bin/sh\n{ echo ${name}; for a in "$@"; do printf '%s\\n' "$a"; done; } >> '${started()}'\n`);
    fs.chmodSync(path.join(run.tmp, "bin", name), 0o755);
  }
  process.env.PATH = `${path.join(run.tmp, "bin")}${path.delimiter}${process.env.PATH}`;

  address = await run.open(project);
  const context = await run.browser.newContext({ viewport: { width: 1500, height: 900 }, reducedMotion: "reduce" });
  page = await context.newPage();
  page.on("console", (message) => void (message.type() === "error" && errors.push(`${message.text()} (${message.location().url})`)));
  page.on("pageerror", (error) => errors.push(error.stack ?? error.message));
  page.on("websocket", (socket) =>
    socket.on("framesent", ({ payload }) => {
      const sent = JSON.parse(String(payload)) as { page?: string; message?: { type: string } };
      if (sent.page === "code" && sent.message?.type === "codeDrawn") drawn.push(sent.message as never);
    }),
  );
  await page.goto(address);
  await row("file", "app.py").waitFor();
});

after(async () => {
  await run?.end();
});

test("a click never opens the code editor; Go to Code does, and it shows the function and nothing else", async () => {
  await open("file", "app.py");
  await row("function", "uses").click();
  await card("app.py::uses").waitFor();
  assert.equal(await page.locator("iframe.code").count(), 0);
  await choose(row("function", "uses"), "goToCode");
  await shows("app.py › uses", 20, "def uses(x):");
  assert.deepEqual((await read()).numbers, ["20", "21", "22", "23", "24"]);
  assert.deepEqual([drawn.at(-1)!.node, drawn.at(-1)!.path, drawn.at(-1)!.firstLine, drawn.at(-1)!.line], ["app.py::uses", "app.py", 20, 20]);
  assert.equal(await tab("Code").getAttribute("aria-selected"), "true");
  await until("the keyboard in the code", () => page.evaluate(() => document.activeElement.className === "code"));
  await picture("01-a-function");
});

test("it follows the selection: a method, a class, a file, and a folder that changes nothing", async () => {
  await open("class", "OrderService");
  await row("function", "reserve_stock").click();
  await shows("app.py › OrderService › reserve_stock", 7, "def reserve_stock(self, order):");
  assert.equal((await read()).lines[1].trim(), '"""Holds the items."""');
  await picture("02-a-method");
  await row("class", "OrderService").click();
  await shows("app.py › OrderService", 4, "class OrderService:");
  await picture("03-a-class");
  await row("file", "app.py").click();
  await shows("app.py", 1, "from lib import inc");
  await picture("04-a-file");
  await row("function", "helper").click();
  await shows("app.py › helper", 16, "def helper(y):");
  await row("folder", "web").click();
  await page.waitForTimeout(500);
  await shows("app.py › helper", 16, "def helper(y):");
});

test("TypeScript and Rust: a class and its method of one line, and a method of an impl", async () => {
  await open("folder", "web");
  await open("folder", "ui");
  await open("file", "tiny.ts");
  await open("class", "Tiny");
  await row("function", "one").click();
  await shows("web › ui › tiny.ts › Tiny › one", 1, "one(): number { return 1; }");
  await row("class", "Tiny").click();
  await shows("web › ui › tiny.ts › Tiny", 1, "export class Tiny { one(): number { return 1; } }");
  await row("function", "twice").click();
  await shows("web › ui › tiny.ts › twice", 3, "export function twice(n: number): number {");
  await picture("05-typescript");
  await open("folder", "src");
  await open("file", "lib.rs");
  await open("class", "impl Counter");
  await row("function", "bump").click();
  await shows("src › lib.rs › impl Counter › bump", 6, "pub fn bump(&mut self) -> u32 {");
  await picture("06-rust");
});

const line = () => drawn.at(-1)!.line;
const call = (name: string) => canvas().locator(`.react-flow__node[data-id^='call:']`).filter({ hasText: name }).first();
const codeLine = (text: string) => code().locator(".view-line").filter({ hasText: text }).first();
const closeCode = async () => {
  await page.getByRole("button", { name: "Close the code editor" }).click();
  await page.locator("iframe.code").waitFor({ state: "detached" });
};

/** All the cards in the canvas's view, when the canvas has stopped moving: a card that is not in the view is not drawn. */
async function fit(wanted: ReturnType<typeof card>): Promise<void> {
  await until("the card in the view", async () => {
    await (await frameOf("canvas")).evaluate(still);
    await canvas().getByRole("button", { name: /fit view/i }).click();
    await (await frameOf("canvas")).evaluate(still);
    return wanted.isVisible();
  });
}

test("from a card, a call card, a search and a tour's stop", async () => {
  await closeCode();
  await row("function", "helper").click();
  await fit(card("app.py::helper"));
  await card("app.py::helper").getByRole("button", { name: "Go to Code" }).click();
  await shows("app.py › helper", 16, "def helper(y):");

  await choose(row("function", "uses"), "showCalls");
  await fit(call("helper"));
  // a call card is the function it calls
  await row("file", "app.py").click();
  await shows("app.py", 1, "from lib import inc");
  await fit(call("helper"));
  await call("helper").click({ position: { x: 80, y: 12 } });
  await shows("app.py › helper", 16, "def helper(y):");
  await picture("07-a-call-card");

  const search = sidebar().getByRole("combobox", { name: "Search nodes" });
  await search.fill("reserve");
  await sidebar().getByRole("option", { name: /reserve_stock/ }).first().click();
  await shows("app.py › OrderService › reserve_stock", 7, "def reserve_stock(self, order):");
  await picture("08-from-a-search");
  await search.fill("");

  const section = sidebar().locator('[data-section="tours"]');
  const header = section.locator("button[aria-expanded]").first();
  if ((await header.getAttribute("aria-expanded")) === "false") await header.click();
  await section.getByText(TOUR).first().click();
  const stage = canvas().locator("[data-stage]");
  await stage.getByRole("button", { name: /Start/ }).click();
  await stage.getByText("Three calls.").waitFor();
  await choose(sidebar().locator('[data-stop="s2"]').first() as never, "tourGoToCode");
  await shows("app.py › helper", 16, "def helper(y):");
  await picture("09-from-a-tour-stop");
});

test("the crumbs show their node and select it", async () => {
  await row("function", "reserve_stock").click();
  await shows("app.py › OrderService › reserve_stock", 7, "def reserve_stock(self, order):");
  await code().getByRole("button", { name: "OrderService" }).click();
  await shows("app.py › OrderService", 4, "class OrderService:");
  await sidebar().locator('[role="treeitem"][aria-selected="true"]').filter({ hasText: "OrderService" }).waitFor();
  await code().getByRole("button", { name: "app.py" }).click();
  await shows("app.py", 1, "from lib import inc");
  await sidebar().locator('[role="treeitem"][aria-selected="true"]').filter({ hasText: "app.py" }).waitFor();
});

test("*Go to Call Site…*: one site marked, several moved through with the arrows", async () => {
  await row("function", "uses").click();
  await shows("app.py › uses", 20, "def uses(x):");
  await fit(call("helper"));
  await row("function", "helper").click();
  await shows("app.py › helper", 16, "def helper(y):");
  await fit(call("helper"));
  await choose(call("helper") as never, "goToCallSite");
  const list = page.locator('[aria-modal="true"]');
  await list.getByRole("option").first().waitFor();
  assert.equal(await list.getByRole("option").count(), 3);
  await shows("app.py › uses", 20, "def uses(x):");
  await until("the first site", () => line() === 22);
  await until("it is marked", async () => (await read()).selected > 0);
  await picture("10-call-sites-the-first");
  await page.keyboard.press("ArrowDown");
  await until("the second site", () => line() === 23);
  await page.keyboard.press("ArrowDown");
  await until("the third site", () => line() === 24);
  // the list keeps the keyboard while it is moved through
  assert.equal(await page.evaluate(() => document.activeElement.closest('[aria-modal="true"]') !== null), true);
  await picture("11-call-sites-the-third");
  await page.keyboard.press("Escape");
  await list.waitFor({ state: "detached" });
});

test("a function that is open, changed above it, in it, deleted and renamed: the cursor and the scroll stay", async (t) => {
  await open("file", "long.py");
  await row("function", "long").click();
  await shows("long.py › long", 1, "def long():");
  // scroll, and put the cursor on a line
  const box = (await page.locator("iframe.code").boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await until("it to scroll", async () => {
    await page.mouse.wheel(0, 120);
    await page.waitForTimeout(100);
    return Number((await read()).numbers[0]) > 20;
  });
  await codeLine("v45 = 45").click();
  await until("the cursor", () => line() === 47);
  const where = async () => ({ top: (await read()).lines[0].trim(), first: (await read()).numbers[0], cursor: line() });
  const before = await where();
  await picture("12-before-a-change");

  write(at("long.py"), `import os\n\n\n${LONG}`);
  // Monaco draws a frame after it is told: the screen is waited for
  await until("the numbers to move", async () => (await where()).cursor === before.cursor + 3 && Number((await where()).first) === Number(before.first) + 3);
  const above = await where();
  assert.equal(above.top, before.top);
  await picture("13-changed-above");

  write(at("long.py"), `import os\n\n\n${LONG.replace("    v2 = 2\n", "    v2 = 2\n    added = True\n")}`);
  await until("the line in it", async () => (await where()).cursor === above.cursor + 1 && Number((await where()).first) === Number(above.first) + 1);
  assert.equal((await where()).top, before.top);
  await picture("14-changed-in-it");
  t.diagnostic(`scroll and cursor: ${JSON.stringify(before)}, above ${JSON.stringify(above)}, in ${JSON.stringify(await where())}`);

  write(at("long.py"), "import os\n");
  await says("long is not in the code any more.");
  await picture("15-deleted");
  await code().getByRole("button", { name: "Show the File" }).click();
  await shows("long.py", 1, "import os");

  write(at("long.py"), LONG);
  await row("function", "long").waitFor();
  await row("function", "long").click();
  // it is where it was left
  await until("long again", async () => {
    const now = await read();
    return now.crumbs === "long.py › long" && now.sentence === null && Number(now.numbers[0]) > 20;
  });
  write(at("long.py"), LONG.replace("def long():", "def longer():"));
  await says("long is not in the code any more.");
  await picture("16-renamed");
});

test("find, fold, the matching bracket, the same word, and go to a line of the file", async () => {
  await row("class", "OrderService").click();
  await shows("app.py › OrderService", 4, "class OrderService:");
  const find = code().locator(".find-widget");
  // with the keyboard on a crumb, not in the code
  await code().getByRole("button", { name: "app.py" }).focus();
  await page.keyboard.press(process.platform === "darwin" ? "Meta+f" : "Control+f");
  await find.waitFor();
  await page.keyboard.type("self");
  await until("the found words", async () => (await read()).found >= 3);
  await picture("17-find");
  await page.keyboard.press("Escape");

  await codeLine("def hold(self, item):").click();
  const folding = code().locator(".margin-view-overlays .codicon-folding-expanded");
  await code().locator(".margin").first().hover();
  const count = (await read()).lines.length;
  await folding.nth(1).click();
  await until("a fold", async () => (await read()).lines.length < count);
  await picture("18-folded");
  await code().locator(".margin-view-overlays .codicon-folding-collapsed").first().click();
  await until("the fold to open", async () => (await read()).lines.length === count);

  await codeLine("return inc(item)").click();
  await page.keyboard.press("End");
  await until("the bracket and its pair", async () => (await read()).brackets >= 2);
  await codeLine("for item in order.items").getByText("item", { exact: true }).first().click();
  await until("the same word", async () => (await read()).words >= 2);
  await picture("19-brackets-and-words");

  const box = code().getByRole("textbox", { name: "Line of the file" });
  const go = async (to: string) => {
    await page.keyboard.press("Control+g");
    await box.waitFor();
    await box.fill(to);
    await box.press("Enter");
  };
  await go("13");
  await until("line 13", () => line() === 13);
  await box.waitFor({ state: "detached" });
  await go("999");
  await code().getByRole("alert").filter({ hasText: "There is no line 999: the file has" }).waitFor();
  await picture("20-no-such-line");
  await box.press("Escape");
  await go("22");
  await shows("app.py", 1, "from lib import inc");
  await until("line 22", () => line() === 22);
  await picture("21-a-line-outside");
});

test("Docs and code: two tabs; each keeps where it was; a click brings neither to the front", async () => {
  await row("function", "long").count();
  await choose(row("function", "uses"), "showDocs");
  await docs().getByRole("combobox", { name: "Doc" }).waitFor();
  assert.equal(await tab("Docs").getAttribute("aria-selected"), "true");
  await picture("22-docs-in-front");
  await row("function", "helper").click();
  await page.waitForTimeout(500);
  assert.equal(await tab("Docs").getAttribute("aria-selected"), "true", "a click brings nothing to the front");
  await tab("Code").click();
  await shows("app.py › helper", 16, "def helper(y):");
  await row("class", "OrderService").click();
  await shows("app.py › OrderService", 4, "class OrderService:");
  await tab("Docs").click();
  await tab("Code").click();
  await shows("app.py › OrderService", 4, "class OrderService:");
  await picture("23-code-in-front");

  await page.reload();
  await shows("app.py › OrderService", 4, "class OrderService:");
  assert.equal(await tab("Code").getAttribute("aria-selected"), "true");
  await page.locator("iframe.docs").waitFor({ state: "attached" });
  await picture("24-the-tab-loaded-again");

  await run.stop();
  await page.getByText("V-NOC stopped", { exact: false }).first().waitFor();
  address = await run.open(project);
  await page.goto(address);
  await shows("app.py › OrderService", 4, "class OrderService:");
  // what the browser says of a server that was stopped, while the tab tries again, is its own
  for (let i = errors.length - 1; i >= 0; i--) if (errors[i].includes("ERR_CONNECTION_REFUSED")) errors.splice(i, 1);
  await picture("25-the-server-again");
});

test("find and go to line, open, in both themes", async () => {
  await codeLine("class OrderService:").click();
  await page.keyboard.press(process.platform === "darwin" ? "Meta+f" : "Control+f");
  await code().locator(".find-widget").waitFor();
  await page.keyboard.type("item");
  for (const theme of ["dark", "light"] as const) {
    await page.emulateMedia({ colorScheme: theme });
    await page.waitForTimeout(700);
    await picture(`26-find-${theme}`);
  }
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+g");
  await code().getByRole("textbox", { name: "Line of the file" }).waitFor();
  for (const theme of ["dark", "light"] as const) {
    await page.emulateMedia({ colorScheme: theme });
    await page.waitForTimeout(700);
    await picture(`27-go-to-line-${theme}`);
  }
  await page.keyboard.press("Escape");
});

test("twenty functions clicked quickly: the last one is shown, and how long a click takes", async (t) => {
  await open("file", "many.py");
  const took = async (name: string, number: number) => {
    const from = Date.now();
    await row("function", name).click();
    await shows(`many.py › ${name}`, number, `def ${name}():`);
    return Date.now() - from;
  };
  const first: number[] = [];
  const again: number[] = [];
  for (const [i, name] of MANY.slice(0, 5).entries()) first.push(await took(name, i * 4 + 1));
  for (const [i, name] of MANY.slice(0, 5).entries()) again.push(await took(name, i * 4 + 1));
  t.diagnostic(`from a click in the tree to its code: the first time ${first.join(", ")} ms, again ${again.join(", ")} ms`);
  for (const name of MANY) await row("function", name).click({ delay: 0 });
  await shows("many.py › f19", 77, "def f19():");
  await page.waitForTimeout(1500);
  await shows("many.py › f19", 77, "def f19():");
  await picture("28-twenty-clicks");
});

test("*Open in …*: the one used last is the button, the others are in its list", { skip: process.platform === "win32" }, async () => {
  await codeLine("return 19").click();
  await until("the cursor", () => line() === 78);
  const given = () => (fs.existsSync(started()) ? fs.readFileSync(started(), "utf8").split("\n") : []);
  await page.getByRole("button", { name: "Open in VS Code" }).click();
  await until("the editor", () => given().length === 5);
  assert.deepEqual(given(), ["code", project, "--goto", `${at("many.py")}:78`, ""]);
  await page.getByRole("button", { name: "Open in another editor" }).click();
  await picture("29-open-in");
  await page.locator('.menu [data-command="cursor"]').click();
  await until("the other editor", () => given().length === 9);
  assert.deepEqual(given().slice(4), ["cursor", project, "--goto", `${at("many.py")}:78`, ""]);
  await page.getByRole("button", { name: "Open in Cursor" }).waitFor();
});

test("a file that is no text, and one that is too large, each have their sentence", async () => {
  fs.writeFileSync(at("bin.py"), "x = 1\0\n");
  fs.writeFileSync(at("huge.py"), `# ${"x".repeat(5 * 1024 * 1024)}\n`);
  await row("file", "bin.py").click();
  await says("is not a text file.");
  await picture("30-not-text");
  await row("file", "huge.py").click();
  await says("is too large to show: it has more than 5 MB.");
  await picture("31-too-large");
});

test("a doc's link and its *Open in Editor* show the file; a file that is not in the tree is read again when its tab comes to the front", async () => {
  await row("function", "uses").click();
  await choose(row("function", "uses"), "showDocs");
  await docs().getByRole("link", { name: "the readme" }).click();
  await shows("README.md", 1, "# Shop");
  assert.equal(await tab("Code").getAttribute("aria-selected"), "true");
  await picture("32-a-link-of-a-doc");

  // nothing watches it: a change is seen when the tab is in front again
  await tab("Docs").click();
  write(at("README.md"), "# Shop, again\n");
  await tab("Code").click();
  await shows("README.md", 1, "# Shop, again");

  await tab("Docs").click();
  await docs().getByRole("button", { name: "Open in Editor" }).click();
  await until("the doc's own file", async () => (await read()).crumbs.startsWith(".vnoc › nodes"));
  await picture("33-a-doc-in-the-editor");
});

test("typing in it writes nothing until a save, and the browser's own menu is there", async () => {
  await row("function", "helper").click();
  await tab("Code").click();
  await shows("app.py › helper", 16, "def helper(y):");
  const before = app();
  await codeLine("return inc(y)").click();
  await page.keyboard.press("End");
  await page.keyboard.type("zzz");
  const discard = code().getByRole("button", { name: "Discard", exact: true });
  await discard.waitFor();
  await page.waitForTimeout(300);
  assert.equal(app(), before);
  const kept = await (await frameOf("code")).evaluate(() => document.querySelector(".view-line")!.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })));
  assert.ok(kept, "nothing stops the browser's menu");
  await discard.click();
  await discard.waitFor({ state: "hidden" });
  await until("the file's text again", async () => (await read()).lines.map((l) => l.trim()).join("\n") === "def helper(y):\nreturn inc(y)");
  assert.equal(app(), before);
});

test("a node that was clicked is the one shown after the tab, or the server, comes back, whatever was written above it meanwhile", async () => {
  await open("file", "many.py");
  await choose(row("function", "f03"), "goToCode");
  await row("function", "f02").click();
  await shows("many.py › f02", 9, "def f02():");
  await row("function", "f03").click();
  await shows("many.py › f03", 13, "def f03():");

  const above = "def new_one():\n    return 1\n\n\ndef new_two():\n    return 2\n\n\n";
  write(at("many.py"), above + fs.readFileSync(at("many.py"), "utf8"));
  await shows("many.py › f03", 21, "def f03():");
  await page.reload();
  await shows("many.py › f03", 21, "def f03():");
  await picture("28-loaded-again-after-a-change-above");

  await run.stop();
  await page.getByText("V-NOC stopped", { exact: false }).first().waitFor();
  write(at("many.py"), above + fs.readFileSync(at("many.py"), "utf8").replaceAll("new_", "more_"));
  address = await run.open(project);
  await page.goto(address);
  await shows("many.py › f03", 29, "def f03():");
  for (let i = errors.length - 1; i >= 0; i--) if (errors[i].includes("ERR_CONNECTION_REFUSED")) errors.splice(i, 1);
  await picture("29-the-server-again-after-a-change-above");
});

test("a function that comes back is where it was left, also when its file was read by the old lines", async () => {
  // the code editor's "the index changed" can be held back: its file is then read again by a tree that is older than the file, as on a slow computer
  let held: (() => void)[] | null = null;
  await page.routeWebSocket(/.*/, (ws) => {
    const server = ws.connectToServer();
    server.onMessage((message) => {
      const sent = JSON.parse(String(message)) as { to?: string; message?: { name?: string } };
      if (held && sent.to === "code" && sent.message?.name === "indexChanged") held.push(() => ws.send(message));
      else ws.send(message);
    });
  });
  write(at("long.py"), LONG);
  await page.reload();
  await open("file", "long.py");
  await row("function", "long").click();
  await shows("long.py › long", 1, "def long():");

  /** the function's first line that is on the screen */
  const top = async () => Number((await read()).numbers[0]);
  const scroll = async (by: number, enough: (line: number) => boolean) => {
    const box = (await page.locator("iframe.code").boundingBox())!;
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await until("it to scroll", async () => {
      await page.mouse.wheel(0, by);
      await page.waitForTimeout(100);
      return enough(await top());
    });
    await page.waitForTimeout(300);
  };
  const back = async (left: number) => {
    await until("the function again", async () => {
      const now = await read();
      return now.crumbs === "long.py › long" && now.sentence === null && now.lines.length > 5;
    });
    await until(`line ${left} again`, async () => (await top()) === left).catch(async (e) => assert.fail(`${String(e)}: ${JSON.stringify(await read())}`));
  };
  /** the function is taken out of its file; the code editor reads the new file by the old lines, and only then hears of the index */
  const takeOut = async () => {
    held = [];
    write(at("long.py"), "import os\n");
    await until("the new file by the old lines", async () => (await read()).lines[0]?.trim() === "import os");
    await until("the index to have something to say", () => held!.length > 0);
    const let_go = held;
    held = null;
    let_go.forEach((send) => send());
    await says("long is not in the code any more.");
  };

  await scroll(120, (line) => line > 20);
  await codeLine("v45 = 45").click();
  const left = await top();
  assert.ok(left > 20, `scrolled: ${left}`);

  // written back while the sentence is there
  await takeOut();
  write(at("long.py"), LONG);
  await back(left);

  // *Show the File* first, and then its row
  await takeOut();
  await code().getByRole("button", { name: "Show the File" }).click();
  await shows("long.py", 1, "import os");
  write(at("long.py"), LONG);
  await row("function", "long").waitFor();
  await row("function", "long").click();
  await back(left);

  // a place that the reader has left is not gone back to: changed, scrolled, changed back
  write(at("long.py"), LONG.replace("    v2 = 2\n", "    v2 = 2\n    added = True\n"));
  await until("the change", async () => (await top()) === left + 1);
  await scroll(-120, (line) => line < left - 5);
  const moved = await top();
  write(at("long.py"), LONG);
  await until("the change back", async () => (await top()) === moved - 1);
  await page.waitForTimeout(500);
  assert.equal(await top(), moved - 1);
  await picture("34-where-it-was-left");
});
