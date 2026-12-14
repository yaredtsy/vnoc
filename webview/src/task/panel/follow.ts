// What a click on a rule's source does (docs/29-tasks/build/05 TK38b): a task is selected, as any task in the panel is; a node is revealed on the canvas — which a touch's click will do in piece C (tasks on the
// code) — and until then the node's file opens. The core says which: the source is data (`TaskRuleSource`), the page parses no address.

import type { TaskRuleSource } from "@vnoc/shared/tasks.ts";
import { request } from "../../host.ts";
import { selectTask } from "../store.ts";

export function followSource(source: TaskRuleSource): void {
  if (source.kind === "task") return selectTask(source.id);
  if (source.file !== null) void request("openAt", { path: source.file, range: { start: { line: 0, character: 0 }, end: { line: 0, character: 0 } } }).catch(() => {});
}
