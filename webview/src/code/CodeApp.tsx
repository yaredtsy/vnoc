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
import { useConnection } from "../state/connection.ts";
import { ACTION_TEXT, AWAY, type DraftAction, canSave, stateLine } from "../state/draftRules.ts";
import { useDrafts } from "../state/drafts.ts";
import { useHeld } from "../state/held.ts";
import { CodeView, type Drawn, type Text } from "./CodeView.tsx";
import { copyCode, discardCode, draftStamp, forgetUndo, renamed, saveCode, setMore, setWrote, showDiffCode, useWrote } from "./edit.ts";
import { holds, takesTyping } from "./editRules.ts";
import { GoToLine } from "./GoToLine.tsx";
import { Line } from "./Line.tsx";
import { TabBar } from "./TabBar.tsx";
import { modelOf, nameOf } from "./tabs.ts";
import { closeTab, keepTab, showTab, useTabs } from "./tabStore.ts";
import { type Resolved, crumbsOf, inText, nodeShown, placeShown, removedFrom, resolve } from "./place.ts";
import { type Shown, keepShown, setShownPath, shownBefore, showKey, useCode } from "./state.ts";

interface Crumbs {
  folders: string[];
  /** the file, the classes, the functions; a file with no node is its name alone */
  nodes: (TreeNode | string)[];
}

const fileName = (path: string) => path.slice(path.lastIndexOf("/") + 1);

const structureNow = () => useCode.getState().structure;

