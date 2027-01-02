import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";

import { useShallow } from "zustand/react/shallow";

import { dedent } from "@vnoc/shared/indent.ts";
import { findNode } from "@vnoc/shared/tree.ts";

import { type Placed, codeColumns } from "../canvas/layout.ts";
import { post, request } from "../host.ts";
import { useConnection } from "../state/connection.ts";
import { useData } from "../state/data.ts";
import { useDirtyFiles } from "../state/dirty.ts";
import { useHeld } from "../state/held.ts";
import { type CodeFacts, type DraftAction, baselineOf, codeMark, draftFor, editBlock, isWritable } from "../state/draftRules.ts";
import { fileStateChanged, setBaseline, useDrafts } from "../state/drafts.ts";
import { cardRef, copyDraft, openInEditor, reloadDraft, saveDraft, saveFile, showDiff, typeIn } from "../state/edit.ts";
import { clearCodeFocus, setCodeSize, setMarkHeight, useView } from "../state/view.ts";
import { showDraft } from "../state/showDraft.ts";
import { useWritten } from "../state/written.ts";
import { CodeEditor } from "./CodeEditor.tsx";
import { Elsewhere, SaveFirst, SaveNotice, StateLine, Waiting } from "./DraftLines.tsx";
import { editStateOf } from "./editState.ts";

type State = { text: string; prefix: string; dirty: boolean; readOnly?: string } | { error: string } | null;

/**
 * The node's own source, read by the host from VS Code's document (so unsaved edits show), shown in Monaco coloured by Shiki. **It takes typing whenever it is shown** (docs/17-edit-in-canvas.md
 * §4, §5, 9.7): what the host answered is the card's baseline (`state/drafts.ts`), and the first keystroke that makes the text differ from it starts the draft, locally; typing back to the original
 * drops it. Not while the file has unsaved changes in a tab (the card's range comes from the last save and can point at the wrong lines): then it is read-only, and the line above the code says
 * "Save `<file>` to edit here" with a Save button; and not while another card holds the node's draft. A card with a draft never reads its code again (§5): the draft keeps its own path, range,
 * version and base. Which line and whether it types are `codeMark` and `isWritable` (`draftRules.ts`); this draws them.
 */
