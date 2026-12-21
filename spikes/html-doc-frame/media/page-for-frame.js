// pageForFrame(text, nonce, theme): the text of an HTML doc in, the text for the frame's `srcdoc` out. Pure: no DOM, no I/O.
// One file for two readers: the panel loads it as a classic <script> (it sets `self.vnocFrame`), the tests `require` it.
(function (root, factory) {
  const api = factory();
  if (typeof module === "object" && module.exports) module.exports = api;
  else root.vnocFrame = api;
})(typeof self !== "undefined" ? self : this, function () {
  /** The variables the viewer sets on `:root` (docs/36 §4). */
  const VARS = ["--vnoc-bg", "--vnoc-fg", "--vnoc-muted", "--vnoc-border", "--vnoc-accent", "--vnoc-font", "--vnoc-mono"];

  /** What a page sees when the panel gives no value (a browser-less test). */
  const FALLBACK = {
    dark: { "--vnoc-bg": "#1f1f1f", "--vnoc-fg": "#cccccc", "--vnoc-muted": "#9d9d9d", "--vnoc-border": "#2b2b2b", "--vnoc-accent": "#4daafc", "--vnoc-font": "system-ui, sans-serif", "--vnoc-mono": "monospace" },
    light: { "--vnoc-bg": "#ffffff", "--vnoc-fg": "#3b3b3b", "--vnoc-muted": "#717171", "--vnoc-border": "#e5e5e5", "--vnoc-accent": "#005fb8", "--vnoc-font": "system-ui, sans-serif", "--vnoc-mono": "monospace" },
  };

  /** The page's own CSP, for the variant that puts one in front (the panel's CSP is inherited by a srcdoc frame; both apply). */
  const META_CSP = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; font-src data:";

  /** The doc without its `---` frontmatter: the same cut as `withoutFrontmatter` in webview/src/docs/markdown.ts. */
  function withoutFrontmatter(text) {
    const match = /^---\r?\n[\s\S]*?\r?\n---\r?\n/.exec(text);
    return match ? text.slice(match[0].length) : text;
  }

  /** `theme` = { kind: "dark" | "light", vars: { "--vnoc-bg": "...", ... } }; a value that could end the style block is cut. */
  function variablesCss(theme) {
    const kind = theme && theme.kind === "light" ? "light" : "dark";
    const vars = Object.assign({}, FALLBACK[kind], (theme && theme.vars) || {});
    const body = VARS.map((name) => `${name}:${String(vars[name]).replace(/[<>{};]/g, "")};`).join("");
    return `:root{${body}color-scheme:${kind};}`;
  }

  /**
   * The small script that goes in front of the page's own. It runs in the frame, so it is written as a function and sent as its source.
   * It tells the parent: `first` (it ran), `load` (the page loaded), `link` (a click on a link; the click does not navigate), `theme-applied`.
   * It takes `vnoc-theme` from the parent, and only from the parent.
   */
  function runtime() {
    var send = function (m) {
      m.__vnoc = 1;
      parent.postMessage(m, "*");
    };
    var base = function (type) {
      return { type: type, at: performance.now(), timeOrigin: performance.timeOrigin };
    };
    send(base("first"));
    window.addEventListener("load", function () {
      var m = base("load");
      m.theme = document.documentElement.getAttribute("data-vnoc-theme");
      m.bg = getComputedStyle(document.documentElement).getPropertyValue("--vnoc-bg");
      m.scrollHeight = document.documentElement.scrollHeight;
      send(m);
      requestAnimationFrame(function () {
        requestAnimationFrame(function () {
          send(base("painted"));
        });
      });
    });
    document.addEventListener(
      "click",
      function (e) {
        var a = e.target && e.target.closest ? e.target.closest("a[href]") : null;
        if (!a) return;
        var href = a.getAttribute("href");
        if (href.charAt(0) === "#") return; // a jump inside the page stays in the page
        e.preventDefault();
        var m = base("link");
        m.href = href;
        m.trusted = e.isTrusted;
        send(m);
      },
      true
    );
    window.addEventListener("message", function (e) {
      if (e.source !== parent) return;
      var d = e.data;
      if (!d || d.type !== "vnoc-theme") return;
      document.documentElement.setAttribute("data-vnoc-theme", d.kind === "light" ? "light" : "dark");
      var style = document.getElementById("vnoc-vars");
      if (style) style.textContent = d.css;
      var m = base("theme-applied");
      m.kind = document.documentElement.getAttribute("data-vnoc-theme");
      m.bg = getComputedStyle(document.documentElement).getPropertyValue("--vnoc-bg");
      m.bodyBg = getComputedStyle(document.body || document.documentElement).backgroundColor;
      send(m);
    });
  }

  /** The same CSS the panel sends when the theme changes, so a page restyles without a reload. */
  function themeMessage(theme) {
    return { type: "vnoc-theme", kind: theme && theme.kind === "light" ? "light" : "dark", css: variablesCss(theme) };
  }

  function pageForFrame(text, nonce, theme, options) {
    const opts = options || {};
    if (!/^[A-Za-z0-9+/=_-]+$/.test(String(nonce))) throw new Error("pageForFrame: the nonce has characters that do not belong in an attribute");
    const kind = theme && theme.kind === "light" ? "light" : "dark";
    let page = withoutFrontmatter(text);

    // the page's scripts get the nonce (ours goes first in the tag, so a nonce the page wrote does not win)
    page = page.replace(/<script(?=[\s/>])/gi, `<script nonce="${nonce}"`);

    // data-vnoc-theme on <html>: the page's own one is dropped
    const htmlTag = /<html(?=[\s/>])([^>]*)>/i;
    if (htmlTag.test(page)) {
      page = page.replace(htmlTag, (_all, attrs) => `<html${attrs.replace(/\sdata-vnoc-theme\s*=\s*("[^"]*"|'[^']*'|[^\s>]+)/gi, "")} data-vnoc-theme="${kind}">`);
    } else {
      const doctype = /^\s*<!doctype[^>]*>/i.exec(page);
      const at = doctype ? doctype[0].length : 0;
      page = `${page.slice(0, at)}<html data-vnoc-theme="${kind}">${page.slice(at)}`;
    }

    // in front of everything of the page: (a CSP), the variables, our script
    const preamble =
      (opts.metaCsp ? `<meta http-equiv="Content-Security-Policy" content="${META_CSP}">` : "") +
      `<style id="vnoc-vars">${variablesCss(theme)}</style>` +
      `<script nonce="${nonce}">(${runtime.toString()})()</script>`;
    const head = /<head(?=[\s/>])[^>]*>/i.exec(page);
    if (head) return page.slice(0, head.index + head[0].length) + preamble + page.slice(head.index + head[0].length);
    const html = /<html(?=[\s/>])[^>]*>/i.exec(page);
    return page.slice(0, html.index + html[0].length) + preamble + page.slice(html.index + html[0].length);
  }

  return { pageForFrame, withoutFrontmatter, themeMessage, variablesCss, VARS, META_CSP };
});
