import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as path from "node:path";
import { after, before, test } from "node:test";

import type { BrowserContext, Frame, Locator, Page } from "playwright-core";

import { codePage, still } from "./inPage.mjs";
import { type Served, gitIn, pictures, served, until, vnocIn, write } from "./serve.ts";

// Typing in the code editor of the browser, in a real one: what is saved byte for byte in three languages, what the keys and the tabs do, and every way a draft
// could be lost; one picture for each (in `out/type/`). It needs what `ui.test.ts` needs. Every file it writes is in a temporary folder of its own.

declare const navigator: object;
declare const Navigator: { prototype: object };

const out = pictures("type");

const APP = `def helper(y):
    return y + 1


class OrderService:
    def hold(self, item):
        return item

    def count(self):
        return 2


def uses(x):
    return helper(x)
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
const NEST = `export function outer() {
  return function inner() {
    return 1;
  }; // of the return
}
`;
/** a byte order mark, CRLF, tabs and no newline at the end */
const WIN = "\ufeffdef tabbed(a):\r\n\treturn a\r\n\r\n\r\ndef last():\r\n\treturn 2";
const FILES: Record<string, string> = {
  "fast.py": "def fast():\n    return 0\n",
  "clash.py": "def clash(a):\n    return a + 100\n",
  "leaving.py": "def leaving():\n    return 1\n\n\ndef staying():\n    return 2\n",
  "locked.py": "def locked():\n    return 1\n",
  "far.py": "def far():\n    return 1\n",
  "name.py": "def before_name():\n    return 1\n",
  "two.py": "def first():\n    return 1\n",
  "note.py": "def noted():\n    return 1\n",
  "undo.py": "def undone():\n    return 1\n\n\ndef other():\n    return 2\n",
  "keys.py": "def keyed():\n    alpha = 1\n    beta = 2\n    gamma = 3\n    return alpha\n",
  "ends.py": "def ended(a):\n    return a\n",
  /** has a doc, which puts an `ID:` line in it */
  "noted.py": "def documented():\n    return 1\n",
  "many.py": Array.from({ length: 12 }, (_, i) => `def many_${String(i).padStart(2, "0")}():\n    return ${i}\n`).join("\n\n"),
};

let run: Served;
let project: string;
let context: BrowserContext;
let page: Page;
/** every error the browser's console had, but those of a line that was down on purpose */
const errors: string[] = [];
let away = false;

const at = (...parts: string[]) => path.join(project, ...parts);
const text = (file: string) => fs.readFileSync(at(file), "utf8");
const sidebar = (tab = page) => tab.frameLocator("iframe.sidebar");
const canvas = (tab = page) => tab.frameLocator("iframe.canvas");
const code = (tab = page) => tab.frameLocator("iframe.code");
const docs = (tab = page) => tab.frameLocator("iframe.docs");
const row = (kind: string, name: string, tab = page) => sidebar(tab).getByRole("treeitem", { name: new RegExp(`^${kind} ${name.replaceAll(".", "\\.")},`) });
const card = (id: string, tab = page) => canvas(tab).locator(`.react-flow__node[data-id="${id}"]`);
const lineOf = (of: Locator, words: string) => of.locator(".view-line").filter({ hasText: words }).first();
const inCode = (words: string, tab = page) => code(tab).locator(".view-line").filter({ hasText: words }).first();
const saveButton = (tab = page) => code(tab).getByRole("button", { name: "Save", exact: true });
const discardButton = (tab = page) => code(tab).getByRole("button", { name: "Discard", exact: true });
const codeTab = (name: string, tab = page) => code(tab).getByRole("tab", { name: new RegExp(`^${name.replaceAll(".", "\\.")}( ?, not saved)?$`) });
const chip = (tab = page) => canvas(tab).getByRole("button", { name: /unsaved drafts?$/ });
const MOD = process.platform === "darwin" ? "Meta" : "Control";

const frameOf = async (name: string, tab = page): Promise<Frame> => (await (await tab.locator(`iframe.${name}`).elementHandle())!.contentFrame())!;
const read = async (tab = page) => (await frameOf("code", tab)).evaluate(codePage);

/** The whole text of the model on the screen, as its lines are drawn: short files only, where every line is on the screen. */
const screen = async (tab = page) => (await read(tab)).lines.join("\n");
/** the names of the tabs, in order: the one in front in brackets, one not kept in capitals, one with a draft with a dot */
const tabs = async (tab = page) =>
  (await frameOf("code", tab)).evaluate(() => {
    type El = { textContent: string; classList: { contains(name: string): boolean } };
    const found = (globalThis as unknown as { document: { querySelectorAll(s: string): ArrayLike<El> } }).document.querySelectorAll(".code-tabs .tab");
    return Array.from(found, (t) => {
      const name = t.textContent.replace(", not saved", "").replace("✕", "");
      const drawn = `${t.classList.contains("preview") ? name.toUpperCase() : name}${t.classList.contains("drafted") ? "•" : ""}`;
      return t.classList.contains("front") ? `[${drawn}]` : drawn;
    }).join(" ");
  });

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

/** A row of the sidebar's tree, which draws only the rows that are in view: it is scrolled to it. */
async function inTree(kind: string, name: string, tab = page): Promise<Locator> {
  const node = row(kind, name, tab);
  const tree = sidebar(tab).getByRole("tree", { name: "Structure" });
  let top = 0;
  await until(`the row of ${name}`, async () => {
    if ((await node.count()) > 0) return true;
    await tree.evaluate((element, to) => void (element.scrollTop = to), top);
    top = top > 2000 ? 0 : top + 250;
    await tab.waitForTimeout(60);
    return false;
  });
  await node.scrollIntoViewIfNeeded();
  return node;
}

/** Opens the rows on the way to one: each `[kind, name]` of the way, from the top. Then a click on the last. */
async function reveal(way: [string, string][], tab = page): Promise<void> {
  for (const [kind, name] of way.slice(0, -1)) {
    const node = await inTree(kind, name, tab);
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
  await (await inTree(...way.at(-1)!, tab)).click();
}

/** *Go to Code* on a row's menu: the code editor is open at that node. */
async function goTo(way: [string, string][], words: string, tab = page): Promise<void> {
  await reveal(way, tab);
  await (await inTree(...way.at(-1)!, tab)).click({ button: "right", position: { x: 40, y: 8 } });
  await tab.locator('.menu [data-command="vnoc.goToCode"]').click();
  await inCode(words, tab).waitFor();
}

/** A click on a row, with the code editor open: it follows. */
async function follow(way: [string, string][], words: string, tab = page): Promise<void> {
  await reveal(way, tab);
  await inCode(words, tab).waitFor();
}

/** Puts the cursor at the end of the line of the code editor that holds these words, and types. */
async function typeAfter(words: string, typed: string, tab = page): Promise<void> {
  await inCode(words, tab).click();
  await tab.keyboard.press("End");
  await tab.keyboard.type(typed);
}

const drafted = (tab = page) => code(tab).locator(".code-tabs .tab.drafted");

/** Saves with the key or the button and waits until the file is as wanted and no tab has a draft. */
async function saved(file: string, wanted: string, how: "key" | "button" = "key", tab = page): Promise<void> {
  if (how === "key") await tab.keyboard.press(`${MOD}+s`);
  else await saveButton(tab).click();
  await until(`${file} to be written`, () => text(file) === wanted).catch((e) => assert.fail(`${String(e)}: ${JSON.stringify(text(file))}`));
  await until("the draft to be gone", async () => (await code(tab).locator(".code-tabs .tab.front.drafted").count()) === 0 && (await saveButton(tab).count()) === 0);
}

const byFile = (name: string, fn: string): [string, string][] => [["file", name], ["function", fn]];
const HELPER = byFile("app.py", "helper");
const HOLD: [string, string][] = [["file", "app.py"], ["class", "OrderService"], ["function", "hold"]];

const newContext = async (os?: "linux") => {
  const made = await run.browser.newContext({
    viewport: { width: 1500, height: 900 },
    reducedMotion: "reduce",
    colorScheme: "light",
    ...(os ? { userAgent: "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36" } : {}),
  });
  if (os) await made.addInitScript(() => Object.defineProperty(Navigator.prototype, "platform", { get: () => "Linux x86_64", configurable: true }));
  return made;
};

before(async () => {
  fs.rmSync(out, { recursive: true, force: true });
  fs.mkdirSync(out, { recursive: true });
  run = await served("type");
  project = path.join(run.tmp, "shop");
  assert.ok(project.startsWith(run.tmp) && fs.statSync(run.tmp).isDirectory(), "the test writes in its own temporary folder");
  write(at("app.py"), APP);
  write(at("web", "tiny.ts"), WEB);
  write(at("web", "nest.js"), NEST);
  write(at("src", "lib.rs"), RUST);
  write(at("Cargo.toml"), '[package]\nname = "shop"\nversion = "0.0.0"\nedition = "2021"\n\n[dependencies]\n');
  write(at("win.py"), WIN);
  for (const [name, content] of Object.entries(FILES)) write(at(name), content);
  fs.chmodSync(at("locked.py"), 0o444);
  const git = gitIn(project);
  git.start();
  const vnoc = vnocIn(project);
  vnoc(["init"]);
  vnoc(["doc", "new", "noted.py::documented", "--title", "Why uses", "--body-file", "-"], "It answers one.\n");
  git.all("fixture");

  context = await newContext();
  page = watch(await context.newPage());
  await page.goto(await run.open(project));
  await row("file", "app.py").waitFor();
});

after(async () => {
  await run?.end();
});

test("Python: a function, a class and a whole file, typed in and saved, byte for byte", async () => {
  await goTo(HELPER, "def helper(y):");
  assert.equal(await tabs(), "[HELPER]", "a tab that was only shown is not kept");
  await typeAfter("return y + 1", "0");
  await drafted().waitFor();
  assert.equal(text("app.py"), APP, "typing writes nothing");
  await picture("01-a-draft");
  let want = APP.replace("return y + 1", "return y + 10");
  await saved("app.py", want);
  await picture("02-saved");

  await follow([["file", "app.py"], ["class", "OrderService"]], "class OrderService:");
  await typeAfter("return 2", " + 2");
  want = want.replace("return 2", "return 2 + 2");
  await saved("app.py", want, "button");
  await picture("03-a-class-saved");

  await follow([["file", "app.py"]], "def helper(y):");
  await typeAfter("return helper(x)", "\n");
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.type("LAST = 1");
  want = want.replace("return helper(x)\n", "return helper(x)\nLAST = 1\n");
  await saved("app.py", want);
  await picture("04-a-whole-file-saved");
  fs.writeFileSync(at("app.py"), APP);
  await until("the file as it was", async () => (await screen()).includes("return y + 1") && !(await screen()).includes("LAST"));
});

test("TypeScript and Rust: a function, a class and a whole file each", async () => {
  await follow([["folder", "web"], ["file", "tiny.ts"], ["function", "twice"]], "function twice");
  await typeAfter("return n + n;", " // two");
  let ts = WEB.replace("return n + n;", "return n + n; // two");
  await saved("web/tiny.ts", ts);
  await follow([["folder", "web"], ["file", "tiny.ts"], ["class", "Tiny"]], "class Tiny");
  await typeAfter("return 1;", " // one");
  ts = ts.replace("return 1;", "return 1; // one");
  await saved("web/tiny.ts", ts);
  await follow([["folder", "web"], ["file", "tiny.ts"]], "function twice");
  await typeAfter("return n + n;", " again");
  ts = ts.replace("// two", "// two again");
  await saved("web/tiny.ts", ts);
  await picture("05-typescript-saved");

  await follow([["folder", "src"], ["file", "lib.rs"], ["function", "double"]], "pub fn double");
  await typeAfter("n + n", " + 0");
  let rs = RUST.replace("    n + n", "    n + n + 0");
  await saved("src/lib.rs", rs);
  await follow([["folder", "src"], ["file", "lib.rs"], ["class", "impl Counter"]], "impl Counter");
  await typeAfter("self.n += 1;", " // up");
  rs = rs.replace("self.n += 1;", "self.n += 1; // up");
  await saved("src/lib.rs", rs);
  await follow([["folder", "src"], ["file", "lib.rs"]], "pub struct Counter");
  await typeAfter("pub struct Counter {", " // held");
  rs = rs.replace("pub struct Counter {", "pub struct Counter { // held");
  await saved("src/lib.rs", rs);
  await picture("06-rust-saved");
});

test("a byte order mark, CRLF, tabs and no newline at the end: every byte outside what is typed stays", async () => {
  await follow(byFile("win.py", "tabbed"), "def tabbed(a):");
  await typeAfter("return a", "\nreturn a");
  await saved("win.py", WIN.replace("\treturn a\r\n", "\treturn a\r\n\treturn a\r\n"));
  await follow([["file", "win.py"]], "def last():");
  await typeAfter("return 2", " + 2");
  await saved("win.py", WIN.replace("\treturn a\r\n", "\treturn a\r\n\treturn a\r\n").replace("return 2", "return 2 + 2"));
  await picture("07-crlf-saved");
});

test("keys typed without a pause while ⌘S is pressed three times: every one is in the file or the draft, in order", async () => {
  await follow(byFile("fast.py", "fast"), "def fast():");
  await inCode("return 0").click();
  await page.keyboard.press("End");
  await page.keyboard.type("  # ");
  const typed = "abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
  for (const [i, letter] of [...typed].entries()) {
    await page.keyboard.type(letter);
    if (i === 10 || i === 25 || i === 40) await page.keyboard.press(`${MOD}+s`);
  }
  await until("every letter on the screen", async () => (await screen()).includes(typed));
  await page.waitForTimeout(3000);
  assert.ok((await screen()).includes(typed), "nothing was taken back from the editor");
  const written = /# (\S*)/.exec(text("fast.py"))?.[1] ?? "";
  assert.ok(typed.startsWith(written) && written.length > 10, `the file has the start of it: ${written}`);
  if (written !== typed) await drafted().waitFor();
  await saved("fast.py", FILES["fast.py"].replace("return 0", `return 0  # ${typed}`));
  await picture("08-typed-while-saving");
});