/** What the page draws: code, or one sentence. What came before stays until the next is there. */
type View =
  | { kind: "nothing" }
  /** `stamp`: how often the node's draft had started or ended when this was read. `readOnly`: why it takes no typing */
  | { kind: "code"; crumbs: Crumbs; text: Text; stamp: number; readOnly?: string }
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
  /** what a draft of the target is held by */
  const target = !found ? null : found.kind === "gone" ? found.id : found.kind === "file" ? found.path : found.node.kind === "file" ? found.node.path : found.node.id;
  const drafted = useDrafts((s) => target !== null && target in s.drafts);
  // after a save, and until the index says something newer, the node's lines are where the save's answer said
  const wrote = useWrote((s) => (target === null ? undefined : s.at[target]));
  const fresh = wrote !== undefined && wrote.revision === structure?.revision && wrote.epoch === structure?.epoch;
  const wanted =
    !found || found.kind === "gone"
      ? null
      : found.kind === "file"
        ? { path: found.path, range: null }
        : { path: found.node.path, range: found.node.kind === "file" ? null : fresh ? wrote.range : found.node.range };
  const key = JSON.stringify([resolved?.n, found?.kind, target, wanted, fresh, structure?.revision, structure?.epoch, disk, drafted]);

  // what comes on the screen has a tab
  useEffect(() => {
    if (!resolved || target === null) return;
    const { found } = resolved;
    const node = found.kind === "node" ? found.node : null;
    const path = found.kind === "node" ? found.node.path : found.path;
    // a node that is gone has the tab it had, and none is made for it
    if (found.kind === "gone" && !useTabs.getState().list.some((t) => t.key === target) && !useDrafts.getState().drafts[target]) return;
    showTab({ key: target, path, name: node?.name ?? nameOf(target) });
    // `drafted`: a node that is gone gets its tab when its draft is here
  }, [resolved?.n, target, drafted]);
  // a double click on its row in the tree keeps it: the first click showed it, the second asks with `keep`
  useEffect(() => {
    if (target !== null && follow.target?.from === "place" && follow.target.keep) keepTab(target);
  }, [follow.target, target]);

  // only the answer to the last ask is drawn
  const asked = useRef(0);
  useEffect(() => {
    const ask = ++asked.current;
    if (!structure || !resolved || target === null) return;
    const { found, place } = resolved;
    const node = found.kind === "node" ? found.node : null;
    const draft = useDrafts.getState().drafts[target];
    // what has a draft is not read: the editor shows the draft, and this is only which node that is
    if (draft) {
      const text: Text = { model: modelOf(target), key: target, language: languageOf(draft.path), text: null, base: null, firstLine: draft.range.start.line + 1, shown: { start: draft.range.start, removed: [] }, node: node?.id ?? null, path: draft.path, place };
      setView({ kind: "code", crumbs: crumbsFor(structure.root, node, draft.path), text, stamp: draftStamp(target) });
      return;
    }
    if (found.kind === "gone") {
      const name = found.id.includes("::") ? found.id.slice(found.id.indexOf("::") + 2) : found.id;
      setView({ kind: "sentence", words: `${name} is not in the code any more.`, crumbs: crumbsFor(structure.root, null, found.path), file: found.path, path: found.path });
      return;
    }
    const { path, range } = wanted!;
    const crumbs = crumbsFor(structure.root, node, path);
    const stamp = draftStamp(target);
    request("code", { path, range }).then(
      (code: CodeResult) => {
        // a key came first: what was read is older than what the model holds
        if (ask !== asked.current || stamp !== draftStamp(target)) return;
        const raw = code.text.replace(/\r\n?/g, "\n");
        const read = code.range ?? range;
        const start = read?.start ?? { line: 0, character: 0 };
        // the file was written again since the save (a card, another program): where the save wrote says nothing of it any more, and the index's lines are read
        if (wrote && fresh && code.version !== wrote.version) return setWrote(target, null);
        // the index has caught up with a save: a node that no longer holds all of what was written is shorter than what was typed
        if (wrote && !fresh) {
          if (range !== null && read && code.version === wrote.version && !holds(read, wrote.range)) {
            setMore(target, true);
            forgetUndo.set(target, null); // undo would bring the other lines back into the node, and Save would write them twice
          }
          setWrote(target, null);
        }
        const base =
          code.readOnly !== undefined || code.dirty || !read
            ? null
            : { ...(range === null ? { kind: "file" as const } : {}), card: target, key: target, path, range: read, version: code.version, text: code.text, prefix: code.prefix, eol: code.eol };
        setView({
          kind: "code",
          crumbs,
          stamp,
          readOnly: code.readOnly,
          text: {
            model: modelOf(target),
            key: target,
            language: languageOf(path),
            text: dedent(raw, code.prefix),
            base,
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

  // what is on the screen, which can be another node than the target while that one is read
  const screen = view.kind === "code" ? view.text : null;
  const draft = useDrafts((s) => (screen ? s.drafts[screen.key] : undefined));
  const baseline = useDrafts((s) => screen !== null && s.baselines[screen.key] !== undefined);
  const notice = useDrafts((s) => (screen ? s.notices[screen.key] : undefined));
  const away = useConnection((s) => s.away);
  const stale = view.kind === "code" && screen !== null && view.stamp !== draftStamp(screen.key);
  const text = useMemo((): Drawn | null => {
    if (!screen) return null;
    const stamp = draftStamp(screen.key);
    if (draft) {
      const lines = draft.text.split("\n");
      return { ...screen, stamp, text: draft.text, base: null, firstLine: draft.range.start.line + 1, shown: { start: draft.range.start, removed: lines.map((_, i) => (i === 0 ? 0 : draft.prefix.length)) } };
    }
    return stale ? { ...screen, stamp, text: null, base: null } : { ...screen, stamp };
  }, [screen, draft, stale]);

  // the node on the screen has a new name (its own save): what is drawn is the same, under the new key
  useEffect(() => {
    const moved = (from: string, to: string) =>
      setView((v) => (v.kind === "code" && v.text.key === from ? { ...v, stamp: draftStamp(to), text: { ...v.text, key: to, model: to, node: to, text: null, base: null } } : v));
    renamed.add(moved);
    return () => void renamed.delete(moved);
  }, []);

  // a line about a save is of the node that was saved, and goes when it is left
  const onScreen = screen?.key ?? null;
  const shown = onScreen;
  useEffect(() => () => void (onScreen !== null && setMore(onScreen, false)), [onScreen]);
  const more = useWrote((s) => onScreen !== null && s.more.has(onScreen));
  const screenKey = useRef<string | null>(null);
  screenKey.current = onScreen;

  const path = view.kind === "code" ? view.text.path : view.kind === "sentence" ? view.path : null;
  useEffect(() => setShownPath(path), [path]);
  // *Open in …* starts at what is shown, a sentence too
  const sentence = view.kind === "sentence" ? view : null;
  useEffect(() => {
    if (sentence) post({ type: "codeDrawn", node: null, path: sentence.path, firstLine: 1, line: 1 });
  }, [sentence]);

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

  const showTabbed = (key: string) => {
    if (key === useTabs.getState().front && shown === key) editor.current?.focus();
    else showKey(key);
  };

  /** One with a draft is not closed. The one used before the one in front comes; with none left the page has nothing to show. */
  const close = (key: string) => {
    const front = useTabs.getState().front;
    if (!closeTab(key) || key !== front) return;
    last.current = null; // a folder that is selected next would bring it back
    asked.current++;
    const next = useTabs.getState().front;
    if (next !== null) {
      // what is drawn stays as it is, with no model, until the next is read
      setView((v) => (v.kind === "code" ? { ...v, text: { ...v.text, text: null, base: null } } : v));
      showKey(next);
    } else {
      setView({ kind: "nothing" });
      keepShown(null);
      useCode.setState(({ follow }) => ({ follow: { ...follow, target: null } }));
    }
  };

  // the keys work wherever in the page the keyboard is
  useEffect(() => {
    const keys = (e: KeyboardEvent) => {
      // Save, never the browser's box: by the letter, and by the place of the key on a layout that has no Latin letters
      if ((e.metaKey || e.ctrlKey) && !e.shiftKey && (e.key.toLowerCase() === "s" || (e.code === "KeyS" && !/^[a-z]$/i.test(e.key)))) {
        e.preventDefault();
        e.stopPropagation();
        if (screenKey.current !== null) void saveCode(screenKey.current, structureNow);
      } else if (e.code === "KeyG" && e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey) {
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
  const by = shown === null ? null : heldBy(structure?.root, shown, inCards.map((d) => d.key));
  const holder = inCards.find((d) => d.key === by);
  const held = holder && { card: holder.card, text: heldText("a card", by === shown ? null : ((structure && findNode(structure.root, holder.key)?.name) ?? holder.key)) };

  const crumbs = view.kind === "nothing" ? null : view.crumbs;
  const writable = text !== null && takesTyping(draft, baseline, held !== undefined);
  const file = fileName(screen?.path ?? "");
  const showFile = () => screen && useCode.setState(({ follow }) => ({ follow: placeShown(follow, screen.path, null) }));
  const act: Record<DraftAction, () => void> = {
    reload: () => screen && discardCode(screen.key),
    showDiff: () => screen && showDiffCode(screen.key),
    openInEditor: showFile,
    copyDraft: () => screen && copyCode(screen.key),
  };
  const state = draft ? stateLine(draft.state, file) : null;
  return (
    <div className="code-page">
      <TabBar show={showTabbed} close={close} />
      <nav className="crumbs" aria-label="Where this code is">
        {crumbs && crumbs.folders.length > 0 && <span className="folders">{crumbs.folders.join(" › ")}</span>}
        {crumbs?.nodes.map((node, i) => (
          <span key={i} className="crumb">
            {(i > 0 || crumbs.folders.length > 0) && <span aria-hidden>›</span>}
            {typeof node === "string" ? <span>{node}</span> : <button onClick={() => showNode(node)}>{node.name}</button>}
          </span>
        ))}
        {screen && draft && (
          // a press of one keeps the keyboard in the code
          <span className="actions" onMouseDown={(e) => e.preventDefault()}>
            <button className="primary" disabled={!canSave(draft) || away} onClick={() => void saveCode(screen.key, structureNow)}>
              Save
            </button>
            <button disabled={draft.state === "saving"} onClick={() => discardCode(screen.key)}>
              Discard
            </button>
          </span>
        )}
      </nav>
      {held && !draft && (
        <button className="held" title={`${held.text}: one draft for the same lines. Click to show it.`} onClick={() => post({ type: "intent", context, intent: { type: "reveal", id: held.card, canvas: true } })}>
          {held.text}
        </button>
      )}
      {state && <Line text={state.text} actions={state.actions.map((a) => ({ label: a === "openInEditor" ? "Show the File" : ACTION_TEXT[a].label, tip: ACTION_TEXT[a].tip, run: act[a] }))} />}
      {draft && away && <Line text={AWAY.text} />}
      {notice && !away && <Line text={notice.text} error={notice.kind === "error"} />}
      {view.kind === "code" && !draft && view.readOnly !== undefined && <Line text={view.readOnly} />}
      {more && !draft && screen?.node && (
        <Line text={`${file} got more than ${(structure && findNode(structure.root, screen.node)?.name) ?? "this"}: it is in the file.`} actions={[{ label: "Show the File", tip: "Show the whole file", run: showFile }]} />
      )}
      <div className="place">
        <CodeView shown={text} writable={writable} onEditor={onEditor} />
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
