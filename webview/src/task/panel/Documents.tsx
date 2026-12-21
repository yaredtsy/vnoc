import { useEffect, useState } from "react";

import { Button } from "@/components/ui/button.tsx";
import { cn } from "@/lib/utils.ts";
import type { TaskDocRow, TaskPageRef, TaskSections } from "@vnoc/shared/tasks.ts";
import { HtmlDoc } from "../../docs/HtmlDoc.tsx";
import { previewKey } from "../../docs/taskPageRef.ts";
import { on, request } from "../../host.ts";
import { addDoc, docDo, editDoc, openTaskPage } from "../../sidebar/tasks/store.ts";
import { Rich } from "../../tour/stage/Rich.tsx";
import { Mono } from "../look/Mono.tsx";
import { chooseDoc, selectTask, useTaskPanel } from "../store.ts";
import { pageOfDoc } from "./pages.ts";
import { Line, Section } from "./Section.tsx";
import { canDrag, chosenOf, docKey, dropAt } from "./viewer.ts";

/** The longest document path drawn whole. */
const LONGEST = 40;

/** How tall a page's frame is when the panel's visible height is not known yet, and the least it is. */
const PAGE_HEIGHT = 360;
const PAGE_LEAST = 160;

const iconButton = "flex-none rounded px-1 text-[12px] text-muted-foreground hover:bg-[color:var(--list-hover-bg)] hover:text-foreground";

const openAt = (path: string) => void request("openAt", { path, range: { start: { line: 0, character: 0 }, end: { line: 0, character: 0 } } }).catch(() => {});

/** What a page's frame is given: the words the core already has (a file of the task's own, or marked `always`), else the host's (`taskPage`: a file of the repository as the editor has it, a file of a task above that a pointer names). */
function usePageText(ref: TaskPageRef, known: string | null): string | null | undefined {
  const [read, setRead] = useState<string | null | undefined>(undefined);
  const wanted = known === null;
  useEffect(() => {
    if (!wanted) return;
    const ask = () => request("taskPage", ref).then((r) => setRead(r.text), () => setRead(null));
    void ask();
    // the page was saved, or the task changed: it loads again
    return on("tasksChanged", () => void ask());
  }, [wanted, ref.id, ref.file, ref.path]);
  return known ?? read;
}

/** What the viewer shows of a page: the page itself, live, in main's sandboxed frame (`HtmlDoc`, as it is), in a box of the height the viewer may be. */
function PagePreview({ id, doc, height }: { id: string; doc: TaskDocRow; height: number }) {
  const ref = pageOfDoc(id, doc);
  const text = usePageText(ref, doc.text);
  if (text === undefined) return null;
  if (text === null) return <p className="m-0 text-[12px] text-muted-foreground">This page is not there any more.</p>;
  return (
    <div data-part="document-page" data-file={doc.at} style={{ height }} className="overflow-hidden rounded border border-border">
      <HtmlDoc path={previewKey(ref)} text={text} title={doc.name} />
    </div>
  );
}

/** One row of the dropdown: the document's place, its name, what it is, and a handle when it can be dragged. */
function PickerRow({ doc, chosen, canEdit, dragged, over, onPick, onDragged, onOver, onDropped }: { doc: TaskDocRow; chosen: boolean; canEdit: boolean; dragged: TaskDocRow | null; over: boolean; onPick: () => void; onDragged: (d: TaskDocRow | null) => void; onOver: (key: string | null) => void; onDropped: (onto: TaskDocRow) => void }) {
  const drag = canDrag(doc, canEdit);
  // a row takes a drop when it is one of the task's own and something else of its own is being dragged
  const target = dragged !== null && doc.n !== null && dropAt(dragged, doc) !== null;
  return (
    <div
      role="option"
      aria-selected={chosen}
      data-part="document-option"
      data-file={doc.at}
      data-n={doc.n ?? ""}
      data-from={doc.from?.id ?? ""}
      draggable={drag}
      onDragStart={(e) => {
        if (!drag) return e.preventDefault();
        e.dataTransfer.setData("text/plain", docKey(doc));
        e.dataTransfer.effectAllowed = "move";
        onDragged(doc);
      }}
      onDragEnd={() => (onDragged(null), onOver(null))}
      onDragOver={(e) => {
        if (!target) return;
        e.preventDefault();
        e.dataTransfer.dropEffect = "move";
        onOver(docKey(doc));
      }}
      onDrop={(e) => {
        e.preventDefault();
        onOver(null);
        onDropped(doc);
      }}
      className={cn("flex min-w-0 cursor-default items-center gap-1.5 px-1.5 py-[3px] text-[12px] hover:bg-[color:var(--list-hover-bg)]", chosen && "font-semibold", over && "bg-[color:var(--list-hover-bg)] outline outline-1 outline-[color:var(--ring)]")}
      onClick={onPick}
    >
      <span data-part="document-handle" title={drag ? "Drag to put it elsewhere in the order" : undefined} className={cn("w-3 flex-none text-center text-muted-foreground", drag ? "cursor-grab" : "opacity-0")}>
        ⠿
      </span>
      <span data-part="document-number" className="w-4 flex-none text-right text-[color:var(--panel-dim)] tabular-nums">
        {doc.n ?? ""}
      </span>
      <span className="min-w-0 truncate">{doc.name}</span>
      {doc.page && <span className="flex-none text-[10px] text-[color:var(--panel-dim)]">page</span>}
      {doc.always && <span className="flex-none rounded-full bg-[color:var(--card-badge-bg)] px-1 text-[10px] text-[color:var(--card-badge-fg)]">always</span>}
      {doc.from !== null && <span className="ml-auto min-w-0 flex-none truncate text-[11px] text-[color:var(--panel-dim)]">from {doc.from.title}</span>}
    </div>
  );
}

