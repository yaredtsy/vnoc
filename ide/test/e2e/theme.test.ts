import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as path from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";

import type { Frame, Page, Route } from "playwright-core";

import { back, backgroundOf, bordersOf, fillOf, kind, mark as markHere, marked as isMarked, post, sizeOf, styled, wrongColours } from "./inPage.mjs";
import { type Served, gitIn, pictures, served, until, vnocIn, write } from "./serve.ts";

// A light and a dark theme (docs/38-standalone/06-steps.md, S6a): everything the window draws is in the theme chosen, from the first paint, and a change
// is live. Each thing is pictured in both, in `out/theme/`, and the colours the browser computed are read: none of the other theme is left.

const out = pictures("theme");
type Colours = "dark" | "light";

const APP = `def uses(x):
    return helper(x) + 1


def helper(y):
    return y


def lonely():
    return 0
`;
const NOTE = 'Words, `code`, and [a link](https://example.com).\n\n```python\nuses(1)\n```\n\n> said before\n\n| a | b |\n|---|---|\n| 1 | 2 |\n';
const PAGE =
  '<!doctype html><html><head><title>Page of uses</title></head><body style="background:var(--vnoc-bg);color:var(--vnoc-fg)"><h1>Page of uses</h1><p style="color:var(--vnoc-muted)">Muted.</p></body></html>\n';
const DIAGRAM = "First this.\n\n```mermaid\ngraph TD\n  a[uses] --> b[helper]\n```\n";

const shellFile = (name: string) => fs.readFileSync(fileURLToPath(new URL(`../../shell/${name}`, import.meta.url)), "utf8");

