// Which page a tab of a task's page for people shows, and the key the viewer is given for it (docs/29-tasks/build/06 FR9). Pure: the tab (`TaskPage.tsx`) reads the root element the host made it with.

import type { TaskPageRef } from "@vnoc/shared/tasks.ts";

/** Which page this tab shows, from the root element the host made it with (`data-page-id`, and `data-page-file` or `data-page-path`). None when the root names none. */
export function pageRefOf(data: Record<string, string | undefined>): TaskPageRef | null {
  const id = data.pageId;
  if (!id) return null;
  if (data.pageFile) return { id, file: data.pageFile };
  if (data.pagePath) return { id, path: data.pagePath };
  return null;
}

/** What the viewer is given for a page as its key (the host's notes name the page by it): a task's page has no folder of its own, so no relative link has anything to be relative to. */
export const pageKey = (ref: TaskPageRef): string => (ref.file !== undefined ? `vnoc-task:/${ref.id}/documents/${ref.file}` : `vnoc-task:/${ref.id}/path/${ref.path}`);

/** The key the panel's own preview of a page gives the viewer: not the tab's key, so that what the host is told of one is not taken for the other. */
export const previewKey = (ref: TaskPageRef): string => `${pageKey(ref)}#panel`;
