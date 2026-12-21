import { Button } from "@/components/ui/button.tsx";
import type { TaskDocFile, TaskPageRef, TaskSections } from "@vnoc/shared/tasks.ts";
import { request } from "../../host.ts";
import { addDoc, editDoc, openTaskPage } from "../../sidebar/tasks/store.ts";
import { Rich } from "../../tour/stage/Rich.tsx";
import { Mono } from "../look/Mono.tsx";
import { selectTask, toggleDocAll, useTaskPanel } from "../store.ts";
import { pageOfFile, pageOfLink } from "./pages.ts";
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

/** What a file is called in the panel's store: the task it is from (none: this task's own) and its file's name. */
export const docKey = (file: TaskDocFile): string => `${file.from?.id ?? "own"}:${file.file}`;

/**
 * **Documents** (docs/29-tasks/screens/02 §6, `build/06` FR7): one block for everything the task is told to read. Its own files first, `plan.md` before the others, each by name with its text and a `✎` that opens the file in an
 * editor tab (the flow of *Edit plan*); then the files marked `always` on the tasks above it, each with the task it is from as a link that selects it; then the paths and pages that are only named, and a pointer that names nothing.
 * A page for people (`.html`) is a row with **Open**, never its words: it shows in a tab of its own, and `✎` opens its source. **+ document** asks a name. A text of more than 8 lines is cut, and **Show all** draws the rest. Every word, count and row is the core's: the page chooses only how they are drawn.
 */
export function Documents({ id, sections, count, canEdit }: { id: string; sections: TaskSections; count: number; canEdit: boolean }) {
  const all = useTaskPanel((s) => s.docsAll);
  const { files, links, unknown } = sections.documents;
  if (files.length === 0 && links.length === 0 && unknown.length === 0 && !canEdit) return null;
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
      {files.length === 0 && links.length === 0 && unknown.length === 0 && <p className="m-0 text-[12px] text-muted-foreground">No documents yet: any .md file in the task's folder is one.</p>}
      {files.map((file) => {
        const showAll = all.includes(docKey(file));
        const cut = file.head !== null && !showAll;
        const text = cut ? file.head : file.text;
        return (
          <div key={docKey(file)} data-part="document" data-file={file.file} data-from={file.from?.id ?? ""} className="pb-1.5">
            <Line part="document-head">
              <span data-part="document-name" title={file.file !== file.name ? file.file : undefined} className="min-w-0 truncate text-[12px] font-semibold">
                {file.name}
              </span>
              {file.always && (
                <span data-part="document-always" title="It reaches everything under its task" className="flex-none rounded-full bg-[color:var(--card-badge-bg)] px-1 text-[10px] text-[color:var(--card-badge-fg)]">
                  always
                </span>
              )}
              {file.why !== null && <span className="min-w-0 flex-1 truncate text-muted-foreground">{file.why}</span>}
              {file.page && <OpenPage page={pageOfFile(id, file)} file={file.file} />}
              {file.from !== null && (
                <button type="button" data-part="document-from" title={`The document of ${file.from.title}`} className={`${file.page ? "" : "ml-auto "}flex-none text-[11.5px] text-[color:var(--panel-dim)] underline-offset-2 hover:text-foreground hover:underline`} onClick={() => selectTask(file.from?.id ?? id)}>
                  from {file.from.title}
                </button>
              )}
              {file.from === null && canEdit && (
                <button type="button" data-part="edit-document" title={file.page ? `Edit the source of ${file.file}` : `Edit ${file.file}`} className={`${file.page ? "" : "ml-auto "}flex-none text-[12px] text-muted-foreground hover:text-foreground`} onClick={() => editDoc(id, file.file)}>
                  ✎
                </button>
              )}
            </Line>
            {file.page ? (
              <p data-part="document-page" data-file={file.file} className="m-0 text-[12px] text-muted-foreground">
                A page for people: it opens on screen.
              </p>
            ) : file.missing ? (
              <p className="m-0 text-[12px] text-muted-foreground">Not in the task's folder yet.</p>
            ) : file.lines === 0 ? (
              <p className="m-0 text-[12px] text-muted-foreground">Empty.</p>
            ) : (
              <div data-part="document-text" data-file={file.file} data-lines={cut ? (text ?? "").split("\n").length : file.lines} className="text-[13px]">
                <Rich text={text ?? ""} breaks />
              </div>
            )}
            {file.head !== null && (
              <div className="pt-0.5">
                <Button type="button" variant="ghost" size="xs" data-part="show-all" onClick={() => toggleDocAll(docKey(file))}>
                  {showAll ? "Show less" : `Show all ${file.lines} lines`}
                </Button>
              </div>
            )}
          </div>
        );
      })}
      {links.map((link) => (
        <Line key={`${link.kind} ${link.at} ${link.from?.id ?? ""}`} part="document-link">
          {link.kind === "file" ? <span className="flex-none">{link.name ?? link.at}</span> : <Mono cut={LONGEST} className="flex-none">{link.at}</Mono>}
          <span className="min-w-0 flex-1 truncate text-muted-foreground">{link.why}</span>
          {link.page && <OpenPage page={pageOfLink(id, link)} file={link.at} />}
          {link.page && link.kind === "path" && (
            <button type="button" data-part="edit-document" title={`Open the source of ${link.at} in the editor`} className="flex-none text-[12px] text-muted-foreground hover:text-foreground" onClick={() => void request("openAt", { path: link.at, range: { start: { line: 0, character: 0 }, end: { line: 0, character: 0 } } }).catch(() => {})}>
              ✎
            </button>
          )}
          {link.from !== null && (
            <button type="button" data-part="document-from" title={`The document of ${link.from.title}`} className="flex-none text-[11.5px] text-[color:var(--panel-dim)] underline-offset-2 hover:text-foreground hover:underline" onClick={() => selectTask(link.from?.id ?? id)}>
              from {link.from.title}
            </button>
          )}
        </Line>
      ))}
      {unknown.map((name) => (
        <Line key={name} part="document-link">
          <Mono className="flex-none">{name}</Mono>
          <span className="min-w-0 flex-1 truncate text-[color:var(--vscode-editorWarning-foreground,#cca700)]">no task above has a document of that name</span>
        </Line>
      ))}
    </Section>
  );
}
