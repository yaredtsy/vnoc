import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";
import { after, before, test } from "node:test";

import { type BrowserContext, type Frame, type Locator, type Page, chromium } from "playwright-core";

import { still } from "./inPage.mjs";
import { type Served, gitIn, pictures, served, until, vnocIn, write } from "./serve.ts";

// Writing in the browser, in a real one: a function and a method in a card in three languages, a note and an HTML doc, the file changed under a draft in each
// way, the question about an `ID:`, a formatter, the ends a draft must come through and how much typing each costs; one picture for each (in `out/edit/`).
// It needs what `ui.test.ts` needs. Every file it writes is in a temporary folder of its own.

declare const navigator: { clipboard: { readText(): Promise<string> } };
declare const document: { activeElement: { textContent: string } };

const out = pictures("edit");
const ID = "0Q8V5W4T2F7KX9M3B6D1RZ4H7K";

const APP = `def helper(y):
    return y + 1


def uses(x):
    return helper(x)


class OrderService:
    def hold(self, item):
        return item


def keeper():
    """Keeps its ID.

    ID: ${ID}
    """
    return 1
`;
const WEB = `export function twice(n: number): number {
  return n + n;
}

export class Tiny {
  one(): number {
    return 1;
  }
}
`;
const RUST = `pub fn double(n: u32) -> u32 {
    n + n
}

pub struct Counter {
    n: u32,
}

impl Counter {
    pub fn bump(&mut self) -> u32 {
        self.n += 1;
        self.n
    }
}
`;
/** a byte order mark, CRLF, tabs and no newline at the end: every byte of it outside what is typed stays */
const WIN = "\ufeffdef tabbed(a):\r\n\treturn a\r\n\r\n\r\ndef last():\r\n\treturn 2";
const CONF = `def target(a):
    return a + 100
`;
const FMT = `def shaped(y):
    return y+1
`;
const CALLS = `def callee(n):
    return n


def caller(n):
    return callee(n)
`;
const LOSS = `def kept(a):
    return a
`;

let run: Served;
let project: string;
let context: BrowserContext;
let page: Page;
/** every error the browser's console had, but those of a line that was down on purpose */
const errors: string[] = [];
let away = false;
/** what is said at the end: the times */
const measured: string[] = [];

const at = (...parts: string[]) => path.join(project, ...parts);
const bytes = (file: string) => fs.readFileSync(at(file));
const text = (file: string) => fs.readFileSync(at(file), "utf8");

