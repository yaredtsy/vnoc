// The code editor of the browser (docs/38-standalone/04-the-shell.md §5): it shows the node, not the file. It follows the selection when that changes, and shows
// what `showCode` asks for; what it shows is the last of the two. In VS Code there is no such page: its own editor is there.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type * as Monaco from "monaco-editor/editor/editor.api.js";

import { type CallId, callFacts } from "@vnoc/shared/calls.ts";
import { heldBy, heldText } from "@vnoc/shared/held.ts";
import { dedent } from "@vnoc/shared/indent.ts";
import type { CodeResult, Range, TreeNode } from "@vnoc/shared/messages.ts";
import { findNode } from "@vnoc/shared/tree.ts";

import { post, request } from "../host.ts";
import { languageOf } from "../node-card/languages.ts";
import { useCalls } from "../state/calls.ts";
import { useHeld } from "../state/held.ts";
import { CodeView, type Text } from "./CodeView.tsx";
import { GoToLine } from "./GoToLine.tsx";
import { type Resolved, crumbsOf, inText, nodeShown, placeShown, removedFrom, resolve } from "./place.ts";
import { type Shown, keepShown, setShownPath, shownBefore, useCode } from "./state.ts";

interface Crumbs {
  folders: string[];
  /** the file, the classes, the functions; a file with no node is its name alone */
  nodes: (TreeNode | string)[];
}

/** What the page draws: code, or one sentence. What came before stays until the next is there. */
type View =
  | { kind: "nothing" }
  | { kind: "code"; crumbs: Crumbs; text: Text }
  /** `file`: a button that shows it */
  | { kind: "sentence"; words: string; crumbs: Crumbs; file?: string; path: string };

const crumbsFor = (root: TreeNode, node: TreeNode | null, path: string): Crumbs => {
  if (node) return crumbsOf(root, node.id);
  const parts = path.split("/");
  return { folders: parts.slice(0, -1), nodes: parts.slice(-1) };
};

const mac = /Mac/.test(navigator.platform);

