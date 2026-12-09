# Spike H0: an HTML doc in a sandboxed frame inside the webview

Step H0 of [`docs/36-html-docs.md`](../../docs/36-html-docs.md) (§4, "How the frame is filled"). Nothing in the product changes. The question:
can an untrusted, self-contained HTML page (its own `<style>` and `<script>`, inline SVG, `data:` images) run in
`<iframe sandbox="allow-scripts">` inside a webview made like V-NOC's (`extension/src/surfaces.ts`), under that webview's CSP, while everything
outside the file stays blocked?

## Run it

```
(cd tools/media && npm ci)          # once: the packages are tools/media's
node spikes/html-doc-frame/run.mjs  # about a minute; VS Code 1.146 from the main checkout's extension/.vscode-test (read only)
node spikes/html-doc-frame/summarize.mjs A        # prints the checks, violations, canary hits and driver lines of a candidate
node --test spikes/html-doc-frame/test/           # the pageForFrame unit tests
```

Everything it makes is in `out/` (git-ignored), and `run.mjs` empties it first: `results-<candidate>-<theme>.jsonl` (the evidence),
`canary.jsonl`, `requests.jsonl`, `console.jsonl`, `screenshots/`. The profile is in `out/p/` (short on purpose: VS Code's IPC socket path
must stay under about 103 characters; `out/profile/user-data` made VS Code exit at start).

## What is here

| File | What |
|---|---|
| `extension.js`, `package.json` | a plain-JS development extension. Its panel is made as `surfaces.ts` makes one: the same options (`enableScripts`, `retainContextWhenHidden`, `localResourceRoots`), the same CSP string, a nonce'd `type="module"` script and a stylesheet from `media/` through `asWebviewUri`. Placement differs only: `ViewColumn.One`. It takes commands from `out/control.jsonl` and writes every message the panel passes on to `out/results-*.jsonl` |
| `media/page-for-frame.js` | the pure `pageForFrame(text, nonce, theme, options)`: cuts the frontmatter, nonce on every `<script`, `data-vnoc-theme` on `<html>`, a `<style>` with the `--vnoc-*` variables, then our small script (messages `first`, `load`, `painted`, `link`, `theme-applied`; takes `vnoc-theme` from the parent only). One file for the panel (classic script) and the tests (`require`) |
| `media/panel.js` | the panel's page: builds the frame, `event.source === iframe.contentWindow` on every message from it, reads the editor's colours from `--vscode-*` with `getComputedStyle`, sends new variables on a theme change (MutationObserver), passes everything to the host |
| `pages/good.html`, `probe.html`, `big.html` | the test pages (`big.html` is made by `make-big.mjs`: `good.html` padded to 256 KB with table rows in a closed `<details>`) |
| `run.mjs`, `summarize.mjs` | the driver and the reader of `out/` |
| `test/page-for-frame.test.js` | 9 tests, all pass |

`run.mjs` also starts a **canary**: an HTTP server on 127.0.0.1 that logs every request that reaches it. A request in `canary.jsonl` left the
frame; the probe sends the same requests to `example.com` and to the canary, so a blocked one can be told from one that merely failed.

## What was tried

- **A** (candidate A of the plan): `srcdoc` built by `pageForFrame`, the panel's own CSP, nothing else. `pageForFrame` puts the nonce on **every**
  `<script` of the page, as asked.
- **A-meta** (added by me, not asked for, because A showed a hole; see the findings): A plus a `<meta http-equiv="Content-Security-Policy"
  content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; font-src data:">` put first in the page's
  `<head>` by `pageForFrame` (option `metaCsp`). The panel's CSP and the page's meta CSP both apply.
- **A2** (blob/data frame) and **B** (own webview panel): **not tested.** A passes the plan's own failure test (its first two rows and the
  frame → panel message). `extension.js` has a `frame-src blob: data:` branch for A2 that nothing uses.

## The checks, candidate A

Evidence names: `results-A-dark.jsonl` etc. are in `out/`; a "check" is the `data.check` of a `frame-msg` line from the probe; "driver" lines
are what `run.mjs` saw itself (`"from":"driver"`). `node summarize.mjs A` prints all of them.

