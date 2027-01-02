import { randomBytes } from "node:crypto";
import * as fs from "node:fs";
import type { IncomingMessage, ServerResponse } from "node:http";
import * as path from "node:path";

import { KEY_ITEM, type Theme } from "../wire.ts";

// The shell, the pages in their frames, and their files (docs/38-standalone/04-the-shell.md §1). Only files that were there when the server started are
// served, each by its exact name: a path is never joined from what a request says.

export interface Site {
  /** `ide/dist` */
  dist: string;
  /** what a page of `/enter/` leaves in the browser */
  key: string;
  /** the project of a ticket, once */
  use(ticket: string): string | undefined;
  /** the colours that are chosen */
  theme(): Theme;
}

const TYPES: Record<string, string> = {
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".ttf": "font/ttf",
  ".woff2": "font/woff2",
  ".png": "image/png",
};

/** How high a row of the sidebar is here (docs/38-standalone/07-the-look.md §2): the list counts with it, so it is not in `shell/look.css`. */
const ROW_HEIGHT = 24;

/** What VS Code gives a webview and a browser does not, beside the colours: those are `shell/theme.css`. */
const LOOK = `html{--vscode-font-family:-apple-system,BlinkMacSystemFont,"Segoe WPC","Segoe UI",system-ui,Ubuntu,"Droid Sans",sans-serif;--vscode-editor-font-family:Menlo,Monaco,Consolas,"Droid Sans Mono","Courier New",monospace}`;

/** A window that opened one of our own pages cannot post to it, nor to its frames. */
const APART = { "Cross-Origin-Opener-Policy": "same-origin" };

const escape = (text: string) => text.replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;");

/** The class VS Code puts on <body>. With the computer's theme only the browser knows which: a script sets it, before any other of the page. */
const bodyOf = (theme: Theme, nonce: string) =>
  theme === "system"
    ? `<body><script nonce="${nonce}">document.body.className = matchMedia("(prefers-color-scheme: dark)").matches ? "vscode-dark" : "vscode-light";</script>`
    : `<body class="vscode-${theme}">`;

/** For a page with no style of ours: what the browser paints it in. */
const schemeOf = (theme: Theme) => `<meta name="color-scheme" content="${theme === "system" ? "light dark" : theme}">`;

/** The HTML of a page in its frame: that of `extension/src/surfaces.ts`, with the bridge in front of the page's own script. `null`: there is no such page. */
function pageHtml(page: string, query: URLSearchParams, nonce: string, theme: Theme): string | null {
  let bundle = "index";
  let attributes: string;
  if (page === "sidebar") {
    bundle = "sidebar";
    attributes = `data-mode="sidebar" data-folder="true" data-hover-delay="500" data-row-height="${ROW_HEIGHT}"`;
  } else if (page === "code" || page === "diff") {
    // one bundle: the code editor, and the diff, which the canvas need not carry
    bundle = "code";
    attributes = `data-mode="${page}"`;
  } else if (page === "canvas" || page === "docs") {
    const node = page === "docs" ? query.get("node") : null;
    const doc = node === null ? null : query.get("doc");
    attributes = `data-mode="${page}"${node === null ? "" : ` data-node="${escape(node)}"`}${doc === null ? "" : ` data-doc="${escape(doc)}"`}`;
  } else return null;
  // the sidebar's style sheet paints `<body>` as the editor, and its script then covers it with the side bar's colour: it has that colour from the start
  const behind = page === "sidebar" ? "\n<style>body { background-color: var(--vscode-sideBar-background) }</style>" : "";
  return `<!doctype html><html data-theme="${theme}"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'nonce-${nonce}'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self' data:;">
<style>${LOOK}</style>
<link rel="stylesheet" href="/shell/theme.css">
<link rel="stylesheet" href="/assets/${bundle}.css">
<link rel="stylesheet" href="/shell/look.css">${behind}
</head>${bodyOf(theme, nonce)}<div id="root" ${attributes}></div>
<script nonce="${nonce}" src="/shell/bridge.js"></script>
<script nonce="${nonce}" type="module" src="/assets/${bundle}.js"></script></body></html>`;
}

/** The same for every project, for an id that is none, and for the list at `/`: the names come over the line, after the key. */
function shellHtml(nonce: string, theme: Theme): string {
  return `<!doctype html><html lang="en" data-theme="${theme}"><head><meta charset="utf-8">
<title>V-NOC</title>
<link rel="icon" href="/shell/icon.png">
<link rel="stylesheet" href="/shell/shell.css">
<link rel="stylesheet" href="/shell/codicons.css">
<link rel="stylesheet" href="/shell/look.css">
</head>${bodyOf(theme, nonce)}<div id="root"></div>
<script nonce="${nonce}" type="module" src="/shell/shell.js"></script></body></html>`;
}

