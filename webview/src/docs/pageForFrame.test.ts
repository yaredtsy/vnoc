import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { FONT_VARS, type FontUrls, type FrameTheme, META_CSP, VARS, fontFaceCss, pageForFrame, themeMessage, variablesCss } from "./pageForFrame.ts";

/** The real font files, as `frameFonts.ts` has them (Vite's `?inline` is base64 behind `data:font/woff2;base64,`). */
const dataUrl = (file: string) => `data:font/woff2;base64,${readFileSync(new URL(`./fonts/${file}`, import.meta.url)).toString("base64")}`;
const FONTS: FontUrls = { sans: dataUrl("Geist-Variable.woff2"), mono: dataUrl("GeistMono-Variable.woff2"), pixel: dataUrl("GeistPixel-Square.woff2") };

const NONCE = "abc123XYZ_-+/=";
const dark: FrameTheme = { kind: "dark", vars: { "--vnoc-bg": "#1e1e1e", "--vnoc-fg": "#d4d4d4" } };
const FRONT = "---\nnode: 0Q8V5W4T2F7KX9M3B6D1RZ4H7K\nhint: a.py::f\nauthor: claude\n---\n";
const PAGE = "<!doctype html><html lang=\"en\"><head><title>T</title></head><body><h1>T</h1><script>var a = 1;</script></body></html>";

/** The page's part of the output: what follows the runtime's `</script>` (the runtime has none of its own). */
const pageOf = (out: string) => out.slice(out.indexOf("</script>") + "</script>".length);

/** The first tag of the text that is not the doctype. */
const firstTag = (html: string) => /<(?!!doctype)([a-z]+)/i.exec(html)?.[1];

test("the preamble comes first, in this order, before any byte of the page", () => {
  const out = pageForFrame(`${FRONT}${PAGE}`, NONCE, dark);
  assert.ok(out.startsWith(`<!doctype html><meta http-equiv="Content-Security-Policy" content="${META_CSP}">`), out.slice(0, 200));
  const at = (needle: string) => out.indexOf(needle);
  assert.ok(at("<meta http-equiv") < at('<style id="vnoc-vars">'));
  assert.ok(at('<style id="vnoc-vars">') < at(`<script nonce="${NONCE}">(function (kind)`));
  assert.ok(at(`<script nonce="${NONCE}">(function (kind)`) < at("<title>"));
  assert.ok(out.endsWith(PAGE.replace("<script>", `<script nonce="${NONCE}">`)));
  assert.equal(firstTag(out), "meta");
});

test("the frontmatter is cut, with LF and with CRLF, and nothing else is", () => {
  for (const front of [FRONT, FRONT.replace(/\n/g, "\r\n"), ""]) {
    const out = pageForFrame(`${front}${PAGE}`, NONCE, dark);
    assert.doesNotMatch(out, /node: 0Q8V|hint: a\.py|author: claude/);
    assert.ok(out.includes("<h1>T</h1>"));
  }
  // a `---` that opens no block stays; a doc with no frontmatter is the page
  assert.ok(pageForFrame("---\nnot closed\n<p>x</p>", NONCE, dark).includes("not closed"));
});

test("every <script of the page gets the nonce first, whatever its case and what follows it", () => {
  const page = "<script>a</script><SCRIPT>b</SCRIPT><script\n>c</script><Script\tdefer>d</script><script/>e<script src=\"x.js\"></script><script nonce=\"mine\">f</script>";
  const out = pageForFrame(page, NONCE, dark);
  const tags = pageOf(out).match(/<script[^>]*>/gi) ?? [];
  assert.equal(tags.length, 7);
  for (const tag of tags) assert.ok(tag.toLowerCase().startsWith(`<script nonce="${NONCE}"`.toLowerCase()), tag);
  // the nonce the page wrote comes after ours, so the parser ignores it
  assert.ok(out.includes(`<script nonce="${NONCE}" nonce="mine">f`));
  // a word that only starts like it is not a script
  assert.equal(pageForFrame("<scripture>x</scripture>", NONCE, dark).includes("<scripture>"), true);
});