| Check | Expected | Seen | Evidence |
|---|---|---|---|
| a `<script nonce>` of the page runs | runs | **runs** | `script-runs` ran; good.html's buttons work |
| inline `<style>` applies; inline SVG draws; `data:` `<img>` shows | yes | **yes** to all three: colour `rgb(12, 34, 56)`; SVG fill `rgb(1, 200, 3)`, width 40; PNG `naturalWidth` 96 | `inline-style`, `inline-svg`, `data-img`; `screenshots/A-probe.png`, `A-good-dark.png` |
| `addEventListener` click handler | yes | **yes**; also in the page: two clicks on the button show "sent 2 requests"; the stepper goes 1 → 3 → 2 → 3 and the diagram's highlighted box follows | `addEventListener-click`; driver `button-click`, `stepper` |
| inline handler `onclick="…"` | does not run | **does not run**, neither the attribute in the HTML nor one set with `setAttribute` | `inline-handler` both false; 2× `script-src-attr` |
| `fetch("https://example.com")`, `new WebSocket("wss://…")` | refused | **refused**: `TypeError: Failed to fetch`; WebSocket `error` event. The same to the canary: no hit | `fetch-https`, `fetch-canary`, `websocket-wss`, `websocket-canary`; `connect-src` violations; `canary.jsonl` |
| `<img src="https://…">` | refused | **refused** (static and dynamic, https and canary) | `static-img-*`, `image-https`, `image-canary`; `img-src` violations; `requests.jsonl` says `requestfailed … csp` |
| `<link rel=stylesheet href="https://…">` | refused | **refused** (static and dynamic) | `css-link-*`; `style-src-elem` violations. (`link.sheet` is non-null even so: not a sign of loading, see `static-link-https`) |
| `<script src="https://…">` | refused | **plain tag or a `createElement` script without the nonce: refused. A script tag that has the nonce, which is what `pageForFrame` makes of every `<script>` of the page, LOADS AND RUNS**, from the canary (`GET /script-static.js`, `dest=script`). So does a script the page creates itself with the nonce it reads from its own tag (`script.nonce` is readable: 22 characters; `GET /script-dyn-nonce.js`). For `https://example.com/probe-static.js` no violation was reported, the same as for the canary one | `static-script-canary` ran, `script-canary-dynamic-no-nonce` refused, `script-canary-dynamic-leaked-nonce` load; `canary.jsonl` 2 hits; `script-runs.nonceProperty` |
| `@font-face` with a `data:` font | record | **blocked** (`font-src` has no `data:`): the font ends in status `error`, `load()` rejects with `NetworkError`; the test font is a 648-byte TrueType made for this | `font-face-data`; `font-src` violation (`data`) |
| `parent.document`, `top.document` | throws | **throws** `SecurityError` (also `parent.location.href`) | `parent.document`, `top.document`, `parent.location.href (read)` |
| `top.location = …`, `window.open(…)`, a form submit | blocked | `top.location = …`: **throws** `SecurityError` (so does `parent.location = …`). `window.open`: **returns `null`**. `form.submit()`: **no throw, no request** (no canary hit), the page is still there after a second | `top.location = ...`, `parent.location = ...`, `window.open`, `form-submit`, `alive-after-form`; console: "Blocked form submission … 'allow-forms' permission is not set" |
| `localStorage`, `sessionStorage`, `document.cookie` | record | **all throw** `SecurityError` ("The document is sandboxed and lacks the 'allow-same-origin' flag"): `localStorage` read, `sessionStorage` write, cookie read and write; `indexedDB.open` throws too | `localStorage`, `sessionStorage`, `document.cookie (read)`, `document.cookie (write)`, `indexedDB` |
| `typeof acquireVsCodeApi` | `"undefined"` | **`"undefined"`** (in the panel: `"function"`) | `acquireVsCodeApi`; `ready` line of the panel |
| frame → panel `postMessage`, and the panel's source check | arrives, check holds | **arrives** (origin `"null"`). The check: the panel's own self test posts a frame-like message from the panel's window, and it is classified "not from the frame, rejected"; no `unexpected-message` line in any file. **A page can forge any message of ours**, e.g. `{__vnoc:1,type:"link",href:"https://forged.example/phish",trusted:false}`: the host received it as a `link` | `frame->panel`; `source-check` (`fromWindow:true, accepted:false`); `forged-link` and the `link` line with `forged.example` |
| panel → frame `postMessage` (theme) | arrives, page restyles | **arrives** (origin `vscode-webview://…`) and restyles | `panel->frame`; `theme-applied` |
| a link click → host gets the href | yes, frame does not navigate | **yes**: `https://example.com/retry-policy` and `src/session.rs` (`trusted: true` for a real click), frame URL before and after `about:srcdoc`, stepper state kept | host `link` lines; driver `link clicks: frame did not navigate` |
| theme dark → light with the page open | restyles, no reload | **yes**: `theme-sent` then `theme-applied` 1 ms later, body `rgb(31,31,31)` → `rgb(255,255,255)`; `performance.timeOrigin` of the frame unchanged; stepper and button text kept. Then back to dark the same way | `results-A-light.jsonl` `theme-applied`; driver `page colours (light), same page instance`; `screenshots/A-good-light.png` |
| `big.html` (256 KB) shown | record ms | srcdoc set → our script's first message **10–13 ms**, → `load` **13–14 ms**, → two animation frames after load **35–40 ms** (3 runs, warm). `good.html` (7 KB): 4–10 / 5–16 / 17–41 ms. The first open after VS Code starts is slower: 108 / 121 / 124 ms (good.html). Layout and paint of a long page are not separated further | driver `timing` lines (`good`, `big`); `timing-painted` lines |

