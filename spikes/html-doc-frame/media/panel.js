// The panel's page script: puts an HTML doc in a sandboxed frame and passes on what the frame says. Everything it learns goes to the host,
// which writes it to the results file. A module script, as V-NOC's page loads its bundle.
const vscode = acquireVsCodeApi();
const root = document.getElementById("root");
const candidate = root.dataset.candidate;
// the page's nonce, which a srcdoc frame needs on its scripts: read from our own script tag
const nonce = document.querySelector("script[nonce]").nonce;
const { pageForFrame, themeMessage } = self.vnocFrame;

const send = (m) => vscode.postMessage(m);
const cap = (value) => {
  const s = JSON.stringify(value);
  return s.length > 4000 ? { truncated: s.slice(0, 4000) } : value;
};

let iframe;
let t0 = 0;
let timing = {};
let lastTheme = "";

/** The editor's colours, as the webview gets them (`--vscode-*` on :root) mapped to the page's `--vnoc-*`. */
function themeNow() {
  const cs = getComputedStyle(document.documentElement);
  const get = (name) => cs.getPropertyValue(name).trim();
  const classes = document.body.classList;
  const kind = classes.contains("vscode-light") || classes.contains("vscode-high-contrast-light") ? "light" : "dark";
  return {
    kind,
    vars: {
      "--vnoc-bg": get("--vscode-editor-background"),
      "--vnoc-fg": get("--vscode-editor-foreground"),
      "--vnoc-muted": get("--vscode-descriptionForeground"),
      "--vnoc-border": get("--vscode-panel-border") || get("--vscode-widget-border"),
      "--vnoc-accent": get("--vscode-textLink-foreground"),
      "--vnoc-font": get("--vscode-font-family"),
      "--vnoc-mono": get("--vscode-editor-font-family"),
    },
  };
}

function frameMessage(e) {
  const m = e.data;
  const entry = { type: "frame-msg", origin: e.origin, data: cap(m) };
  if (m && m.__vnoc) {
    const ms = Math.round((performance.now() - t0) * 10) / 10;
    if (m.type === "first" && timing.firstMs === undefined) timing.firstMs = ms;
    if (m.type === "load" && timing.loadMs === undefined) {
      timing.loadMs = ms;
      send({ type: "timing", ...timing });
      iframe.contentWindow.postMessage({ type: "panel-ping", n: 1 }, "*");
    }
    if (m.type === "painted" && timing.paintMs === undefined) {
      timing.paintMs = ms;
      send({ type: "timing-painted", ...timing });
    }
    if (m.type === "link") entry.type = "link";
  }
  send(entry);
}

window.addEventListener("message", (e) => {
  // 1. from the frame: only the frame's own window counts
  if (iframe && e.source === iframe.contentWindow) return frameMessage(e);
  const m = e.data;
  if (!m) return;
  // 2. a message that claims to be from the frame but is not (the self test below, or anything else): refused and told
  if (m.type === "source-check-self-test") return send({ type: "source-check", fromWindow: e.source === window, fromFrame: !!iframe && e.source === iframe.contentWindow, accepted: false });
  // 3. from the extension host (through VS Code's outer frame)
  if (m.type === "load") return load(m);
  send({ type: "unexpected-message", fromParent: e.source === window.parent, origin: e.origin, data: cap(m) });
});

function load(m) {
  const theme = themeNow();
  lastTheme = JSON.stringify(theme);
  const doc = pageForFrame(m.text, nonce, theme, { metaCsp: candidate === "A-meta" });
  iframe = document.createElement("iframe");
  iframe.setAttribute("sandbox", "allow-scripts");
  iframe.title = m.page;
  root.replaceChildren(iframe);
  timing = { page: m.page, bytes: m.text.length };
  t0 = performance.now();
  iframe.srcdoc = doc;
  send({ type: "frame-set", page: m.page, bytes: m.text.length, srcdocBytes: doc.length, sandbox: iframe.getAttribute("sandbox"), theme: theme.kind, bg: theme.vars["--vnoc-bg"] });
  window.postMessage({ type: "source-check-self-test" }, "*");
}

// a theme change: the new variables go into the open frame, no reload
const watch = new MutationObserver(() => {
  if (!iframe) return;
  const theme = themeNow();
  const key = JSON.stringify(theme);
  if (key === lastTheme) return;
  lastTheme = key;
  send({ type: "theme-sent", kind: theme.kind, bg: theme.vars["--vnoc-bg"] });
  iframe.contentWindow.postMessage(themeMessage(theme), "*");
});
watch.observe(document.documentElement, { attributes: true, attributeFilter: ["style", "class"] });
watch.observe(document.body, { attributes: true, attributeFilter: ["class"] });

send({
  type: "ready",
  nonceReadable: !!nonce && nonce.length > 10,
  cspSource: root.dataset.cspSource,
  acquireVsCodeApi: typeof acquireVsCodeApi,
  documentURL: location.href,
  sample: themeNow(),
});
