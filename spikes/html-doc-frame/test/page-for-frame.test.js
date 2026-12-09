const test = require("node:test");
const assert = require("node:assert/strict");
const { pageForFrame, withoutFrontmatter, themeMessage } = require("../media/page-for-frame.js");

const dark = { kind: "dark", vars: { "--vnoc-bg": "#111111" } };
const page = "<!doctype html><html lang=\"en\"><head><title>t</title><style>p{color:red}</style></head><body><script>a()</script><SCRIPT type=\"module\">b()</SCRIPT></body></html>";

test("the frontmatter block is cut off, and only a block at the start", () => {
  assert.equal(withoutFrontmatter("---\nnode: X\ntags: [a]\n---\n<p>hi</p>"), "<p>hi</p>");
  assert.equal(withoutFrontmatter("---\r\nnode: X\r\n---\r\n<p>hi</p>"), "<p>hi</p>");
  assert.equal(withoutFrontmatter("<p>---\nx\n---\n</p>"), "<p>---\nx\n---\n</p>");
  assert.ok(!pageForFrame("---\nnode: X\n---\n" + page, "abc123", dark).includes("node: X"));
});

test("every <script> of the page gets the nonce, ours too; other tags that start alike do not", () => {
  const out = pageForFrame(page + "<scripture>x</scripture><script\n>c()</script>", "abc123", dark);
  const scripts = out.match(/<script\b[^>]*>/gi);
  assert.equal(scripts.length, 4); // ours + a + b + c
  for (const tag of scripts) assert.match(tag, /^<script nonce="abc123"/i);
  assert.ok(out.includes("<scripture>"));
});

test("a nonce the page wrote itself does not win: ours is the first attribute", () => {
  const out = pageForFrame('<html><body><script nonce="evil">x()</script></body></html>', "abc123", dark);
  assert.ok(out.includes('<script nonce="abc123" nonce="evil">'));
});

test("data-vnoc-theme goes on <html>, once, and the page's own is dropped", () => {
  const out = pageForFrame('<html lang="en" data-vnoc-theme="light"><body></body></html>', "n1", dark);
  assert.equal(out.match(/data-vnoc-theme/g).length >= 1, true);
  assert.match(out, /<html lang="en" data-vnoc-theme="dark">/);
  assert.equal(out.match(/<html[^>]*>/)[0].match(/data-vnoc-theme/g).length, 1);
});

test("the variables come before the page's own <style>, and the runtime before the page's first script", () => {
  const out = pageForFrame(page, "n1", dark);
  assert.ok(out.indexOf("--vnoc-bg:#111111;") < out.indexOf("p{color:red}"));
  assert.ok(out.indexOf("--vnoc-fg:") > 0 && out.indexOf("--vnoc-mono:") > 0);
  assert.ok(out.indexOf("performance.timeOrigin") < out.indexOf("a()"));
  assert.ok(out.indexOf('id="vnoc-vars"') < out.indexOf("<title>") + 1000 && out.indexOf("<head>") < out.indexOf('id="vnoc-vars"'));
});

test("a page without <html> or <head> still gets the theme, the style and the script", () => {
  const out = pageForFrame("<h1>x</h1><script>y()</script>", "n1", { kind: "light" });
  assert.match(out, /^<html data-vnoc-theme="light"><style id="vnoc-vars">/);
  assert.ok(out.indexOf("y()") > out.indexOf("timeOrigin"));
  const withDoctype = pageForFrame("<!DOCTYPE html><p>x</p>", "n1", dark);
  assert.match(withDoctype, /^<!DOCTYPE html><html data-vnoc-theme="dark">/);
});

test("a theme value cannot end the style block; a bad nonce is refused", () => {
  const out = pageForFrame(page, "n1", { kind: "dark", vars: { "--vnoc-font": "a</style><script>evil()</script>" } });
  assert.ok(!out.includes("</style><script>evil"));
  assert.equal(out.match(/<\/style>/g).length, 2); // ours and the page's own, no more
  assert.throws(() => pageForFrame(page, 'x"><script>', dark), /nonce/);
  assert.throws(() => pageForFrame(page, "", dark), /nonce/);
});

test("the option metaCsp puts a CSP meta first", () => {
  const out = pageForFrame(page, "n1", dark, { metaCsp: true });
  assert.ok(out.indexOf('http-equiv="Content-Security-Policy"') < out.indexOf("<style"));
  assert.ok(!pageForFrame(page, "n1", dark).includes("http-equiv"));
});

test("the message for a theme change carries the same CSS", () => {
  const m = themeMessage({ kind: "light", vars: { "--vnoc-bg": "#fafafa" } });
  assert.equal(m.kind, "light");
  assert.match(m.css, /--vnoc-bg:#fafafa;/);
  assert.match(m.css, /color-scheme:light/);
});
