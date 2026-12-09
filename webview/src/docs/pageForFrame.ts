// What the viewer makes of an HTML doc (docs/36-html-docs.md §4): the text of the file in, the text of the frame's `srcdoc` out. Pure: no DOM, no I/O, so it is tested without a browser.
//
// A doc arrives by `git pull` from other people, so its page is untrusted code and runs in a box (`HtmlDoc.tsx`): `<iframe sandbox="allow-scripts">`, two policies. Ours comes FIRST in the
// text, before any byte of the page: a page cannot put anything in front of it (a `<script>` before `<head>`, a `<head>` inside a comment). The page's own `<!doctype>`, `<html>` and
// `<head>` come after ours; the HTML parser ignores a second doctype and a second `<head>`, and merges the attributes of a second `<html>` into the one that is there.

import { withoutFrontmatter } from "./markdown.ts";

/** The variables a page may use, set on `:root` (§4). */
export const VARS = ["--vnoc-bg", "--vnoc-fg", "--vnoc-muted", "--vnoc-border", "--vnoc-accent", "--vnoc-warn", "--vnoc-font", "--vnoc-mono"] as const;
export type VarName = (typeof VARS)[number];

export type ThemeKind = "light" | "dark";

/** The editor's look: its kind, and the values of the variables (a missing or empty one gets the fallback of the kind). */
export interface FrameTheme {
  kind: ThemeKind;
  vars: Partial<Record<VarName, string>>;
}

/** What a page sees for a variable the editor gave no value for. */
const FALLBACK: Record<ThemeKind, Record<VarName, string>> = {
  dark: { "--vnoc-bg": "#1f1f1f", "--vnoc-fg": "#cccccc", "--vnoc-muted": "#9d9d9d", "--vnoc-border": "#2b2b2b", "--vnoc-accent": "#4daafc", "--vnoc-warn": "#cca700", "--vnoc-font": "system-ui, sans-serif", "--vnoc-mono": "monospace" },
  light: { "--vnoc-bg": "#ffffff", "--vnoc-fg": "#3b3b3b", "--vnoc-muted": "#717171", "--vnoc-border": "#e5e5e5", "--vnoc-accent": "#005fb8", "--vnoc-warn": "#bf8803", "--vnoc-font": "system-ui, sans-serif", "--vnoc-mono": "monospace" },
};

/** The page's own policy: inline `<script>` and `<style>` run, `data:` images and fonts load, nothing is fetched. It applies together with the V-NOC page's (the stricter wins). */
export const META_CSP = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; font-src data:";

/** A nonce is base64-ish: anything else could end the attribute it is put in. */
const NONCE = /^[A-Za-z0-9+/=_-]+$/;

/** The CSS of the variables: a value is the editor's, so `<>{};` are taken out (nothing in it can end the rule or the `<style>`). */
export function variablesCss(theme: FrameTheme): string {
  const kind: ThemeKind = theme.kind === "light" ? "light" : "dark";
  const body = VARS.map((name) => `${name}:${(theme.vars[name]?.trim() || FALLBACK[kind][name]).replace(/[<>{};]/g, "")};`).join("");
  return `:root{${body}color-scheme:${kind};}`;
}

/** What the panel sends the frame when the editor's theme changes: the runtime sets the attribute and swaps the variables, and the page restyles without a reload. */
export interface ThemeMessage {
  type: "vnoc-theme";
  kind: ThemeKind;
  css: string;
}

export function themeMessage(theme: FrameTheme): ThemeMessage {
  return { type: "vnoc-theme", kind: theme.kind === "light" ? "light" : "dark", css: variablesCss(theme) };
}

/**
 * The runtime that goes in front of the page: a function's source, called with the theme's kind. It has no other powers than these:
 * sets `data-vnoc-theme` on `<html>` as its first act (no search in the page's text for the tag); takes `vnoc-theme` from `parent` only; catches a click on a link in the capture phase,
 * `preventDefault`s it and sends `{ href }` to the panel (a `#…` jump stays in the page); tells the panel `ready` when the page has loaded. Written as text, not as a function of this file,
 * so what a bundler does to code cannot change what runs in the frame.
 */
const RUNTIME = `function (kind) {
  var root = document.documentElement;
  root.setAttribute("data-vnoc-theme", kind);
  var send = function (m) { m.__vnoc = 1; parent.postMessage(m, "*"); };
  window.addEventListener("message", function (e) {
    if (e.source !== parent) return;
    var d = e.data;
    if (!d || d.type !== "vnoc-theme") return;
    root.setAttribute("data-vnoc-theme", d.kind === "light" ? "light" : "dark");
    var style = document.getElementById("vnoc-vars");
    if (style && typeof d.css === "string") style.textContent = d.css;
  });
  document.addEventListener("click", function (e) {
    var a = e.target && e.target.closest ? e.target.closest("a[href]") : null;
    if (!a) return;
    var href = a.getAttribute("href");
    if (href.charAt(0) === "#") return;
    e.preventDefault();
    send({ type: "link", href: href });
  }, true);
  window.addEventListener("load", function () { send({ type: "ready" }); });
}`;

/**
 * The text of an HTML doc as the frame's `srcdoc`: the preamble, then the page. The preamble is, in this order, `<!doctype html>`, the page's own CSP in a `<meta>`, a `<style>` with the
 * variables, and the runtime in a `<script>` with `nonce` (the V-NOC page's: a srcdoc frame takes its policy, and a script runs only with it). The page is the file without its `---`
 * frontmatter, with the same `nonce` put first on each of its `<script` tags (also `<SCRIPT`, and `<script` followed by a line end). Throws when `nonce` is not base64-ish.
 */
export function pageForFrame(text: string, nonce: string, theme: FrameTheme): string {
  if (!NONCE.test(nonce)) throw new Error("pageForFrame: the nonce has characters that do not belong in an attribute");
  const kind: ThemeKind = theme.kind === "light" ? "light" : "dark";
  // ours goes first in the tag: the parser keeps the first of two `nonce` attributes, so a nonce the page wrote does not win
  const page = withoutFrontmatter(text).replace(/<script(?=[\s/>])/gi, `<script nonce="${nonce}"`);
  return (
    `<!doctype html><meta http-equiv="Content-Security-Policy" content="${META_CSP}">` +
    `<style id="vnoc-vars">${variablesCss(theme)}</style>` +
    `<script nonce="${nonce}">(${RUNTIME})(${JSON.stringify(kind)})</script>` +
    page
  );
}