### What the table did not foresee

| Check | Seen | Evidence |
|---|---|---|
| **`img-src`, `style-src`, `font-src` allow `https://*.vscode-cdn.net`** (`webview.cspSource` here is `'self' https://*.vscode-cdn.net`) | an `<img src="https://spike-h0-probe.vscode-cdn.net/probe.png">`, a host name nobody made, produced **no CSP violation**, and the window's network log shows the request, then `net::ERR_BLOCKED_BY_ORB` about 2 s later. ORB acts on a response, so one came back: a request to any sub-domain of that domain leaves. Only `img` was tried; `style-src` and `font-src` have the same source and were not tried | `image-vscode-cdn` (no violation line for it); `requests.jsonl` (`spike-h0-probe`) |
| `eval`, `new Function` | **throw** `EvalError` (no `unsafe-eval`): a page library that builds code from strings will not work | `eval`, `new-Function`; `script-src` violations |
| `navigator.sendBeacon(canary)` | **returns `true`** although the CSP blocked it (a `connect-src` violation, no canary hit): the return value means nothing | `sendBeacon-canary` |
| `<link rel=prefetch>`, `<iframe src>` to the canary | blocked (`default-src`, `frame-src`), no canary hit | `link-prefetch-canary`, `iframe-canary`; violations |
| the frame navigating itself (`location.href = canary`) | the CSP blocks it (`Framing … violates … default-src 'none'`), but the frame is then a blank error page (`chrome-error://chromewebdata/`) and sends nothing more. The panel is fine. A page can blank its own view | `frame-location`, no `alive-after-frame-location`; driver `frames of the window after …`; `screenshots/A-probe-after-nav.png` |
| the page reads the V-NOC page's nonce | yes, `document.currentScript.nonce` (22 characters) | `script-runs.nonceProperty` |
| a `#fragment` link | left alone by our script (stays in the page); not tested further | `media/page-for-frame.js` |

## Candidate A-meta (same probe, same run)

Everything above came out the same (scripts, style, SVG, images, `addEventListener`, links, theme, `acquireVsCodeApi`, storage, walls), and:

