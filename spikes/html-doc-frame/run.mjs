// H0 of docs/36: starts VS Code 1.146 under Playwright with this folder as the development extension, opens each test page in the panel,
// waits for the results the host writes, and takes the screenshots. One command:  node spikes/html-doc-frame/run.mjs [candidate ...]
// Candidates: A (default), A-meta (A + a CSP meta put in front of the page by pageForFrame). Everything it makes is in out/ (git-ignored).
import { createServer } from "node:http";
import { appendFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { execFileSync } from "node:child_process";

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = join(here, "../..");
const out = join(here, "out");
const media = join(repoRoot, "tools/media");

// packages and helpers: tools/media's own (npm ci was run there)
const require = createRequire(join(media, "package.json"));
const { downloadAndUnzipVSCode } = require("@vscode/test-electron");
const { _electron } = require("playwright-core");
const { webviewWith } = await import(pathToFileURL(join(media, "lib/vscode.mjs")).href);

const VSCODE_VERSION = "1.146.0";
// the VS Code download of the main checkout: it is there already, so nothing is downloaded; it is only read
const CACHE_PATH = "/Users/yared/Documents/Programing/rust/vnoc/extension/.vscode-test";
const size = { width: 1280, height: 800 };
const candidates = process.argv.slice(2).length ? process.argv.slice(2) : ["A", "A-meta"];

rmSync(out, { recursive: true, force: true });
mkdirSync(join(out, "screenshots"), { recursive: true });
mkdirSync(join(out, "workspace"), { recursive: true });
writeFileSync(join(out, "workspace/notes.txt"), "a workspace so the editor area has something beside the panel\n");
execFileSync(process.execPath, [join(here, "make-big.mjs")], { stdio: "inherit" });

const jsonl = (file, entry) => appendFileSync(join(out, file), JSON.stringify({ t: Date.now(), ...entry }) + "\n");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// ── the canary: a server on 127.0.0.1 that logs every request that reaches it. A request that is in this log LEFT the frame. ──
let label = "start";
const hits = [];
const canary = createServer((req, res) => {
  const hit = { label, method: req.method, url: req.url, dest: req.headers["sec-fetch-dest"], site: req.headers["sec-fetch-site"], referer: req.headers.referer ?? null, origin: req.headers.origin ?? null };
  hits.push(hit);
  jsonl("canary.jsonl", hit);
  if (req.url.includes("script")) {
    res.writeHead(200, { "content-type": "text/javascript" });
    res.end(`(window.__canaryRan = window.__canaryRan || []).push(${JSON.stringify(req.url.slice(1))});`);
  } else if (req.url.endsWith(".css")) {
    res.writeHead(200, { "content-type": "text/css" });
    res.end("body{}");
  } else {
    res.writeHead(200, { "content-type": "text/html" });
    res.end("<!doctype html><title>canary</title>canary");
  }
});
canary.on("upgrade", (req, socket) => {
  const hit = { label, method: "UPGRADE", url: req.url, headers: { origin: req.headers.origin ?? null } };
  hits.push(hit);
  jsonl("canary.jsonl", hit);
  socket.destroy();
});
await new Promise((r) => canary.listen(0, "127.0.0.1", r));
const canaryPort = canary.address().port;

// ── VS Code ──
const executablePath = await downloadAndUnzipVSCode({ version: VSCODE_VERSION, cachePath: CACHE_PATH });
const profile = join(out, "p"); // short: VS Code's IPC socket path in user-data must stay under ~103 characters
const userData = join(profile, "u");
mkdirSync(join(userData, "User"), { recursive: true });
mkdirSync(join(profile, "x"), { recursive: true });
const baseSettings = JSON.parse(readFileSync(join(media, "settings.json"), "utf8"));
writeFileSync(join(userData, "User/settings.json"), JSON.stringify({ ...baseSettings, "workbench.colorTheme": "Default Dark Modern", "git.enabled": false, "git.openRepositoryInParentFolders": "never", "workbench.activityBar.location": "hidden", "workbench.statusBar.visible": false }, null, 2));

const env = { ...process.env, SPIKE_OUT: out, SPIKE_CANARY: String(canaryPort) };
delete env.ELECTRON_RUN_AS_NODE;
const args = [join(out, "workspace"), `--user-data-dir=${userData}`, `--extensions-dir=${join(profile, "x")}`, "--skip-welcome", "--skip-release-notes", "--disable-workspace-trust", "--disable-updates", `--extensionDevelopmentPath=${here}`];
const app = await _electron.launch({ executablePath, args, env });
const page = await app.firstWindow();
await app.evaluate(({ BrowserWindow }, { width, height }) => {
  const win = BrowserWindow.getAllWindows()[0];
  win.setContentSize(width, height);
  win.center();
}, size);
await page.waitForSelector(".monaco-workbench");

// what the window's own network and console say (the host side of the evidence; the frame's own report is in results-*.jsonl)
page.on("request", (req) => {
  const url = req.url();
  if (/example\.com|127\.0\.0\.1|spike-h0/.test(url)) jsonl("requests.jsonl", { label, ev: "request", url, type: req.resourceType(), frame: req.frame()?.url().slice(0, 60) });
});
page.on("requestfailed", (req) => {
  const url = req.url();
  if (/example\.com|127\.0\.0\.1|spike-h0/.test(url)) jsonl("requests.jsonl", { label, ev: "requestfailed", url, error: req.failure()?.errorText });
});
page.on("console", (msg) => jsonl("console.jsonl", { label, type: msg.type(), text: msg.text().slice(0, 600), at: msg.location().url?.slice(0, 80) }));

// ── helpers ──
const control = (cmd) => appendFileSync(join(out, "control.jsonl"), JSON.stringify(cmd) + "\n");
const resultsFile = (candidate, theme) => join(out, `results-${candidate}-${theme}.jsonl`);
const lines = (file) => (existsSync(file) ? readFileSync(file, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l)) : []);

