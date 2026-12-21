import { Button } from "@/components/ui/button.tsx";
import type { TaskPageRef, TaskSections } from "@vnoc/shared/tasks.ts";
import { request } from "../../host.ts";
import { addDoc, editDoc, openTaskPage } from "../../sidebar/tasks/store.ts";
import { Rich } from "../../tour/stage/Rich.tsx";
import { Mono } from "../look/Mono.tsx";
import { selectTask } from "../store.ts";
import { pageOfDoc } from "./pages.ts";
import { Line, Section } from "./Section.tsx";

/** **Open**: a page for people shows in a tab of its own (the core says which documents are pages; the host opens the viewer). */
function OpenPage({ page, file }: { page: TaskPageRef; file: string }) {
  return (
    <button type="button" data-part="open-page" data-file={file} title={`Open ${file} on screen`} className="ml-auto flex-none rounded border border-border px-1.5 text-[11.5px] text-foreground hover:bg-[color:var(--list-hover-bg)]" onClick={() => openTaskPage(page)}>
      Open
    </button>
  );
}

/** The longest document path drawn whole. */
const LONGEST = 40;

/**
 * **Documents** (docs/29-tasks/screens/02 §6, `build/06` FR7, DOC1): one block for everything the task is told to read, in the order the core gives: its own (each with its text and a `✎` that opens the file in an editor tab, the
 * flow of *Edit plan*), then the ones above it marked `always` (each with the task it is from as a link that selects it), then what is only named. A page for people (`.html`) is a row with **Open**, never its words: it shows in a
 * tab of its own, and `✎` opens its source. **+ document** asks a name. Every word, count and row is the core's: the page chooses only how they are drawn.
 */
export function Documents({ id, sections, count, canEdit }: { id: string; sections: TaskSections; count: number; canEdit: boolean }) {
  const { docs, unknown } = sections.documents;
  if (docs.length === 0 && unknown.length === 0 && !canEdit) return null;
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
      {docs.length === 0 && unknown.length === 0 && <p className="m-0 text-[12px] text-muted-foreground">No documents yet: any .md file in the task's folder is one.</p>}
      {docs.map((doc) => {
        const key = `${doc.from?.id ?? "own"}:${doc.kind}:${doc.at}`;
        const from = doc.from !== null && (
          <button type="button" data-part="document-from" title={`The document of ${doc.from.title}`} className="ml-auto flex-none text-[11.5px] text-[color:var(--panel-dim)] underline-offset-2 hover:text-foreground hover:underline" onClick={() => selectTask(doc.from?.id ?? id)}>
            from {doc.from.title}
          </button>
        );
        if (doc.kind !== "file" || (doc.text === null && !doc.missing)) {
          return (
            <Line key={key} part="document-link">
              {doc.kind === "file" ? <span className="flex-none">{doc.name}</span> : <Mono cut={LONGEST} className="flex-none">{doc.at}</Mono>}
              <span className="min-w-0 flex-1 truncate text-muted-foreground">{doc.why}</span>
              {doc.page && <OpenPage page={pageOfDoc(id, doc)} file={doc.at} />}
              {doc.page && doc.kind === "path" && (
                <button type="button" data-part="edit-document" title={`Open the source of ${doc.at} in the editor`} className="flex-none text-[12px] text-muted-foreground hover:text-foreground" onClick={() => void request("openAt", { path: doc.at, range: { start: { line: 0, character: 0 }, end: { line: 0, character: 0 } } }).catch(() => {})}>
                  ✎
                </button>
              )}
              {from}
            </Line>
          );
        }
        return (
          <div key={key} data-part="document" data-file={doc.at} data-from={doc.from?.id ?? ""} className="pb-1.5">
            <Line part="document-head">
              <span data-part="document-name" title={doc.at !== doc.name ? doc.at : undefined} className="min-w-0 truncate text-[12px] font-semibold">
                {doc.name}
              </span>
              {doc.always && (
                <span data-part="document-always" title="It reaches everything under its task" className="flex-none rounded-full bg-[color:var(--card-badge-bg)] px-1 text-[10px] text-[color:var(--card-badge-fg)]">
                  always
                </span>
              )}
              {doc.why !== null && <span className="min-w-0 flex-1 truncate text-muted-foreground">{doc.why}</span>}
              {doc.page && <OpenPage page={pageOfDoc(id, doc)} file={doc.at} />}
              {from}
              {doc.from === null && canEdit && (
                <button type="button" data-part="edit-document" title={doc.page ? `Edit the source of ${doc.at}` : `Edit ${doc.at}`} className={`${doc.page ? "" : "ml-auto "}flex-none text-[12px] text-muted-foreground hover:text-foreground`} onClick={() => editDoc(id, doc.at)}>
                  ✎
                </button>
              )}
            </Line>
            {doc.page ? (
              <p data-part="document-page" data-file={doc.at} className="m-0 text-[12px] text-muted-foreground">
                A page for people: it opens on screen.
              </p>
            ) : doc.missing ? (
              <p className="m-0 text-[12px] text-muted-foreground">Not in the task's folder yet.</p>
            ) : doc.lines === 0 ? (
              <p className="m-0 text-[12px] text-muted-foreground">Empty.</p>
            ) : (
              <div data-part="document-text" data-file={doc.at} data-lines={doc.lines} className="text-[13px]">
                <Rich text={doc.text ?? ""} breaks />
              </div>
            )}
          </div>
        );
      })}
      {unknown.map((name) => (
        <Line key={name} part="document-link">
          <Mono className="flex-none">{name}</Mono>
          <span className="min-w-0 flex-1 truncate text-[color:var(--vscode-editorWarning-foreground,#cca700)]">no task above has a document of that name</span>
        </Line>
      ))}
    </Section>
  );
}