/** What is under the dropdown: the chosen document, as itself. A page runs live; Markdown is its words with their line breaks; a link has its why and **Open**. */
function Shown({ id, doc, height }: { id: string; doc: TaskDocRow; height: number }) {
  if (doc.page && !doc.missing) return <PagePreview id={id} doc={doc} height={Math.max(PAGE_LEAST, height)} />;
  if (doc.missing) return <p className="m-0 text-[12px] text-muted-foreground">Not in the task's folder yet.</p>;
  if (doc.text === null) {
    // only named: a path of the repository, a page outside it, a file of a task above that a pointer names
    return (
      <div data-part="document-link" className="flex min-w-0 items-baseline gap-1.5 text-[12px]">
        {doc.kind === "file" ? <span className="flex-none">{doc.name}</span> : <Mono cut={LONGEST} className="flex-none">{doc.at}</Mono>}
        <span className="min-w-0 flex-1 truncate text-muted-foreground">{doc.why}</span>
        <Button type="button" variant="ghost" size="xs" data-part="open-document" onClick={() => (doc.kind === "url" ? void request("openUrl", { url: doc.at }).catch(() => {}) : doc.kind === "path" ? openAt(doc.at) : editDoc(doc.from?.id ?? id, doc.at))}>
          Open
        </Button>
      </div>
    );
  }
  if (doc.lines === 0) return <p className="m-0 text-[12px] text-muted-foreground">Empty.</p>;
  return (
    <div data-part="document-text" data-file={doc.at} data-lines={doc.lines} style={{ maxHeight: height }} className="overflow-y-auto pr-1 text-[13px]">
      <Rich text={doc.text} breaks />
    </div>
  );
}

/**
 * **Documents** (docs/29-tasks/screens/02 §6, `build/06` FR7 and DOC1): one viewer for everything the task is told to read. A dropdown lists the documents in the core's order: its own first, numbered and with a handle to drag one to
 * another's place (the core's `edit --doc <name> --at <n>`), then the ones from above with the task each is from, never dragged. The chosen one has its actions: **Always** (on or off), ✎ (its source, in the editor), ⤢ (a page in a
 * tab of its own, Markdown in an editor), 🗑 (the host asks first); one from above has *Go to <task>*. Under them, the document itself: a page live in the sandboxed frame, Markdown with its line breaks, a link with its why and
 * **Open**. The first is chosen when the panel opens. The viewer is at most `maxHeight` tall (the panel's visible height) and scrolls inside. Every word, number and row is the core's: the page chooses only how they are drawn.
 */