test("an import typed in the file while a card of it is open; a card's draft while the editor shows the class around it", async () => {
  await follow(HELPER, "def helper(y):");
  await row("function", "helper").click();
  await (await frameOf("canvas")).evaluate(still);
  const helper = card("app.py::helper");
  await helper.waitFor();
  const open = helper.getByRole("button", { name: "Code in Card", exact: true });
  if ((await open.count()) > 0) await open.click();
  await helper.locator(".view-line").first().waitFor();

  await follow([["file", "app.py"]], "def helper(y):");
  await row("function", "helper").click();
  await follow([["file", "app.py"]], "def helper(y):");
  await inCode("def helper(y):").click();
  await page.keyboard.press("Home");
  await page.keyboard.type("import os\n");
  await drafted().waitFor();
  await helper.getByText("Being edited in the code editor").waitFor();
  await picture("09-the-card-waits");
  await helper.getByRole("button", { name: "Being edited in the code editor" }).click();
  await inCode("import os").waitFor();
  assert.equal(text("app.py"), APP);
  await discardButton().click();
  await until("the file's text", async () => !(await screen()).includes("import os"));

  await follow(HOLD, "def hold(self, item):");
  const hold = card("app.py::OrderService.hold");
  await hold.waitFor();
  const openHold = hold.getByRole("button", { name: "Code in Card", exact: true });
  if ((await openHold.count()) > 0) await openHold.click();
  await lineOf(hold, "return item").click();
  await page.keyboard.press("End");
  await page.keyboard.type(" or 0");
  await hold.getByRole("button", { name: "Discard" }).waitFor();
  await follow([["file", "app.py"], ["class", "OrderService"]], "class OrderService:");
  await code().getByRole("button", { name: /[Bb]eing edited in a card/ }).waitFor();
  await inCode("return 2").click();
  await page.keyboard.press("End");
  await page.keyboard.type("9");
  assert.ok(!(await screen()).includes("return 29"), "the class takes no typing");
  await picture("10-the-class-waits");
  await hold.getByRole("button", { name: "Discard" }).click();
  await until("the line to go", async () => (await code().getByRole("button", { name: /[Bb]eing edited/ }).count()) === 0);
});

