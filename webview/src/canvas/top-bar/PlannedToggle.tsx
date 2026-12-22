import { useEffect } from "react";

import { BarButton } from "@/components/BarButton.tsx";
import { on, post } from "../../host.ts";
import { setPlannedShown, usePlannedShown } from "../../state/plannedShown.ts";

/** Draws the plan on the code, or only the code (docs/29-tasks/screens/02 §7): pressed, with a filled check, while the planned nodes are shown. */
export function PlannedToggle() {
  const shown = usePlannedShown((s) => s.shown) === true;
  const label = shown ? "Planned nodes: shown" : "Planned nodes: hidden";
  // the extension's test suite cannot see the bar or click it: it reads what was drawn and sends the click
  useEffect(() => post({ type: "plannedSwitch", pressed: shown, label }), [shown, label]);
  useEffect(() => on("viewCommand", ({ name }) => void (name === "plannedClick" && setPlannedShown(!shown))), [shown]);
  return <BarButton icon={shown ? "pass-filled" : "circle-large-outline"} label={label} aria-pressed={shown} data-part="planned-toggle" onClick={() => setPlannedShown(!shown)} />;
}
