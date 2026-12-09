// H6b of docs/36: what do the three Geist fonts cost? A small page, shown 12 times in the real docs tab (VS Code 1.146 from source, as run-product.mjs does):
// the size of the frame's `srcdoc`, and the time from the frame being filled to the page's `ready` message.
//   node spikes/html-doc-frame/measure-fonts.mjs <label>        writes out/fonts-<label>.json   (label: before | after)
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { execFileSync } from "node:child_process";

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = join(here, "../..");
const media = join(repoRoot, "tools/media");
const label = process.argv[2] ?? "run";
const require = createRequire(join(media, "package.json"));
const { downloadAndUnzipVSCode } = require("@vscode/test-electron");
const { _electron } = require("playwright-core");
const { webviewWith, runCommand } = await import(pathToFileURL(join(media, "lib/vscode.mjs")).href);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const CACHE_PATH = "/Users/yared/Documents/Programing/rust/vnoc/extension/.vscode-test";

const work = "/tmp/vnoc-h6f";
rmSync(work, { recursive: true, force: true });
const proj = join(work, "proj");
mkdirSync(join(work, "pages"), { recursive: true });
cpSync(join(repoRoot, "crates/vnoc/tests/sample"), proj, { recursive: true, filter: (src) => !src.endsWith("/.vnoc") && !src.includes("/.vnoc/") });
const git = (...a) => execFileSync("git", ["-c", "user.name=m", "-c", "user.email=m@x.invalid", "-c", "commit.gpgsign=false", ...a], { cwd: proj, stdio: "ignore" });
git("init", "-q");
git("add", "-A");
git("commit", "-q", "-m", "sample");
const vnocBin = join(repoRoot, "target/debug/vnoc");
const driver = join(repoRoot, "drivers/python/target/debug/vnoc-driver-python");
const vnoc = (args, input) => execFileSync(vnocBin, ["--driver", driver, ...args], { cwd: proj, encoding: "utf8", input });
vnoc(["init"]);
const page = (t) => `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>${t}</title><style>body{margin:0;padding:1.5rem;background:var(--vnoc-bg);color:var(--vnoc-fg);font:16px/1.6 var(--vnoc-font)}h1{font:600 28px var(--vnoc-pixel,var(--vnoc-font))}code{font-family:var(--vnoc-mono)}</style></head><body><h1>${t}</h1><p>A small page: a title, a paragraph and <code>some_code()</code>.</p></body></html>\n`;
for (const t of ["Small A", "Small B"]) {
  const f = join(work, "pages", `${t.toLowerCase().replace(" ", "-")}.html`);
  writeFileSync(f, page(t));
  vnoc(["doc", "new", "billing/tax.py::rate_for", "--title", t, "--html", "--body-file", f, "--author", "m"]);
}

const executablePath = await downloadAndUnzipVSCode({ version: "1.146.0", cachePath: CACHE_PATH });
const userData = join(work, "u");
mkdirSync(join(userData, "User"), { recursive: true });
mkdirSync(join(work, "x"), { recursive: true });
const base = JSON.parse(readFileSync(join(media, "settings.json"), "utf8"));
writeFileSync(join(userData, "User/settings.json"), JSON.stringify({ ...base, "workbench.colorTheme": "Default Dark Modern", "git.enabled": false, "workbench.statusBar.visible": false }, null, 2));
const env = { ...process.env };
delete env.ELECTRON_RUN_AS_NODE;
const app = await _electron.launch({ executablePath, args: [proj, `--user-data-dir=${userData}`, `--extensions-dir=${join(work, "x")}`, "--skip-welcome", "--skip-release-notes", "--disable-workspace-trust", "--disable-updates", `--extensionDevelopmentPath=${join(repoRoot, "extension")}`], env });
const win = await app.firstWindow();
await app.evaluate(({ BrowserWindow }) => { const w = BrowserWindow.getAllWindows()[0]; w.setContentSize(1280, 800); w.center(); });
await win.waitForSelector(".monaco-workbench");
const result = { label, runs: [] };
try {
  await sleep(4000);
  await win.keyboard.press("Meta+P");
  await win.locator(".quick-input-widget input.input").fill("billing/tax.py:7");
  await sleep(800);
  await win.keyboard.press("Enter");
  await sleep(1500);
  await runCommand(win, "V-NOC: Show Docs");
  const docs = await webviewWith(win, 'button[aria-label="Doc"]', { timeout: 120_000 });
  await docs.evaluate(() => {
    window.__t = { set: null, ready: null, len: null };
    new MutationObserver((records) => {
      for (const r of records) {
        for (const n of r.addedNodes) if (n.tagName === "IFRAME" || n.querySelector?.("iframe")) { window.__t.set = performance.now(); window.__t.len = (n.tagName === "IFRAME" ? n : n.querySelector("iframe")).srcdoc?.length ?? null; }
        if (r.type === "attributes" && r.target.tagName === "IFRAME") { window.__t.set = performance.now(); window.__t.len = r.target.srcdoc?.length ?? null; }
      }
    }).observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ["srcdoc"] });
    window.addEventListener("message", (e) => { if (e.data?.__vnoc === 1 && e.data.type === "ready") window.__t.ready = performance.now(); });
  });
  for (let i = 0; i < 12; i++) {
    const title = i % 2 === 0 ? "Small B" : "Small A"; // the tab starts on "Small A": the first pick must be the other one
    await docs.evaluate(() => { window.__t.set = null; window.__t.ready = null; });
    await docs.locator('button[aria-label="Doc"]').click();
    await docs.locator('[role="option"]', { hasText: title }).first().click();
    const end = Date.now() + 15000;
    let t;
    for (;;) {
      t = await docs.evaluate(() => window.__t);
      if (t.ready !== null) break;
      if (Date.now() > end) break;
      await sleep(20);
    }
    const fonts = await docs.childFrames().find((f) => f.url() === "about:srcdoc")?.evaluate(() => ({ pixel: document.fonts.check('16px "Geist Pixel"'), mono: document.fonts.check('16px "Geist Mono"'), sans: document.fonts.check('16px "Geist"') })).catch(() => null);
    result.runs.push({ i, title, srcdocChars: t.len, ms: t.set !== null && t.ready !== null ? +(t.ready - t.set).toFixed(1) : null, fonts });
    await sleep(500);
  }
  const ms = result.runs.slice(1).map((r) => r.ms).filter((m) => m !== null).sort((a, b) => a - b);
  result.first = result.runs[0].ms;
  result.median = ms[Math.floor(ms.length / 2)];
  result.min = ms[0];
  result.max = ms[ms.length - 1];
  result.srcdocChars = result.runs[0].srcdocChars;
} finally {
  mkdirSync(join(here, "out"), { recursive: true });
  writeFileSync(join(here, `out/fonts-${label}.json`), JSON.stringify(result, null, 2));
  console.log(JSON.stringify({ ...result, runs: undefined }));
  await app.close().catch(() => {});
}
