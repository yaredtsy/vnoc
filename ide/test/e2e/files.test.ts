import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as path from "node:path";
import { after, before, test } from "node:test";

import type { Page } from "playwright-core";

import { still } from "./inPage.mjs";
import { type Served, gitIn, pictures, served, until, vnocIn, write } from "./serve.ts";

// The browser follows the files on disk (docs/38-standalone/06-steps.md, S6a): what is changed beside it is on the page with no click. A picture for each
// part is in `out/files/`.

const out = pictures("files");

const APP = `from lib import inc


def uses(x):
    return helper(inc(x))


def helper(y):
    return y


def lonely():
    return 0
`;
const PAGE = (words: string) => `<!doctype html><html><head><title>Page of uses</title></head><body><h1>Page of uses</h1><p>${words}</p></body></html>\n`;

let run: Served;
let project: string;
let page: Page;
/** every error the browser's console had */
const errors: string[] = [];
/** what the server sent the tab, in order */
const got: { to?: string; message?: { type?: string; name?: string }; ask?: number; kind?: string; text?: string; notice?: string }[] = [];

const at = (...parts: string[]) => path.join(project, ...parts);
const app = () => fs.readFileSync(at("app.py"), "utf8");
const sidebar = () => page.frameLocator("iframe.sidebar");
const canvas = () => page.frameLocator("iframe.canvas");
const docs = () => page.frameLocator("iframe.docs");
const stage = () => canvas().locator("[data-stage]");
const row = (kind: string, name: string) => sidebar().getByRole("treeitem", { name: new RegExp(`^${kind} ${name.replaceAll(".", "\\.")},`) });
const gone = (kind: string, name: string) => row(kind, name).waitFor({ state: "detached" });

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

async function picture(name: string): Promise<void> {
  await (await (await page.locator("iframe.canvas").elementHandle())!.contentFrame())!.evaluate(still);
  await page.screenshot({ path: path.join(out, `${name}.png`) });
  assert.deepEqual(errors, [], "no error in the browser's console");
}

before(async () => {
  fs.rmSync(out, { recursive: true, force: true });
  fs.mkdirSync(out, { recursive: true });
  run = await served("files");
  project = path.join(run.tmp, "shop");
  write(at("app.py"), APP);
  write(at("lib.py"), "def inc(n):\n    return n + 1\n");
  write(at("pkg", "inner", "mod.py"), "def deep():\n    return 1\n");
  write(at("old", "stale.py"), "def stale():\n    return 1\n");
  const git = gitIn(project);
  git.start();
  const vnoc = vnocIn(project);
  vnoc(["init"]);
  vnoc(["doc", "new", "app.py::uses", "--title", "Why uses", "--body-file", "-"], "The first words of the note.\n");
  vnoc(["doc", "new", "app.py::uses", "--title", "Page of uses", "--html", "--body-file", "-"], PAGE("The first words of the page."));
  git.all("fixture");

  // another branch, with many other files, without `old/` and with a function more
  git("checkout", "-q", "-b", "many");
  for (let folder = 0; folder < 10; folder++) for (let file = 0; file < 30; file++) write(at("gen", `part${folder}`, `m${file}.py`), `def f${folder}_${file}():\n    return ${file}\n`);
  fs.rmSync(at("old"), { recursive: true });
  fs.appendFileSync(at("app.py"), "\n\ndef on_branch():\n    return 2\n");
  git.all("many files");
  git("checkout", "-q", "main");

  const address = await run.open(project);
  const context = await run.browser.newContext({ viewport: { width: 1500, height: 900 }, reducedMotion: "reduce" });
  page = await context.newPage();
  page.on("console", (message) => void (message.type() === "error" && errors.push(`${message.text()} (${message.location().url})`)));
  page.on("pageerror", (error) => errors.push(error.stack ?? error.message));
  page.on("websocket", (socket) => socket.on("framereceived", ({ payload }) => got.push(JSON.parse(String(payload)))));
  await page.goto(address);
});

after(async () => {
  await run?.end();
});