test("the file changed under a draft: a conflict, Show Diff, Reload", async () => {
  await follow(byFile("clash.py", "clash"), "def clash(a):");
  await typeAfter("return a + 100", "0");
  write(at("clash.py"), FILES["clash.py"].replace("100", "200"));
  await page.waitForTimeout(800);
  assert.ok((await screen()).includes("1000"), "the draft stays as it was typed");
  await page.keyboard.press(`${MOD}+s`);
  await code().getByRole("button", { name: "Show Diff" }).waitFor();
  await picture("11-a-conflict");
  await code().getByRole("button", { name: "Show Diff" }).click();
  await page.locator(".diff-dialog").waitFor();
  await page.frameLocator("iframe.diff").locator(".view-line").first().waitFor();
  await picture("12-show-diff");
  await page.keyboard.press("Escape");
  await page.locator(".diff-dialog").waitFor({ state: "detached" });
  assert.equal(text("clash.py"), FILES["clash.py"].replace("100", "200"));
  await code().getByRole("button", { name: "Reload" }).click();
  await until("the file's text", async () => (await screen()).includes("a + 200"));
  assert.equal(await drafted().count(), 0);
  await inCode("return a + 200").click();
  await page.keyboard.press(`${MOD}+z`);
  await page.waitForTimeout(300);
  assert.ok((await screen()).includes("a + 200") && (await drafted().count()) === 0, "undo brings back nothing that would be written over theirs");
});

