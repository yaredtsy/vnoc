// An HTML doc in the doc panel (docs/36-html-docs.md §4): the page runs in `<iframe sandbox="allow-scripts">`, in a box of its own. A doc arrives by `git pull` from other people, so its page is
// untrusted code. What the box is, what the page gets, and what it can say to us is written in `pageForFrame.ts`; this file is the frame itself: what the panel reads from the editor for the page,
// what it takes from the page (only from its own frame), and what it does when the page misbehaves.

import { useEffect, useMemo, useRef, useState } from "react";

import { Button } from "@/components/ui/button.tsx";
import { post, request } from "../host.ts";
import { FRAME_FONTS } from "./frameFonts.ts";
import { afterLoad, mayLink, mayPutBack } from "./frameRules.ts";
import { type FrameTheme, type ThemeKind, themeMessage, pageForFrame } from "./pageForFrame.ts";

/** The V-NOC page's own nonce: the one on its script tag (a srcdoc frame takes the page's policy, and its scripts need it). `null` when there is none to read. */
export function readNonce(): string | null {
  const nonce = (document.querySelector("script[nonce]") as HTMLScriptElement | null)?.nonce;
  return nonce ? nonce : null;
}

/** The editor's colours as the page's variables: from the webview's own `--vscode-*` values, and the kind from the class VS Code puts on `<body>`. The fonts are not the editor's: they are V-NOC's own (`pageForFrame.ts`). */
export function readTheme(): FrameTheme {
  const style = getComputedStyle(document.documentElement);
  const get = (name: string) => style.getPropertyValue(name).trim();
  const classes = document.body.classList;
  const kind: ThemeKind = classes.contains("vscode-light") || classes.contains("vscode-high-contrast-light") ? "light" : "dark";
  return {
    kind,
    vars: {
      "--vnoc-bg": get("--vscode-editor-background"),
      "--vnoc-fg": get("--vscode-editor-foreground"),
      "--vnoc-muted": get("--vscode-descriptionForeground"),
      "--vnoc-border": get("--vscode-panel-border") || get("--vscode-widget-border"),
      "--vnoc-accent": get("--vscode-textLink-foreground"),
      "--vnoc-warn": get("--vscode-editorWarning-foreground"),
    },
  };
}

function Notice({ text, path }: { text: string; path: string }) {
  return (
    <div className="mt-10 flex flex-col items-center gap-3 px-4 text-center text-muted-foreground">
      <p>{text}</p>
      <Button variant="outline" size="sm" onClick={() => void request("openDoc", { path }).catch(() => {})}>
        Open in Editor
      </Button>
    </div>
  );
}

interface HtmlDocProps {
  /** the doc's absolute path: where its links are relative to, and the key of what the panel tells the host */
  path: string;
  /** the file's text, frontmatter and all; null while it is read */
  text: string | null;
  title?: string;
}

export function HtmlDoc({ path, text, title }: HtmlDocProps) {
  const nonce = useMemo(readNonce, []);
  const frame = useRef<HTMLIFrameElement>(null);
  // a new text (a push of the host, a save) is a new document for the frame: the page loads again
  const srcDoc = useMemo(() => (text === null || nonce === null ? null : pageForFrame(text, nonce, readTheme(), FRAME_FONTS)), [text, nonce]);
  const [navigating, setNavigating] = useState(false);
  // how many loads of the frame the panel has asked for and not yet seen (`frameRules.ts`)
  const expected = useRef(0);
  const putBack = useRef<number[]>([]);
  const lastLink = useRef(0);
  const lastTheme = useRef("");

  // each time the panel fills the frame with a new document, one load is its own; whatever the last document did is forgotten
  useEffect(() => {
    expected.current = srcDoc !== null ? 1 : 0;
    setNavigating(false);
    putBack.current = [];
  }, [srcDoc]);

  // what the page says, and only the page's own frame counts
  useEffect(() => {
    const onMessage = (e: MessageEvent) => {
      const f = frame.current;
      if (!f || e.source !== f.contentWindow) return;
      const m = e.data as { __vnoc?: number; type?: string; href?: unknown } | null;
      if (!m || m.__vnoc !== 1) return;
      if (m.type === "ready") post({ type: "htmlDocState", key: path, state: "ready" });
      else if (m.type === "link" && typeof m.href === "string" && m.href !== "") {
        // a page can send a made-up link: it is taken while the reader is in the page (the frame has the focus), and not faster than a click
        const now = Date.now();
        if (document.activeElement !== f || !mayLink(lastLink.current, now)) return;
        lastLink.current = now;
        void request("openLink", { href: m.href, from: path }).catch(() => {});
      }
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, [path]);

  // the editor's theme changes: the page restyles without a reload (its state is kept)
  useEffect(() => {
    lastTheme.current = JSON.stringify(readTheme());
    const send = () => {
      const f = frame.current;
      const theme = readTheme();
      const key = JSON.stringify(theme);
      if (!f?.contentWindow || key === lastTheme.current) return;
      lastTheme.current = key;
      f.contentWindow.postMessage(themeMessage(theme), "*");
    };
    const watch = new MutationObserver(send);
    watch.observe(document.body, { attributes: true, attributeFilter: ["class"] });
    // VS Code sets the colours as the style of `<html>`, with the class of `<body>` changing in the same step
    watch.observe(document.documentElement, { attributes: true, attributeFilter: ["style", "class"] });
    return () => watch.disconnect();
  }, []);

  // a load nobody asked for: the page navigated its own frame away. The page is put back, a few times; then the panel stops
  const onLoad = () => {
    const loaded = afterLoad(expected.current);
    expected.current = loaded.expected;
    if (loaded.own) return;
    const f = frame.current;
    const now = Date.now();
    if (!f || srcDoc === null) return;
    if (!mayPutBack(putBack.current, now)) return setNavigating(true);
    putBack.current = [...putBack.current.filter((t) => now - t < 1000), now];
    expected.current = 1;
    f.srcdoc = srcDoc;
  };

  if (nonce === null) return <Notice path={path} text="This page cannot be shown here." />;
  if (navigating) return <Notice path={path} text="This page keeps navigating away." />;
  if (srcDoc === null) return null;
  return <iframe ref={frame} title={title ? `Page: ${title}` : "Page"} sandbox="allow-scripts" srcDoc={srcDoc} onLoad={onLoad} className="block size-full border-0" />;
}