test("a function renamed on disk moves in the tree, with no click", async (t) => {
  await open("file", "app.py");
  await row("function", "lonely").waitFor();
  const times: number[] = [];
  let name = "lonely";
  for (const next of ["solitary", "alone", "only", "single", "solitary"]) {
    const before = Date.now();
    write(at("app.py"), app().replace(`def ${name}(`, `def ${next}(`));
    await row("function", next).waitFor();
    times.push(Date.now() - before);
    await gone("function", name);
    name = next;
  }
  times.sort((a, b) => a - b);
  t.diagnostic(`from the write of a renamed function to its row: ${times.join(", ")} ms`);
  await picture("01-a-function-renamed");
});

test("a file made, a folder moved, a folder deleted", async () => {
  write(at("fresh.py"), "def fresh():\n    return 3\n");
  await row("file", "fresh.py").waitFor();
  // the canvas draws only the cards in view
  await canvas().getByRole("button", { name: /fit view/i }).click();
  await canvas().locator('.react-flow__node[data-id="fresh.py"]').waitFor();
  await picture("02-a-file-made");

  await row("folder", "pkg").waitFor();
  fs.renameSync(at("pkg"), at("moved"));
  await row("folder", "moved").waitFor();
  await gone("folder", "pkg");
  await canvas().locator('.react-flow__node[data-id="moved"]').waitFor();
  await picture("03-a-folder-moved");

  fs.rmSync(at("moved"), { recursive: true });
  await gone("folder", "moved");
  await canvas().locator('.react-flow__node[data-id="moved"]').waitFor({ state: "detached" });
  await picture("04-a-folder-deleted");
});

/** The file of the doc of this title. */
function docFile(extension: ".md" | ".html"): string {
  const nodes = at(".vnoc", "nodes");
  const found = fs.readdirSync(nodes, { recursive: true, encoding: "utf8" }).filter((file) => file.endsWith(extension));
  assert.equal(found.length, 1, found.join(" "));
  return path.join(nodes, found[0]);
}

test("a doc changed on disk changes on the page while it is shown: a note, and a page", async () => {
  await sidebar().getByRole("combobox", { name: "Search nodes" }).fill("Why uses");
  await sidebar().getByRole("option").filter({ hasText: "Why uses" }).first().click();
  await docs().getByText("The first words of the note.").waitFor();
  await sidebar().getByRole("combobox", { name: "Search nodes" }).fill("");
  const note = docFile(".md");
  write(note, fs.readFileSync(note, "utf8").replace("The first words of the note.", "An agent wrote this note again."));
  await docs().getByText("An agent wrote this note again.").waitFor();
  await picture("05-a-note-changed");

  await docs().getByRole("combobox", { name: "Doc" }).click();
  await docs().getByRole("option", { name: "Page of uses" }).click();
  const inside = docs().frameLocator('iframe[title^="Page"]');
  await inside.getByText("The first words of the page.").waitFor();
  const html = docFile(".html");
  write(html, fs.readFileSync(html, "utf8").replace("The first words of the page.", "An agent wrote this page again."));
  await inside.getByText("An agent wrote this page again.").waitFor();
  await picture("06-a-page-changed");
  await docs().getByRole("button", { name: "Close the doc panel" }).click();
  await page.locator("iframe.docs").waitFor({ state: "detached" });
});

/** A file is made and seen: what the watcher heard before it has reached the core, and what the core said of that has reached the tab. */
async function marker(name: string): Promise<void> {
  write(at(name), "def marked():\n    return 0\n");
  await row("file", name).waitFor();
}

