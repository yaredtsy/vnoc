// Where **Open** goes for a page for people of the panel's Documents (docs/29-tasks/build/06 FR9). Which documents are pages is the core's (`page` on a file or a link); this says only which page to ask the host for.

import type { TaskDocRow, TaskPageRef } from "@vnoc/shared/tasks.ts";

/** The page a document is: a file of the folder of the task it is from (a task above, when it is marked `always` or a pointer names it), else this one; or a file of the repository, which a document of that task points at. */
export const pageOfDoc = (id: string, doc: TaskDocRow): TaskPageRef => (doc.kind === "path" ? { id: doc.from?.id ?? id, path: doc.at } : { id: doc.from?.id ?? id, file: doc.at });
