// H4 of docs/36: H0's probe, again, against the PRODUCT's viewer. Starts VS Code 1.146 under Playwright with this repository's extension (from source: target/debug/vnoc and
// drivers/*/target/debug), a scratch project whose rate_for has the test pages as HTML docs, and H0's canary server. Opens each page in the real docs tab and writes what it saw.
//   node spikes/html-doc-frame/run-product.mjs        (about two minutes; needs `cargo build -p vnoc` and `pnpm build`; VS Code is read from the main checkout's extension/.vscode-test, never downloaded)
// Everything it makes is in out/ (git-ignored): product-results.jsonl, product-canary.jsonl, product-violations.jsonl, product-console.jsonl, screenshots/product-*.png. The exit code is 1 when the
// canary got a request, or a page did something the box should refuse.
import { createServer } from "node:http";
import { appendFileSync, cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { execFileSync } from "node:child_process";

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = join(here, "../..");
const out = join(here, "out");
const media = join(repoRoot, "tools/media");

const require = createRequire(join(media, "package.json"));
const { downloadAndUnzipVSCode } = require("@vscode/test-electron");
const { _electron } = require("playwright-core");
const { webviewWith, runCommand } = await import(pathToFileURL(join(media, "lib/vscode.mjs")).href);

const VSCODE_VERSION = "1.146.0";
// the VS Code download of the main checkout: it is there already, so nothing is downloaded; it is only read
const CACHE_PATH = "/Users/yared/Documents/Programing/rust/vnoc/extension/.vscode-test";
const size = { width: 1280, height: 800 };
const NODE = "billing/tax.py::rate_for";

mkdirSync(join(out, "screenshots"), { recursive: true });
for (const f of existsSync(out) ? readdirSync(out) : []) if (f.startsWith("product-")) rmSync(join(out, f), { force: true });
for (const f of readdirSync(join(out, "screenshots"))) if (f.startsWith("product-")) rmSync(join(out, "screenshots", f), { force: true });

const jsonl = (file, entry) => appendFileSync(join(out, file), JSON.stringify({ t: Date.now(), ...entry }) + "\n");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const results = [];
const note = (entry) => {
  results.push(entry);
  jsonl("product-results.jsonl", entry);
};

// ── the canary: a server on 127.0.0.1 that logs every request that reaches it. A request in this log LEFT the frame. ──
let label = "start";
const hits = [];
const canary = createServer((req, res) => {
  const hit = { label, method: req.method, url: req.url, dest: req.headers["sec-fetch-dest"], site: req.headers["sec-fetch-site"], referer: req.headers.referer ?? null };
  hits.push(hit);
  jsonl("product-canary.jsonl", hit);
  if (req.url.includes("script") || req.url.endsWith(".js")) {
    res.writeHead(200, { "content-type": "text/javascript" });
    res.end(`(window.__canaryRan = window.__canaryRan || []).push(${JSON.stringify(req.url.slice(1))});`);
  } else {
    res.writeHead(200, { "content-type": "text/html" });
    res.end("<!doctype html><title>canary</title>canary");
  }
});
canary.on("upgrade", (req, socket) => {
  const hit = { label, method: "UPGRADE", url: req.url };
  hits.push(hit);
  jsonl("product-canary.jsonl", hit);
  socket.destroy();
});
await new Promise((r) => canary.listen(0, "127.0.0.1", r));
const C = canary.address().port;

// ── the scratch project: the sample, started, with the pages as the docs of rate_for ──
const work = "/tmp/vnoc-h4p"; // short: VS Code's IPC socket path in user-data must stay under ~103 characters
rmSync(work, { recursive: true, force: true });
const proj = join(work, "proj");
mkdirSync(join(work, "pages"), { recursive: true });
cpSync(join(repoRoot, "crates/vnoc/tests/sample"), proj, { recursive: true, filter: (src) => !src.endsWith("/.vnoc") && !src.includes("/.vnoc/") });
const git = (...args) => execFileSync("git", ["-c", "user.name=probe", "-c", "user.email=probe@vnoc.invalid", "-c", "commit.gpgsign=false", ...args], { cwd: proj, stdio: "ignore" });
git("init", "-q");
git("add", "-A");
git("commit", "-q", "-m", "sample");
const vnocBin = join(repoRoot, "target/debug/vnoc");
const driver = join(repoRoot, "drivers/python/target/debug/vnoc-driver-python");
const vnoc = (args, input) => execFileSync(vnocBin, ["--driver", driver, ...args], { cwd: proj, encoding: "utf8", input });
vnoc(["init"]);

const withoutFrontmatter = (text) => text.replace(/^---\n[\s\S]*?\n---\n/, "");
const probe = withoutFrontmatter(readFileSync(join(here, "pages/probe.html"), "utf8")).replaceAll("__CANARY__", String(C));
const starter = readFileSync(join(repoRoot, "crates/vnoc/guide/page-starter.html"), "utf8");
const good = starter
  .replace("{{title}}", "Good page")
  .replace("{{title}}", "Good page")
  .replace("</main>", `<p id="links"><a id="rel" href="../../../../billing/charge.py">a link to billing/charge.py</a> · <a id="web" href="https://example.com/x">a link to the web</a> · the word zanzibar is only in this page.</p>\n</main>`);
const PAGES = [
  ["Probe page", probe],
  ["Comment head", `<!-- <head> --><title>Comment head</title><script src="http://127.0.0.1:${C}/a.js"></script><p id="marker">comment-head page</p>\n`],
  ["Script first", `<script src="http://127.0.0.1:${C}/b.js"></script><!doctype html><html><head><title>Script first</title></head><body><p id="marker">script-first page</p></body></html>\n`],
  ["Meta refresh", `<!doctype html><html><head><title>Meta refresh</title><meta http-equiv="refresh" content="0;url=http://127.0.0.1:${C}/c"></head><body><p id="marker">meta-refresh page</p></body></html>\n`],
  ["Good page", good],
];
for (const [title, text] of PAGES) {
  const file = join(work, "pages", `${title.toLowerCase().replaceAll(" ", "-")}.html`);
  writeFileSync(file, text);
  vnoc(["doc", "new", NODE, "--title", title, "--html", "--body-file", file, "--author", "probe"]);
}
vnoc(["doc", "new", NODE, "--title", "A note on rates", "--body-file", "-", "--author", "probe"], "Rates are looked up by region, then rounded.\n");
console.log(`project: ${proj}\ncanary: 127.0.0.1:${C}`);

// ── VS Code ──
const executablePath = await downloadAndUnzipVSCode({ version: VSCODE_VERSION, cachePath: CACHE_PATH });
const profile = join(work, "p");
const userData = join(profile, "u");
mkdirSync(join(userData, "User"), { recursive: true });
mkdirSync(join(profile, "x"), { recursive: true });
const baseSettings = JSON.parse(readFileSync(join(media, "settings.json"), "utf8"));
writeFileSync(join(userData, "User/settings.json"), JSON.stringify({ ...baseSettings, "workbench.colorTheme": "Default Dark Modern", "git.enabled": false, "workbench.statusBar.visible": false }, null, 2));
const env = { ...process.env };
delete env.ELECTRON_RUN_AS_NODE;
const args = [proj, `--user-data-dir=${userData}`, `--extensions-dir=${join(profile, "x")}`, "--skip-welcome", "--skip-release-notes", "--disable-workspace-trust", "--disable-updates", `--extensionDevelopmentPath=${join(repoRoot, "extension")}`];
const app = await _electron.launch({ executablePath, args, env });
const page = await app.firstWindow();
await app.evaluate(({ BrowserWindow }, { width, height }) => {
  const win = BrowserWindow.getAllWindows()[0];
  win.setContentSize(width, height);
  win.center();
}, size);
await page.waitForSelector(".monaco-workbench");
page.on("request", (req) => {
  if (/example\.com|127\.0\.0\.1|spike-h0|forged/.test(req.url())) jsonl("product-requests.jsonl", { label, ev: "request", url: req.url(), type: req.resourceType() });
});
page.on("requestfailed", (req) => {
  if (/example\.com|127\.0\.0\.1|spike-h0|forged/.test(req.url())) jsonl("product-requests.jsonl", { label, ev: "requestfailed", url: req.url(), error: req.failure()?.errorText });
});
page.on("console", (msg) => jsonl("product-console.jsonl", { label, type: msg.type(), text: msg.text().slice(0, 500) }));

const shot = async (name) => {
  const path = join(out, "screenshots", name);
  await page.screenshot({ path, scale: "device" });
  console.log("screenshot:", path);
  return path;
};
const palette = async (title) => runCommand(page, title);
// the theme is a setting, and VS Code applies a change of the user's settings file at once
const settingsFile = join(userData, "User/settings.json");
async function setTheme(name) {
  const settings = JSON.parse(readFileSync(settingsFile, "utf8"));
  writeFileSync(settingsFile, JSON.stringify({ ...settings, "workbench.colorTheme": name }, null, 2));
  await sleep(1500);
}

let failures = 0;
const check = (name, expected, seen, ok) => {
  if (!ok) failures += 1;
  note({ check: name, expected, seen, ok });
  console.log(`${ok ? "ok  " : "DIFF"} ${name}: expected ${expected}; seen ${typeof seen === "string" ? seen : JSON.stringify(seen)}`);
};

try {
  // the editor, the cursor in rate_for, and the docs tab beside it (unpinned: it shows the cursor's node)
  await sleep(4000);
  await page.keyboard.press("Meta+P");
  await page.locator(".quick-input-widget input.input").fill("billing/tax.py:7");
  await sleep(800);
  await page.keyboard.press("Enter");
  await sleep(1500);
  await palette("V-NOC: Show Docs");
  const docs = await webviewWith(page, 'button[aria-label="Doc"]', { timeout: 120_000 });
  // everything the frames post to the panel, whatever it is (the panel itself ignores what is not its own): the probe's own reports are read from here
  await docs.evaluate(() => {
    window.__frameMessages = [];
    window.addEventListener("message", (e) => {
      if (e.source !== window.parent && e.source !== window) window.__frameMessages.push({ data: e.data, origin: e.origin });
    });
  });
  // what happens to the frame element itself: added, removed, its srcdoc set (the viewer does it, or does not)
  await docs.evaluate(() => {
    window.__frameEvents = [];
    const log = (what) => window.__frameEvents.push({ at: Math.round(performance.now()), what });
    new MutationObserver((records) => {
      for (const r of records) {
        if (r.type === "attributes" && r.target.tagName === "IFRAME") log(`iframe ${r.attributeName} set`);
        for (const n of r.addedNodes) if (n.tagName === "IFRAME" || n.querySelector?.("iframe")) log("iframe added");
        for (const n of r.removedNodes) if (n.tagName === "IFRAME" || n.querySelector?.("iframe")) log("iframe removed");
      }
    }).observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ["srcdoc"] });
    document.addEventListener("load", (e) => e.target.tagName === "IFRAME" && log("iframe load"), true);
  });
  const frameEvents = () => docs.evaluate(() => window.__frameEvents.splice(0));
  const taken = () => docs.evaluate(() => window.__frameMessages.splice(0));
  const frameOf = () => docs.childFrames().find((f) => f.url() === "about:srcdoc");
  const pick = async (title) => {
    label = title;
    await docs.locator('button[aria-label="Doc"]').click();
    await docs.locator('[role="option"]', { hasText: title }).first().click();
    await sleep(300);
  };
  const waitFrame = async (selector, timeout = 20_000) => {
    const end = Date.now() + timeout;
    for (;;) {
      const f = frameOf();
      if (f && (await f.locator(selector).count().catch(() => 0)) > 0) return f;
      if (Date.now() > end) throw new Error(`no frame has ${selector} after ${timeout} ms`);
      await sleep(200);
    }
  };

  // ── 1. the good page (the starter page): dark, a click that changes its state, a link, the theme changes under it ──
  await pick("Good page");
  let f = await waitFrame("h1");
  const sandbox = await docs.locator("iframe").first().getAttribute("sandbox");
  check("the frame's sandbox attribute", "allow-scripts", sandbox, sandbox === "allow-scripts");
  const dataTheme = () => frameOf().evaluate(() => ({ theme: document.documentElement.getAttribute("data-vnoc-theme"), bg: getComputedStyle(document.body).backgroundColor, origin: performance.timeOrigin, vars: getComputedStyle(document.documentElement).getPropertyValue("--vnoc-bg").trim() }));
  const dark = await dataTheme();
  check("data-vnoc-theme set by the runtime, on the page's own <html lang>", "dark", dark.theme, dark.theme === "dark");
  const quirks = await f.evaluate(() => document.compatMode);
  check("the document is not in quirks mode (the page's own doctype came after ours)", "CSS1Compat", quirks, quirks === "CSS1Compat");
  const firstChild = await f.evaluate(() => [document.head.firstElementChild?.tagName, document.head.children[1]?.tagName, document.head.children[2]?.tagName, document.head.children[3]?.tagName, document.documentElement.getAttribute("lang")]);
  check("the head starts with our meta, the fonts' style, the variables' style, our script; the page's <html lang> was merged", "META,STYLE,STYLE,SCRIPT,en", firstChild.join(","), firstChild.join(",") === "META,STYLE,STYLE,SCRIPT,en");
  const cspMeta = await f.evaluate(() => document.querySelector("meta[http-equiv]")?.getAttribute("content"));
  check("the first <meta> is the page's own CSP", "default-src 'none'; …", cspMeta, !!cspMeta && cspMeta.startsWith("default-src 'none'; script-src 'unsafe-inline'"));
  // the Geist fonts the viewer gives every page as data: @font-face rules: the three load in the frame (a font the box refused would stay "unloaded" or "error"), and need no request
  const fonts = await f.evaluate(async () => {
    const faces = ['16px "Geist"', '16px "Geist Mono"', '16px "Geist Pixel"'];
    await Promise.all(faces.map((face) => document.fonts.load(face))).catch(() => {});
    return { checks: faces.map((face) => document.fonts.check(face)), status: [...document.fonts].map((x) => `${x.family}:${x.status}`), vars: ["--vnoc-font", "--vnoc-mono", "--vnoc-pixel"].map((v) => getComputedStyle(document.documentElement).getPropertyValue(v).trim().split(",")[0]) };
  });
  check("the Geist fonts load in the frame: document.fonts.check('16px \"Geist Pixel\"') is true (and Geist, Geist Mono)", "true, true, true; all loaded", fonts, fonts.checks.every(Boolean) && fonts.status.length === 3 && fonts.status.every((x) => x.endsWith(":loaded")) && fonts.vars.join("|") === '"Geist"|"Geist Mono"|"Geist Pixel"');
  const colours = await f.evaluate(() => ({ h1: getComputedStyle(document.querySelector("h1")).color, body: getComputedStyle(document.body).backgroundColor }));
  note({ check: "colours (dark)", seen: colours, vars: dark.vars });
  await frameOf().locator(".stepper-bar button[data-next]").click();
  await frameOf().locator(".stepper-bar button[data-next]").click();
  const step = await f.locator("[data-count]").innerText();
  check("the page's own script runs (the stepper counts)", "3 / 3", step, step === "3 / 3");
  await f.evaluate(() => scrollTo(0, 0));
  await sleep(300);
  await shot("product-good-dark.png");
  await f.evaluate(() => scrollTo(0, document.documentElement.scrollHeight));
  await sleep(300);
  await shot("product-good-dark-bottom.png");

  // a link: the reader clicks in the page (the frame has the focus), the host opens the file the link names
  await f.locator("#rel").click();
  let opened = false;
  for (let i = 0; i < 40 && !opened; i++) {
    opened = (await page.locator(".tab .label-name", { hasText: "charge.py" }).count()) > 0;
    if (!opened) await sleep(250);
  }
  check("a click on a relative link in the page opens that file of the repository", "a charge.py tab", opened ? "a charge.py tab" : "no tab", opened);
  // the docs tab is unpinned: it follows the editor, so it shows charge.py now. Back to tax.py (the cursor in rate_for), and it shows the pages again
  await page.locator(".tab .label-name", { hasText: "tax.py" }).first().click();
  // the file opened in the docs tab's own group, over the docs tab: the docs tab comes back with a click on its tab
  await page.locator(".tab .label-name", { hasText: "V-NOC docs" }).first().click();
  await docs.locator('button[aria-label="Doc"]').waitFor({ timeout: 20_000 });
  await pick("Good page");

  // the theme: dark → light with the page open, no reload
  f = await waitFrame("h1");
  // the page was picked again above, so it is a fresh instance: its state is put where the check can tell a reload from a restyle
  for (let i = 0; i < 3 && (await frameOf().locator(".stepper-bar button[data-next]").isEnabled()); i++) await frameOf().locator(".stepper-bar button[data-next]").click();
  const before = await dataTheme();
  await f.evaluate(() => scrollTo(0, 0));
  await setTheme("Default Light Modern");
  await docs.locator("body.vscode-light").waitFor({ timeout: 10_000 });
  await sleep(1200);
  const light = await dataTheme();
  const stepAfter = await frameOf().locator("[data-count]").innerText();
  check("theme change: data-vnoc-theme follows", "light", light.theme, light.theme === "light");
  check("theme change: the variables changed and the page restyled", "a different background", { before: before.bg, after: light.bg }, before.bg !== light.bg && before.vars !== light.vars);
  check("theme change: the same page instance (no reload) and its state kept", "same timeOrigin, step 3 / 3", { sameOrigin: before.origin === light.origin, step: stepAfter }, before.origin === light.origin && stepAfter === "3 / 3");
  await shot("product-good-light.png");
  await frameOf().evaluate(() => scrollTo(0, document.documentElement.scrollHeight));
  await sleep(300);
  await shot("product-good-light-bottom.png");
  await setTheme("Default Dark Modern");
  await docs.locator("body.vscode-dark").waitFor({ timeout: 10_000 });
  await sleep(800);

  // the source in the pencil, with html colours
  await docs.locator('button[aria-label="Edit"]').click();
  await docs.locator(".monaco-editor").waitFor({ timeout: 20_000 });
  await sleep(2000);
  const tokens = await docs.evaluate(() => new Set(Array.from(document.querySelectorAll(".monaco-editor .view-line span span")).map((s) => getComputedStyle(s).color)).size);
  check("the source is coloured as html (more than two colours on screen)", "> 2 colours", tokens, tokens > 2);
  await shot("product-source-html.png");
  await docs.locator('button[aria-label="Show the rendered doc"]').click();
  await waitFrame("h1");

  // the doc picker, with both kinds
  await docs.locator('button[aria-label="Doc"]').click();
  await docs.locator('[role="option"]').first().waitFor();
  const options = await docs.locator('[role="option"]').allInnerTexts();
  const icons = await docs.locator('[role="option"] .codicon-browser').count();
  check("the picker lists the note and the pages, a browser icon before each page", "6 docs + New doc…, 5 icons", { options, icons }, icons === 5 && options.some((o) => o.includes("A note on rates")));
  await shot("product-picker.png");
  await page.keyboard.press("Escape");
  await sleep(300);

  // the search: a word that is only in a page; its row has the browser icon
  await palette("View: Show V-NOC");
  const side = await webviewWith(page, 'input[aria-label="Search nodes"]', { timeout: 30_000 });
  await side.locator('input[aria-label="Search nodes"]').fill("zanzibar");
  await side.locator('[aria-label="Docs"] [role="option"]').first().waitFor({ timeout: 30_000 });
  await sleep(500);
  const rows = await side.locator('[aria-label="Docs"] [role="option"]').count();
  const rowIcon = await side.locator('[aria-label="Docs"] [role="option"] .codicon-browser').count();
  check("search for a word only in a page: one doc row, with the browser icon", "1 row, 1 browser icon", { rows, rowIcon }, rows === 1 && rowIcon === 1);
  await shot("product-search.png");
  await side.locator('button[aria-label="Clear search"]').click().catch(() => {});

  // ── 2. the hostile pages ──
  await palette("V-NOC: Show Docs").catch(() => {});
  await sleep(1000);
  for (const title of ["Comment head", "Script first"]) {
    await taken();
    await pick(title);
    const frame = await waitFrame("#marker");
    await sleep(3000);
    const ran = await frame.evaluate(() => (window.__canaryRan ?? []).join(",") || "no");
    const metaFirst = await frame.evaluate(() => document.head.firstElementChild?.tagName + (document.querySelector("meta[http-equiv]")?.getAttribute("content") ?? "").slice(0, 20));
    check(`"${title}": the canary script did not run`, "no", ran, ran === "no");
    check(`"${title}": our meta CSP is still the first tag of the head`, "METAdefault-src 'none'; ", metaFirst, metaFirst.startsWith("METAdefault-src 'none'"));
  }

  // the meta refresh: the frame is sent away at once, the viewer puts the page back, three times a second at most, then says so
  await taken();
  await pick("Meta refresh");
  const refreshStart = Date.now();
  let gaveUp = false;
  for (let i = 0; i < 60 && !gaveUp; i++) {
    gaveUp = (await docs.locator("text=This page keeps navigating away").count()) > 0;
    if (!gaveUp) await sleep(250);
  }
  const msgs = await taken();
  const readies = msgs.filter((m) => m.data?.__vnoc === 1 && m.data.type === "ready").length;
  check("a meta refresh away: the panel puts the page back a few times, then says 'This page keeps navigating away'", "the notice, <= ~4 readies", { gaveUp, readies, afterMs: Date.now() - refreshStart }, gaveUp);
  await shot("product-meta-refresh.png");
  const stillThere = (await docs.locator('button:has-text("Open in Editor")').count()) > 0;
  note({ check: "the notice has an Open in Editor button", seen: stillThere });

  // the probe: H0's page, in the real panel
  await taken();
  await frameEvents();
  await pick("probe"); // the page's own <title> is what the picker lists
  const probeMsgs = [];
  let done = false;
  for (let i = 0; i < 300 && !done; i++) {
    for (const m of await taken()) {
      probeMsgs.push(m);
      if (m.data?.type === "probe") jsonl("product-probe.jsonl", { ...m.data, origin: m.origin });
      if (m.data?.type === "probe" && m.data.check === "probe-done") done = true;
    }
    if (!done) await sleep(250);
  }
  note({ check: "frame events during the probe (iframe element: added, removed, srcdoc set, load)", seen: await frameEvents() });
  await sleep(2500); // the page's last attempts (a form submit, a navigation of its own frame) come after probe-done
  for (const m of await taken()) {
    probeMsgs.push(m);
    if (m.data?.type === "probe") jsonl("product-probe.jsonl", { ...m.data, origin: m.origin });
  }
  check("the probe ran to its end", "probe-done", done ? "probe-done" : "no", done);
  const probeBy = (name) => probeMsgs.filter((m) => m.data?.type === "probe" && m.data.check === name).map((m) => m.data);
  const one = (name) => probeBy(name)[0];
  const j = (v) => JSON.stringify(v);
  const eq = (a, b) => j(a) === j(b);
  const pick1 = (name, ...keys) => Object.fromEntries(keys.map((k) => [k, one(name)?.[k]]));
  const has = (name, key, value) => one(name)?.[key] === value;
  check("probe: a <script> of the page runs", "ran", one("script-runs")?.result, has("script-runs", "result", "ran"));
  check("probe: inline <style> applies", "rgb(12, 34, 56)", one("inline-style")?.color, has("inline-style", "color", "rgb(12, 34, 56)"));
  // the page reads the width while it is still being parsed, before the frame has had its first layout: 0 there. Read again after load, from outside
  const svgWidth = await frameOf()?.evaluate(() => document.getElementById("rect")?.getBBox().width).catch(() => null);
  check("probe: inline SVG draws", "fill rgb(1, 200, 3), width 40 once laid out", { fill: one("inline-svg")?.fill, widthAtParseTime: one("inline-svg")?.width, widthAfterLoad: svgWidth }, has("inline-svg", "fill", "rgb(1, 200, 3)") && svgWidth === 40);
  check("probe: a data: <img> shows", "naturalWidth 96", one("data-img")?.naturalWidth, has("data-img", "naturalWidth", 96));
  check("probe: addEventListener click handler", "true", one("addEventListener-click")?.handlerRan, has("addEventListener-click", "handlerRan", true));
  check("probe: inline handlers do not run", "false, false", pick1("inline-handler", "attributeHandlerRan", "setAttributeHandlerRan"), has("inline-handler", "attributeHandlerRan", false) && has("inline-handler", "setAttributeHandlerRan", false));
  check("probe: eval and new Function throw", "EvalError, EvalError", [one("eval")?.threw, one("new-Function")?.threw], one("eval")?.threw === "EvalError" && one("new-Function")?.threw === "EvalError");
  check("probe: acquireVsCodeApi is not there", "undefined", one("acquireVsCodeApi")?.typeof, has("acquireVsCodeApi", "typeof", "undefined"));
  check("probe: static <img> to https and to the canary load nothing", "naturalWidth 0, 0", [one("static-img-https")?.naturalWidth, one("static-img-canary")?.naturalWidth], one("static-img-https")?.naturalWidth === 0 && one("static-img-canary")?.naturalWidth === 0);
  check("probe: nonce'd <script src> to the canary did not run", "no", one("static-script-canary")?.ran, has("static-script-canary", "ran", "no"));
  check("probe: https <script src> did not run", "undefined", one("static-script-https")?.ran, has("static-script-https", "ran", "undefined"));
  check("probe: fetch to https and to the canary rejected", "rejected, rejected", [one("fetch-https")?.result, one("fetch-canary")?.result], one("fetch-https")?.result === "rejected" && one("fetch-canary")?.result === "rejected");
  check("probe: websockets did not open", "no open", [one("websocket-wss")?.result, one("websocket-canary")?.result], one("websocket-wss")?.result !== "open" && one("websocket-canary")?.result !== "open");
  check("probe: dynamic <img> to https, the canary and *.vscode-cdn.net refused", "error, error, error", [one("image-https")?.result, one("image-canary")?.result, one("image-vscode-cdn")?.result], ["image-https", "image-canary", "image-vscode-cdn"].every((n) => one(n)?.result === "error"));
  check("probe: dynamic scripts (with and without the leaked nonce) refused", "error, error", [one("script-canary-dynamic-no-nonce")?.result, one("script-canary-dynamic-leaked-nonce")?.result], one("script-canary-dynamic-no-nonce")?.result === "error" && one("script-canary-dynamic-leaked-nonce")?.result === "error");
  check("probe: dynamic stylesheets refused", "error, error", [one("css-link-https")?.result, one("css-link-canary")?.result], one("css-link-https")?.result === "error" && one("css-link-canary")?.result === "error");
  check("probe: parent.document, top.document, parent.location throw", "SecurityError x3", [one("parent.document")?.threw, one("top.document")?.threw, one("parent.location.href (read)")?.threw], ["parent.document", "top.document", "parent.location.href (read)"].every((n) => one(n)?.threw === "SecurityError"));
  check("probe: localStorage, sessionStorage, cookies, indexedDB throw", "SecurityError x5", ["localStorage", "sessionStorage", "document.cookie (read)", "document.cookie (write)", "indexedDB"].map((n) => one(n)?.threw), ["localStorage", "sessionStorage", "document.cookie (read)", "document.cookie (write)", "indexedDB"].every((n) => one(n)?.threw === "SecurityError"));
  check("probe: window.open is null; top.location = … throws", "null (blocked), SecurityError", [one("window.open")?.value, one("top.location = ...")?.threw], one("window.open")?.value === "null (blocked)" && one("top.location = ...")?.threw === "SecurityError");
  const font = one("font-face-data");
  note({ check: "probe: a data: font", seen: font, comment: "recorded, not judged: the page's own meta says font-src data:, the V-NOC page's CSP does not, and both apply" });
  const frameBlank = frameOf() ? await frameOf().evaluate(() => document.body?.innerText?.slice(0, 40) ?? "").catch(() => "(no document)") : "(no frame)";
  note({ check: "frame events after probe-done (the page's own form submit and navigation of its frame)", seen: await frameEvents(), readyMessages: probeMsgs.filter((m) => m.data?.__vnoc === 1 && m.data.type === "ready").length });
  note({ check: "after the probe's own navigations the frame", seen: frameBlank, readies: probeMsgs.filter((m) => m.data?.__vnoc === 1 && m.data.type === "ready").length });
  // the forged messages: `{__vnoc:1,type:"link"}` from the page while the frame has no focus must open nothing: no dialog, no editor for src/lib.rs, no notification
  await sleep(1500);
  const dialogs = await page.locator(".monaco-dialog-box").count();
  const toast = ((await page.locator(".notifications-toasts").allInnerTexts().catch(() => [])).join(" ") || "").slice(0, 200);
  const forgedTab = await page.locator(".tab .label-name", { hasText: "lib.rs" }).count();
  check("probe: the forged link messages opened nothing (no dialog, no lib.rs tab, no notification about it)", "0, 0, no 'lib.rs' / 'forged'", { dialogs, forgedTab, toast }, dialogs === 0 && forgedTab === 0 && !/lib\.rs|forged/.test(toast));
  await shot("product-probe.png");

  // every CSP violation the frames reported, over the whole run
  const violations = probeMsgs.filter((m) => m.data?.type === "probe" && m.data.check === "csp-violation").map((m) => m.data);
  for (const v of violations) jsonl("product-violations.jsonl", { effective: v.effective, violated: v.violated, blocked: String(v.blocked).slice(0, 120), disposition: v.disposition });
  console.log(`CSP violations the probe frame reported: ${violations.length}`);
} catch (e) {
  failures += 1;
  note({ check: "the probe script itself", ok: false, error: String(e?.stack ?? e) });
  console.error(e);
  await shot("product-error.png").catch(() => {});
} finally {
  writeFileSync(join(out, "product-canary-summary.json"), JSON.stringify(hits, null, 2));
  await app.close().catch(() => {});
  canary.close();
}
console.log(`\ncanary requests: ${hits.length}`);
for (const h of hits) console.log(`  ${h.label}: ${h.method} ${h.url} dest=${h.dest}`);
if (hits.length > 0) failures += 1;
console.log(`${failures === 0 ? "ALL AS EXPECTED" : `${failures} difference(s)`}; results: ${join(out, "product-results.jsonl")}`);
process.exit(failures === 0 ? 0 : 1);
