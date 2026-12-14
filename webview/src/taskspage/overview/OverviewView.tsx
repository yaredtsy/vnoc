import type { ReactNode } from "react";

import { cn } from "@/lib/utils.ts";
import type { TaskButton, TaskRow as TaskRowData, TasksOverview } from "@vnoc/shared/tasks.ts";
import { request } from "../../host.ts";
import { TurnRowView } from "../../sidebar/tasks/TurnRowView.tsx";
import { Bar } from "../../task/look/Bar.tsx";
import { Mono } from "../../task/look/Mono.tsx";
import { NodeName } from "../../task/look/NodeName.tsx";
import { TaskCard } from "../../task/look/TaskCard.tsx";
import { TaskRow } from "../../task/look/TaskRow.tsx";
import { TONE_COLOR, dueLook } from "../due.ts";
import { Part } from "./Part.tsx";

/** What the Overview does with a click: the page's own selection and focus, the host's buttons. */
export interface OverviewActions {
  select(id: string): void;
  /** `⌖` or a double-click on a parent: the page goes in */
  focus(id: string): void;
  /** a button of a row of *your turn*: *Look* selects, the others send the core's verb */
  press(id: string, button: TaskButton): void;
  /** *n drafts, not planned yet*: the List grouped by state, until the Backlog */
  drafts(): void;
}

const openAt = (path: string) => void request("openAt", { path, range: { start: { line: 0, character: 0 }, end: { line: 0, character: 0 } } }).catch(() => {});

/** What a click on a document does: the plan opens in its editor tab, a file of the project opens, a page outside it opens in the browser. */
function openDocument(doc: TasksOverview["documents"]["rows"][number]): void {
  if (doc.kind === "plan") void request("taskEditPlan", { id: doc.from_id }).catch(() => {});
  else if (doc.kind === "path") openAt(doc.at);
  else void request("openUrl", { url: doc.at }).catch(() => {});
}

/** A row of a part, as the suite reads it back: its task's id, and the words it drew. */
function Row({ id, children }: { id?: string; children: ReactNode }) {
  return (
    <div data-row={id ?? ""} data-task={id}>
      {children}
    </div>
  );
}

/**
 * **The Overview** (docs/29-tasks/screens/02 §5.1): where the project, or the task in focus, stands, on one screen. The head, then two columns: *your turn*, *late · due soon*, *the work* and *lately* on the left, *next
 * up*, *stuck*, *busy nodes* and *documents* on the right, and one column when the page is narrow. Every row is the one task row; the work's are task cards. A click selects; a double-click or `⌖` on a card goes in; a busy
 * node's click opens its file; a document opens. **Nothing here is counted, ordered or worded**: it draws what the core gave.
 */