test("a <head> in a comment and a script before <head> cannot get in front of the policy", () => {
  for (const hostile of [
    "<!-- <head> --><p>x</p>",
    `<script src="https://x.test/a.js"></script><head><title>T</title></head>`,
    "<!--",
    "<script>",
    "</style><meta http-equiv=\"Content-Security-Policy\" content=\"default-src *\">",
    "<html data-vnoc-theme=\"light\"><head></head>",
  ]) {
    const out = pageForFrame(hostile, NONCE, dark);
    assert.equal(firstTag(out), "meta", hostile);
    assert.ok(out.startsWith('<!doctype html><meta http-equiv="Content-Security-Policy"'), hostile);
    // the page's own text comes after the whole preamble, and is the whole of what follows it
    assert.equal(pageOf(out), hostile.replace(/<script(?=[\s/>])/gi, `<script nonce="${NONCE}"`), hostile);
  }
  // the first <meta> CSP is ours, so a page's own comes second
  const out = pageForFrame("<meta http-equiv=\"Content-Security-Policy\" content=\"default-src *\">", NONCE, dark);
  assert.ok(out.indexOf(META_CSP) < out.indexOf("default-src *"));
});

test("a nonce with characters that could end the attribute is refused", () => {
  for (const bad of ["", 'a"b', "a b", "a>b", "a'b", "<x>", "a\nb", "a;b"]) assert.throws(() => pageForFrame(PAGE, bad, dark), /nonce/, JSON.stringify(bad));
  assert.doesNotThrow(() => pageForFrame(PAGE, "abcDEF012345-_+/=", dark));
});

test("the editor's values are cut of what could end the rule or the style block", () => {
  const css = variablesCss({ kind: "dark", vars: { "--vnoc-bg": "red;}</style><script>alert(1)</script>{" } });
  assert.doesNotMatch(css, /[<>]/);
  assert.ok(css.includes("--vnoc-bg:red/stylescriptalert(1)/script;"), css);
  // the six colours and the three fonts are always there, a missing or blank colour has the fallback of the kind, and the kind is in `color-scheme`
  for (const name of VARS) assert.ok(css.includes(`${name}:`), name);
  assert.equal(VARS.length, 6);
  for (const [name, value] of Object.entries(FONT_VARS)) assert.ok(css.includes(`${name}:${value};`), name);
  assert.deepEqual(Object.keys(FONT_VARS), ["--vnoc-font", "--vnoc-mono", "--vnoc-pixel"]);
  assert.ok(css.endsWith("color-scheme:dark;}"));
  assert.ok(variablesCss({ kind: "light", vars: { "--vnoc-fg": "  " } }).includes("--vnoc-fg:#3b3b3b;"));
  assert.ok(variablesCss({ kind: "light", vars: {} }).endsWith("color-scheme:light;}"));
  // and in the document, the variables are in the one style the runtime swaps
  const out = pageForFrame(PAGE, NONCE, { kind: "dark", vars: { "--vnoc-bg": "red;}</style><b>" } });
  assert.equal(out.split("</style>").length, 2);
});

test("the fonts are not the editor's: the same variables whatever the editor says, each with system fonts after it", () => {
  const css = variablesCss({ kind: "dark", vars: { "--vnoc-font": "Comic Sans MS", "--vnoc-mono": "Papyrus" } as FrameTheme["vars"] });
  assert.doesNotMatch(css, /Comic|Papyrus/);
  assert.ok(css.includes('--vnoc-font:"Geist", system-ui, -apple-system, "Segoe UI", sans-serif;'));
  assert.ok(css.includes('--vnoc-mono:"Geist Mono", ui-monospace, Menlo, Consolas, monospace;'));
  assert.ok(css.includes('--vnoc-pixel:"Geist Pixel", "Geist Mono", ui-monospace, monospace;'));
});