export function CodeApp() {
  const follow = useCode((s) => s.follow);
  const structure = useCode((s) => s.structure);
  const context = useCode((s) => s.context);
  const disk = useCode((s) => s.disk);
  const trees = useCalls((s) => s.trees);
  const [view, setView] = useState<View>({ kind: "nothing" });
  const [line, setLine] = useState(false);
  const editor = useRef<Monaco.editor.IStandaloneCodeEditor | null>(null);

  // the target, against the tree; one that gives nothing (a folder) leaves the last one that did
  const last = useRef<(Shown & { place: Text["place"] }) | null>(shownBefore ? { ...shownBefore, place: null } : null);
  const resolved = useMemo((): { found: Exclude<Resolved, { kind: "keep" }>; n: number; place: Text["place"] } | null => {
    if (!structure || !follow.target) return null;
    const facts = (call: CallId) => callFacts(trees, call);
    const before = last.current;
    let target = follow.target;
    let found = resolve(structure.root, target, facts, before ?? undefined);
    if (found.kind === "keep") {
      if (!before) return null;
      target = before.target;
      found = resolve(structure.root, target, facts, before);
      if (found.kind === "keep") return null;
    }
    const id = found.kind === "node" ? found.node.id : found.kind === "gone" ? found.id : null;
    // one click gives the place and the selection, in either order: a place that is not drawn yet is not lost to the selection of its own node
    let place = before && before.id === id ? before.place : null;
    if (found.kind !== "gone" && found.place !== null) place = { range: found.place, n: target.n, asked: target.from === "place" && target.whole === true };
    last.current = { target, n: target.n, id, path: found.kind === "node" ? found.node.path : found.path, place };
    return { found, n: target.n, place };
  }, [structure, follow.target, trees]);

  useEffect(() => {
    if (last.current) keepShown(last.current);
  }, [resolved]);

  // what is to be read: the same words for the same text, so that nothing is asked twice
  const found = resolved?.found;
  const wanted = !found || found.kind === "gone" ? null : found.kind === "file" ? { path: found.path, range: null } : { path: found.node.path, range: found.node.kind === "file" ? null : found.node.range };
  const key = JSON.stringify([resolved?.n, found?.kind, found?.kind === "node" ? found.node.id : found?.kind === "gone" ? found.id : null, wanted, structure?.revision, structure?.epoch, disk]);

  // only the answer to the last ask is drawn
  const asked = useRef(0);
  useEffect(() => {
    const ask = ++asked.current;
    if (!structure || !resolved) return;
    const { found, place } = resolved;
    if (found.kind === "gone") {
      const name = found.id.includes("::") ? found.id.slice(found.id.indexOf("::") + 2) : found.id;
      setView({ kind: "sentence", words: `${name} is not in the code any more.`, crumbs: crumbsFor(structure.root, null, found.path), file: found.path, path: found.path });
      return;
    }
    const node = found.kind === "node" ? found.node : null;
    const { path, range } = wanted!;
    const crumbs = crumbsFor(structure.root, node, path);
    request("code", { path, range }).then(
      (code: CodeResult) => {
        if (ask !== asked.current) return;
        const raw = code.text.replace(/\r\n?/g, "\n");
        const start = range?.start ?? { line: 0, character: 0 };
        setView({
          kind: "code",
          crumbs,
          text: {
            model: node && node.kind !== "file" ? node.id : `file:${path}`,
            language: languageOf(path),
            text: dedent(raw, code.prefix),
            firstLine: start.line + 1,
            shown: { start, removed: removedFrom(raw, code.prefix) },
            node: node?.id ?? null,
            path,
            place,
          },
        });
      },
      (e: Error) => ask === asked.current && setView({ kind: "sentence", words: range === null ? e.message : `The code cannot be read: ${e.message}`, crumbs, path }),
    );
  }, [key]);

  const path = view.kind === "code" ? view.text.path : view.kind === "sentence" ? view.path : null;
  useEffect(() => setShownPath(path), [path]);
  // *Open in …* starts at what is shown, a sentence too
  const sentence = view.kind === "sentence" ? view : null;
  useEffect(() => {
    if (sentence) post({ type: "codeDrawn", node: null, path: sentence.path, firstLine: 1, line: 1 });
  }, [sentence]);

  const text = view.kind === "code" ? view.text : null;
  const lines = text ? text.shown.removed.length : 0;

  /** A line of the file: in the text it is gone to, outside it the file is shown there; `words` when there is no such line. */
  const goToLine = useCallback(
    async (line: number): Promise<string | undefined> => {
      const e = editor.current;
      if (!text || !e) return;
      if (line >= text.firstLine && line < text.firstLine + lines) {
        const at = e.getModel()!.validatePosition(inText(text.shown, { line: line - 1, character: text.shown.start.character }));
        e.setPosition(at);
        e.revealPositionInCenter(at);
        e.focus();
        return;
      }
      let whole: CodeResult;
      try {
        whole = await request("code", { path: text.path, range: null });
      } catch (x) {
        return (x as Error).message;
      }
      const count = whole.text.split(/\r\n|\r|\n/).length;
      if (line > count) return `There is no line ${line}: the file has ${count}.`;
      const at = { line: line - 1, character: 0 };
      useCode.setState(({ follow }) => ({ follow: placeShown(follow, text.path, { start: at, end: at }, true) }));
      e.focus();
    },
    [text, lines],
  );

  const showNode = (node: TreeNode) => {
    post({ type: "intent", context, intent: { type: "select", id: node.id } });
    useCode.setState(({ follow }) => ({ follow: nodeShown(follow, node.id) }));
  };

  // the keys work wherever in the page the keyboard is
  useEffect(() => {
    const keys = (e: KeyboardEvent) => {
      if (e.code === "KeyG" && e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey) {
        e.preventDefault();
        e.stopPropagation();
        setLine(true);
      } else if (e.code === "KeyF" && (mac ? e.metaKey && !e.ctrlKey : e.ctrlKey && !e.metaKey) && !e.altKey && !e.shiftKey) {
        // with the keyboard in the editor it is Monaco's
        e.preventDefault(); // not the browser's find
        const held = editor.current;
        if (!held || held.hasWidgetFocus()) return;
        held.focus();
        void held.getAction("actions.find")?.run();
      }
    };
    // a frame that is given the keyboard gives it to the code
    const focus = () => {
      if (document.activeElement === document.body) editor.current?.focus();
    };
    window.addEventListener("keydown", keys, true);
    window.addEventListener("focus", focus);
    return () => {
      window.removeEventListener("keydown", keys, true);
      window.removeEventListener("focus", focus);
    };
  }, []);

  const onEditor = useCallback((made: Monaco.editor.IStandaloneCodeEditor | null) => {
    editor.current = made;
    if (made && document.hasFocus() && document.activeElement === document.body) made.focus();
  }, []);

  // a draft in a card of these lines, of one inside or around what is shown: the line says so, and a click goes to that card
  const inCards = useHeld((s) => s.canvas);
  const shown = text ? (text.node ?? text.path) : null;
  const by = shown === null ? null : heldBy(structure?.root, shown, inCards.map((d) => d.key));
  const holder = inCards.find((d) => d.key === by);
  const held = holder && { card: holder.card, text: heldText("a card", by === shown ? null : ((structure && findNode(structure.root, holder.key)?.name) ?? holder.key)) };

  const crumbs = view.kind === "nothing" ? null : view.crumbs;
  return (
    <div className="code-page">
      <nav className="crumbs" aria-label="Where this code is">
        {crumbs && crumbs.folders.length > 0 && <span className="folders">{crumbs.folders.join(" › ")}</span>}
        {crumbs?.nodes.map((node, i) => (
          <span key={i} className="crumb">
            {(i > 0 || crumbs.folders.length > 0) && <span aria-hidden>›</span>}
            {typeof node === "string" ? <span>{node}</span> : <button onClick={() => showNode(node)}>{node.name}</button>}
          </span>
        ))}
      </nav>
      {held && (
        <button className="held" title={`${held.text}: one draft for the same lines. Click to show it.`} onClick={() => post({ type: "intent", context, intent: { type: "reveal", id: held.card, canvas: true } })}>
          {held.text}
        </button>
      )}
      <div className="place">
        <CodeView shown={text} onEditor={onEditor} />
        {view.kind === "nothing" && <div className="sentence">Select a function, a class or a file to see its code.</div>}
        {view.kind === "sentence" && (
          <div className="sentence" role="status">
            <p>{view.words}</p>
            {view.file !== undefined && <button onClick={() => useCode.setState(({ follow }) => ({ follow: placeShown(follow, view.file!, null) }))}>Show the File</button>}
          </div>
        )}
        {line && text && <GoToLine first={text.firstLine} last={text.firstLine + lines - 1} go={goToLine} close={() => setLine(false)} />}
      </div>
    </div>
  );
}
