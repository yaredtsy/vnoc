import { ReactFlowProvider } from "@xyflow/react";

import { TooltipProvider } from "@/components/ui/tooltip.tsx";
import { useCanvasKeys } from "./app/useCanvasKeys.ts";
import { useFocusedView } from "./app/useFocusedView.ts";
import { pageBody } from "./app/pageBody.ts";
import { useRenderedReport } from "./app/useRenderedReport.ts";
import { paneContext } from "./node-card/nodeContext.ts";
import { Canvas } from "./canvas/Canvas.tsx";
import { CanvasMessage } from "./canvas/CanvasMessage.tsx";
import { TopBar } from "./canvas/top-bar/TopBar.tsx";
import { DocPanel } from "./docs/DocPanel.tsx";
import { on, post, request } from "./host.ts";
import { MAIN } from "@vnoc/shared/session.ts";
import { useData } from "./state/data.ts";
import { useSession } from "./state/session.ts";
import { TaskPanel } from "./task/TaskPanel.tsx";
import { AskDialog } from "./tour/AskDialog.tsx";
import { PinDialog } from "./tour/PinDialog.tsx";
import { Stage } from "./tour/Stage.tsx";
import { TourCanvas } from "./tour/TourCanvas.tsx";
import "./state/draftFeed.ts"; // the canvas page tells the host its drafts, and takes the host's copy when it starts with none (9.5c)
import { setDocsOpen, useView } from "./state/view.ts";
import { useEffect } from "react";

// The canvas page: the bar, the cards, the doc panel. It reads the stores and draws; nothing here keeps state of its own.

// right-click on the empty canvas: its own menu (Fit View, Collapse All, ...); a card inside it says "node" and wins
const PANE_CONTEXT = paneContext("canvas");

export function App() {
  const { status, message, structure, reloads } = useData();
  const docsOpen = useView((v) => v.docsOpen);
  const { root, top, laid, selected, active, subject } = useFocusedView(structure);
  useCanvasKeys(laid, root, selected);
  // a tour is the active context: the stage is the dock under the map (docs/26-tours/design/03-stage.md)
  const tour = useSession((s) => (s.contexts[s.active]?.kind === "tour" ? s.contexts[s.active].tour : null));
  // the test suite cannot click the bar's ⓘ: this opens the doc panel the way it does
  useEffect(() => on("viewCommand", ({ name }) => name === "showDocPanel" && setDocsOpen(true)), []);
  // the extension's test suite reads whether the doc panel (the bar's ⓘ) is open, and for which node
  useEffect(() => post({ type: "docPanel", open: docsOpen, node: docsOpen ? (subject.node?.id ?? null) : null }), [docsOpen, subject.node?.id]);
  useRenderedReport(laid, active);
  const body = pageBody(status, laid !== null);

  return (
    <TooltipProvider>
      <ReactFlowProvider>
        <div className="flex h-screen flex-col">
          <TopBar structure={structure} status={status} message={message} cards={laid ? { drawn: laid.nodes.length, total: laid.total } : null} />
          <div className="flex min-h-0 flex-1 flex-col">
            <div className="flex min-h-0 flex-1" data-vscode-context={PANE_CONTEXT}>
              {/* nothing drawn yet: the message alone. Once cards are drawn they stay, whatever a later refresh says (the bar's ⚠ tells) */}
              {tour !== null ? <TourCanvas key={active} tourId={tour} contextId={active} /> : body === "canvas" && laid ? <Canvas key={`${active}:${reloads}:${top?.id ?? ""}`} laid={laid} context={active} at={`${reloads}:${top?.id ?? ""}`} /> : <CanvasMessage status={body === "error" ? "error" : "loading"} message={message} />}
              {docsOpen && (
                <DocPanel
                  node={subject.node}
                  calledBy={subject.calledBy}
                  revision={structure?.revision ?? 0}
                  onAddDoc={(key) => void request("addDoc", { key }).catch(() => {})}
                  onClose={() => setDocsOpen(false)}
                />
              )}
            </div>
            {tour !== null && <Stage tourId={tour} contextId={active} />}
            {/* a selected task is the dock under MAIN's canvas (docs/29-tasks/build/01 §6, TK23); a tour's stage is the dock of a tour context */}
            {active === MAIN && <TaskPanel />}
          </div>
        </div>
        {/* **Commit and Pin…**: over the page, for the tour the cover or the host chose it for */}
        <PinDialog />
        {/* **Ask for a Tour**: the dialog that builds the sentence for an agent, over the page as well */}
        <AskDialog />
      </ReactFlowProvider>
    </TooltipProvider>
  );
}
