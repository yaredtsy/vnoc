// Which nodes the other pages have a draft of (docs/38-standalone/04-the-shell.md §5), as the host's copy of the drafts says. Not saved: the host knows it at
// every start. Asked once when the page starts, then the host sends all of it whenever it changes. What holds what is `shared/held.ts`.

import { create } from "zustand";

import type { DraftNodes } from "@vnoc/shared/messages.ts";

import { on, request } from "../host.ts";

export const useHeld = create<DraftNodes>(() => ({ canvas: [], docs: [], code: [] }));

const accept = (nodes: DraftNodes) => useHeld.setState(nodes);

request("draftNodes").then(accept, () => {});
on("draftNodes", accept);