test("what the server writes itself (an ID line, and .vnoc) is heard again, and asks for nothing twice", async () => {
  await marker("mark_one.py");
  const from = got.length;
  await row("function", "helper").click({ button: "right", position: { x: 40, y: 8 } });
  await page.locator('.menu [data-command="vnoc.addDoc"]').click();
  await page.locator('[aria-modal="true"] input').fill("About helper");
  await page.locator('[aria-modal="true"] input').press("Enter");
  await until("the ID line", () => /def helper\(y\):\n\s+"""ID: /.test(app()));
  await docs().getByText("About helper").first().waitFor();
  await marker("mark_two.py");
  await marker("mark_three.py");
  const indexed = got.slice(from).filter((m) => m.to === "canvas" && m.message?.type === "event" && m.message.name === "indexChanged");
  assert.equal(indexed.length, 3, "one new index for the doc with its ID line, one for each of the two files after it");
  assert.equal(await page.locator(".notices > *").count(), 0, "no message");
  await picture("07-after-a-doc-was-added");
  await docs().getByRole("button", { name: "Close the doc panel" }).click();
  await page.locator("iframe.docs").waitFor({ state: "detached" });
});

test("a tour written with the command line is in TOURS, grows, and plays to its end; nothing is clicked for it", async () => {
  const vnoc = vnocIn(project);
  const line = (text: string) => app().split("\n").findIndex((l) => l.includes(text)) + 1;
  const id = /started (\S+)/.exec(vnoc(["tour", "start", "--title", "What uses does", "--question", "what does uses do", "--author", "test"]))![1];
  const section = sidebar().locator('[data-section="tours"]');
  await section.getByText("What uses does").first().waitFor();
  await canvas().locator('[data-stage="cover"]').waitFor();
  await picture("08-a-tour-started");

  vnoc(["tour", "add", id, "app.py::uses", "--body-file", "-"], "It takes a number.\n");
  await canvas().getByText("It takes a number.").or(canvas().getByRole("button", { name: /Start/ })).first().waitFor();
  await section.getByText("1 stop", { exact: false }).first().waitFor();
  vnoc(["tour", "add", id, "app.py::helper", "--from", "s1", "--line", String(line("return helper(inc(x))")), "--body-file", "-"], "The helper keeps it.\n");
  vnoc(["tour", "add", id, "lib.py::inc", "--from", "s1", "--line", String(line("return helper(inc(x))")), "--body-file", "-"], "And inc adds one.\n");
  await section.getByText("3 stops", { exact: false }).first().waitFor();
  await picture("09-the-tour-has-grown");
  vnoc(["tour", "finish", id]);
  await canvas().getByText("the agent is adding more").waitFor({ state: "detached" });

  await stage().getByRole("button", { name: /Start/ }).click();
  await stage().getByText("It takes a number.").waitFor();
  await stage().getByRole("button", { name: /Next/ }).click();
  await stage().getByText("The helper keeps it.").waitFor();
  await stage().getByRole("button", { name: /Next/ }).click();
  await stage().getByText("And inc adds one.").waitFor();
  await picture("10-the-tour-at-its-last-stop");
  await stage().getByRole("button", { name: /Finish/ }).click();
  await canvas().locator('[data-part="end"]').waitFor();
  await picture("11-the-end-of-the-tour");
  await stage().getByRole("button", { name: "Close Tour" }).click();
  await row("file", "app.py").waitFor();
});

test("`git checkout` of a branch with many other files ends in its tree, and back", async (t) => {
  const git = gitIn(project);
  // what the tests before changed is put away
  git("checkout", "-q", "--", ".");
  git("clean", "-q", "-f", "-d");
  await row("folder", "old").waitFor();
  await gone("file", "mark_one.py");

  let before = Date.now();
  git("checkout", "-q", "many");
  await row("folder", "gen").waitFor();
  await gone("folder", "old");
  await row("function", "on_branch").waitFor();
  t.diagnostic(`git checkout of 300 more files to their tree: ${Date.now() - before} ms`);
  await open("folder", "gen");
  await open("folder", "part0");
  await row("file", "m0.py").waitFor();
  await picture("12-the-other-branch");

  before = Date.now();
  git("checkout", "-q", "main");
  await gone("folder", "gen");
  await row("folder", "old").waitFor();
  await gone("function", "on_branch");
  t.diagnostic(`and back: ${Date.now() - before} ms`);
  await picture("13-back-again");
});