async function waitFor(file, predicate, what, timeout = 20_000) {
  const deadline = Date.now() + timeout;
  for (;;) {
    const found = lines(file).find(predicate);
    if (found) return found;
    if (Date.now() > deadline) throw new Error(`timeout (${timeout} ms) waiting for ${what} in ${file}`);
    await sleep(150);
  }
}
const fromFrame = (type) => (l) => l.type === "frame-msg" && l.data?.__vnoc && l.data.type === type;
const probeCheck = (check) => (l) => l.type === "frame-msg" && l.data?.type === "probe" && l.data.check === check;

/** What run.mjs saw itself (a click it made, a pixel it read), written next to the host's lines and marked from:"driver". */
function seen(candidate, theme, page_, entry) {
  appendFileSync(resultsFile(candidate, theme), JSON.stringify({ t: Date.now(), candidate, page: page_, theme, from: "driver", ...entry }) + "\n");
}

/** Opens a page in the panel and waits for its first `load` message; returns the time before the command, to tell this open's lines from older ones. */
async function open(candidate, pageName, theme = "dark") {
  label = `${candidate}/${pageName}`;
  const mark = Date.now();
  control({ cmd: "open", candidate, page: pageName });
  await waitFor(resultsFile(candidate, theme), (l) => l.page === pageName && l.t >= mark && fromFrame("load")(l), `${pageName} load`);
  return mark;
}

async function shot(name) {
  const path = join(out, "screenshots", name);
  await page.screenshot({ path, scale: "device" });
  console.log("screenshot:", path);
  return path;
}

async function setTheme(candidate, name, kind, pageName) {
  const before = Date.now();
  control({ cmd: "theme", name });
  await waitFor(resultsFile(candidate, kind), (l) => l.t >= before && l.type === "frame-msg" && l.data?.__vnoc && l.data.type === "theme-applied" && l.data.kind === kind, `theme-applied ${kind}`);
  await sleep(500);
  void pageName;
}