test("the function deleted under a draft: gone, and the draft is kept", async () => {
  await follow(byFile("leaving.py", "leaving"), "def leaving():");
  await typeAfter("return 1", "1");
  write(at("leaving.py"), "def staying():\n    return 2\n");
  await page.waitForTimeout(1500);
  await page.keyboard.press(`${MOD}+s`);
  await code().getByRole("button", { name: "Copy Draft" }).waitFor();
  assert.ok((await screen()).includes("return 11"));
  assert.equal(text("leaving.py"), "def staying():\n    return 2\n", "nothing is written");
  await picture("13-gone");
  await code().getByRole("button", { name: "Copy Draft" }).click();
  await code().getByRole("button", { name: "Show the File" }).click();
  await inCode("def staying():").waitFor();
  await codeTab("leaving").click();
  await inCode("return 11").waitFor();
  await discardButton().click();
  await until("no draft", async () => (await drafted().count()) === 0);
});

test("a file that cannot be written takes no typing", async () => {
  await follow(byFile("locked.py", "locked"), "def locked():");
  await code().locator(".note").waitFor();
  await code().getByText("locked.py is read-only", { exact: false }).waitFor();
  await inCode("return 1").click();
  await page.keyboard.press("End");
  await page.keyboard.type("5");
  await page.waitForTimeout(300);
  assert.ok(!(await screen()).includes("15") && (await code().locator(".code-tabs .tab.front.drafted").count()) === 0);
  await picture("14-read-only");
});