export function Documents({ id, sections, count, canEdit, maxHeight }: { id: string; sections: TaskSections; count: number; canEdit: boolean; maxHeight: number | null }) {
  const key = useTaskPanel((s) => s.docChosen);
  const [open, setOpen] = useState(false);
  const [dragged, setDragged] = useState<TaskDocRow | null>(null);
  const [over, setOver] = useState<string | null>(null);
  const { docs, unknown } = sections.documents;
  // a task that is another: the dropdown is shut
  useEffect(() => setOpen(false), [id]);
  if (docs.length === 0 && unknown.length === 0 && !canEdit) return null;
  const chosen = chosenOf(docs, key);
  const height = maxHeight === null || maxHeight <= 0 ? PAGE_HEIGHT : maxHeight;
  const own = chosen !== null && chosen.from === null;
  const acts = own && canEdit && chosen.doc !== null;
  const drop = (onto: TaskDocRow) => {
    const send = dragged === null ? null : dropAt(dragged, onto);
    setDragged(null);
    if (send !== null) docDo(id, send.doc, { at: send.at });
  };
  return (
    <Section
      name="Documents"
      part="documents"
      count={count > 0 ? count : null}
      action={
        canEdit && (
          <Button type="button" variant="ghost" size="xs" data-part="add-document" onClick={() => addDoc(id)}>
            + document
          </Button>
        )
      }
    >
      {docs.length === 0 && unknown.length === 0 && <p className="m-0 text-[12px] text-muted-foreground">No documents yet: any .md or .html file in the task's folder is one.</p>}
      {chosen !== null && (
        <div data-part="document-viewer" data-file={chosen.at} data-n={chosen.n ?? ""} data-from={chosen.from?.id ?? ""} data-from-title={chosen.from?.title ?? ""} data-page={chosen.page ? "true" : "false"} data-max={height} className="relative flex min-w-0 flex-col gap-1">
          <div data-part="document-head" className="flex min-w-0 items-center gap-1">
            <button
              type="button"
              data-part="document-picker"
              aria-haspopup="listbox"
              aria-expanded={open}
              title="Choose a document"
              className="flex min-w-0 flex-1 items-center gap-1.5 rounded border border-border px-1.5 py-[2px] text-left text-[12px] hover:bg-[color:var(--list-hover-bg)]"
              onClick={() => setOpen(!open)}
            >
              {chosen.n !== null && <span className="flex-none text-[color:var(--panel-dim)] tabular-nums">{chosen.n}</span>}
              <span data-part="document-name" title={chosen.at !== chosen.name ? chosen.at : undefined} className="min-w-0 truncate font-semibold">
                {chosen.name}
              </span>
              {chosen.always && (
                <span data-part="document-always" title="It reaches everything under its task" className="flex-none rounded-full bg-[color:var(--card-badge-bg)] px-1 text-[10px] text-[color:var(--card-badge-fg)]">
                  always
                </span>
              )}
              {chosen.from !== null && <span className="min-w-0 flex-none truncate text-[11px] text-[color:var(--panel-dim)]">from {chosen.from.title}</span>}
              <span className="ml-auto flex-none text-muted-foreground">▾</span>
            </button>
            {acts && (
              <button type="button" data-part="document-always-toggle" aria-pressed={chosen.always} title={chosen.always ? "It reaches everything under this task: click to stop" : "Make it reach everything under this task"} className={cn(iconButton, chosen.always && "text-foreground")} onClick={() => chosen.doc !== null && docDo(id, chosen.doc, { always: !chosen.always })}>
                {chosen.always ? "Always ✓" : "Always"}
              </button>
            )}
            {own && canEdit && chosen.kind === "file" && !chosen.missing && (
              <button type="button" data-part="edit-document" title={chosen.page ? `Edit the source of ${chosen.at}` : `Edit ${chosen.at}`} className={iconButton} onClick={() => editDoc(id, chosen.at)}>
                ✎
              </button>
            )}
            {chosen.kind === "path" && chosen.page && (
              <button type="button" data-part="edit-document" title={`Open the source of ${chosen.at} in the editor`} className={iconButton} onClick={() => openAt(chosen.at)}>
                ✎
              </button>
            )}
            {chosen.page && !chosen.missing && (
              <button type="button" data-part="expand-document" data-file={chosen.at} title={`Open ${chosen.at} in a tab of its own`} className={iconButton} onClick={() => openTaskPage(pageOfDoc(id, chosen))}>
                ⤢
              </button>
            )}
            {!chosen.page && chosen.kind === "file" && chosen.text !== null && own && canEdit && (
              <button type="button" data-part="expand-document" data-file={chosen.at} title={`Open ${chosen.at} in an editor`} className={iconButton} onClick={() => editDoc(id, chosen.at)}>
                ⤢
              </button>
            )}
            {acts && (
              <button type="button" data-part="delete-document" title={`Delete ${chosen.at}`} className={iconButton} onClick={() => chosen.doc !== null && docDo(id, chosen.doc, { remove: true })}>
                🗑
              </button>
            )}
            {chosen.from !== null && (
              <button type="button" data-part="document-from" title={`The document of ${chosen.from.title}`} className="flex-none text-[11.5px] text-[color:var(--panel-dim)] underline-offset-2 hover:text-foreground hover:underline" onClick={() => selectTask(chosen.from?.id ?? id)}>
                Go to {chosen.from.title}
              </button>
            )}
          </div>
          {open && (
            <div role="listbox" aria-label="Documents" data-part="document-list" className="absolute top-[26px] right-0 left-0 z-30 max-h-[260px] overflow-y-auto rounded border border-border bg-[color:var(--vscode-editorWidget-background,var(--background))] py-0.5 shadow-md">
              {docs.map((d) => (
                <PickerRow
                  key={docKey(d)}
                  doc={d}
                  chosen={chosen !== null && docKey(d) === docKey(chosen)}
                  canEdit={canEdit}
                  dragged={dragged}
                  over={over === docKey(d)}
                  onPick={() => (chooseDoc(docKey(d)), setOpen(false))}
                  onDragged={setDragged}
                  onOver={setOver}
                  onDropped={drop}
                />
              ))}
            </div>
          )}
          {chosen.why !== null && chosen.text !== null && <p data-part="document-why" className="m-0 truncate text-[12px] text-muted-foreground">{chosen.why}</p>}
          <Shown id={id} doc={chosen} height={height} />
        </div>
      )}
      {unknown.map((name) => (
        <Line key={name} part="document-link">
          <Mono className="flex-none">{name}</Mono>
          <span className="min-w-0 flex-1 truncate text-[color:var(--vscode-editorWarning-foreground,#cca700)]">no task above has a document of that name</span>
        </Line>
      ))}
    </Section>
  );
}