/** `app.py` as the command line left it: the doc on `uses` put an `ID:` line there */
let app = "";
const sidebar = (tab = page) => tab.frameLocator("iframe.sidebar");
const canvas = (tab = page) => tab.frameLocator("iframe.canvas");
const docs = (tab = page) => tab.frameLocator("iframe.docs");
const row = (kind: string, name: string, tab = page) => sidebar(tab).getByRole("treeitem", { name: new RegExp(`^${kind} ${name.replaceAll(".", "\\.")},`) });
const card = (id: string, tab = page) => canvas(tab).locator(`.react-flow__node[data-id="${id}"]`);
const line = (of: Locator, words: string) => of.locator(".view-line").filter({ hasText: words }).first();
/** Every process below this one: a server that is killed is not there to say which were its own. */
function below(pid: number): number[] {
  const rows = execFileSync("ps", ["-A", "-o", "pid=,ppid="], { encoding: "utf8" }).split("\n").flatMap((row) => (row.trim() ? [row.trim().split(/\s+/).map(Number)] : []));
  const found = [pid];
  for (let i = 0; i < found.length; i++) found.push(...rows.filter(([, parent]) => parent === found[i]).map(([child]) => child));
  return found.slice(1);
}
const alive = (pid: number) => {
  try {
    return process.kill(pid, 0);
  } catch {
    return false;
  }
};
const saveButton = (of: Locator) => of.getByRole("button", { name: /^Save \(/ });
const discardButton = (of: Locator) => of.getByRole("button", { name: "Discard" });
const chip = (tab = page) => canvas(tab).getByText(/unsaved drafts?$/);

const frameOf = async (name: string, tab = page): Promise<Frame> => (await (await tab.locator(`iframe.${name}`).elementHandle())!.contentFrame())!;

function watch(tab: Page): Page {
  tab.on("console", (message) => void (message.type() === "error" && !away && errors.push(`${message.text()} (${message.location().url})`)));
  tab.on("pageerror", (error) => void (away || errors.push(error.stack ?? error.message)));
  return tab;
}

async function picture(name: string, tab = page): Promise<void> {
  if ((await tab.locator("iframe.canvas").count()) > 0) await (await frameOf("canvas", tab)).evaluate(still);
  await tab.screenshot({ path: path.join(out, `${name}.png`) });
  assert.deepEqual(errors, [], "no error in the browser's console");
}

/** Opens the rows on the way to one: each `[kind, name]` of the way, from the top. */
async function reveal(way: [string, string][], tab = page): Promise<void> {
  for (const [kind, name] of way.slice(0, -1)) {
    const node = row(kind, name, tab);
    const expanded = async () => (await node.getAttribute("aria-expanded")) === "true";
    await until(`${name} to be open`, async () => {
      if (await expanded()) return true;
      await node.click();
      await tab.waitForTimeout(150);
      if (!(await expanded())) await tab.keyboard.press("ArrowRight");
      await tab.waitForTimeout(150);
      return expanded();
    });
  }
  await row(...way.at(-1)!, tab).click();
}

/** The card of a node, in view, with its code. */
async function coded(id: string, way: [string, string][], tab = page): Promise<Locator> {
  await reveal(way, tab);
  const node = card(id, tab);
  await node.waitFor();
  await (await frameOf("canvas", tab)).evaluate(still);
  const open = node.getByRole("button", { name: "Code in Card", exact: true });
  if ((await open.count()) > 0) await open.click();
  await node.locator(".view-line").first().waitFor();
  await (await frameOf("canvas", tab)).evaluate(still);
  return node;
}

const HELPER: [string, [string, string][]] = ["app.py::helper", [["file", "app.py"], ["function", "helper"]]];
const HOLD: [string, [string, string][]] = ["app.py::OrderService.hold", [["file", "app.py"], ["class", "OrderService"], ["function", "hold"]]];
const KEEPER: [string, [string, string][]] = ["app.py::keeper", [["file", "app.py"], ["function", "keeper"]]];
const TWICE: [string, [string, string][]] = ["web/tiny.ts::twice", [["folder", "web"], ["file", "tiny.ts"], ["function", "twice"]]];
const ONE: [string, [string, string][]] = ["web/tiny.ts::Tiny.one", [["folder", "web"], ["file", "tiny.ts"], ["class", "Tiny"], ["function", "one"]]];
const DOUBLE: [string, [string, string][]] = ["src/lib.rs::double", [["folder", "src"], ["file", "lib.rs"], ["function", "double"]]];
const BUMP: [string, [string, string][]] = ["src/lib.rs::Counter::bump", [["folder", "src"], ["file", "lib.rs"], ["class", "impl Counter"], ["function", "bump"]]];
const TABBED: [string, [string, string][]] = ["win.py::tabbed", [["file", "win.py"], ["function", "tabbed"]]];
const TARGET: [string, [string, string][]] = ["conf.py::target", [["file", "conf.py"], ["function", "target"]]];
const SHAPED: [string, [string, string][]] = ["fmt.py::shaped", [["file", "fmt.py"], ["function", "shaped"]]];
const KEPT: [string, [string, string][]] = ["loss.py::kept", [["file", "loss.py"], ["function", "kept"]]];

/** Puts the caret at the end of a line of the editor and types. */
async function typeAt(of: Locator, words: string, typed: string, tab = page): Promise<void> {
  await line(of, words).click();
  await tab.keyboard.press("End");
  await tab.keyboard.type(typed);
}

/** Waits until the card has no draft and takes typing again. */
async function writable(of: Locator): Promise<void> {
  await until("the card to be writable again", async () => (await discardButton(of).count()) === 0 && (await of.locator("textarea").first().getAttribute("readonly")) === null && (await of.getByText(/^Saving /).count()) === 0);
}

/** Saves what is typed and waits for the file and the card. The milliseconds until the card takes typing again. */
async function saved(of: Locator, file: string, wanted: Buffer | string, how: "key" | "button" = "key", tab = page): Promise<number> {
  const asked = Date.now();
  if (how === "key") await tab.keyboard.press(process.platform === "darwin" ? "Meta+s" : "Control+s");
  else await saveButton(of).click();
  await writable(of);
  const took = Date.now() - asked;
  await until(`${file} to be written`, () => bytes(file).equals(Buffer.from(wanted)));
  return took;
}

const newTab = async (address: string) => {
  const tab = watch(await context.newPage());
  await tab.goto(address);
  await row("file", "app.py", tab).waitFor();
  return tab;
};

before(async () => {
  fs.rmSync(out, { recursive: true, force: true });
  fs.mkdirSync(out, { recursive: true });
  run = await served("edit");
  project = path.join(run.tmp, "shop");
  assert.ok(project.startsWith(run.tmp) && fs.statSync(run.tmp).isDirectory(), "the test writes in its own temporary folder");
  write(at("app.py"), APP);
  write(at("web", "tiny.ts"), WEB);
  write(at("src", "lib.rs"), RUST);
  write(at("Cargo.toml"), '[package]\nname = "shop"\nversion = "0.0.0"\nedition = "2021"\n\n[dependencies]\n');
  write(at("win.py"), WIN);
  write(at("conf.py"), CONF);
  write(at("fmt.py"), FMT);
  write(at("loss.py"), LOSS);
  write(at("calls.py"), CALLS);
  const git = gitIn(project);
  git.start();
  const vnoc = vnocIn(project);
  vnoc(["init"]);
  vnoc(["doc", "new", "app.py::uses", "--title", "Why uses", "--body-file", "-"], "It asks helper the zephyr way.\n");
  vnoc(["doc", "new", "app.py::uses", "--title", "How it flows", "--html", "--body-file", "-"], "<!doctype html>\n<html><body><h1>How it flows</h1><p>A quokka follows it.</p></body></html>\n");
  git.all("fixture");
  app = text("app.py");

  context = await run.browser.newContext({ viewport: { width: 1500, height: 900 }, reducedMotion: "reduce", colorScheme: "light" });
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  page = watch(await context.newPage());
  await page.goto(await run.open(project));
  await row("file", "app.py").waitFor();
});

after(async () => {
  for (const said of measured) console.log(said);
  await run?.end();
});

test("Python: a function saved with the key, a method with the button, in a folder that is not trusted", async () => {
  await page.getByText("Not trusted").waitFor();
  const helper = await coded(...HELPER);
  await typeAt(helper, "return y + 1", "0");
  await discardButton(helper).waitFor();
  await picture("01-a-draft");
  const before = text("app.py");
  assert.equal(before, app, "typing writes nothing");
  measured.push(`save (⌘S) until the card is writable again, Python: ${await saved(helper, "app.py", app.replace("return y + 1", "return y + 10"))} ms`);
  await picture("02-saved");

  const hold = await coded(...HOLD);
  await typeAt(hold, "return item", " or None");
  measured.push(`save (the button) until writable, Python method: ${await saved(hold, "app.py", app.replace("return y + 1", "return y + 10").replace("return item", "return item or None"), "button")} ms`);
  await picture("03-a-method-saved");
});

test("⌘S saves the draft of the card it is pressed in, and no other card's", async () => {
  const before = text("app.py");
  const helper = await coded(...HELPER);
  await typeAt(helper, "return y + 10", "1");
  const hold = await coded(...HOLD);
  await typeAt(hold, "return item or None", " or 0");
  // the first card of the two again: its editor was made before the other's
  await line(await coded(...HELPER), "return y + 101").click();
  await saved(helper, "app.py", before.replace("return y + 10", "return y + 101"));
  await page.waitForTimeout(500);
  assert.equal(text("app.py"), before.replace("return y + 10", "return y + 101"), "the other card's draft is not written");
  await discardButton(await coded(...HOLD)).click();
  await writable(hold);
});

test("every byte outside the range stays: a byte order mark, CRLF, tabs, no newline at the end", async () => {
  const tabbed = await coded(...TABBED);
  await typeAt(tabbed, "return a", " + 1");
  await saved(tabbed, "win.py", WIN.replace("\treturn a", "\treturn a + 1"));
  await picture("04-crlf-saved");
});

test("TypeScript and Rust: a function and a method each", async () => {
  const twice = await coded(...TWICE);
  await typeAt(twice, "return n + n;", " // two");
  await saved(twice, "web/tiny.ts", WEB.replace("return n + n;", "return n + n; // two"));
  const one = await coded(...ONE);
  await typeAt(one, "return 1;", " // one");
  await saved(one, "web/tiny.ts", WEB.replace("return n + n;", "return n + n; // two").replace("return 1;", "return 1; // one"), "button");
  await picture("05-typescript-saved");

  const double = await coded(...DOUBLE);
  await typeAt(double, "n + n", " + 0");
  await saved(double, "src/lib.rs", RUST.replace("    n + n", "    n + n + 0"));
  const bump = await coded(...BUMP);
  await typeAt(bump, "self.n += 1;", " // up");
  await saved(bump, "src/lib.rs", RUST.replace("    n + n", "    n + n + 0").replace("self.n += 1;", "self.n += 1; // up"), "button");
  await picture("06-rust-saved");
});

test("a note and an HTML doc, written in the docs page", async () => {
  await reveal([["file", "app.py"], ["function", "uses"]]);
  await card("app.py::uses").waitFor();
  const box = sidebar().getByRole("combobox", { name: "Search nodes" });
  await box.fill("zephyr");
  await sidebar().getByRole("option").filter({ hasText: "Why uses" }).first().click();
  await docs().getByText("It asks helper the zephyr way.").waitFor();
  await box.fill("");

  const nodes = at(".vnoc", "nodes");
  const docFiles = fs.readdirSync(nodes, { recursive: true, encoding: "utf8" }).map((file) => path.join(".vnoc", "nodes", file));
  const note = docFiles.find((file) => file.endsWith(".md"))!;
  const html = docFiles.find((file) => file.endsWith(".html"))!;
  const noteBefore = text(note);
  const htmlBefore = text(html);

  await docs().getByRole("button", { name: "Edit", exact: true }).click();
  await typeAt(docs().locator("body"), "the zephyr way.", " Twice.");
  await picture("07-a-note-draft");
  await page.keyboard.press(process.platform === "darwin" ? "Meta+s" : "Control+s");
  await until("the note to be written", () => text(note) === noteBefore.replace("the zephyr way.", "the zephyr way. Twice."));
  await docs().getByText("It asks helper the zephyr way. Twice.").waitFor();
  await picture("08-a-note-saved");

  await docs().getByRole("combobox", { name: "Doc" }).click();
  await docs().getByRole("option", { name: "How it flows" }).click();
  await docs().getByRole("button", { name: "Edit", exact: true }).click();
  await typeAt(docs().locator("body"), "A quokka follows it.", "<p>And back.</p>");
  await picture("09-an-html-draft");
  await docs().getByRole("button", { name: /^Save \(/ }).click();
  await until("the HTML doc to be written", () => text(html) !== htmlBefore);
  // the caret was at the end of the doc's one line: what was typed is there, and nothing else
  assert.equal(text(html), htmlBefore.replace("</html>", "</html><p>And back.</p>"));
  await docs().frameLocator('iframe[title^="Page"]').getByText("And back.").waitFor();
  await picture("10-an-html-doc-saved");
  await docs().getByRole("button", { name: "Close the doc panel" }).click();
});

test("the file changed above the function: saved at its new place", async () => {
  const target = await coded(...TARGET);
  await typeAt(target, "return a + 100", "0");
  const moved = `def one():\n    return 1\n\n\ndef two():\n    return 2\n\n\n${CONF}`;
  write(at("conf.py"), moved);
  await page.waitForTimeout(600);
  await saved(target, "conf.py", moved.replace("return a + 100", "return a + 1000"));
  await picture("11-saved-at-the-new-place");
});

test("the file changed in the function: a conflict, Show Diff in both themes, Reload", async () => {
  write(at("conf.py"), CONF);
  const target = await coded(...TARGET);
  await line(target, "return a + 100").waitFor();
  await typeAt(target, "return a + 100", " + 5");
  const theirs = CONF.replace("a + 100", "a + 200");
  write(at("conf.py"), theirs);
  await page.waitForTimeout(600);
  await page.keyboard.press(process.platform === "darwin" ? "Meta+s" : "Control+s");
  await target.getByRole("button", { name: "Show Diff" }).waitFor();
  assert.equal(text("conf.py"), theirs, "a conflict writes nothing");
  await picture("12-conflict");

  for (const scheme of ["light", "dark"] as const) {
    await page.emulateMedia({ colorScheme: scheme });
    await target.getByRole("button", { name: "Show Diff" }).click();
    const diff = page.frameLocator("iframe.diff");
    await diff.locator(".line-delete, .line-insert").first().waitFor();
    await diff.getByText("200").first().waitFor();
    await (await frameOf("canvas")).evaluate(still);
    await picture(`13-diff-${scheme}`);
    await page.keyboard.press("Escape");
    await page.locator("iframe.diff").waitFor({ state: "detached" });
    // the keyboard is where it was
    await until("the keyboard back on Show Diff", async () => (await frameOf("canvas")).evaluate(() => document.activeElement.textContent === "Show Diff"));
  }
  await page.emulateMedia({ colorScheme: "light" });
  assert.equal(text("conf.py"), theirs, "Show Diff writes nothing");

  await target.getByRole("button", { name: "Reload" }).click();
  await writable(target);
  await line(target, "a + 200").waitFor();
  await picture("14-reloaded");
});

const box = (tab = page) => canvas(tab).getByRole("dialog", { name: /^Your draft of / });

test("the function deleted: the box from the count, Copy Draft, Open in Editor, and back in its card", async () => {
  write(at("conf.py"), CONF);
  const target = await coded(...TARGET);
  await line(target, "return a + 100").waitFor();
  await typeAt(target, "return a + 100", " + 7");
  // a second draft, with a card: the count goes from one to the other
  await typeAt(await coded(...KEPT), "return a", "  # second");
  const without = "def other():\n    return 0\n";
  write(at("conf.py"), without);
  await card(TARGET[0]).waitFor({ state: "detached" });
  await until("two drafts counted", async () => (await chip().textContent())?.startsWith("2 "));

  await chip().click();
  await box().waitFor();
  assert.equal(await box().locator("pre").textContent(), "def target(a):\n    return a + 100 + 7");
  await box().getByText("Not found in conf.py any more.").waitFor();
  await picture("15-gone-the-box");
  await box().getByRole("button", { name: "Copy Draft" }).click();
  await until("the draft on the clipboard", async () => (await page.evaluate(() => navigator.clipboard.readText())).includes("a + 100 + 7"));
  await page.keyboard.press("Escape");
  await box().waitFor({ state: "detached" });
  assert.equal((await chip().textContent())?.startsWith("2 "), true, "Escape keeps the draft");
  // the next click: the draft that has a card, and no box
  await chip().click();
  await card(KEPT[0]).locator('.view-line').first().waitFor();
  await page.waitForTimeout(300);
  assert.equal(await box().count(), 0);
  await chip().click();
  await box().waitFor();
  await box().getByRole("button", { name: "Open in Editor" }).click();
  await page.frameLocator("iframe.code").getByText("other").first().waitFor();
  assert.equal(text("conf.py"), without, "nothing is written");
  await picture("16-opened-from-the-box");

  // the function comes back: the box goes, and the draft is in its card
  write(at("conf.py"), CONF);
  await box().waitFor({ state: "detached" });
  const back = await coded(...TARGET);
  await line(back, "a + 100 + 7").waitFor();
  await line(back, "a + 100 + 7").click();
  await saved(back, "conf.py", CONF.replace("a + 100", "a + 100 + 7"), "button");
  await picture("17-back-and-saved");
  await discardButton(await coded(...KEPT)).click();
  write(at("conf.py"), CONF);
});

test("the file deleted: the box says so; Discard", async () => {
  write(at("conf.py"), CONF);
  const target = await coded(...TARGET);
  await line(target, "return a + 100").waitFor();
  await typeAt(target, "return a + 100", " + 8");
  fs.rmSync(at("conf.py"));
  await card(TARGET[0]).waitFor({ state: "detached" });
  await chip().click();
  await box().getByText("conf.py is not there any more.").waitFor();
  await picture("18-the-file-gone");
  await box().getByRole("button", { name: "Discard" }).click();
  await box().waitFor({ state: "detached" });
  assert.equal(await chip().count(), 0);
  assert.equal(fs.existsSync(at("conf.py")), false, "the file is not made again");
  write(at("conf.py"), CONF);
});

test("a call card's draft, the call gone and the function there", async () => {
  await reveal([["file", "calls.py"], ["function", "caller"]]);
  await card("calls.py::caller").getByRole("button", { name: "Expand caller" }).click();
  const call = canvas().locator(`.react-flow__node[data-id^='call:["calls.py::caller",']`);
  await call.getByRole("button", { name: "Code in Card", exact: true }).click();
  await typeAt(call, "return n", " or 0");
  await discardButton(call).waitFor();
  write(at("calls.py"), CALLS.replace("return callee(n)", "return n"));
  await call.waitFor({ state: "detached" });
  await chip().click();
  await box().getByText("The call it was typed in is gone. callee itself is still there.").waitFor();
  await picture("19-the-call-gone");
  // the function's own card names the same box
  const own = await coded("calls.py::callee", [["file", "calls.py"], ["function", "callee"]]);
  await box().getByRole("button", { name: "Close" }).click();
  await own.getByRole("button", { name: "Being edited in another card" }).click();
  await box().waitFor();
  await box().getByRole("button", { name: "Discard" }).click();
  await writable(own);
  assert.equal(text("calls.py"), CALLS.replace("return callee(n)", "return n"), "nothing is written");
  write(at("calls.py"), CALLS);
});

test("the ID line taken out: the question, Cancel, Save Anyway", async () => {
  const keeper = await coded(...KEEPER);
  await line(keeper, `ID: ${ID}`).click();
  await page.keyboard.press("End");
  await page.keyboard.press("Shift+Home");
  await page.keyboard.press("Delete");
  const before = text("app.py");
  await saveButton(keeper).click();
  const question = page.locator(".backdrop");
  await question.getByRole("button", { name: "Save Anyway" }).waitFor();
  await picture("20-the-question");
  await question.getByRole("button", { name: "Cancel" }).click();
  await question.waitFor({ state: "detached" });
  await page.waitForTimeout(300);
  assert.equal(text("app.py"), before, "Cancel writes nothing");
  await discardButton(keeper).waitFor();
  await saveButton(keeper).click();
  await question.getByRole("button", { name: "Save Anyway" }).click();
  await writable(keeper);
  await until("the ID gone from the file", () => !text("app.py").includes(ID));
  assert.equal(text("app.py"), before.replace(`    ID: ${ID}\n`, "    \n"));
});

test("a formatter writes the file at each save: no loop, and no false conflict at the next edit", async () => {
  let last = "";
  let written = 0;
  const format = (source: string) => source.replace(/y\+(\d)/g, "y + $1");
  const watcher = setInterval(() => {
    const now = text("fmt.py");
    if (now === last || now === FMT) return;
    last = format(now);
    written++;
    fs.writeFileSync(at("fmt.py"), last);
  }, 20);
  try {
    const shaped = await coded(...SHAPED);
    await typeAt(shaped, "return y+1", "0");
    await page.keyboard.press(process.platform === "darwin" ? "Meta+s" : "Control+s");
    await writable(shaped);
    await line(shaped, "return y + 10").waitFor();
    assert.equal(text("fmt.py"), FMT.replace("y+1", "y + 10"));
    await typeAt(shaped, "return y + 10", "0");
    await page.keyboard.press(process.platform === "darwin" ? "Meta+s" : "Control+s");
    await writable(shaped);
    await line(shaped, "return y + 100").waitFor();
    await page.waitForTimeout(1500);
    assert.equal(text("fmt.py"), FMT.replace("y+1", "y + 100"));
    assert.equal(written, 2, "one write of the formatter for each save");
    assert.equal(await shaped.getByRole("button", { name: "Show Diff" }).count(), 0);
    await picture("21-after-a-formatter");
  } finally {
    clearInterval(watcher);
  }
});

test("two tabs: the server's drafts are what a tab shows when it takes the project back", async () => {
  const taken = (tab: Page) => tab.getByRole("alert").filter({ hasText: "This project is open in another tab." });
  const a = await coded(...KEPT);
  await typeAt(a, "return a", "  # from A");
  // at once: what a reload loses
  await page.reload();
  const again = await coded(...KEPT);
  await line(again, "# from A").waitFor();
  await picture("22-a-reload-keeps-it");

  const second = await newTab(page.url());
  await taken(page).waitFor();
  const b = await coded(...KEPT, second);
  await line(b, "# from A").waitFor();
  await picture("23-the-draft-in-the-second-tab", second);
  await discardButton(b).click();
  await typeAt(b, "return a", "  # from B", second);
  await second.waitForTimeout(800);
  await taken(page).getByRole("button", { name: "Use Here" }).click();
  await line(await coded(...KEPT), "# from B").waitFor();
  assert.equal(await line(card(KEPT[0]), "# from A").count(), 0, "the first tab's old draft does not come back");
  await picture("24-use-here-shows-the-others");

  // and the other way: saved in the second tab, there is no draft in the first
  await taken(second).getByRole("button", { name: "Use Here" }).click();
  const saving = await coded(...KEPT, second);
  await line(saving, "# from B").click();
  await saved(saving, "loss.py", LOSS.replace("return a", "return a  # from B"), "button", second);
  await taken(page).getByRole("button", { name: "Use Here" }).click();
  const first = await coded(...KEPT);
  await writable(first);
  assert.equal(await chip().count(), 0, "no draft is left");
  await second.close();
  write(at("loss.py"), LOSS);
});

test("the tab closed with a draft and opened again; the docs page closed with one", async () => {
  await line(await coded(...KEPT), "return a").waitFor();
  await typeAt(card(KEPT[0]), "return a", "  # kept");
  // what the last moment before a close costs is measured further down; here the draft has had its time to be sent
  await page.waitForTimeout(600);
  const address = page.url();
  await page.close({ runBeforeUnload: true });
  await new Promise((resolve) => setTimeout(resolve, 500));
  page = await newTab(address);
  await line(card(KEPT[0]), "# kept").waitFor();
  // the count brings its card into view
  await chip().click();
  await picture("25-opened-again");
  await discardButton(await coded(...KEPT)).click();

  await sidebar().getByRole("combobox", { name: "Search nodes" }).fill("zephyr");
  await sidebar().getByRole("option").filter({ hasText: "Why uses" }).first().click();
  await sidebar().getByRole("combobox", { name: "Search nodes" }).fill("");
  await docs().getByRole("button", { name: "Edit", exact: true }).click();
  await typeAt(docs().locator("body"), "the zephyr way.", " Thrice.");
  await page.waitForTimeout(600);
  await docs().getByRole("button", { name: "Close the doc panel" }).click();
  await page.locator("iframe.docs").waitFor({ state: "detached" });
  await page.reload();
  await docs().getByText("Thrice.").waitFor();
  await picture("26-the-docs-page-comes-for-its-draft");
  await docs().getByRole("button", { name: "Discard" }).click();
  await docs().getByRole("button", { name: "Close the doc panel" }).click();
});

test("the server stopped and started with a draft: kept, not saved while away, saved with a Save after", async () => {
  const kept = await coded(...KEPT);
  await typeAt(kept, "return a", "  # before");
  away = true;
  await run.stop();
  await kept.getByText(/V-NOC is not running/).waitFor();
  await line(kept, "# before").click();
  await page.keyboard.press("End");
  await page.keyboard.type(" and away");
  assert.equal(await saveButton(kept).isDisabled(), true);
  await page.keyboard.press(process.platform === "darwin" ? "Meta+s" : "Control+s");
  await picture("27-the-server-is-away");
  const address = await run.open(project);
  await page.goto(address);
  away = false;
  const back = await coded(...KEPT);
  await line(back, "# before and away").waitFor();
  await page.waitForTimeout(800);
  assert.equal(text("loss.py"), LOSS, "nothing is written without a Save");
  await picture("28-back-with-the-draft");
  await line(back, "# before and away").click();
  await saved(back, "loss.py", LOSS.replace("return a", "return a  # before and away"), "button");
  write(at("loss.py"), LOSS);
});

const KEYS = 40;
const APART_MS = 25;

/** Types `#` and then one `x` every {@link APART_MS}; when each was typed. */
async function typing(of: Locator, tab: Page): Promise<number[]> {
  await typeAt(of, "return a", "  #", tab);
  await tab.waitForTimeout(600); // the draft is there before what is measured starts
  const times: number[] = [];
  for (let i = 0; i < KEYS; i++) {
    await tab.keyboard.type("x");
    times.push(Date.now());
    await tab.waitForTimeout(APART_MS);
  }
  return times;
}

/** How many of the typed `x` the server's file of drafts holds. */
function onDisk(): number {
  const windows = path.join(run.home, "windows");
  const held = fs.readdirSync(windows).map((file) => fs.readFileSync(path.join(windows, file), "utf8")).join("\n");
  return Math.max(0, ...[...held.matchAll(/  #(x*)/g)].map((found) => found[1].length));
}

/** How long before the end the first key that is not there was typed. */
const lost = (times: number[], end: number, there: number) => (there >= times.length ? 0 : end - times[there]);

test("what each kind of end loses, in milliseconds of typing", async () => {
  const address = () => page.url();
  const worst = new Map<string, number[]>();
  const note = (what: string, ms: number) => worst.set(what, [...(worst.get(what) ?? []), ms]);
  const drop = async () => {
    await discardButton(await coded(...KEPT)).click();
    await page.waitForTimeout(700);
    assert.equal(onDisk(), 0);
  };

  for (let trial = 0; trial < 3; trial++) {
    // the tab closed
    const times = await typing(await coded(...KEPT), page);
    const url = address();
    const end = Date.now();
    await page.close({ runBeforeUnload: true });
    await new Promise((resolve) => setTimeout(resolve, 1500));
    note("the tab closed", lost(times, end, onDisk()));
    page = await newTab(url);
    await drop();

    // the browser killed: one of its own, so that it can be
    const url2 = address();
    await page.close();
    const server = await chromium.launchServer({ channel: "chrome", headless: true });
    const other = await chromium.connect(server.wsEndpoint());
    const its = await other.newContext({ viewport: { width: 1500, height: 900 }, reducedMotion: "reduce" });
    const tab = await its.newPage();
    await tab.goto(await run.open(project));
    const typed = await typing(await coded(...KEPT, tab), tab);
    const killed = Date.now();
    server.process().kill("SIGKILL");
    await new Promise((resolve) => setTimeout(resolve, 1500));
    note("the browser killed", lost(typed, killed, onDisk()));
    await other.close().catch(() => {});
    page = await newTab(url2);
    await drop();

    // the server stopped, and killed: what the server's file holds, and what the tab that stayed still has
    for (const how of ["stopped", "killed"] as const) {
      const keys = await typing(await coded(...KEPT), page);
      away = true;
      const now = Date.now();
      const server = (JSON.parse(fs.readFileSync(path.join(run.home, "server.json"), "utf8")) as { pid: number }).pid;
      const children = how === "killed" ? below(server) : [];
      if (how === "stopped") await run.stop();
      else process.kill(server, "SIGKILL");
      await new Promise((resolve) => setTimeout(resolve, 1500));
      // a server that is killed leaves no core behind
      assert.deepEqual(children.filter(alive), []);
      note(`the server ${how}: its file`, lost(keys, now, onDisk()));
      await page.goto(await run.open(project));
      away = false;
      const back = await coded(...KEPT);
      await line(back, "#x").waitFor();
      const shown = ((await line(back, "#x").textContent()) ?? "").split("#")[1].trim().length;
      note(`the server ${how}: the tab that stayed`, lost(keys, now, shown));
      await drop();
    }

    // the core crashes while it is typed in
    const times2 = await typing(await coded(...KEPT), page);
    const crashed = Date.now();
    away = true; // the page says what the core's end did to its requests
    run.killCores();
    await page.waitForTimeout(1500);
    away = false;
    note("the core crashed", lost(times2, crashed, onDisk()));
    await page.reload();
    await drop();
  }
  for (const [what, ms] of worst) {
    measured.push(`typing lost, ${what}: ${ms.join(", ")} ms`);
    assert.ok(Math.max(...ms) <= 500, `${what} lost ${Math.max(...ms)} ms of typing`);
  }
  assert.equal(text("loss.py"), LOSS, "no draft wrote the file");
});
