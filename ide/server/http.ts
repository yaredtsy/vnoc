import { randomBytes } from "node:crypto";
import * as fs from "node:fs";
import type { IncomingMessage, ServerResponse } from "node:http";
import * as path from "node:path";

import { KEY_ITEM } from "../wire.ts";

// The shell, the pages in their frames, and their files (docs/38-standalone/04-the-shell.md §1). Only files that were there when the server started are
// served, each by its exact name: a path is never joined from what a request says.

export interface Site {
  /** `ide/dist` */
  dist: string;
  /** the folder's name of a project; `undefined`: there is no such project */
  name(id: string): string | undefined;
  /** what a page of `/enter/` leaves in the browser */
  key: string;
  /** the project of a ticket, once */
  use(ticket: string): string | undefined;
}

const TYPES: Record<string, string> = {
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".ttf": "font/ttf",
  ".woff2": "font/woff2",
  ".png": "image/png",
};

/** What VS Code gives a webview and a browser does not. The colours are the fallbacks of `webview/src/tokens.css` (dark) until S6. */
const LOOK = `html{color-scheme:dark;--vscode-font-family:-apple-system,BlinkMacSystemFont,"Segoe WPC","Segoe UI",system-ui,Ubuntu,"Droid Sans",sans-serif;--vscode-editor-font-family:Menlo,Monaco,Consolas,"Droid Sans Mono","Courier New",monospace}`;

const escape = (text: string) => text.replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;");

/** The HTML of a page in its frame: that of `extension/src/surfaces.ts`, with the bridge in front of the page's own script. `null`: there is no such page. */
function pageHtml(page: string, query: URLSearchParams, nonce: string): string | null {
  let bundle = "index";
  let attributes: string;
  if (page === "sidebar") {
    bundle = "sidebar";
    attributes = `data-mode="sidebar" data-folder="true" data-hover-delay="500"`;
  } else if (page === "canvas" || page === "docs") {
    const node = page === "docs" ? query.get("node") : null;
    const doc = node === null ? null : query.get("doc");
    attributes = `data-mode="${page}"${node === null ? "" : ` data-node="${escape(node)}"`}${doc === null ? "" : ` data-doc="${escape(doc)}"`}`;
  } else return null;
  return `<!doctype html><html><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'nonce-${nonce}'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self' data:;">
<style>${LOOK}</style>
<link rel="stylesheet" href="/assets/${bundle}.css">
</head><body class="vscode-dark"><div id="root" ${attributes}></div>
<script nonce="${nonce}" src="/shell/bridge.js"></script>
<script nonce="${nonce}" type="module" src="/assets/${bundle}.js"></script></body></html>`;
}

function shellHtml(name: string, nonce: string): string {
  return `<!doctype html><html lang="en"><head><meta charset="utf-8">
<title>${escape(name)} · V-NOC</title>
<link rel="icon" href="/shell/icon.png">
<link rel="stylesheet" href="/shell/shell.css">
</head><body class="vscode-dark"><div id="root" data-name="${escape(name)}"></div>
<script nonce="${nonce}" type="module" src="/shell/shell.js"></script></body></html>`;
}

const USED = "This address was used or is too old. Run `vnoc ui` again.";

/** Puts the key where the shell reads it, and goes to the project in place of itself: the ticket is not in the history. */
function enterHtml(key: string, id: string, nonce: string): string {
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>V-NOC</title></head><body>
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
    if (address === "/") return say(200, "Run `vnoc ui` in your project to open it.");
    const [, id, below] = /^\/p\/([0-9a-f]{12})(\/.*)?$/.exec(address) ?? [];
    const name = id === undefined ? undefined : site.name(id);
    if (name !== undefined && below === undefined) return send(308, "text/plain", "", { Location: `/p/${id}/` });

    const nonce = randomBytes(16).toString("base64");
    const ticket = /^\/enter\/([^/]+)$/.exec(address)?.[1];
    if (ticket !== undefined) {
      // only a GET uses a ticket up
      if (request.method !== "GET") return say(405, "Not allowed.");
      const project = site.use(ticket);
      if (project === undefined) return say(410, USED);
      const policy = `default-src 'none'; script-src 'nonce-${nonce}'; frame-ancestors 'none'`;
      return send(200, "text/html; charset=utf-8", enterHtml(site.key, project, nonce), { "Content-Security-Policy": policy });
    }
    if (name !== undefined && below === "/") {
      const policy = `default-src 'none'; script-src 'nonce-${nonce}'; style-src 'self'; img-src 'self'; connect-src 'self'; frame-src 'self'; frame-ancestors 'none'`;
      return send(200, "text/html; charset=utf-8", shellHtml(name, nonce), { "Content-Security-Policy": policy });
    }
    if (name !== undefined && below?.startsWith("/frame/")) {
      const html = pageHtml(below.slice("/frame/".length), new URLSearchParams(query), nonce);
      // the page's own policy is in its HTML, as in VS Code; who may frame it cannot be said there
      if (html !== null) return send(200, "text/html; charset=utf-8", html, { "Content-Security-Policy": "frame-ancestors 'self'" });
    }
    say(404, "There is no such page. The address of a project is printed by `vnoc ui`.");
  };
}
