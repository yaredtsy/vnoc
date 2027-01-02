// The docs tab beside a code editor (07-ui/02-design.md §3, "Docs beside the code"): the doc panel alone. Unpinned, it shows whichever changed last:
// the node the text cursor is in (`session.cursor`, widened to the innermost node around it that has docs), or the card selected on the canvas
// (`session.selected`, exactly that node). The pin holds it on one node. A tab opened by "Show Docs" on a row or a card starts pinned to that
// node. The pin is this tab's own state: nothing else needs to know.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { IconPin, IconPinFilled } from "@tabler/icons-react";

import { Toggle } from "@/components/ui/toggle.tsx";
import { TooltipProvider } from "@/components/ui/tooltip.tsx";
import { callFacts } from "@vnoc/shared/calls.ts";
import { docsNode, firstSource, followSource } from "@vnoc/shared/docsFollow.ts";
import type { StructureResult } from "@vnoc/shared/messages.ts";
import { MISSING_PIN, docTarget, findNode, missingAsNode, pathTo } from "@vnoc/shared/tree.ts";
import { on, post, request } from "../host.ts";
import { useCalls } from "../state/calls.ts"; // a selected call card is its callee: the tab needs the trees the host holds, as the canvas does
import "../state/pageDrafts.ts"; // the docs tab tells the host its drafts, and takes the host's copy when it starts with none (docs/17-edit-in-canvas.md §8, 9.6)
import { useDrafts } from "../state/drafts.ts";
import { useSession } from "../state/session.ts";
import { pin, useView } from "../state/view.ts";
import { DocPanel } from "./DocPanel.tsx";

export function DocsApp() {
  const [structure, setStructure] = useState<StructureResult | null>(null);
  const cursor = useSession((s) => s.cursor);
  const selected = useSession((s) => s.contexts[s.active].selected);

  const trees = useCalls((s) => s.trees);

  // Which of the two moved last. Kept by comparing during the render (React's way to derive state from changing values, no effect needed). Both moving in one snapshot (a new tab's first):
  // the cursor, when there is one.
  const [seen, setSeen] = useState({ cursor, selected, source: firstSource({ cursor, selected }) });
  if (seen.cursor !== cursor || seen.selected !== selected) {
    setSeen({ cursor, selected, source: followSource(seen, { cursor, selected }) });
  }

  // the node it is held on (a tab opened by "Show Docs" on a row or a card starts pinned; saved with the tab by state/view.ts)
  const pinned = useView((v) => v.pinned);
  // The node of a doc this tab has a draft of (§8). While there is one the tab stays on that node: it does not follow the cursor away from a draft, and a tab that was closed and reopened
  // with the drafts the host kept comes back on it.
  const drafting = useDrafts((s) => Object.values(s.drafts).find((d) => d.kind === "doc")?.card ?? null);
  useEffect(() => {
    if (drafting !== null && pinned !== drafting) pin(drafting);
  }, [drafting, pinned]);

  // The doc a search pick chose: a tab opened by the pick finds it in the page's `data-doc` (set with `data-node`, so no message can be lost), an open tab hears `showNode`. `n` makes a second
  // pick of the same doc a new one: the panel chooses it again even after another was chosen by hand.
  const [choose, setChoose] = useState<{ path: string; n: number } | null>(() => {
    const path = document.getElementById("root")?.dataset.doc;
    return path ? { path, n: 0 } : null;
  });

  // Only the newest ask speaks: two asks can cross, and the older answer must not replace the newer one. Not by index revision: a core that was
  // restarted counts revisions from the start again, and its answers would be dropped for ever.
  const latest = useRef(0);
  const refresh = useCallback(() => {
    const ask = ++latest.current;
    request("structure").then((data) => ask === latest.current && setStructure(data), () => {});
  }, []);
  useEffect(() => {
    refresh();
    const stops = [on("indexChanged", refresh), on("showNode", ({ id, path }) => {
        pin(id);
        if (path) setChoose((c) => ({ path, n: (c?.n ?? 0) + 1 }));
      }),
    ];
    return () => stops.forEach((stop) => stop());
  }, [refresh]);

  // the cursor node, widened to what has docs (a folder is never the answer there: the tab follows the code)
  const cursorNode = useMemo(() => (structure && seen.cursor ? docTarget((pathTo(structure.root, seen.cursor) ?? []).filter((n) => n.kind !== "folder")) ?? null : null), [structure, seen.cursor]);
  // a Missing node is not in the tree: its pin carries the permanent ID, and the structure lists it
  const pinnedNode = !structure || !pinned ? null : pinned.startsWith(MISSING_PIN) ? ((m) => (m ? missingAsNode(m) : null))(structure.missing.find((m) => MISSING_PIN + m.id === pinned)) : findNode(structure.root, pinned) ?? null;
  // the pin; else what moved last (a selected call card is its callee; where that gives nothing, the cursor's node)
  const node = useMemo(
    () => (structure ? docsNode({ pinned: pinnedNode, source: seen.source, selected: seen.selected, cursorNode, root: structure.root, facts: (call) => callFacts(trees, call) }) : null),
    [structure, pinnedNode, seen.source, seen.selected, cursorNode, trees],
  );
  // what the tab shows, for the extension's test suite
  const [shownDoc, setShownDoc] = useState<string | null>(null);
  const nodeShown = node?.id ?? null;
  useEffect(() => post({ type: "docsShown", pinned, node: nodeShown, doc: shownDoc }), [pinned, nodeShown, shownDoc]);
  const addDoc = (key: string) => void request("addDoc", { key }).catch(() => {});

  return (
    <TooltipProvider>
      <div className="flex h-screen">
        <DocPanel
          fill
          emptyText="Put the cursor in a function or class, or click a node on the canvas, to see its docs here."
          node={node}
          choose={choose}
          onShown={setShownDoc}
          revision={structure?.revision ?? 0}
          onAddDoc={addDoc}
          onClose={() => post({ type: "close" })}
          extra={
            <Toggle
              size="sm"
              pressed={pinned !== null}
              disabled={!node || drafting !== null}
              aria-label="Keep showing this node"
              title={pinned ? "Pinned: click to follow the cursor and the canvas again" : "Stop following the cursor and the canvas"}
              onPressedChange={(pressed) => pin(pressed && node ? node.id : null)}
            >
              {pinned ? <IconPinFilled /> : <IconPin />}
            </Toggle>
          }
        />
      </div>
    </TooltipProvider>
  );
}