export function OverviewView({ view, selected, actions }: { view: TasksOverview; selected: string | null; actions: OverviewActions }) {
  const { head } = view;
  const row = (r: TaskRowData, right?: ReactNode) => <TaskRow key={r.id} list face={r} kind={r.kind} selected={r.id === selected} focused={false} onClick={() => actions.select(r.id)} right={right} />;
  const left = (
    <div className="flex min-w-0 flex-col gap-5">
      <Part name="your-turn" title="Your turn" count={view.your_turn.count} empty={view.your_turn.empty} more={view.your_turn.more}>
        {view.your_turn.rows.map((r) => (
          <Row key={`${r.id}:${r.kind}:${r.since}`} id={r.id}>
            <TurnRowView row={r} selected={r.id === selected} onClick={() => actions.select(r.id)} onButton={(b) => actions.press(r.id, b)} />
          </Row>
        ))}
      </Part>
      {view.due.count > 0 && (
        <Part name="due" title="Late · due soon" count={view.due.count} more={view.due.more}>
          {view.due.rows.map((r) => {
            const look = dueLook(r.due);
            return (
              <Row key={r.id} id={r.id}>
                <TaskRow
                  list
                  face={r}
                  kind={r.kind}
                  selected={r.id === selected}
                  focused={false}
                  onClick={() => actions.select(r.id)}
                  right={
                    <span data-part="due" data-tone={look.tone} title={look.title} style={TONE_COLOR[look.tone] ? { color: TONE_COLOR[look.tone] } : undefined}>
                      {look.text}
                    </span>
                  }
                />
              </Row>
            );
          })}
        </Part>
      )}
      <Part name="work" title="The work" count={view.work.count} empty={view.work.empty} more={view.work.more}>
        <div data-part="cards" className="grid gap-2 [grid-template-columns:repeat(auto-fill,minmax(260px,1fr))]">
          {view.work.rows.map((r) => {
            const look = r.due === null ? null : dueLook(r.due);
            return (
              <Row key={r.id} id={r.id}>
                <TaskCard
                  face={r}
                  kind={r.kind}
                  selected={r.id === selected}
                  meta={{ size: r.size.text, due: look === null ? null : { text: look.text, title: look.title, color: TONE_COLOR[look.tone] } }}
                  onClick={() => actions.select(r.id)}
                  onFocus={r.has_children ? () => actions.focus(r.id) : undefined}
                />
              </Row>
            );
          })}
        </div>
        {view.work.drafts !== null && (
          <button type="button" data-part="drafts" className="flex items-center gap-1 text-left text-[12px] text-muted-foreground hover:underline" onClick={actions.drafts}>
            <span aria-hidden>▸</span>
            {view.work.drafts.text}
          </button>
        )}
      </Part>
      <Part name="lately" title="Lately" count={null} empty={view.lately.empty} more={view.lately.more}>
        {view.lately.rows.map((r, i) => (
          <Row key={`${r.at}:${i}`} id={r.task.id}>
            <button type="button" data-part="lately-line" title={r.at} className="flex w-full min-w-0 items-baseline gap-2 text-left text-[12px] hover:bg-[color:var(--list-hover-bg)]" onClick={() => actions.select(r.task.id)}>
              <span className="w-[52px] flex-none text-muted-foreground tabular-nums">{r.words}</span>
              <span className="min-w-0 truncate">{r.text}</span>
            </button>
          </Row>
        ))}
      </Part>
    </div>
  );
  const right = (
    <div className="flex min-w-0 flex-col gap-5">
      <Part name="next-up" title="Next up" hint="ready, most waited for first" count={view.next_up.count} empty={view.next_up.empty} more={view.next_up.more}>
        {view.next_up.rows.map((r) => (
          <Row key={r.id} id={r.id}>
            {row(r, r.words === "" ? undefined : r.words)}
          </Row>
        ))}
      </Part>
      <Part name="stuck" title="Stuck" hint="waiting, the longest first" count={view.stuck.count} empty={view.stuck.empty} more={view.stuck.more}>
        {view.stuck.rows.map((r) => (
          <Row key={r.id} id={r.id}>
            {row(
              r,
              <>
                {r.waits === null ? (
                  r.text
                ) : (
                  <button type="button" data-part="waits" title={`${r.waits.row.number ?? ""} ${r.waits.row.line}`.trim()} className="hover:underline" onClick={() => r.waits && actions.select(r.waits.row.id)}>
                    {r.text}
                  </button>
                )}
                {r.waited !== null && <span data-part="waited"> · {r.waited}</span>}
              </>,
            )}
          </Row>
        ))}
      </Part>
      <Part name="busy" title="Busy nodes" hint="where open tasks meet" count={view.busy.count} empty={view.busy.empty} more={view.busy.more}>
        {view.busy.rows.map((b) => (
          <Row key={b.node.address}>
            <div role="button" tabIndex={0} data-part="busy-node" data-file={b.file ?? undefined} title={b.title} className={cn("flex h-[22px] items-center gap-2 text-[13px]", b.file !== null && "cursor-pointer hover:bg-[color:var(--list-hover-bg)]")} onClick={() => b.file !== null && openAt(b.file)} onKeyDown={(e) => e.key === "Enter" && b.file !== null && openAt(b.file)}>
              <NodeName node={b.node} className="min-w-0 flex-1" />
              <span className="flex-none text-[11px] text-muted-foreground">{b.words}</span>
            </div>
          </Row>
        ))}
      </Part>
      <Part name="documents" title="Documents" count={view.documents.count} empty={view.documents.empty} more={view.documents.more}>
        {view.documents.rows.map((d) => (
          <Row key={`${d.from_id}:${d.kind}:${d.at}`}>
            <div role="button" tabIndex={0} data-part="document" data-kind={d.kind} className="flex min-h-[22px] cursor-pointer items-baseline gap-2 text-[13px] hover:bg-[color:var(--list-hover-bg)]" onClick={() => openDocument(d)} onKeyDown={(e) => e.key === "Enter" && openDocument(d)}>
              <Mono cut={34} className="flex-none text-[12px]">
                {d.at}
              </Mono>
              <span className="min-w-0 flex-1 truncate text-muted-foreground" title={d.why}>
                {d.why}
              </span>
              <span className="flex-none text-[11px] text-[color:var(--panel-dim)]">{d.from}</span>
            </div>
          </Row>
        ))}
      </Part>
    </div>
  );
  return (
    <div data-part="overview" className="@container flex min-h-0 min-w-0 flex-1 flex-col overflow-y-auto">
      <header data-part="overview-head" className="flex flex-none flex-wrap items-center gap-x-4 gap-y-1 border-b border-b-border px-4 py-2">
        <h1 data-part="head-title" className="min-w-0 truncate text-[15px] font-semibold">
          {head.title}
        </h1>
        <span data-part="head-size" className="text-[12px] text-muted-foreground">
          {head.size}
        </span>
        <span className="min-w-0 flex-1" />
        <Bar plain pieces={head.bar} className="h-2 w-40" />
        <span data-part="head-counts" className="text-[12px] text-muted-foreground">
          {head.counts}
        </span>
      </header>
      <div data-part="overview-columns" className="grid flex-none gap-x-8 gap-y-5 p-4 @min-[760px]:grid-cols-2 @min-[760px]:items-start">
        {left}
        {right}
      </div>
    </div>
  );
}