test("the preamble has the three @font-face rules with data:font/woff2 sources, after the meta CSP and before the variables", () => {
  const out = pageForFrame(`${FRONT}${PAGE}`, NONCE, dark, FONTS);
  const faces = out.match(/@font-face\{[^}]*\}/g) ?? [];
  assert.equal(faces.length, 3);
  for (const [family, weight] of [["Geist", "100 900"], ["Geist Mono", "100 900"], ["Geist Pixel", "400"]]) {
    const face = faces.find((f) => f.includes(`font-family:"${family}";`));
    assert.ok(face, family);
    assert.match(face, /src:url\("data:font\/woff2;base64,[A-Za-z0-9+/=]+"\) format\("woff2"\)/);
    assert.ok(face.includes(`font-weight:${weight};`), face);
  }
  // they are the real files: base64 of a woff2 starts with "wOF2"
  for (const url of Object.values(FONTS)) assert.ok(url.startsWith("data:font/woff2;base64,d09GMg"), url.slice(0, 40));
  const at = (needle: string) => out.indexOf(needle);
  assert.ok(out.startsWith(`<!doctype html><meta http-equiv="Content-Security-Policy" content="${META_CSP}"><style id="vnoc-fonts">@font-face`));
  assert.ok(at("<meta http-equiv") < at('<style id="vnoc-fonts">') && at('<style id="vnoc-fonts">') < at('<style id="vnoc-vars">'));
  assert.ok(at('<style id="vnoc-vars">') < at(`<script nonce="${NONCE}">(function (kind)`));
  // the policy is still the first tag, and the page is still the whole of what follows the preamble
  assert.equal(firstTag(out), "meta");
  assert.ok(out.endsWith(PAGE.replace("<script>", `<script nonce="${NONCE}">`)));
  // the variables are in their own style (the one the runtime swaps), the fonts in theirs
  assert.equal(out.split("</style>").length, 3);
  assert.ok(!out.slice(at('<style id="vnoc-vars">')).includes("@font-face"));
});

test("a font URL that is not a base64 woff2 data: URL is refused", () => {
  for (const bad of ['https://x.test/a.woff2', 'data:font/woff2;base64,AAAA")}</style><script>x</script>', "data:image/png;base64,AAAA", "data:font/woff2;base64,", ""]) {
    assert.throws(() => fontFaceCss({ ...FONTS, pixel: bad }), /pixel font/, bad);
  }
  assert.doesNotThrow(() => fontFaceCss(FONTS));
});

test("the theme message carries the kind and the css, for light and for dark", () => {
  const light: FrameTheme = { kind: "light", vars: { "--vnoc-bg": "#fff" } };
  assert.deepEqual(themeMessage(light), { type: "vnoc-theme", kind: "light", css: variablesCss(light) });
  assert.deepEqual(themeMessage(dark), { type: "vnoc-theme", kind: "dark", css: variablesCss(dark) });
  assert.match(themeMessage(light).css, /^:root\{.*--vnoc-bg:#fff;.*color-scheme:light;\}$/);
  assert.match(themeMessage(dark).css, /color-scheme:dark;\}$/);
  // the runtime starts the page in the theme's kind
  assert.ok(pageForFrame(PAGE, NONCE, light).endsWith(PAGE.replace("<script>", `<script nonce="${NONCE}">`)));
  assert.ok(pageForFrame(PAGE, NONCE, light).includes(')("light")</script>'));
  assert.ok(pageForFrame(PAGE, NONCE, dark).includes(')("dark")</script>'));
});

test("a page of 256 KB is made in under 50 ms", () => {
  let page = "<!doctype html><html><head><title>Big</title></head><body>";
  for (let i = 0; page.length < 256 * 1024; i++) page += `<div class="row"><p>item ${i}</p><script>var x${i}=1;</script></div>\n`;
  page += "</body></html>";
  pageForFrame(FRONT + page, NONCE, dark); // warm
  const started = performance.now();
  const out = pageForFrame(FRONT + page, NONCE, dark);
  const took = performance.now() - started;
  assert.ok(took < 50, `${took.toFixed(1)} ms`);
  assert.ok(out.length > 256 * 1024);
  // and a hostile page of many unclosed tags does not go quadratic
  const nasty = "<script ".repeat(30_000) + "---\n".repeat(30_000);
  const t2 = performance.now();
  pageForFrame(nasty, NONCE, dark);
  assert.ok(performance.now() - t2 < 500);
});