/** The values of one theme in the shell's `theme.css`, and the colours its `look.css` has for it. */
function valuesOf(theme: Colours): string[] {
  const css = shellFile("theme.css");
  const rule = css.slice(css.indexOf(`:root[data-theme="${theme}"] {`));
  const own = [...shellFile("look.css").matchAll(new RegExp(`:root\\[data-theme="${theme}"\\][^{]*\\{([^}]*)\\}`, "g"))].flatMap(([, body]) => [...body.matchAll(/(#[0-9a-f]{6});/g)].map((m) => m[1]));
  return [...rule.slice(0, rule.indexOf("}")).matchAll(/--vscode-[\w-]+: ([^;]+);/g)].map((m) => m[1]).filter((v) => v !== "initial").concat(own);
}
const VALUES: Record<Colours, string[]> = { dark: valuesOf("dark"), light: valuesOf("light") };

let run: Served;
let project: string;
let second: string;
let page: Page;
let address: string;
const errors: string[] = [];

const sidebar = () => page.frameLocator("iframe.sidebar");
const canvas = () => page.frameLocator("iframe.canvas");
const docs = () => page.frameLocator("iframe.docs");
const row = (kind: string, name: string) => sidebar().getByRole("treeitem", { name: new RegExp(`^${kind} ${name.replaceAll(".", "\\.")},`) });
const card = (id: string) => canvas().locator(`.react-flow__node[data-id="${id}"]`);
const modal = () => page.locator('[aria-modal="true"]');
const frameOf = async (name: string): Promise<Frame> => (await (await page.locator(`iframe.${name}`).elementHandle())!.contentFrame())!;
/** what every document of the tab has on `<body>`: the shell, the frames, and an HTML doc is not one of ours */
const bodies = (on: Page) =>
  Promise.all(
    on
      .frames()
      .filter((frame) => !frame.url().startsWith("about:"))
      .map((frame) => frame.evaluate(kind)),
  );
const settle = () => page.waitForTimeout(700);

/** The colours drawn in a document that are not the theme's. */
const wrongIn = (frame: Frame, theme: Colours) => frame.evaluate(wrongColours, { theme, own: VALUES[theme], other: VALUES[theme === "dark" ? "light" : "dark"] });

const wrong: string[] = [];

/** What is on the window, in both themes: the computer changes, and the choice is *Same as the Computer*. */
async function both(name: string, on = page): Promise<void> {
  for (const theme of ["dark", "light"] as const) {
    await on.emulateMedia({ colorScheme: theme });
    await on.waitForTimeout(700);
    await on.screenshot({ path: path.join(out, `${name}-${theme}.png`) });
    assert.deepEqual([...new Set(await bodies(on))], [`vscode-${theme}`], `${name}: every document of the tab is ${theme}`);
    for (const frame of on.frames()) for (const line of await wrongIn(frame, theme)) wrong.push(`${name} ${theme} ${new URL(frame.url()).pathname.split("/").pop() || "shell"}: ${line}`);
  }
  assert.deepEqual(errors, [], "no error in the browser's console");
}

before(async () => {
  fs.rmSync(out, { recursive: true, force: true });
  fs.mkdirSync(out, { recursive: true });
  run = await served("theme");
  project = path.join(run.tmp, "shop");
  second = path.join(run.tmp, "other");
  write(path.join(second, "one.py"), "def one():\n    return 1\n");
  write(path.join(project, "app.py"), APP);
  const git = gitIn(project);
  git.start();
  const vnoc = vnocIn(project);
  vnoc(["init"]);
  vnoc(["doc", "new", "app.py::uses", "--title", "Why uses", "--body-file", "-"], NOTE);
  vnoc(["doc", "new", "app.py::uses", "--title", "Page of uses", "--html", "--body-file", "-"], PAGE);
  vnoc(["doc", "new", "app.py::lonely", "--title", "Why lonely", "--body-file", "-"], "It is alone.\n");
  git.all("fixture");
  const id = /started (\S+)/.exec(vnoc(["tour", "start", "--title", "What uses does", "--question", "what does uses do", "--author", "test"]))![1];
  vnoc(["tour", "add", id, "app.py::uses", "--body-file", "-"], DIAGRAM);
  vnoc(["tour", "add", id, "app.py::helper", "--from", "s1", "--line", "2", "--body-file", "-"], "And then `helper`:\n\n```python\nhelper(1)\n```\n");
  vnoc(["tour", "finish", id]);

  address = await run.open(project);
  const context = await run.browser.newContext({ viewport: { width: 1500, height: 900 }, reducedMotion: "reduce", colorScheme: "dark", permissions: ["clipboard-read", "clipboard-write"] });
  page = await context.newPage();
  page.on("console", (message) => void (message.type() === "error" && errors.push(`${message.text()} (${message.location().url})`)));
  page.on("pageerror", (error) => errors.push(error.stack ?? error.message));
  await page.goto(address);
  await row("file", "app.py").waitFor();
});

after(async () => {
  await run?.end();
});

/** A page's scripts are held back: what is on the screen is what its HTML and style sheets draw. */
async function held(pattern: RegExp): Promise<() => Promise<void>> {
  const waiting: Route[] = [];
  let open = false;
  await page.route(pattern, (route) => void (open ? route.continue() : waiting.push(route)));
  return async () => {
    open = true;
    for (const route of waiting.splice(0)) await route.continue();
    await page.unroute(pattern);
  };
}

const backOf = (frame: Frame) => frame.evaluate(back);
const BACK: Record<Colours, { editor: string; side: string }> = {
  dark: { editor: "rgb(31, 31, 31)", side: "rgb(24, 24, 24)" },
  light: { editor: "rgb(255, 255, 255)", side: "rgb(248, 248, 248)" },
};

/** *Colours* at the foot: its list, and one of its three. */
async function choose(choice: "Same as the Computer" | "Dark" | "Light"): Promise<void> {
  await page.locator("footer button.theme").click();
  await modal().getByRole("option", { name: choice }).click();
  await modal().waitFor({ state: "detached" });
  await until(`the button to say ${choice}`, async () => (await page.locator("footer button.theme").getAttribute("title")) === `Colours: ${choice}`);
}

test("nothing is drawn in the wrong colours first, in the shell or in a frame, for all three choices", async () => {
  const cases = [
    ["Same as the Computer", "dark", "dark"],
    ["Same as the Computer", "light", "light"],
    ["Dark", "light", "dark"],
    ["Light", "dark", "light"],
  ] as const;
  for (const [at, [choice, computer, theme]] of cases.entries()) {
    await page.emulateMedia({ colorScheme: computer });
    await choose(choice);
    // the shell, before its script: its HTML and CSS alone
    const shell = await held(/\/shell\/shell\.js$/);
    await page.reload({ waitUntil: "commit" });
    await page.mainFrame().waitForFunction(styled);
    assert.equal(await backOf(page.mainFrame()), BACK[theme].editor, `the shell, ${choice} on a ${computer} computer`);
    await page.screenshot({ path: path.join(out, `00-first-paint-${at + 1}-shell-${theme}.png`) });
    // the frames, before theirs
    const frames = await held(/\/assets\/.*\.js$/);
    await shell();
    for (const name of ["sidebar", "canvas"]) {
      await page.locator(`iframe.${name}`).waitFor();
      let frame = await frameOf(name);
      await until(`the ${name}'s document`, async () => (frame = await frameOf(name)).url().includes("/p/"));
      await frame.waitForFunction(styled);
      assert.equal(await backOf(frame), name === "sidebar" ? BACK[theme].side : BACK[theme].editor, `the ${name}, ${choice} on a ${computer} computer`);
    }
    await page.screenshot({ path: path.join(out, `00-first-paint-${at + 1}-frames-${theme}.png`) });
    await frames();
    await row("file", "app.py").waitFor();
  }
  assert.equal((JSON.parse(fs.readFileSync(path.join(run.home, "settings.json"), "utf8")) as { theme: string }).theme, "light");
  await choose("Same as the Computer");
});

/** Marks every document of the tab, to see later that none was loaded again. */
const mark = () => Promise.all(page.frames().map((frame) => frame.evaluate(markHere)));
const marked = () => Promise.all(page.frames().map((frame) => frame.evaluate(isMarked)));

test("the tree and the canvas, a menu, a question, a list and a message, in both", async () => {
  await row("file", "app.py").click();
  await until("app.py to be open", async () => {
    if ((await row("file", "app.py").getAttribute("aria-expanded")) === "true") return true;
    await page.keyboard.press("ArrowRight");
    await page.waitForTimeout(300);
    return false;
  });
  await card("app.py::uses").waitFor();
  await mark();
  await both("01-the-tree-and-the-canvas");
  const borders = await page.locator(".side button.icon").evaluateAll(bordersOf);
  assert.deepEqual([...new Set(borders)], ["0px"], "an icon button has no border");

  await row("function", "uses").click({ button: "right", position: { x: 40, y: 8 } });
  await page.locator('.menu [data-command="vnoc.copyPath"]').hover();
  await both("02-the-menu");
  await page.keyboard.press("Escape");
  await canvas().getByRole("button", { name: /fit view/i }).click();
  await card("app.py::helper").getByRole("button", { name: "Go to Code" }).click();
  await page.frameLocator("iframe.code").locator(".view-line").filter({ hasText: "def helper" }).waitFor();
  await both("03-the-code-editor");
  await page.getByRole("button", { name: "Close the code editor" }).click();
  // what the browser cannot do yet says so: a tour as a file
  const tours = sidebar().locator('[data-section="tours"]');
  await tours.locator('[data-part="more"]').click();
  await sidebar().getByRole("menuitem", { name: "Import a Tour from JSON…" }).click();
  await page.locator(".notices .message").filter({ hasText: "not in the browser yet" }).hover();
  await both("03-a-message");
  await page.locator(".notices .message button.close").click();

  await row("function", "helper").click({ button: "right", position: { x: 40, y: 8 } });
  await page.locator('.menu [data-command="vnoc.addDoc"]').click();
  await modal().locator("input").fill("A title");
  await both("04-a-question");
  await page.keyboard.press("Escape");

  await page.locator("footer button.theme").click();
  await modal().getByRole("option", { name: "Same as the Computer" }).waitFor();
  await both("05-a-list");
  await page.keyboard.press("Escape");

  await page.locator("footer .trust").click();
  await both("06-the-question-of-trust");
  await page.keyboard.press("Escape");
  assert.ok((await marked()).every(Boolean), "no document was loaded again");
});

test("the button changes it at once, in every frame, and a computer's change then does nothing", async () => {
  await page.emulateMedia({ colorScheme: "dark" });
  await mark();
  await choose("Light");
  await settle();
  assert.deepEqual([...new Set(await bodies(page))], ["vscode-light"]);
  await page.screenshot({ path: path.join(out, "07-light-by-the-button-on-a-dark-computer.png") });
  await page.emulateMedia({ colorScheme: "light" });
  await choose("Dark");
  await settle();
  assert.deepEqual([...new Set(await bodies(page))], ["vscode-dark"]);
  await page.screenshot({ path: path.join(out, "08-dark-by-the-button-on-a-light-computer.png") });
  assert.ok((await marked()).every(Boolean), "no document was loaded again");
  await choose("Same as the Computer");
});

test("a doc, an HTML doc and the code of a card follow", async () => {
  await row("function", "uses").click();
  await card("app.py::uses").waitFor();
  await canvas().getByRole("button", { name: /fit view/i }).click();
  await card("app.py::uses").getByRole("button", { name: "Code in Card" }).click();
  await canvas().locator(".monaco-editor .view-lines").first().waitFor();
  const editor = () => canvas().locator(".monaco-editor .monaco-editor-background").first().evaluate(backgroundOf);
  await mark();
  await both("09-the-code-of-a-card");
  assert.equal(await editor(), "rgb(255, 255, 255)", "the code is light");
  await page.emulateMedia({ colorScheme: "dark" });
  await settle();
  assert.notEqual(await editor(), "rgb(255, 255, 255)", "the code is dark");

  await page.locator('[data-more="vnoc.structure"]').waitFor();
  await row("function", "uses").click({ button: "right", position: { x: 40, y: 8 } });
  await page.locator('.menu [data-command="vnoc.showDocs"]').click();
  await docs().getByRole("combobox", { name: "Doc" }).click();
  await docs().getByRole("option", { name: "Why uses" }).click();
  await docs().getByText("said before").waitFor();
  await mark();
  await both("10-a-note");
  await docs().getByRole("combobox", { name: "Doc" }).click();
  await both("11-the-list-of-docs");
  await docs().getByRole("option", { name: "Page of uses" }).click();
  const inside = docs().frameLocator('iframe[title^="Page"]');
  await inside.getByText("Muted.").waitFor();
  const words = () => inside.locator("body").evaluate(backgroundOf);
  await mark();
  await both("12-an-html-doc");
  assert.equal(await words(), BACK.light.editor, "the HTML doc is light");
  await page.emulateMedia({ colorScheme: "dark" });
  await settle();
  assert.equal(await words(), BACK.dark.editor, "the HTML doc is dark");
  assert.ok((await marked()).every(Boolean), "no document was loaded again");

  // what a page or a doc posts does not change it
  await choose("Dark");
  const doc = (await (await docs().locator('iframe[title^="Page"]').elementHandle())!.contentFrame())!;
  for (const frame of [await frameOf("canvas"), await frameOf("sidebar"), await frameOf("docs"), doc]) await frame.evaluate(post);
  await settle();
  assert.deepEqual([...new Set(await bodies(page))], ["vscode-dark"]);
  assert.equal(await modal().count(), 0, "no list of colours");
  await choose("Same as the Computer");
  await docs().getByRole("button", { name: "Close the doc panel" }).click();
});

test("a tour: its cover, its diagram and its code, in both", async () => {
  const section = sidebar().locator('[data-section="tours"]');
  if (!(await section.getByText("What uses does").first().isVisible())) await section.getByRole("button", { name: /tours/i }).first().click();
  await section.getByText("What uses does").first().click();
  const stage = canvas().locator("[data-stage]");
  await stage.getByRole("button", { name: /Start/ }).waitFor();
  await mark();
  await both("13-the-cover-of-a-tour");
  await stage.getByRole("button", { name: /Start/ }).click();
  await stage.locator(".tour-diagram-drawn svg").waitFor();
  // two boxes, one under the other: with Reduce Motion on, which this browser has, a transition of any length put them more than 1200 px apart
  const size = await stage.locator(".tour-diagram-drawn svg").first().evaluate(sizeOf);
  assert.ok(size.width < 400 && size.height < 400, `the diagram is ${size.width} by ${size.height}`);
  /** what Mermaid filled a node with */
  const node = () => stage.locator(".tour-diagram-drawn svg .node rect").first().evaluate(fillOf);
  await page.emulateMedia({ colorScheme: "dark" });
  await settle();
  const dark = await node();
  await both("14-a-diagram");
  assert.notEqual(await node(), dark, "the diagram is drawn again in the other theme");
  // and with Reduce Motion off, drawn again by the change of theme
  await page.emulateMedia({ colorScheme: "light", reducedMotion: "no-preference" });
  await settle();
  await stage.locator(".tour-diagram-drawn svg").waitFor();
  const moving = await stage.locator(".tour-diagram-drawn svg").first().evaluate(sizeOf);
  assert.ok(moving.width < 400 && moving.height < 400, `with motion the diagram is ${moving.width} by ${moving.height}`);
  await page.emulateMedia({ colorScheme: "dark", reducedMotion: "reduce" });
  await settle();
  await stage.getByRole("button", { name: /Next/ }).click();
  await stage.getByText("And then").waitFor();
  await both("15-code-in-a-tour");
  assert.ok((await marked()).every(Boolean), "no document was loaded again");
  await stage.getByRole("button", { name: /Finish/ }).click();
  await canvas().locator('[data-part="end"]').waitFor();
  await both("16-the-end-of-a-tour");
  await stage.getByRole("button", { name: "Close Tour" }).click();
});

test("Needs Attention, the log, another project and the list of projects", async () => {
  write(path.join(project, "app.py"), fs.readFileSync(path.join(project, "app.py"), "utf8").replace(/\n\ndef lonely\(\):[\s\S]*$/, ""));
  await page.locator(".attention").getByRole("treeitem").filter({ hasText: "lonely" }).waitFor();
  await both("17-needs-attention");

  // another project, in another tab: a choice in one is the other's too
  const other = await page.context().newPage();
  await other.emulateMedia({ colorScheme: "dark" });
  await other.goto(await run.open(second));
  await other.frameLocator("iframe.sidebar").getByRole("treeitem").first().waitFor();
  await choose("Light");
  await until("the other project to be light", async () => (await bodies(other)).every((b) => b === "vscode-light"));
  await other.screenshot({ path: path.join(out, "18-the-other-project-light.png") });
  await choose("Same as the Computer");
  await until("the other project to follow the computer", async () => (await bodies(other)).every((b) => b === "vscode-dark"));

  // the list at `/`: it has the theme when it is loaded
  for (const theme of ["dark", "light"] as const) {
    await other.emulateMedia({ colorScheme: theme });
    await other.goto(new URL("/", address).href);
    await other.getByText("shop").first().waitFor();
    await other.screenshot({ path: path.join(out, `19-the-list-of-projects-${theme}.png`) });
    assert.equal(await backOf(other.mainFrame()), BACK[theme].editor);
    for (const line of await wrongIn(other.mainFrame(), theme)) wrong.push(`19-the-list-of-projects ${theme}: ${line}`);
  }
  await other.close();

  // the core crashes until the window says so
  await until("the notice of a core that stopped", async () => {
    if (await page.getByRole("button", { name: "Try Again" }).first().isVisible()) return true;
    run.killCores();
    await page.waitForTimeout(1500);
    return false;
  });
  errors.length = 0;
  await both("20-a-core-that-stopped");
  await page.getByRole("button", { name: "Show Log" }).first().click();
  await modal().locator("pre").waitFor();
  await both("21-the-log");
  await modal().getByRole("button", { name: "Close" }).click();
});

test("no colour of the other theme is left", () => {
  assert.deepEqual(wrong, []);
});
