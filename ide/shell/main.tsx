import "./shell.css";

import { useCallback, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";

import type { Answered, Frame, NoticeKind, State, Theme } from "../wire.ts";
import { Attention } from "./attention.tsx";
import { Messages, Modal, Question, useAsks } from "./dialogs.tsx";
import { Divider } from "./divider.tsx";
import { type Menus, groupsOf, isButtons } from "./entries.ts";
import { type Line, type LineState, connect } from "./frames.ts";
import { isSearchKey, onMac } from "./keys.ts";
import { Icon } from "./icon.tsx";
import { List } from "./list.tsx";
import { Log } from "./log.tsx";
import { Menu, type OpenMenu } from "./menu.tsx";
import { themes } from "./theme.ts";
import { NO_KEY_SENTENCE, Notice, STOPPED, Sentence } from "./notice.tsx";
import { DEFAULTS, type Widths, readWidths } from "./widths.ts";
import { UNTRUSTED, noticeText } from "./words.ts";

// The page around the pages (docs/38-standalone/04-the-shell.md): the sidebar, the canvas, and the docs page and the code editor when they are opened, each
// in a frame. At `/` the same bundle is the list of projects.

/** `/p/<id>/` */
const HOME = location.pathname;
/** that the docs page is open: a reload of the browser's tab is where it was */
const DOCS_KEY = `vnoc:${HOME}docs`;
/** that the code editor is open */
const CODE_KEY = `vnoc:${HOME}code`;
/** which of the two is in front */
const FRONT_KEY = `vnoc:${HOME}front`;
/** how wide the panes are, for this project */
const WIDTHS_KEY = `vnoc:${HOME}widths`;
/** what a `when` reads of the page a right-click was in: VS Code's `webviewId` */
const VIEW: Record<Frame, string> = { sidebar: "vnoc.structure", canvas: "vnoc.canvas", docs: "vnoc.docs", code: "vnoc.code" };
const NOTHING: Required<Omit<State, "theme" | "openIn">> & Pick<State, "theme" | "openIn"> = { keys: {}, names: [], busy: false, attention: [], tour: null, trusted: true };
/** what the button at the foot says of the colours */
const THEMES: Record<Theme, string> = { system: "Same as the Computer", dark: "Dark", light: "Light" };
/** the colours of the HTML, and from then on those the server says */
const setTheme = themes();
/** the one button of each notice */
const BUTTON: Record<NoticeKind, string> = { untrusted: "Trust This Folder", coreStopped: "Try Again" };

function Shell() {
  const [state, setState] = useState<LineState>("connecting");
  /** the project's: the server says it when the key was right */
  const [name, setName] = useState("");
  /** how many times the line came up: the frames are made again each time. 0: there are none yet */
  const [generation, setGeneration] = useState(0);
  /** the query of the docs frame's address; `null`: the docs page is not open */
  const [docs, setDocs] = useState<string | null>(() => (sessionStorage.getItem(DOCS_KEY) === null ? null : ""));
  const docsOpen = useRef(docs !== null);
  const [code, setCode] = useState(() => sessionStorage.getItem(CODE_KEY) !== null);
  const codeOpen = useRef(code);
  /** which of the two was asked for last: with one of them open, that one is in front */
  const [asked, setAsked] = useState<"docs" | "code">(() => (sessionStorage.getItem(FRONT_KEY) === "code" ? "code" : "docs"));
  const front = code && (asked === "code" || docs === null) ? "code" : "docs";
  /** a page that takes the keyboard once it is drawn: a frame that is not there yet, or that is behind, cannot */
  const [wanted, setWanted] = useState<{ page: Frame } | null>(null);
  const line = useRef<Line | null>(null);
  /** how many drafts each page that is there holds */
  const [drafts, setDrafts] = useState<Partial<Record<Frame, number>>>({});
  const [folder, setFolder] = useState("");
  const [notices, setNotices] = useState<Partial<Record<NoticeKind, string>>>({});
  const forget = (kind: NoticeKind) => setNotices(({ [kind]: _, ...rest }) => rest);
  const send = useCallback((message: Answered) => line.current?.answer(message), []);
  /** what the server said of what the shell draws */
  const [ui, setUi] = useState(NOTHING);
  const [menus, setMenus] = useState<Menus | null>(null);
  const [menu, setMenu] = useState<OpenMenu | null>(null);
  const closeMenu = useCallback(() => setMenu(null), []);
  /** as of the last draw, for what is heard by a listener that was made once */
  const now = useRef({ ui, menus });
  now.current = { ui, menus };

  const [widths, setWidths] = useState(() => readWidths(localStorage.getItem(WIDTHS_KEY)));
  const [dragging, setDragging] = useState(false);
  const setWidth = (pane: keyof Widths) => (width: number | undefined) =>
    setWidths((held) => {
      const next = { ...held, [pane]: width ?? DEFAULTS[pane] };
      localStorage.setItem(WIDTHS_KEY, JSON.stringify(next));
      return next;
    });
  /** the shell asks whether the folder is to be trusted */
  const [trusting, setTrusting] = useState(false);
  const trust = () => {
    line.current?.trust();
    forget("untrusted");
    setTrusting(false);
  };
  /** the lines of the log, while it is shown */
  const [log, setLog] = useState<string | null>(null);
  const closeLog = useCallback(() => setLog(null), []);
  /** goes up each time a page asks for Needs Attention */
  const [askedAttention, setAskedAttention] = useState(0);

  /** the entries of one of the menus that hold now, each group a list of its own */
  const entries = (which: keyof Menus, context: Record<string, unknown>) => {
    const { ui, menus } = now.current;
    return menus ? groupsOf(menus[which], { ...context, ...ui.keys }, new Set(ui.names)) : [];
  };
  const openMenu = useCallback((which: keyof Menus, context: Record<string, unknown>, place: { x: number; y: number }, argument: unknown, from: HTMLElement | null) => {
    const all = entries(which, context);
    // of a view's menus, what is a button is not in the menu too
    const groups = which === "webview/context" ? all : all.filter((group) => !isButtons(group));
    if (groups.length > 0) setMenu({ ...place, groups, argument, from });
  }, []);
  const buttons = (which: keyof Menus, context: Record<string, unknown>) => entries(which, context).filter(isButtons).flat();
  const titleMenu = (view: string, from: HTMLElement) => {
    const box = from.getBoundingClientRect();
    openMenu("view/title", { view }, { x: box.left, y: box.bottom }, undefined, from);
  };

  const run = useCallback((command: string, argument?: unknown) => {
    // Search is the sidebar's box: the cursor goes into it, so its frame has the keyboard first
    if (command === "vnoc.search") line.current?.focus("sidebar");
    line.current?.command(command, argument);
  }, []);
  const asks = useAsks(send);

  /** a page takes the keyboard, but not from a question that is open */
  const focus = (page: Frame) => {
    if (!document.querySelector('[aria-modal="true"]')) line.current?.focus(page);
  };

  useEffect(() => {
    line.current ??= connect(`ws://${location.host}${HOME}socket`, {
      state: (next, gone) => {
        setState(next);
        // what was asked over the line that is gone is answered by nobody
        asks.clear();
        setMenu(null);
        setTrusting(false);
        setLog(null);
        if (gone !== undefined) setFolder(gone);
      },
      drafts: (page, count) => setDrafts((held) => (held[page] === count ? held : { ...held, [page]: count })),
      frames: () => ["sidebar", "canvas", ...(docsOpen.current ? (["docs"] as const) : []), ...(codeOpen.current ? (["code"] as const) : [])],
      project: (next) => {
        setState("open");
        // what still holds comes after this
        setNotices({});
        asks.clear();
        setMenu(null);
        setTrusting(false);
        setLog(null);
        setUi(NOTHING);
        setDrafts({});
        setName(next);
        document.title = `${next} · V-NOC`;
        setGeneration((n) => n + 1);
        // a docs page made again keeps its pin itself: what it was first opened with would take it back
        setDocs((query) => (query === null ? null : ""));
      },
      notice: (kind, text) => setNotices((held) => ({ ...held, [kind]: text })),
      ask: asks.receive,
      update: (changed) => {
        if (changed.theme !== undefined) {
          setTheme(changed.theme);
          line.current?.theme(changed.theme);
        }
        setUi((held) => ({ ...held, ...changed, keys: { ...held.keys, ...changed.keys } }));
      },
      bridge: (page, frame, message) => {
        if (document.querySelector('[aria-modal="true"]')) return;
        if (message.vnocBridge === "search") return run("vnoc.search");
        const at = frame.getBoundingClientRect();
        openMenu("webview/context", { ...message.context, webviewId: VIEW[page] }, { x: at.left + message.x, y: at.top + message.y }, message.context, frame);
      },
      show: (message) => {
        if (message.show === "url") {
          if (/^https?:\/\//i.test(message.url)) window.open(message.url, "_blank", "noopener,noreferrer");
        } else if (message.show === "copy") {
          // `?.`: a page that is not at 127.0.0.1 or https has no clipboard at all
          navigator.clipboard?.writeText(message.text).catch(() => asks.copyBy(message.text));
        } else if (message.show === "log") {
          setMenu(null);
          setLog(message.text);
        } else if (message.show === "attention") {
          setAskedAttention((n) => n + 1);
        } else if (message.show === "close") {
          if (message.page !== "docs") return;
          line.current?.close("docs");
          setDocs(null);
          setDrafts(({ docs: _, ...rest }) => rest);
        } else if (message.page === "code") {
          setCode(true);
          setAsked("code");
          if (!message.keepFocus) setWanted({ page: "code" });
        } else if (message.page === "docs") {
          const query = new URLSearchParams({ ...(message.node === undefined ? {} : { node: message.node }), ...(message.doc === undefined ? {} : { doc: message.doc }) });
          setDocs((held) => held ?? (query.size > 0 ? `?${query}` : ""));
          setAsked("docs");
          if (!message.keepFocus) setWanted({ page: "docs" });
        } else if (!message.keepFocus) focus(message.page);
      },
    });
  }, []);

  useEffect(() => {
    void fetch("/shell/menus.json")
      .then((answer) => answer.json())
      .then((read) => setMenus(read as Menus));
  }, []);

  useEffect(() => {
    const search = (e: KeyboardEvent) => {
      if (!isSearchKey(e, onMac()) || document.querySelector('[aria-modal="true"]')) return;
      e.preventDefault();
      run("vnoc.search");
    };
    window.addEventListener("keydown", search);
    return () => window.removeEventListener("keydown", search);
  }, [run]);

  useEffect(() => {
    docsOpen.current = docs !== null;
    if (docs === null) sessionStorage.removeItem(DOCS_KEY);
    else sessionStorage.setItem(DOCS_KEY, "open");
  }, [docs]);

  useEffect(() => {
    codeOpen.current = code;
    if (code) sessionStorage.setItem(CODE_KEY, "open");
    else sessionStorage.removeItem(CODE_KEY);
    sessionStorage.setItem(FRONT_KEY, asked);
  }, [code, asked]);

  useEffect(() => {
    if (code && front === "code") line.current?.codeFront();
  }, [code, front]);

  useEffect(() => {
    if (wanted) focus(wanted.page);
  }, [wanted]);

  /** a tab was clicked: the page comes to the front, and takes the keyboard */
  const choosePage = (page: "docs" | "code") => {
    if (page === "docs") setDocs((held) => held ?? "");
    setAsked(page);
    setWanted({ page });
  };
  /** *Open in …*: the one used last is the button, the others are in its list */
  const elsewhere = ui.openIn?.editors ?? [];
  const used = elsewhere.find((editor) => editor.id === ui.openIn?.last) ?? elsewhere[0];
  const openIn = (editor: string) => line.current?.openIn(editor);
  const otherEditors = (from: HTMLElement) => {
    const box = from.getBoundingClientRect();
    const group = elsewhere.filter((editor) => editor !== used).map((editor) => ({ command: editor.id, title: `Open in ${editor.name}` }));
    setMenu({ x: box.left, y: box.bottom, groups: [group], argument: undefined, from, choose: openIn });
  };
  const closeFront = () => {
    line.current?.close(front);
    if (front === "code") setCode(false);
    else {
      setDocs(null);
      setDrafts(({ docs: _, ...rest }) => rest);
    }
  };

  if (state === "taken") return <Notice text="This project is open in another tab." button="Use Here" run={() => line.current?.useHere()} />;
  if (state === "refused") return <Notice text={NO_KEY_SENTENCE} />;
  if (state === "gone") return <Notice text={`\`${folder}\` is not there any more.`} />;
  return (
    <>
      {generation > 0 && (
        <div className={dragging ? "window dragging" : "window"}>
          <main style={{ "--side-width": `${widths.side}px`, "--docs-width": `${widths.docs}px` } as React.CSSProperties}>
            <div className="side">
              {ui.busy && <div className="busy" role="progressbar" aria-label="Reading" />}
              <div className="head title">
                <a className="project" href="/" title="All projects">
                  {name}
                </a>
                {buttons("view/title", { view: "vnoc.structure" }).map((item) => (
                  <button key={item.command} className="icon" title={item.title} aria-label={item.title} data-command={item.command} onClick={() => run(item.command)}>
                    {item.icon === undefined ? item.title : <Icon name={item.icon} />}
                  </button>
                ))}
                <button className="icon" title="More Actions…" aria-label="More Actions" data-more="vnoc.structure" onClick={(e) => titleMenu("vnoc.structure", e.currentTarget)}>
                  <Icon name="ellipsis" />
                </button>
              </div>
              <PageFrame key={`sidebar ${generation}`} page="sidebar" title={`${name}: structure`} line={line} />
              {ui.attention.length > 0 && (
                <Attention
                  rows={ui.attention}
                  asked={askedAttention}
                  buttons={({ drawn }) => buttons("view/item/context", { view: "vnoc.attention", viewItem: drawn.context })}
                  run={run}
                  rowMenu={({ drawn, row }, place, from) => openMenu("view/item/context", { view: "vnoc.attention", viewItem: drawn.context }, place, row, from)}
                  titleMenu={(from) => titleMenu("vnoc.attention", from)}
                />
              )}
            </div>
            <Divider key="side" pane="side" label="Width of the sidebar" width={widths.side} set={setWidth("side")} dragging={setDragging} />
            <PageFrame key={`canvas ${generation}`} page="canvas" title={`${name}: canvas`} line={line} />
            {(docs !== null || code) && <Divider key="docs line" pane="docs" label="Width of the docs page" width={widths.docs} set={setWidth("docs")} dragging={setDragging} />}
            {/* the docs page and the code editor: one place, one width. Both stay loaded, and the one behind keeps where it was */}
            {(docs !== null || code) && (
              <div key="right" className="right">
                {code && (
                  <div className="head tabs">
                    <div role="tablist" aria-label="Docs and code">
                      <button role="tab" aria-selected={front === "docs"} onClick={() => choosePage("docs")}>
                        Docs
                      </button>
                      <button role="tab" aria-selected={front === "code"} onClick={() => choosePage("code")}>
                        Code
                      </button>
                    </div>
                    <span className="space" />
                    {front === "code" && used !== undefined && (
                      <>
                        <button className="icon open-in" title={`Open this line in ${used.name}`} onClick={() => openIn(used.id)}>
                          Open in {used.name}
                        </button>
                        {elsewhere.length > 1 && (
                          <button className="icon" title="Open in…" aria-label="Open in another editor" onClick={(e) => otherEditors(e.currentTarget)}>
                            <Icon name="chevron-down" />
                          </button>
                        )}
                      </>
                    )}
                    <button className="icon close" title={`Close ${front === "code" ? "the Code" : "the Docs"}`} aria-label={`Close ${front === "code" ? "the code editor" : "the docs"}`} onClick={closeFront}>
                      <Icon name="close" />
                    </button>
                  </div>
                )}
                <div className="stack">
                  {docs !== null && <PageFrame key={`docs ${generation}`} page="docs" title={`${name}: docs`} query={docs} behind={front !== "docs"} line={line} />}
                  {code && <PageFrame key={`code ${generation}`} page="code" title={`${name}: code`} behind={front !== "code"} line={line} />}
                </div>
              </div>
            )}
          </main>
          <footer>
            {ui.tour !== null && (
              <button className="tour" title="The tour: show it, stop writing it, or stop playing it" onClick={() => line.current?.tourStatus()}>
                {ui.tour}
              </button>
            )}
            <span className="space" />
            {!ui.trusted && (
              <button className="trust" onClick={() => setTrusting(true)}>
                <Icon name="workspace-untrusted" />
                Not trusted
              </button>
            )}
            <button className="theme" title={`Colours: ${THEMES[ui.theme ?? "system"]}`} aria-label={`Colours: ${THEMES[ui.theme ?? "system"]}`} onClick={() => line.current?.chooseTheme()}>
              <Icon name="color-mode" />
            </button>
          </footer>
        </div>
      )}
      {menu !== null && <Menu menu={menu} choose={run} close={closeMenu} />}
      {log !== null && <Log text={log} close={closeLog} />}
      {trusting && <Question text={UNTRUSTED} button="Trust This Folder" run={trust} cancel={() => setTrusting(false)} />}
      <Modal entries={asks.entries} answer={asks.answer} send={send} />
      <div className="notices">
        {(Object.keys(notices) as NoticeKind[]).filter((kind) => kind !== "untrusted" || !ui.trusted).map((kind) => (
          <div key={kind} className="box" role="status" data-notice={kind}>
            <Sentence text={noticeText(kind, notices[kind]!)} />
            <button
              onClick={() => {
                if (kind === "untrusted") return trust();
                line.current?.tryAgain();
                forget(kind);
              }}
            >
              {BUTTON[kind]}
            </button>
            {kind === "coreStopped" && (
              <button className="secondary" onClick={() => line.current?.showLog()}>
                Show Log
              </button>
            )}
          </div>
        ))}
        <Messages entries={asks.entries} answer={asks.answer} />
      </div>
      {/* a page with a draft is not covered: its text can still be typed in, and it says that it cannot be saved */}
      {state === "lost" &&
        (Object.values(drafts).some((count) => count! > 0) ? (
          <div className="away" role="status">
            <Sentence text={STOPPED} />
          </div>
        ) : (
          <Notice text={STOPPED} />
        ))}
    </>
  );
}

function PageFrame({ page, title, query = "", behind, line }: { page: Frame; title: string; query?: string; behind?: boolean; line: React.RefObject<Line | null> }) {
  // the same function each time: React would take the frame away and give it back on every draw
  const frame = useCallback((element: HTMLIFrameElement | null) => line.current?.frame(page, element), [page, line]);
  // not `display: none`: in Firefox a frame that is not displayed has no computed style, and a page that measures itself then is wrong
  return <iframe ref={frame} className={behind ? `${page} behind` : page} title={title} src={`${HOME}frame/${page}${query}`} />;
}

window.addEventListener("keydown", (e) => {
  if ((e.metaKey || e.ctrlKey) && !e.altKey && e.key.toLowerCase() === "s") e.preventDefault();
});

const root = document.getElementById("root")!;
createRoot(root).render(HOME === "/" ? <List /> : <Shell />);