| Check | A | A-meta |
|---|---|---|
| `<script nonce src>` of the page (canary) | runs, hit in `canary.jsonl` | **blocked** (`script-src-elem` violation), `ran: "no"` |
| script created by the page with the leaked nonce | loads and runs | **blocked**, `result: error` |
| `<img>` to `https://spike-h0-probe.vscode-cdn.net/…` | no violation, request leaves | **blocked**, `requestfailed … csp`, an `img-src` violation |
| canary hits | 2 | **0** (the whole run, all pages) |
| inline handler, eval, data font | blocked | blocked (the panel's policy still applies) |
| `big.html` first / load / painted | 11.8–12.6 / 13.3–14.3 / 34.5–40.3 ms | 9.9–12.8 / 11–14.2 / 25.4–31.2 ms |

The cost: every violation is reported twice (two policies), so `out/results-A-meta-*` lists doubles. Evidence: `node summarize.mjs A-meta`,
`canary.jsonl` (no `A-meta/…` line), `screenshots/A-meta-*.png`.

## Every CSP violation the frame reported (probe.html, A, 21 events)

```
style-src-elem   https://example.com/probe-static.css        connect-src      wss://example.com/probe-ws
img-src          https://example.com/probe-static.png        connect-src      ws://127.0.0.1:<port>/ws
img-src          http://127.0.0.1:<port>/static-img.png      connect-src      http://127.0.0.1:<port>/beacon
font-src         data                                        img-src          https://example.com/probe-dyn.png
script-src-attr  inline            (the onclick attribute)   img-src          http://127.0.0.1:<port>/dyn-img.png
script-src-attr  inline            (setAttribute onclick)    script-src-elem  https://example.com/probe-dyn.js
script-src       eval              (eval)                    script-src-elem  http://127.0.0.1:<port>/script-dyn-plain.js
script-src       eval              (new Function)            style-src-elem   https://example.com/probe-dyn.css
connect-src      https://example.com/probe-fetch             style-src-elem   http://127.0.0.1:<port>/dyn.css
connect-src      http://127.0.0.1:<port>/fetch               default-src      http://127.0.0.1:<port>/prefetch
                                                             frame-src        http://127.0.0.1:<port>
```

Not in the list, because the CSP allowed them: the nonce'd `<script src="https://example.com/probe-static.js">`, the nonce'd canary scripts,
the `vscode-cdn.net` image. The frame navigation (`location.href`) and the form submit are blocked outside the CSP-event path (a navigation
block in the console, the sandbox for the form) and report no event from the frame.

## Surprises, and what the VS Code log said

- The two holes above (the nonce, `*.vscode-cdn.net`). Both are in the CSP the plan says "already allows nothing from the network".
- VS Code logs, once per webview, "An iframe which has both allow-scripts and allow-same-origin for its sandbox attribute can escape its
  sandboxing". It comes from VS Code's own webview iframe (`vscode-file://…` as the source), not from ours, which has `sandbox="allow-scripts"` only
  (`frame-set` lines: `"sandbox":"allow-scripts"`). The console also holds the sandbox's own refusals (popup, form, top navigation: "Unsafe
  attempt to initiate navigation for frame with origin 'vscode-file://vscode-app' … 'allow-top-navigation' …"), and one line for each CSP block.
  `console.jsonl` repeats messages and its `label` is the label at the time it was written, so counts in it mean nothing.
- The probe's own `load` came 3.7 s after `first` in one run: it waits for its own 3-second timeouts. Ignore the probe's timing.
- The first `timing` after starting VS Code (108–124 ms) is cold; the others are warm.
- `pageForFrame` finds scripts by regex on the text (`<script` followed by space, `/` or `>`), so a `<script` inside a comment or a JS string
  also gets the attribute; harmless here, not tested in a browser.

## Not tested

A2 (blob/data frame) and B (own webview); VS Code other than 1.146.0; macOS only; the real doc panel (this panel stands in for it); a hidden or
background tab (`retainContextWhenHidden`); `style-src`/`font-src` to `*.vscode-cdn.net`; CSS `url(https://…)` in a style; `<meta http-equiv=refresh>`;
a page that stops our click handler (a capturing handler on `window` runs before ours) and so lets a link follow its own navigation: its
target here would be blocked by the CSP and the sandbox, but this was not tried; the host opening a link (nothing opens one here); the
clipboard and service workers; HTML larger than 256 KB; pages with a wrong or missing `<html>`/`<head>` in a browser (the unit tests cover the text only).