test("a function renamed by its own save keeps its tab; one typed below it is in the file, and a line says so", async () => {
  await follow(byFile("name.py", "before_name"), "def before_name():");
  await inCode("def before_name():").click();
  for (let i = 0; i < 20; i++) await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("Home");
  for (let i = 0; i < "def ".length; i++) await page.keyboard.press("ArrowRight");
  for (let i = 0; i < "before".length; i++) await page.keyboard.press("Delete");
  await page.keyboard.type("after");
  const before = (await tabs()).split(" ").length;
  await saved("name.py", FILES["name.py"].replace("before_name", "after_name"));
  await until("the tab under its new name", async () => (await tabs()).includes("[after_name]"));
  assert.equal((await tabs()).split(" ").length, before, "the same tab");
  await page.keyboard.type("_x");
  await until("the cursor stayed", async () => (await screen()).includes("def after_x_name():"));
  await page.keyboard.press("Backspace");
  await page.keyboard.press("Backspace");
  await until("no draft", async () => (await drafted().count()) === 0);
  await picture("15-renamed");

  await follow(byFile("two.py", "first"), "def first():");
  await typeAfter("return 1", "\n\n");
  await page.keyboard.press("Shift+Tab");
  // not all at once: an Enter in the same moment as the ":" does not indent
  await page.keyboard.type("def second():\nreturn 2", { delay: 40 });
  await page.keyboard.press(`${MOD}+s`);
  await code().getByText("two.py got more than first: it is in the file.").waitFor();
  assert.match(text("two.py"), /def second\(\):\n +return 2\n/);
  await picture("16-more-than-the-node");
  await code().locator(".note").getByRole("button", { name: "Show the File" }).click();
  await inCode("def second():").waitFor();
});

