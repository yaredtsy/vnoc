// What the suite reads of the panel: the `taskDrawn` note, made from the core's answer and the tab. Pure, so that what the note says of a row (its words, in the order drawn) is a test.

import type { Notes } from "@vnoc/shared/messages.ts";
import type { TaskAnswer, TaskRelation, TaskRow, TaskSections, TaskTouchRow } from "@vnoc/shared/tasks.ts";
import type { Tab } from "./store.ts";

export type TaskDrawn = Extract<Notes, { type: "taskDrawn" }>;

const rowOf = (r: TaskRow) => ({ id: r.id, number: r.number, mark: r.mark, line: r.line, state: r.state, count: r.all !== null && r.done !== null ? `${r.done}/${r.all}` : null, right: r.right?.text ?? null, bar: r.bar.map((p) => `${p.count} ${p.state}`) });

const relationOf = (r: TaskRelation) => ({ number: r.row.number, line: r.row.line, mark: r.row.mark, named: r.row.node?.name ?? null, reason: r.reason.words, node: r.reason.node?.name ?? null, more: r.reason.more });

/** The controls the panel draws to edit its task, as the core's `allows` has them: the title, the description, the why of a read, its documents. A task the core allows no edit on draws none. */
export const controlsOf = (task: Pick<NonNullable<TaskAnswer["task"]>, "row"> | null): string[] => {
  const allows = task?.row.allows;
  return allows ? [...(allows.title ? ["title"] : []), ...(allows.description ? ["description"] : []), ...(allows.why ? ["why"] : []), ...(allows.documents ? ["documents"] : [])] : [];
};

const touchOf = (t: TaskTouchRow) => ({ role: t.role, word: t.word, mark: t.mark, node: t.node.address, name: t.node.name, kind: t.node.kind, file: t.file, why: t.why, place: t.place.text, implied: t.implied, edit: t.edit });

/** The sections as drawn, in the words the core gave: what the suite checks the panel against. */
export function sectionsOf(s: TaskSections | null): TaskDrawn["sections"] {
  if (s === null) return null;
  return {
    proposed: s.proposed,
    started: s.started,
    sentBack: s.sent_back && { by: s.sent_back.by, when: s.sent_back.when, text: s.sent_back.text },
    handoff: s.handoff && { by: s.handoff.by, next: s.handoff.next, tried: s.handoff.tried, watchOut: s.handoff.watch_out },
    changedSince: s.changed_since,
    description: s.description,
    descriptionFrom: s.description_from?.title ?? null,
    write: s.write.map(touchOf),
    reads: s.reads.map(touchOf),
    about: s.about.map(touchOf),
    waitsFor: s.waits_for.flat.map(relationOf),
    waitedForBy: s.waited_for_by.flat.map(relationOf),
    meets: s.meets.map((m) => ({ number: m.row.number, line: m.row.line, mine: m.mine && `${m.mine.number ?? ""} ${m.mine.line}`.trim(), node: m.node.address, name: m.name })),
    check: s.check,
    rules: s.rules.map((r) => ({ lines: r.lines, from: r.from, source: r.source.kind === "task" ? `task:${r.source.id}` : `node:${r.source.address}` })),
    documents: {
      docs: s.documents.docs.map((d) => ({ n: d.n, kind: d.kind, name: d.name, at: d.at, doc: d.doc, lines: d.lines, always: d.always, why: d.why, from: d.from?.title ?? null, missing: d.missing, page: d.page })),
      unknown: s.documents.unknown,
    },
    fields: { id: s.fields.id, kind: s.fields.kind, kindIcon: s.fields.kind_icon, labels: s.fields.labels.map((l) => `${l.key}=${l.value}`), made: s.fields.made && `${s.fields.made.how} by ${s.fields.made.by}`, skills: s.fields.skills.map((k) => k.name), assigned: s.fields.assigned, assignedFrom: s.fields.assigned_from?.title ?? null, noCode: s.fields.no_code, noCodeFrom: s.fields.no_code_from?.title ?? null, assignedKind: s.fields.assigned_kind, noCodeKind: s.fields.no_code_kind, lines: s.fields.lines.map((l) => ({ name: l.name, text: l.text, from: l.from?.title ?? null, kind: l.kind })), instructions: s.fields.instructions.map((i) => ({ text: i.text, kind: i.kind, from: i.from?.title ?? null })) },
  };
}

/** The note for a panel that shows `answer` (null: the core has not answered yet) on `tab`, with `copied`: the handover words were just copied. `mono`: the text drawn in the editor's font. `shape`: the blocks and the documents as laid out. */
export function drawnOf(id: string | null, answer: TaskAnswer | null, tab: Tab, copied: boolean, mono: string[], shape: Pick<TaskDrawn, "blocks" | "docsShown" | "viewer" | "notShown"> = { blocks: [], docsShown: [], viewer: null, notShown: [] }): TaskDrawn {
  const task = answer?.task ?? null;
  return {
    type: "taskDrawn",
    id,
    tab,
    gone: id !== null && answer !== null && task === null ? (answer.message ?? "the task is gone") : null,
    head: task && { number: task.row.number, mark: task.row.mark, role: task.row.role, line: task.row.line, state: task.row.state, held: task.row.held_by, node: task.row.node?.address ?? null },
    under: task?.under ?? null,
    agentSize: task?.agent_size ?? null,
    holder: task?.holder ?? null,
    sections: sectionsOf(task?.sections ?? null),
    children: task?.children.map(rowOf) ?? [],
    dropped: task?.dropped.map(rowOf) ?? [],
    plan: task?.plan?.text ?? null,
    buttons: task?.buttons.map((b) => ({ verb: b.verb, label: b.label, primary: b.primary })) ?? [],
    log: task?.log.map((e) => ({ when: e.when, by: e.by, kind: e.kind, text: e.text })) ?? [],
    handover: task?.handover ?? null,
    copied,
    title: task?.title ?? "",
    controls: controlsOf(task),
    mono,
    blocks: shape.blocks,
    docsShown: shape.docsShown,
    viewer: shape.viewer,
    notShown: shape.notShown,
  };
}
