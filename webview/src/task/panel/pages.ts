// Where **Open** goes for a page for people of the panel's Documents (docs/29-tasks/build/06 FR9). Which documents are pages is the core's (`page` on a file or a link); this says only which page to ask the host for.

import type { TaskDocFile, TaskDocLink, TaskPageRef } from "@vnoc/shared/tasks.ts";

/** A file of the panel's own list: a file of the folder of the task it is from (a task above, when it is marked `always`), else this one. */
export const pageOfFile = (id: string, file: TaskDocFile): TaskPageRef => ({ id: file.from?.id ?? id, file: file.file });

/** A page that is only named: a file of a task above that a pointer names, or a file of the repository. */
export const pageOfLink = (id: string, link: TaskDocLink): TaskPageRef => (link.kind === "path" ? { id: link.from?.id ?? id, path: link.at } : { id: link.from?.id ?? id, file: link.at });
