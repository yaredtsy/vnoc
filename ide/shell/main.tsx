import "./shell.css";

import { useCallback, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";

import type { Answered, Frame, NoticeKind } from "../wire.ts";
import { Messages, Modal, useAsks } from "./dialogs.tsx";
import { type Line, type LineState, connect } from "./frames.ts";
import { List } from "./list.tsx";
import { NO_KEY_SENTENCE, Notice, STOPPED, Sentence } from "./notice.tsx";
import { noticeText } from "./words.ts";

// The page around the pages (docs/38-standalone/04-the-shell.md): the sidebar, the canvas, and the docs page when it is opened, each in a frame. At `/`
// the same bundle is the list of projects.

/** `/p/<id>/` */
const HOME = location.pathname;
/** that the docs page is open: a reload of the browser's tab is where it was */
const DOCS_KEY = `vnoc:${HOME}docs`;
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
  const line = useRef<Line | null>(null);
  const [folder, setFolder] = useState("");
  const [notices, setNotices] = useState<Partial<Record<NoticeKind, string>>>({});
  const forget = (kind: NoticeKind) => setNotices(({ [kind]: _, ...rest }) => rest);
  const send = useCallback((message: Answered) => line.current?.answer(message), []);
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
        if (gone !== undefined) setFolder(gone);
      },
      frames: () => (docsOpen.current ? ["sidebar", "canvas", "docs"] : ["sidebar", "canvas"]),
      project: (next) => {
        setState("open");
        // what still holds comes after this
        setNotices({});
        asks.clear();
        setName(next);
        document.title = `${next} · V-NOC`;
        setGeneration((n) => n + 1);
        // a docs page made again keeps its pin itself: what it was first opened with would take it back
        setDocs((query) => (query === null ? null : ""));
      },
      notice: (kind, text) => setNotices((held) => ({ ...held, [kind]: text })),
      ask: asks.receive,
      show: (message) => {
        if (message.show === "url") {
          if (/^https?:\/\//i.test(message.url)) window.open(message.url, "_blank", "noopener,noreferrer");
        } else if (message.show === "copy") {
          // `?.`: a page that is not at 127.0.0.1 or https has no clipboard at all
          navigator.clipboard?.writeText(message.text).catch(() => asks.copyBy(message.text));
        } else if (message.show === "close") {
          if (message.page !== "docs") return;
          line.current?.close("docs");
          setDocs(null);
        } else if (message.page === "docs") {
          const query = new URLSearchParams({ ...(message.node === undefined ? {} : { node: message.node }), ...(message.doc === undefined ? {} : { doc: message.doc }) });
          setDocs((held) => held ?? (query.size > 0 ? `?${query}` : ""));
          if (!message.keepFocus) focus("docs");
        } else if (!message.keepFocus) focus(message.page);
      },
    });
  }, []);

  useEffect(() => {
    docsOpen.current = docs !== null;
    if (docs === null) sessionStorage.removeItem(DOCS_KEY);
    else sessionStorage.setItem(DOCS_KEY, "open");
  }, [docs]);

  if (state === "taken") return <Notice text="This project is open in another tab." button="Use Here" run={() => line.current?.useHere()} />;
  if (state === "refused") return <Notice text={NO_KEY_SENTENCE} />;
  if (state === "gone") return <Notice text={`\`${folder}\` is not there any more.`} />;
  return (
    <>
      {generation > 0 && (
        <main>
          <div className="side">
            <a className="project" href="/" title="All projects">
              {name}
            </a>
            <PageFrame key={`sidebar ${generation}`} page="sidebar" title={`${name}: structure`} line={line} />
          </div>
          <PageFrame key={`canvas ${generation}`} page="canvas" title={`${name}: canvas`} line={line} />
          {docs !== null && <PageFrame key={`docs ${generation}`} page="docs" title={`${name}: docs`} query={docs} line={line} />}
        </main>
      )}
      <Modal entries={asks.entries} answer={asks.answer} send={send} />
      <div className="notices">
        {(Object.keys(notices) as NoticeKind[]).map((kind) => (
          <div key={kind} className="box" role="status" data-notice={kind}>
            <Sentence text={noticeText(kind, notices[kind]!)} />
            <button
              onClick={() => {
                line.current?.[kind === "untrusted" ? "trust" : "tryAgain"]();
                forget(kind);
              }}
            >
              {BUTTON[kind]}
            </button>
          </div>
        ))}
        <Messages entries={asks.entries} answer={asks.answer} />
      </div>
      {state === "lost" && <Notice text={STOPPED} />}
    </>
  );
}

function PageFrame({ page, title, query = "", line }: { page: Frame; title: string; query?: string; line: React.RefObject<Line | null> }) {
  // the same function each time: React would take the frame away and give it back on every draw
  const frame = useCallback((element: HTMLIFrameElement | null) => line.current?.frame(page, element), [page, line]);
  return <iframe ref={frame} className={page} title={title} src={`${HOME}frame/${page}${query}`} />;
}

window.addEventListener("keydown", (e) => {
  if ((e.metaKey || e.ctrlKey) && !e.altKey && e.key.toLowerCase() === "s") e.preventDefault();
});

const root = document.getElementById("root")!;
createRoot(root).render(HOME === "/" ? <List /> : <Shell />);
