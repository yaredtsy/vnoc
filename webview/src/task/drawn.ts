// What the suite reads of the panel: the `taskDrawn` note, made from the core's answer and the tab. Pure, so that what the note says of a row (its words, in the order drawn) is a test.

import type { Notes } from "@vnoc/shared/messages.ts";
import type { TaskAnswer, TaskRow } from "@vnoc/shared/tasks.ts";
import type { Tab } from "./store.ts";

export type TaskDrawn = Extract<Notes, { type: "taskDrawn" }>;

const rowOf = (r: TaskRow) => ({ id: r.id, number: r.number, mark: r.mark, line: r.line, state: r.state, count: r.all !== null && r.done !== null ? `${r.done}/${r.all}` : null, right: r.right?.text ?? null });

/** The controls the panel draws to edit its task, as the core's `allows` has them: the title, the why of a touch, the plan. A task the core allows no edit on draws none. */
export const controlsOf = (task: Pick<NonNullable<TaskAnswer["task"]>, "row"> | null): string[] => {
  const allows = task?.row.allows;
  return allows ? [...(allows.title ? ["title"] : []), ...(allows.why ? ["why"] : []), ...(allows.plan ? ["plan"] : [])] : [];
};

/** The note for a panel that shows `answer` (null: the core has not answered yet) on `tab`, with `copied`: the handover words were just copied. */
export function drawnOf(id: string | null, answer: TaskAnswer | null, tab: Tab, copied: boolean): TaskDrawn {
  const task = answer?.task ?? null;
  return {
    type: "taskDrawn",
    id,
    tab,
    gone: id !== null && answer !== null && task === null ? (answer.message ?? "the task is gone") : null,
    head: task && { number: task.row.number, mark: task.row.mark, role: task.row.role, line: task.row.line, state: task.row.state, held: task.row.held_by },
    under: task?.under ?? null,
    words: task?.words ?? null,
    parts: task?.parts ?? [],
    children: task?.children.map(rowOf) ?? [],
    dropped: task?.dropped.map(rowOf) ?? [],
    plan: task?.plan?.text ?? null,
    widest: task?.widest.map((w) => ({ number: w.number, leaf: w.leaf, nodes: w.nodes, why: w.why, said: w.said })) ?? [],
    buttons: task?.buttons.map((b) => ({ verb: b.verb, label: b.label, primary: b.primary })) ?? [],
    log: task?.log.map((e) => ({ when: e.when, by: e.by, kind: e.kind, text: e.text })) ?? [],
    handover: task?.handover ?? null,
    copied,
    title: task?.title ?? "",
    touches: task?.touches.map((t) => ({ role: t.role, node: t.node, why: t.why })) ?? [],
    controls: controlsOf(task),
  };
}
