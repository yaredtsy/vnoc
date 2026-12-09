// The spike's extension host: opens a panel made as V-NOC's are (extension/src/surfaces.ts), takes commands from `out/control.jsonl`
// (written by run.mjs), and writes every message the panel passes on to `out/results-<candidate>-<theme>.jsonl`.
const vscode = require("vscode");
const fs = require("node:fs");
const path = require("node:path");

const OUT = process.env.SPIKE_OUT;
const CANARY = process.env.SPIKE_CANARY || "0";
const MEDIA = vscode.Uri.file(path.join(__dirname, "media"));

let panel;
let current = { candidate: "A", page: "good" };
let offset = 0;

function themeKind() {
  const k = vscode.window.activeColorTheme.kind;
  return k === vscode.ColorThemeKind.Light || k === vscode.ColorThemeKind.HighContrastLight ? "light" : "dark";
}

function record(entry) {
  const theme = themeKind();
  const line = JSON.stringify({ t: Date.now(), candidate: current.candidate, page: current.page, theme, from: "host", ...entry });
  fs.appendFileSync(path.join(OUT, `results-${current.candidate}-${theme}.jsonl`), line + "\n");
}

/** As `html()` in surfaces.ts: the same CSP string, a nonce'd module script from the media folder through asWebviewUri, a stylesheet from there too. */
function html(webview, candidate) {
  const asUri = (file) => webview.asWebviewUri(vscode.Uri.joinPath(MEDIA, file));
  const nonce = Math.random().toString(36).slice(2) + Math.random().toString(36).slice(2);
  const frameSrc = candidate === "A2" ? " frame-src blob: data:;" : "";
  return `<!doctype html><html><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'nonce-${nonce}'; style-src ${webview.cspSource} 'unsafe-inline'; img-src ${webview.cspSource} data:; font-src ${webview.cspSource};${frameSrc}">
<link rel="stylesheet" href="${asUri("panel.css")}">
</head><body><div id="root" data-candidate="${candidate}" data-csp-source="${webview.cspSource}"></div>
<script nonce="${nonce}" src="${asUri("page-for-frame.js")}"></script>
<script nonce="${nonce}" type="module" src="${asUri("panel.js")}"></script></body></html>`;
}

function open(cmd) {
  if (panel) panel.dispose();
  current = { candidate: cmd.candidate || "A", page: cmd.page };
  const text = fs.readFileSync(path.join(__dirname, "pages", `${cmd.page}.html`), "utf8").replaceAll("__CANARY__", CANARY);
  // the options of surfaces.ts `options()`
  panel = vscode.window.createWebviewPanel("htmlDocFrameSpike", `spike ${current.candidate} ${cmd.page}`, { viewColumn: vscode.ViewColumn.One }, {
    enableScripts: true,
    retainContextWhenHidden: true,
    localResourceRoots: [MEDIA],
  });
  const mine = panel;
  panel.webview.html = html(panel.webview, current.candidate);
  panel.webview.onDidReceiveMessage((m) => {
    if (m && m.type === "ready") {
      record({ ev: "ready", ...m });
      void mine.webview.postMessage({ type: "load", page: cmd.page, text, candidate: current.candidate });
    } else record({ from: "panel", ...m });
  });
  mine.onDidDispose(() => {
    if (panel === mine) panel = undefined;
  });
}

async function handle(cmd) {
  record({ ev: "command", cmd });
  if (cmd.cmd === "open") open(cmd);
  else if (cmd.cmd === "theme") await vscode.workspace.getConfiguration("workbench").update("colorTheme", cmd.name, vscode.ConfigurationTarget.Global);
  else if (cmd.cmd === "close" && panel) panel.dispose();
}

function poll() {
  const file = path.join(OUT, "control.jsonl");
  if (!fs.existsSync(file)) return;
  const size = fs.statSync(file).size;
  if (size <= offset) return;
  const fd = fs.openSync(file, "r");
  const buf = Buffer.alloc(size - offset);
  fs.readSync(fd, buf, 0, buf.length, offset);
  fs.closeSync(fd);
  offset = size;
  for (const line of buf.toString("utf8").split("\n")) if (line.trim()) void handle(JSON.parse(line));
}

function activate(context) {
  if (!OUT) return; // started by hand: nothing to do
  fs.mkdirSync(OUT, { recursive: true });
  for (const c of ["workbench.action.closeSidebar", "workbench.action.closePanel", "workbench.action.closeAuxiliaryBar"]) void vscode.commands.executeCommand(c);
  record({ ev: "activated", vscode: vscode.version, env: { SPIKE_CANARY: CANARY } });
  context.subscriptions.push(vscode.window.onDidChangeActiveColorTheme(() => record({ ev: "theme-changed", kind: themeKind() })));
  const timer = setInterval(poll, 100);
  context.subscriptions.push({ dispose: () => clearInterval(timer) });
}

function deactivate() {}
module.exports = { activate, deactivate };