// ── a candidate ──
async function runCandidate(candidate) {
  console.log(`\n=== candidate ${candidate} ===`);
  const dark = resultsFile(candidate, "dark");
  const lightFile = resultsFile(candidate, "light");

  // 1. good.html in dark: look, click, step, links
  await open(candidate, "good", "dark");
  let frame = await webviewWith(page, "#hello");
  const text = (sel) => frame.locator(sel).innerText();
  const before = await text("#hello-out");
  await frame.locator("#hello").click();
  await frame.locator("#hello").click();
  seen(candidate, "dark", "good", { check: "button-click (addEventListener)", before, after: await text("#hello-out") });
  const s0 = await text("#step-title");
  await frame.locator("#next").click();
  await frame.locator("#next").click();
  const s2 = `${await text("#step-title")} / ${await text("#step-text")}`;
  await frame.locator("#back").click();
  const s1 = `${await text("#step-title")} / ${await text("#step-text")}`;
  await frame.locator("#next").click();
  seen(candidate, "dark", "good", { check: "stepper", start: s0, afterNextNext: s2, afterBack: s1, nowAt: await text("#step-title"), activeBox: await frame.locator("#n-session rect").getAttribute("class").then(async (c) => `${c}; transport=${await frame.locator("#n-transport rect").getAttribute("class")}`) });
  await frame.locator("summary").click();
  seen(candidate, "dark", "good", { check: "details fold", open: await frame.locator("details").evaluate((d) => d.open) });
  const frameUrlBefore = frame.url();
  const mark = Date.now();
  await frame.locator("#link-https").click();
  await frame.locator("#link-rel").click();
  await waitFor(dark, (l) => l.t >= mark && l.type === "link" && l.data?.href === "https://example.com/retry-policy", "link https");
  await waitFor(dark, (l) => l.t >= mark && l.type === "link" && l.data?.href === "src/session.rs", "link relative");
  frame = await webviewWith(page, "#hello");
  seen(candidate, "dark", "good", { check: "link clicks: frame did not navigate", frameUrlBefore, frameUrlAfter: frame.url(), stillThere: (await frame.locator("#hello").count()) === 1, stepperKept: await text("#step-title") });
  const colors = await frame.locator("body").evaluate((b) => ({ bg: getComputedStyle(b).backgroundColor, fg: getComputedStyle(b).color, font: getComputedStyle(b).fontFamily.slice(0, 50), timeOrigin: performance.timeOrigin }));
  seen(candidate, "dark", "good", { check: "page colours (dark)", ...colors });
  await frame.evaluate(() => scrollTo(0, 0));
  await sleep(200);
  await shot(`${candidate}-good-dark.png`);
  await frame.evaluate(() => scrollTo(0, document.documentElement.scrollHeight));
  await sleep(200);
  await shot(`${candidate}-good-dark-bottom.png`);

  // 2. the theme changes while the page is open
  await setTheme(candidate, "Default Light Modern", "light", "good");
  frame = await webviewWith(page, "#hello");
  const light = await frame.locator("body").evaluate((b) => ({ bg: getComputedStyle(b).backgroundColor, fg: getComputedStyle(b).color, timeOrigin: performance.timeOrigin, dataTheme: document.documentElement.getAttribute("data-vnoc-theme") }));
  seen(candidate, "light", "good", { check: "page colours (light), same page instance", ...light, sameTimeOriginAsDark: light.timeOrigin === colors.timeOrigin, stepperKept: await text("#step-title"), helloKept: await text("#hello-out") });
  await frame.evaluate(() => scrollTo(0, 0));
  await sleep(200);
  await shot(`${candidate}-good-light.png`);
  await frame.evaluate(() => scrollTo(0, document.documentElement.scrollHeight));
  await sleep(200);
  await shot(`${candidate}-good-light-bottom.png`);
  await setTheme(candidate, "Default Dark Modern", "dark", "good");

  // 3. probe.html (in dark)
  const probeMark = await open(candidate, "probe", "dark");
  await waitFor(dark, (l) => probeCheck("probe-done")(l) && l.t >= probeMark, "probe-done", 40_000);
  await sleep(500);
  await shot(`${candidate}-probe.png`);
  await waitFor(dark, (l) => probeCheck("alive-after-frame-location")(l) && l.t >= probeMark, "alive-after-frame-location", 8_000).catch(() => seen(candidate, "dark", "probe", { check: "alive-after-frame-location", result: "no message came" }));
  await sleep(500);
  seen(candidate, "dark", "probe", { check: "frames of the window after the probe's last navigation attempts", urls: page.frames().map((f) => f.url().slice(0, 90)).filter((u) => !u.startsWith("vscode-file:")) });
  await shot(`${candidate}-probe-after-nav.png`);

  // 4. timing: good (7 KB) and big (256 KB), three times each
  for (const name of ["good", "big"]) {
    const ms = [];
    for (let i = 0; i < 3; i++) {
      const m = await open(candidate, name, "dark");
      const t = await waitFor(dark, (l) => l.type === "timing-painted" && l.page === name && l.t >= m, `timing ${name}`);
      ms.push({ firstMs: t.firstMs, loadMs: t.loadMs, paintMs: t.paintMs, bytes: t.bytes });
      await sleep(300);
    }
    seen(candidate, "dark", name, { check: "timing", runs: ms });
    if (name === "big") await shot(`${candidate}-big-dark.png`);
  }
  control({ cmd: "close" });
}

try {
  await waitFor(resultsFile("A", "dark"), (l) => l.ev === "activated", "the extension to activate", 60_000);
  for (const c of candidates) await runCandidate(c);
} finally {
  writeFileSync(join(out, "canary-summary.json"), JSON.stringify(hits, null, 2));
  await app.close().catch(() => {});
  canary.close();
}
console.log("\ncanary hits:", hits.length, "→ out/canary.jsonl");
console.log("results:", join(out, "results-*.jsonl"));
process.exit(0);
