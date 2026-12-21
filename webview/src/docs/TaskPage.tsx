// A page for people of a task, in an editor tab of its own (docs/29-tasks/build/06 FR9). The page runs in `HtmlDoc`, the docs' own frame as it is: `<iframe sandbox="allow-scripts">`, with its theme, never in this webview's context.
// This file is only what a second caller of that viewer needs: which page it is (the host says, on the root element), where its words come from (`taskPage`: the core's, or the editor's for a file of the repository), and when to read
// them again (`tasksChanged`). It decides nothing about the page.

import { useCallback, useEffect, useState } from "react";

import type { TaskPageRef } from "@vnoc/shared/tasks.ts";
import { on, request } from "../host.ts";
import { HtmlDoc } from "./HtmlDoc.tsx";
import { pageKey } from "./taskPageRef.ts";

export function TaskPage({ pageRef }: { pageRef: TaskPageRef }) {
  const [shown, setShown] = useState<{ title: string; text: string | null } | null>(null);
  const read = useCallback(() => {
    request("taskPage", pageRef).then(setShown, () => setShown({ title: "", text: null }));
  }, [pageRef]);
  useEffect(() => {
    read();
    // the page was saved (its ✎ tab), or the task changed: it loads again
    return on("tasksChanged", read);
  }, [read]);
  if (shown === null) return null;
  if (shown.text === null) return <p className="mt-10 px-4 text-center text-muted-foreground">This page is not there any more.</p>;
  return (
    <div className="h-screen">
      <HtmlDoc path={pageKey(pageRef)} text={shown.text} title={shown.title} />
    </div>
  );
}
