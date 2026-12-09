// H6 of docs/36: screenshots of the pages a fresh agent wrote, in the real docs tab (VS Code 1.146 from source, as run-product.mjs does).
//   node spikes/html-doc-frame/h6-shots.mjs <project>      (the project is a scratch copy whose node has the pages as docs)
// Environment: H6_PAGES  JSON [{ "n": 1, "title": "start of the doc's title in the picker", "figure": true }, …]  (default: the three pages of H6a)
//              H6_PREFIX  file prefix, `h6` (so: out/screenshots/h6-<n>-*.png and out/h6/measure.json)
//              H6_KEEP    `1`: keep the files of earlier runs with the same prefix (the default is to delete them first)
//              H6_MEASURE  name of the measure file in out/<prefix>/ (default measure.json)
//              a page with "md": true is a Markdown doc: one screenshot of the panel (<prefix>-<n>-md.png), nothing measured
//              H6_CURSOR  what Quick Open is given to put the cursor in the node whose docs show (default packages/agent/src/agent.ts:386)
// Nothing here judges: it records.
import { mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = join(here, "../..");
const media = join(repoRoot, "tools/media");
const out = join(here, "out");
const proj = process.argv[2];
if (!proj) throw new Error("usage: h6-shots.mjs <project>");

const require = createRequire(join(media, "package.json"));
const { downloadAndUnzipVSCode } = require("@vscode/test-electron");
const { _electron } = require("playwright-core");
const { webviewWith, runCommand } = await import(pathToFileURL(join(media, "lib/vscode.mjs")).href);

const CACHE_PATH = "/Users/yared/Documents/Programing/rust/vnoc/extension/.vscode-test";
const PREFIX = process.env.H6_PREFIX ?? "h6";
const CURSOR = process.env.H6_CURSOR ?? "packages/agent/src/agent.ts:386";
const PAGES = process.env.H6_PAGES
  ? JSON.parse(process.env.H6_PAGES)
  : [
      { n: 1, title: "How a prompt travels", figure: true },
      { n: 2, title: "Steering vs. follow-up", figure: false },
      { n: 3, title: "Plan: turn limit", figure: false },
    ];
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
mkdirSync(join(out, "screenshots"), { recursive: true });
if (process.env.H6_KEEP !== "1") for (const f of readdirSync(join(out, "screenshots"))) if (f.startsWith(`${PREFIX}-`)) rmSync(join(out, "screenshots", f), { force: true });

const work = `/tmp/${PREFIX}u`;
rmSync(work, { recursive: true, force: true });
const profile = work;
const userData = join(profile, "u");
mkdirSync(join(userData, "User"), { recursive: true });
mkdirSync(join(profile, "x"), { recursive: true });
const settingsFile = join(userData, "User/settings.json");
const baseSettings = JSON.parse(readFileSync(join(media, "settings.json"), "utf8"));
writeFileSync(settingsFile, JSON.stringify({ ...baseSettings, "workbench.colorTheme": "Default Dark Modern", "git.enabled": false, "workbench.statusBar.visible": false }, null, 2));
const executablePath = await downloadAndUnzipVSCode({ version: "1.146.0", cachePath: CACHE_PATH });
const env = { ...process.env };
delete env.ELECTRON_RUN_AS_NODE;
const args = [proj, `--user-data-dir=${userData}`, `--extensions-dir=${join(profile, "x")}`, "--skip-welcome", "--skip-release-notes", "--disable-workspace-trust", "--disable-updates", `--extensionDevelopmentPath=${join(repoRoot, "extension")}`];
const app = await _electron.launch({ executablePath, args, env });
const page = await app.firstWindow();
const setWindow = async (width, height) => {
  await app.evaluate(({ BrowserWindow }, { width, height }) => {
    const win = BrowserWindow.getAllWindows()[0];
    win.setContentSize(width, height);
    win.center();
  }, { width, height });
  await sleep(1200);
};
await setWindow(1280, 800);
await page.waitForSelector(".monaco-workbench");

const measures = [];
const toggleMaximizeDocs = async () => {
  await page.locator(".tab .label-name", { hasText: "V-NOC docs" }).first().click();
  await sleep(400);
  await runCommand(page, "View: Toggle Maximize Editor Group");
  await sleep(1500);
};
const shot = async (name) => {
  const path = join(out, "screenshots", name);
  await page.screenshot({ path, scale: "device" });
  console.log("screenshot:", path);
};
async function setTheme(name) {
  const settings = JSON.parse(readFileSync(settingsFile, "utf8"));
  writeFileSync(settingsFile, JSON.stringify({ ...settings, "workbench.colorTheme": name }, null, 2));
  await sleep(1800);
}

try {
  await sleep(4000);
  await page.keyboard.press("Meta+P");
  await page.locator(".quick-input-widget input.input").fill(CURSOR);
  await sleep(800);
  await page.keyboard.press("Enter");
  await sleep(1500);
  await runCommand(page, "V-NOC: Show Docs");
  const docs = await webviewWith(page, 'button[aria-label="Doc"]', { timeout: 120_000 });
  const frameOf = () => docs.childFrames().find((f) => f.url() === "about:srcdoc");
  const pick = async (title) => {
    await docs.locator('button[aria-label="Doc"]').click();
    await docs.locator('[role="option"]', { hasText: title }).first().click();
    await sleep(500);
  };
  const waitFrame = async (selector = "h1", timeout = 20_000) => {
    const end = Date.now() + timeout;
    for (;;) {
      const f = frameOf();
      if (f && (await f.locator(selector).count().catch(() => 0)) > 0) return f;
      if (Date.now() > end) throw new Error(`no frame has ${selector}`);
      await sleep(200);
    }
  };
  // what the page measures, in the frame, in the state it is in now
  const measure = async (label, n) => {
    const f = await waitFrame();
    await sleep(600);
    const m = await f.evaluate(() => {
      const vw = innerWidth;
      const wide = [];
      for (const el of document.querySelectorAll("body *")) {
        const r = el.getBoundingClientRect();
        if (r.width === 0) continue;
        let clipped = false;
        for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) {
          const o = getComputedStyle(p).overflowX;
          if (o === "auto" || o === "scroll" || o === "hidden") clipped = true;
        }
        if (r.right > vw + 1 && !clipped) wide.push(`${el.tagName.toLowerCase()}${el.className && typeof el.className === "string" ? "." + el.className : ""} right=${Math.round(r.right)}`);
      }
      const svg = document.querySelector("svg");
      let diagram = null;
      if (svg) {
        const vb = svg.viewBox.baseVal;
        const rect = svg.getBoundingClientRect();
        const scale = rect.width / (vb.width || rect.width);
        let minText = Infinity;
        for (const t of svg.querySelectorAll("text")) minText = Math.min(minText, parseFloat(getComputedStyle(t).fontSize) * scale);
        diagram = { renderedWidth: Math.round(rect.width), renderedHeight: Math.round(rect.height), viewBox: `${vb.width}x${vb.height}`, scale: +scale.toFixed(2), smallestTextPx: Math.round(minText * 10) / 10 };
      }
      const cs = getComputedStyle(document.body);
      const tableScroll = [...document.querySelectorAll("table")].map((t) => ({ tableWidth: Math.round(t.getBoundingClientRect().width), inScrollBox: !!t.closest(".scroll"), parentScrollWidth: t.parentElement.scrollWidth, parentClientWidth: t.parentElement.clientWidth }));
      return {
        innerWidth: vw,
        docScrollWidth: document.documentElement.scrollWidth,
        scrollHeight: document.documentElement.scrollHeight,
        innerHeight,
        wideElementsOutsideScrollBoxes: wide.slice(0, 8),
        theme: document.documentElement.getAttribute("data-vnoc-theme"),
        prefersDark: matchMedia("(prefers-color-scheme: dark)").matches,
        bodyBackground: cs.backgroundColor,
        bodyColor: cs.color,
        vnocBgVar: getComputedStyle(document.documentElement).getPropertyValue("--vnoc-bg").trim(),
        usesVnocVars: [...document.querySelectorAll("style")].some((s) => /--vnoc-bg/.test(s.textContent) && /var\(--vnoc-bg\)/.test(s.textContent)),
        ownColourVars: [...new Set([...document.querySelectorAll("style")].flatMap((s) => [...s.textContent.matchAll(/--(?!vnoc)([a-z-]+)\s*:\s*#/g)].map((x) => x[1])))],
        hexColoursInCss: [...new Set([...document.querySelectorAll("style")].flatMap((s) => s.textContent.match(/#[0-9a-fA-F]{3,8}\b/g) ?? []))].length,
        diagram,
        tables: tableScroll,
        sandboxScripts: document.querySelectorAll("script").length,
        details: document.querySelectorAll("details").length,
      };
    });
    measures.push({ label, n, ...m });
    console.log(label, n, JSON.stringify({ iw: m.innerWidth, sw: m.docScrollWidth, sh: m.scrollHeight, bg: m.bodyBackground, wide: m.wideElementsOutsideScrollBoxes.length }));
    return m;
  };
  // screens from the top to the end, step = 85% of the height (at most 8)
  const screens = async (n, kind) => {
    const f = await waitFrame();
    const { sh, ih } = await f.evaluate(() => ({ sh: document.documentElement.scrollHeight, ih: innerHeight }));
    const step = Math.floor(ih * 0.85);
    const ys = [];
    for (let y = 0; y < sh - ih + step && ys.length < 8; y += step) ys.push(Math.min(y, Math.max(0, sh - ih)));
    const uniq = [...new Set(ys)];
    let i = 0;
    for (const y of uniq) {
      i += 1;
      await f.evaluate((y) => scrollTo(0, y), y);
      await sleep(350);
      await shot(`${PREFIX}-${n}-${kind}-${i}${i === 1 ? "-top" : i === uniq.length ? "-end" : ""}.png`);
    }
    await f.evaluate(() => scrollTo(0, 0));
    return uniq.length;
  };

  // a Markdown doc: one screenshot of the panel
  for (const p of PAGES.filter((x) => x.md)) {
    await pick(p.title);
    await sleep(2500);
    await shot(`${PREFIX}-${p.n}-md.png`);
  }
  const FRAMES = PAGES.filter((x) => !x.md);
  if (FRAMES.length === 0) throw Object.assign(new Error("only Markdown pages: done"), { done: true });
  // wide: the docs group takes the whole window
  await toggleMaximizeDocs();
  for (const p of FRAMES) {
    await pick(p.title);
    await waitFrame();
    await measure("wide-dark", p.n);
    const k = await screens(p.n, "wide-dark");
    console.log(`page ${p.n}: ${k} screens`);
  }
  // narrow: the docs group beside the editor, the window narrowed until the frame is ~360 px wide
  await toggleMaximizeDocs();
  let W = 760;
  for (let i = 0; i < 4; i++) {
    await setWindow(W, 800);
    await pick(FRAMES[0].title);
    const f = await waitFrame();
    const iw = await f.evaluate(() => innerWidth);
    console.log(`window ${W} → frame ${iw}`);
    if (Math.abs(iw - 360) <= 3) break;
    W += 360 - iw;
  }
  for (const p of FRAMES) {
    await pick(p.title);
    const f = await waitFrame();
    await measure("narrow-dark", p.n);
    await f.evaluate(() => scrollTo(0, 0));
    await sleep(350);
    await shot(`${PREFIX}-${p.n}-narrow-dark-top.png`);
    if (p.figure) {
      await f.evaluate(() => document.querySelector("figure, svg")?.scrollIntoView({ block: "center" }));
      await sleep(350);
      await shot(`${PREFIX}-${p.n}-narrow-dark-diagram.png`);
    } else {
      await f.evaluate(() => document.querySelector("table")?.scrollIntoView({ block: "start" }));
      await sleep(350);
      await shot(`${PREFIX}-${p.n}-narrow-dark-table.png`);
    }
    await f.evaluate(() => scrollTo(0, 0));
  }
  // light, wide
  await setWindow(1280, 800);
  await toggleMaximizeDocs();
  await setTheme("Default Light Modern");
  await docs.locator("body.vscode-light").waitFor({ timeout: 10_000 });
  await sleep(1200);
  for (const p of FRAMES) {
    await pick(p.title);
    const f = await waitFrame();
    await measure("wide-light", p.n);
    await f.evaluate(() => scrollTo(0, 0));
    await sleep(350);
    await shot(`${PREFIX}-${p.n}-wide-light-top.png`);
  }
} catch (e) {
  if (!e?.done) {
    console.error(e);
    await shot(`${PREFIX}-error.png`).catch(() => {});
    process.exitCode = 1;
  }
} finally {
  writeFileSync(join(out, `${PREFIX}/${process.env.H6_MEASURE ?? "measure.json"}`), JSON.stringify(measures, null, 2));
  await app.close().catch(() => {});
}
