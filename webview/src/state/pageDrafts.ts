// The drafts of the canvas page and of the docs tab: told to the host, and taken from its copy at the start (`draftFeed.ts`). What is taken is shown: a card its
// code, a doc its panel.

import type { Draft } from "@vnoc/shared/messages.ts";

import { startDraftFeed } from "./draftFeed.ts";
import { revealCard } from "./edit.ts";
import { PAGE } from "./page.ts";
import { setCodeOpen, setDocsOpen } from "./view.ts";

startDraftFeed((taken: readonly Draft[]) => {
  for (const d of taken) {
    if (d.kind !== "doc") setCodeOpen(d.card, true);
    // a doc's draft shows in the panel, for the node it was started on: the canvas opens the panel and brings the node into view; the docs tab pins itself to it (`DocsApp`)
    else if (PAGE === "canvas") {
      setDocsOpen(true);
      revealCard(d.card);
    }
  }
});