/** A ticket that opens nothing: the same for one that was used, is too old or never was. */
const usedHtml = (theme: Theme) => `<!doctype html><html lang="en"><head><meta charset="utf-8">${schemeOf(theme)}<title>V-NOC</title></head><body>
<p>This address was used or is too old. Run <code>vnoc ui</code> again.</p></body></html>`;

/** Puts the key where the shell reads it, and goes to the project in place of itself: the ticket is not in the history. */
function enterHtml(key: string, id: string, nonce: string, theme: Theme): string {
  return `<!doctype html><html lang="en"><head><meta charset="utf-8">${schemeOf(theme)}<title>V-NOC</title></head><body>
<script nonce="${nonce}">localStorage.setItem(${JSON.stringify(KEY_ITEM)}, ${JSON.stringify(key)}); location.replace(${JSON.stringify(`/p/${id}/`)});</script></body></html>`;
}

/** The files of a folder, by the path they are asked for with. */
function filesIn(folder: string, at: string): [string, string][] {
  if (!fs.existsSync(folder)) return [];
  return fs.readdirSync(folder, { withFileTypes: true }).flatMap((entry) => (entry.isFile() ? [[`${at}${entry.name}`, path.join(folder, entry.name)] as [string, string]] : []));
}

export function createHttp(site: Site): (request: IncomingMessage, response: ServerResponse) => void {
  const files = new Map([...filesIn(path.join(site.dist, "pages", "assets"), "/assets/"), ...filesIn(path.join(site.dist, "shell"), "/shell/")]);

  return (request, response) => {
    const send = (status: number, type: string, body: string | Buffer, headers: Record<string, string> = {}) => {
      response.writeHead(status, { "Content-Type": type, "X-Content-Type-Options": "nosniff", "Referrer-Policy": "no-referrer", "Cache-Control": "no-store", ...headers });
      response.end(request.method === "HEAD" ? undefined : body);
    };
    const say = (status: number, sentence: string) => send(status, "text/plain; charset=utf-8", `${sentence}\n`);
    if (request.method !== "GET" && request.method !== "HEAD") return say(405, "Not allowed.");

    const [address, query = ""] = (request.url ?? "").split(/\?(.*)/s);
    const file = files.get(address);
    if (file !== undefined) return send(200, TYPES[path.extname(file)] ?? "application/octet-stream", fs.readFileSync(file));
    const [, id, below] = /^\/p\/([0-9a-f]{12})(\/.*)?$/.exec(address) ?? [];
    if (id !== undefined && below === undefined) return send(308, "text/plain", "", { Location: `/p/${id}/` });

    const nonce = randomBytes(16).toString("base64");
    const ticket = /^\/enter\/([^/]+)$/.exec(address)?.[1];
    if (ticket !== undefined) {
      // only a GET uses a ticket up
      if (request.method !== "GET") return say(405, "Not allowed.");
      const project = site.use(ticket);
      if (project === undefined) return send(410, "text/html; charset=utf-8", usedHtml(site.theme()), { "Content-Security-Policy": "default-src 'none'; frame-ancestors 'none'", ...APART });
      const policy = `default-src 'none'; script-src 'nonce-${nonce}'; frame-ancestors 'none'`;
      return send(200, "text/html; charset=utf-8", enterHtml(site.key, project, nonce, site.theme()), { "Content-Security-Policy": policy, ...APART });
    }
    if (address === "/" || below === "/") {
      const policy = `default-src 'none'; script-src 'nonce-${nonce}'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; frame-src 'self'; frame-ancestors 'none'`;
      return send(200, "text/html; charset=utf-8", shellHtml(nonce, site.theme()), { "Content-Security-Policy": policy, ...APART });
    }
    if (below?.startsWith("/frame/")) {
      const html = pageHtml(below.slice("/frame/".length), new URLSearchParams(query), nonce, site.theme());
      // the page's own policy is in its HTML, as in VS Code; who may frame it cannot be said there
      if (html !== null) return send(200, "text/html; charset=utf-8", html, { "Content-Security-Policy": "frame-ancestors 'self'" });
    }
    say(404, "There is no such page. The address of a project is printed by `vnoc ui`.");
  };
}