export function NodeCode({ node }: { node: Placed }) {
  const [state, setState] = useState<State>(null);
  const dirty = useDirtyFiles((s) => s.paths.has(node.path));
  const dirtyNow = useRef(dirty);
  dirtyNow.current = dirty;
  const written = useWritten((s) => s.times[node.path] ?? 0);
  const draft = useDrafts((s) => draftFor(s.drafts, node));
  const hasDraft = draft !== undefined;
  // a draft in another card, or in the code editor, of these lines: of this node, of one inside it or of one around it
  const root = useData((s) => s.structure?.root ?? null);
  const inCode = useHeld((s) => s.code);
  const block = useDrafts(useShallow((s) => editBlock(s.drafts, node, root, inCode)));
  const held = block?.kind === "other" ? { in: block.in, key: block.key, name: block.key === node.key ? null : ((root && findNode(root, block.key)?.name) ?? block.key) } : null;
  const settling = useDrafts((s) => s.settling.has(node.id));
  const notice = useDrafts((s) => s.notices[node.id]);
  const editState = editStateOf(true, draft); // NodeCode is drawn only while the code is shown
  const focusRequest = useView((v) => (v.focusCode?.id === node.id ? v.focusCode.n : 0));
  const onFocused = useCallback((n: number) => clearCodeFocus(node.id, n), [node.id]);
  useEffect(() => {
    if (hasDraft) return;
    let live = true;
    request("code", { path: node.path, range: node.range! }).then(
      (got) => {
        if (!live) return;
        setState({ text: got.text, prefix: got.prefix, dirty: got.dirty, readOnly: got.readOnly });
        // the baseline a draft starts from: not of a file that cannot be edited now (unsaved changes, or not to be written)
        setBaseline(node.id, got.dirty || got.readOnly !== undefined || node.key === null ? null : baselineOf({ id: node.id, key: node.key, path: node.path, range: node.range! }, got));
        post({ type: "codeShown", key: node.id, dirty: dirtyNow.current, text: dedent(got.text, got.prefix) });
      },
      (e: Error) => live && setState({ error: e.message }),
    );
    return () => {
      live = false;
    };
  }, [node.id, node.key, node.path, node.range, dirty, hasDraft, written]); // a new range (the code above moved, or the index changed) reads the code again, and so does a write, a save or a revert of the file, and a Discard
  // the card is as wide and its code view as tall as the code it read (not as the draft types: the size would follow each keystroke; a draft that grows scrolls inside the view)
  // A card with a draft reads nothing: one that is drawn with its draft already is as large as the text the draft started from.
  const read = state && "text" in state ? dedent(state.text, state.prefix) : draft ? dedent(draft.base, draft.prefix) : undefined;
  const first = node.line ?? 1;
  useEffect(() => {
    if (read !== undefined) setCodeSize(node.id, { columns: codeColumns(read, first), lines: read.split("\n").length });
  }, [node.id, read, first]);
  // **The size stays when the card goes.** A card off screen is taken out of the page; were its size forgotten then, it would be as tall as the tallest, which moves the
  // cards, which brings it or another back, which reads and is small again: the canvas jumped for as long as it was left so.
  useEffect(() => () => setBaseline(node.id, null), [node.id]); // a card that hides its code (or leaves the page) has no baseline to start a draft from
  useEffect(() => {
    fileStateChanged(node.id, dirty); // a "written, not saved" line has nothing left to wait for once the file is saved or reverted
  }, [dirty, node.id]);
  const file = node.path.slice(node.path.lastIndexOf("/") + 1);
  const fileDirty = dirty || (state !== null && "text" in state && state.dirty);
  const readOnly = state && "text" in state ? state.readOnly : undefined;
  const away = useConnection((s) => s.away);
  const facts: CodeFacts = { hasDraft, held, state: draft?.state ?? null, dirty: fileDirty, settling, readOnly, away, file, notice };
  const mark = codeMark(facts);
  useEffect(() => {
    post({ type: "editState", key: node.id, state: editState, elsewhere: held !== null, mark: mark?.kind ?? null });
  }, [node.id, editState, held !== null, mark?.kind]);

  // The card grows by the line above its code, and the cards below make room. Before the paint, so the code is not seen covered. The height stays when the card goes
  // off screen (as the code's size does), and until the code is read again it is not known that there is no line.
  const above = useRef<HTMLDivElement>(null);
  const marked = mark !== null;
  const known = hasDraft || state !== null;
  useLayoutEffect(() => {
    const box = above.current;
    if (!box) {
      if (known) setMarkHeight(node.id, null);
      return;
    }
    const say = () => setMarkHeight(node.id, box.offsetHeight); // in the card's own pixels, whatever the zoom
    say();
    const watched = new ResizeObserver(say);
    watched.observe(box);
    return () => watched.disconnect();
  }, [node.id, marked, known]);

  const act: Record<DraftAction, () => void> = {
    reload: () => node.key !== null && reloadDraft(node.key),
    showDiff: () => node.key !== null && showDiff(node.key),
    openInEditor: () => node.key !== null && openInEditor(node.key),
    copyDraft: () => node.key !== null && copyDraft(node.key),
  };
  const shown = draft ? draft.text : state && "text" in state ? dedent(state.text, state.prefix) : undefined;
  const key = node.key;
  return (
    <>
      {mark !== null && (
        <div ref={above} className="flex-none">
          {mark.kind === "elsewhere" ? (
            <Elsewhere
              text={mark.text}
              tip={`${mark.text}: one draft for the same lines. Click to show it.`}
              onClick={() => (mark.in === "card" ? showDraft(mark.key) : void request("goToCode", { key: mark.key }).catch(() => {}))}
            />
          ) : mark.kind === "state" ? (
            <StateLine text={mark.text} actions={mark.actions} act={act} />
          ) : mark.kind === "saveFirst" ? (
            <SaveFirst text={mark.text} tip={`${file} has unsaved changes. The card's lines come from the last save, so the code is read-only until it is saved.`} onSave={() => void saveFile(cardRef(node))} />
          ) : mark.kind === "saving" ? (
            <Waiting text={mark.text} />
          ) : mark.kind === "notice" ? (
            <SaveNotice notice={mark.notice} />
          ) : null}
        </div>
      )}
      {shown !== undefined ? (
        <CodeEditor
          text={shown}
          path={draft?.path ?? node.path}
          firstLine={draft ? draft.range.start.line + 1 : node.line ?? 1}
          editState={editState}
          writable={isWritable(facts)}
          focusRequest={focusRequest}
          onFocused={onFocused}
          onText={(text) => key !== null && typeIn(node.id, key, text)}
          onSave={() => key !== null && saveDraft(key)}
        />
      ) : state && "error" in state ? (
        <div className="node-code error">{state.error}</div>
      ) : (
        <div className="node-code muted">loading…</div>
      )}
    </>
  );
}