test("a comment at the end stays in the function, in a card and in the editor", async () => {
  await follow(byFile("note.py", "noted"), "def noted():");
  await typeAfter("return 1", "  # of the return");
  await saved("note.py", FILES["note.py"].replace("return 1", "return 1  # of the return"));
  await page.waitForTimeout(1500);
  assert.ok((await screen()).includes("# of the return"));
  const noted = card("note.py::noted");
  await row("function", "noted").click();
  await noted.waitFor();
  const open = noted.getByRole("button", { name: "Code in Card", exact: true });
  if ((await open.count()) > 0) await open.click();
  await lineOf(noted, "# of the return").waitFor();
  await lineOf(noted, "# of the return").click();
  await page.keyboard.press("End");
  await page.keyboard.type("!");
  await noted.getByRole("button", { name: /^Save \(/ }).click();
  await until("written", () => text("note.py") === FILES["note.py"].replace("return 1", "return 1  # of the return!"));
  await inCode("# of the return!").waitFor();
  await picture("17-a-comment-at-the-end");
});

test("a line added in the card of a function that is returned: only spaces go in front of it", async () => {
  await reveal([["folder", "web"], ["file", "nest.js"], ["function", "outer"], ["function", "inner"]]);
  const inner = card("web/nest.js::outer.<locals>.inner");
  await inner.waitFor();
  const open = inner.getByRole("button", { name: "Code in Card", exact: true });
  if ((await open.count()) > 0) await open.click();
  await lineOf(inner, "return 1;").waitFor();
  await lineOf(inner, "return 1;").click();
  await page.keyboard.press("Home");
  await page.keyboard.type("typed();\n");
  await inner.getByRole("button", { name: /^Save \(/ }).click();
  await until("written", () => text("web/nest.js") !== NEST);
  assert.equal(text("web/nest.js"), NEST.replace("    return 1;", "    typed();\n    return 1;"));
});

test("undo: after a visit to another node, after a save, and after both", async () => {
  await follow(byFile("undo.py", "undone"), "def undone():");
  await typeAfter("return 1", "1");
  await follow(byFile("undo.py", "other"), "def other():");
  await codeTab("undone").click();
  await inCode("return 11").waitFor();
  await inCode("return 11").click();
  await page.keyboard.press(`${MOD}+z`);
  await until("undone", async () => !(await screen()).includes("return 11") && (await drafted().count()) === 0);
  await page.keyboard.press(`Shift+${MOD}+z`);
  await until("redone", async () => (await screen()).includes("return 11") && (await drafted().count()) === 1);

  await saved("undo.py", FILES["undo.py"].replace("return 1", "return 11"));
  await page.waitForTimeout(1200);
  await page.keyboard.press(`${MOD}+z`);
  await until("undo after the save is a new draft", async () => !(await screen()).includes("return 11") && (await drafted().count()) === 1);
  await page.keyboard.press(`Shift+${MOD}+z`);
  await until("and back to what the file holds is none", async () => (await drafted().count()) === 0);

  await follow(byFile("undo.py", "other"), "def other():");
  await codeTab("undone").click();
  await inCode("return 11").click();
  await page.keyboard.press(`${MOD}+z`);
  await until("after both", async () => !(await screen()).includes("return 11") && (await drafted().count()) === 1);
  await discardButton().click();
  await until("no draft", async () => (await drafted().count()) === 0 && (await screen()).includes("return 11"));
});

const ENDS = byFile("ends.py", "ended");
const newTab = async (address: string) => {
  const tab = watch(await context.newPage());
  await tab.goto(address);
  await row("file", "app.py", tab).waitFor();
  return tab;
};

test("two tabs of the browser: a reload keeps the draft, and the server's drafts are what a tab shows when it takes the project back", async () => {
  const taken = (tab: Page) => tab.getByRole("alert").filter({ hasText: "This project is open in another tab." });
  await follow(ENDS, "def ended(a):");
  await typeAfter("return a", "  # from A");
  // at once: what a reload loses
  await page.reload();
  await inCode("# from A").waitFor();

  const second = await newTab(page.url());
  await taken(page).waitFor();
  // opened for its draft, with nothing clicked
  await inCode("# from A", second).waitFor();
  await picture("23-the-draft-in-a-second-tab", second);
  await discardButton(second).click();
  await until("no draft", async () => (await drafted(second).count()) === 0);
  await typeAfter("return a", "  # from B", second);
  await second.waitForTimeout(800);
  await taken(page).getByRole("button", { name: "Use Here" }).click();
  await inCode("# from B").waitFor();
  assert.equal(await inCode("# from A").count(), 0, "the first tab's old draft does not come back");

  // and the other way: saved in the second tab, there is no draft in the first
  await taken(second).getByRole("button", { name: "Use Here" }).click();
  await inCode("# from B", second).click();
  await saved("ends.py", FILES["ends.py"].replace("return a", "return a  # from B"), "button", second);
  await taken(page).getByRole("button", { name: "Use Here" }).click();
  await inCode("# from B").waitFor();
  await until("no draft is left", async () => (await drafted().count()) === 0 && (await saveButton().count()) === 0);
  await second.close();
  write(at("ends.py"), FILES["ends.py"]);
  await until("the file's text", async () => !(await screen()).includes("from B"));
});

test("the browser's tab closed with a draft: opened again, the code editor comes by itself, in front of the docs page", async () => {
  await follow(ENDS, "def ended(a):");
  await typeAfter("return a", "  # kept");
  await page.waitForTimeout(600);
  const url = page.url();
  await page.close({ runBeforeUnload: true });
  await new Promise((resolve) => setTimeout(resolve, 500));
  page = await newTab(url);
  await inCode("# kept").waitFor();
  assert.equal(await tabs(), "[ended•]");
  await picture("24-opened-again-for-its-draft");
  assert.equal(text("ends.py"), FILES["ends.py"], "nothing is written without a Save");

  // and with a draft on the docs page too
  await reveal(byFile("noted.py", "documented"));
  await row("function", "documented").click({ button: "right", position: { x: 40, y: 8 } });
  await page.locator('.menu [data-command="vnoc.showDocs"]').click();
  await docs().getByRole("button", { name: "Edit", exact: true }).click();
  await docs().locator(".view-line").first().click();
  await page.keyboard.type("Typed in the docs page. ");
  await page.waitForTimeout(600);
  const url2 = page.url();
  await page.close({ runBeforeUnload: true });
  await new Promise((resolve) => setTimeout(resolve, 500));
  page = await newTab(url2);
  await inCode("# kept").waitFor();
  await page.locator("iframe.docs").waitFor({ state: "attached" });
  assert.equal(await page.getByRole("tab", { name: "Code" }).getAttribute("aria-selected"), "true");
  await picture("25-both-and-the-editor-in-front");
  await page.getByRole("tab", { name: "Docs" }).click();
  await docs().getByText("Typed in the docs page.").waitFor();
  await docs().getByRole("button", { name: "Discard" }).click();
  await page.getByRole("button", { name: "Close the docs" }).click();
  await inCode("# kept").waitFor();
  await discardButton().click();
  await until("no draft", async () => (await drafted().count()) === 0);
});

test("the server stopped and started with a draft: kept, not saved while away, saved with a Save after", async () => {
  await follow(ENDS, "def ended(a):");
  await typeAfter("return a", "  # before");
  away = true;
  await run.stop();
  await code().getByText(/V-NOC is not running/).waitFor();
  await inCode("# before").click();
  await page.keyboard.press("End");
  await page.keyboard.type(" and away");
  assert.equal(await saveButton().isDisabled(), true);
  await page.keyboard.press(`${MOD}+s`);
  await picture("26-the-server-is-away");
  await page.goto(await run.open(project));
  away = false;
  await inCode("# before and away").waitFor();
  await page.waitForTimeout(800);
  assert.equal(text("ends.py"), FILES["ends.py"], "nothing is written without a Save");
  await inCode("# before and away").click();
  await saved("ends.py", FILES["ends.py"].replace("return a", "return a  # before and away"), "button");
  write(at("ends.py"), FILES["ends.py"]);
});

test("tabs: italic, kept, a dot, closed, too many, and after a reload", async () => {
  await page.getByRole("button", { name: "Close the code editor" }).click();
  await page.locator("iframe.code").waitFor({ state: "detached" });
  await page.reload();
  await row("file", "app.py").waitFor();
  // a new window of the browser: no tabs of before
  const fresh = await newContext();
  const first = page;
  page = watch(await fresh.newPage());
  await first.close();
  // a link of the server lets one browser in, once
  await page.goto(await run.open(project));
  await row("file", "app.py").waitFor();
  await goTo(byFile("many.py", "many_00"), "def many_00():");
  await codeTab("many_00").dblclick();
  await follow(byFile("many.py", "many_01"), "def many_01():");
  assert.equal(await tabs(), "many_00 [MANY_01]", "the one that is not kept is in italics");
  await follow(byFile("many.py", "many_02"), "def many_02():");
  assert.equal(await tabs(), "many_00 [MANY_02]", "and the next takes its place");
  await codeTab("many_02").dblclick();
  await follow(byFile("many.py", "many_03"), "def many_03():");
  assert.equal(await tabs(), "many_00 many_02 [MANY_03]");
  await typeAfter("return 3", "0");
  await until("typing keeps it", async () => (await tabs()) === "many_00 many_02 [many_03•]");
  assert.equal(await code().getByRole("button", { name: "Close many_03" }).count(), 0, "one with a draft has no ✕");
  await codeTab("many_03").click({ button: "middle" });
  assert.equal(await tabs(), "many_00 many_02 [many_03•]", "and a middle click does not close it");
  await (await inTree("function", "many_04")).dblclick();
  await inCode("def many_04():").waitFor();
  assert.equal(await tabs(), "many_00 many_02 many_03• [many_04]", "a double click on the row keeps it");
  await picture("18-tabs");

  await codeTab("many_00").click();
  await inCode("def many_00():").waitFor();
  await code().getByRole("button", { name: "Close many_00" }).click();
  await inCode("def many_04():").waitFor();
  assert.equal(await tabs(), "many_02 many_03• [many_04]", "the one used before it comes");
  await codeTab("many_02").click({ button: "middle" });
  assert.equal(await tabs(), "many_03• [many_04]");
  await codeTab("many_04").focus();
  await page.keyboard.press("ArrowLeft");
  await inCode("return 30").waitFor();
  assert.equal(await tabs(), "[many_03•] many_04");
  await page.keyboard.press("ArrowRight");
  await inCode("def many_04():").waitFor();
  await page.keyboard.press("Delete");
  await inCode("return 30").waitFor();
  assert.equal(await tabs(), "[many_03•]");

  for (let i = 5; i < 12; i++) await (await inTree("function", `many_${String(i).padStart(2, "0")}`)).dblclick();
  for (const name of ["helper", "uses"]) {
    await reveal(byFile("app.py", name));
    await (await inTree("function", name)).dblclick();
  }
  await (await inTree("file", "app.py")).dblclick();
  for (let i = 0; i < 3; i++) await (await inTree("function", `many_0${i}`)).dblclick();
  await inCode("def many_02():").waitFor();
  await picture("19-too-many-tabs");
  const held = await tabs();
  await page.reload();
  await inCode("def many_02():").waitFor();
  assert.equal(await tabs(), held, "a reload brings the tabs and which was in front");
  await codeTab("many_03").click();
  await inCode("return 30").waitFor();

  await page.getByRole("button", { name: "Close the code editor" }).click();
  await page.locator("iframe.code").waitFor({ state: "detached" });
  await chip().getByText("1 unsaved draft").waitFor();
  await picture("20-closed-with-a-draft");
  await follow(byFile("many.py", "many_00"), "def many_00():").catch(() => {});
  await chip().click();
  await inCode("return 30").waitFor();
  assert.ok((await tabs()).includes("[many_03•]"));
  await discardButton().click();
  await until("no draft", async () => (await drafted().count()) === 0);
});

for (const os of process.platform === "darwin" ? (["mac", "linux"] as const) : (["linux"] as const)) {
  test(`each key of the table, as on ${os === "mac" ? "a Mac" : "Linux"}`, async () => {
    const own = await newContext(os === "linux" ? "linux" : undefined);
    const first = page;
    page = watch(await own.newPage());
    await first.close();
    await page.goto(await run.open(project));
    await row("file", "app.py").waitFor();
    await goTo(byFile("keys.py", "keyed"), "def keyed():");
    const mac = os === "mac";
    const mod = mac ? "Meta" : "Control";
    const click = async (words: string) => {
      await inCode(words).click();
      await page.keyboard.press("End");
    };
    const is = (what: string, want: string) => until(what, async () => (await screen()) === want).catch(async (e) => assert.fail(`${String(e)}: ${JSON.stringify(await screen())}`));
    const start = "def keyed():\n    alpha = 1\n    beta = 2\n    gamma = 3\n    return alpha";
    const back = async () => {
      await discardButton().click();
      await until("no draft", async () => (await drafted().count()) === 0);
      await is("the file's text", start);
    };

    await is("the start", start);
    await click("beta = 2");
    await page.keyboard.type("0");
    await page.keyboard.press(`${mod}+z`);
    await is("undo", start);
    await page.keyboard.press(mac ? "Shift+Meta+z" : "Control+y");
    await is("redo", start.replace("beta = 2", "beta = 20"));
    await back();

    await click("beta = 2");
    await page.keyboard.press(`${mod}+/`);
    await is("comment a line", start.replace("beta = 2", "# beta = 2"));
    await page.keyboard.press(`${mod}+/`);
    await is("and back", start);

    await page.keyboard.press("Alt+ArrowUp");
    await is("move a line", "def keyed():\n    beta = 2\n    alpha = 1\n    gamma = 3\n    return alpha");
    await page.keyboard.press("Alt+ArrowDown");
    await is("and back", start);
    // VS Code's on Linux has Control too
    await page.keyboard.press(mac ? "Shift+Alt+ArrowDown" : "Control+Shift+Alt+ArrowDown");
    await is("copy a line", start.replace("    beta = 2\n", "    beta = 2\n    beta = 2\n"));
    await page.keyboard.press(`Shift+${mod}+k`);
    await is("delete a line", start);

    await click("alpha = 1");
    await page.keyboard.press("Home");
    await page.keyboard.press(`${mod}+d`);
    await page.keyboard.press(`${mod}+d`);
    await page.keyboard.type("omega");
    await is("the next one like it too", start.replaceAll("alpha", "omega"));
    await back();
    await click("gamma = 3");
    // and on Linux a cursor is added with Shift+Alt
    await page.keyboard.press(mac ? "Alt+Meta+ArrowUp" : "Shift+Alt+ArrowUp");
    await page.keyboard.type("0");
    await is("a cursor above", start.replace("beta = 2", "beta = 20").replace("gamma = 3", "gamma = 30"));
    await back();

    const word = mac ? "Alt" : "Control";
    await click("gamma = 3");
    await page.keyboard.press(`${word}+ArrowLeft`);
    await page.keyboard.press(`${word}+ArrowLeft`);
    await page.keyboard.type("x");
    await is("by word", start.replace("gamma = 3", "gamma x= 3"));
    await back();
    await click("gamma = 3");
    await page.keyboard.press(`${word}+Backspace`);
    await is("delete a word", start.replace("gamma = 3", "gamma = "));
    await back();

    await click("beta = 2");
    await page.keyboard.press(`${mod}+]`);
    await is("indent", start.replace("    beta", "        beta"));
    await page.keyboard.press(`${mod}+[`);
    await is("and back", start);
    await page.keyboard.press("Home");
    await page.keyboard.press("Tab");
    await is("Tab indents", start.replace("    beta", "        beta"));
    await page.keyboard.press("Shift+Tab");
    await is("and Shift+Tab back", start);

    await click("return alpha");
    // as a person types: Monaco pairs only where the line's colours are done
    const slow = { delay: 40 };
    await page.keyboard.type("\nx = (", slow);
    await is("the closing bracket", `${start}\n    x = ()`);
    await page.keyboard.type("'", slow);
    await is("and quote", `${start}\n    x = ('')`);
    await page.keyboard.type("a')", slow);
    await is("typed over, not twice", `${start}\n    x = ('a')`);
    await back();

    // replace
    await click("beta = 2");
    await page.keyboard.press(mac ? "Alt+Meta+f" : "Control+h");
    const widget = code().locator(".find-widget");
    await widget.locator(".replace-part textarea").waitFor();
    await widget.locator(".find-part textarea").fill("alpha");
    await widget.locator(".replace-part textarea").fill("delta");
    await page.keyboard.press(mac ? "Meta+Enter" : "Control+Alt+Enter");
    await is("replace all", start.replaceAll("alpha", "delta"));
    await picture(`21-replace-${os}`);
    await page.keyboard.press("Escape");
    await back();

    // out of the editor by the keyboard
    await click("beta = 2");
    await page.keyboard.press(mac ? "Control+Shift+m" : "Control+m");
    await page.keyboard.press("Tab");
    await page.waitForTimeout(200);
    assert.equal(await screen(), start, "Tab moves the keyboard then, and types nothing");
    await page.keyboard.press(mac ? "Control+Shift+m" : "Control+m");

    // save, wherever in the window the keyboard is
    await click("beta = 2");
    await page.keyboard.type("1");
    await sidebar().getByRole("combobox", { name: "Search nodes" }).click();
    await page.keyboard.press(`${mod}+s`);
    await page.waitForTimeout(500);
    assert.equal(text("keys.py"), FILES["keys.py"], "in another page it saves nothing of the editor, and no browser's box opens");
    await code().locator(".crumbs button").first().focus();
    await saved("keys.py", FILES["keys.py"].replace("beta = 2", "beta = 21"), "key").catch(async (e) => assert.fail(String(e)));
    write(at("keys.py"), FILES["keys.py"]);
    await is("the file's text", start);
  });
}

test("both themes", async () => {
  await follow(byFile("keys.py", "keyed"), "def keyed():");
  await follow(byFile("app.py", "helper"), "def helper(y):");
  await typeAfter("return y + 1", "0");
  for (const theme of ["dark", "light"] as const) {
    await page.emulateMedia({ colorScheme: theme });
    await page.waitForTimeout(700);
    await picture(`22-a-draft-${theme}`);
  }
  await discardButton().click();
});
