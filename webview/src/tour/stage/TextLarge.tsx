import { useEffect } from "react";
import { createPortal } from "react-dom";

import type { Beat, NextState } from "@vnoc/shared/tourWriting.ts";
import type { StepView, TourStop, TourView } from "@vnoc/shared/tours.ts";
import { type Look, notWrittenSentence, positionWords, textLargeEscape } from "../layout.ts";
import { Foot } from "./Foot.tsx";
import { Rich } from "./Rich.tsx";

/**
 * The step's text, large (docs/39 §3b): a dialog over the page, drawn as the diagram's large view is (`Rich.tsx`'s `Enlarged`; Esc, ✕ or a click outside closes it). Only the step's content: its
 * title and its text in a column (the grey bars and their sentence for a step that is not written), then a bar with where the step is and the stage's own foot. It draws the step the stage
 * draws, so a move shows the new step in it.
 */
export function TextLarge(p: { view: TourView; stop: TourStop; step: StepView; look: Look; beat: Beat; next: NextState; onJump: (stop: string) => void; onMove: (move: "next" | "prev") => void; onClose: () => void }) {
  const { view, stop, step, look } = p;
  // `Esc` closes this and nothing under it; a diagram opened above (its own handler comes later and closes it, once) is left to close first
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      if (textLargeEscape(document.querySelector('[data-part="diagram-large"]') !== null) === "leave") return;
      e.preventDefault();
      e.stopImmediatePropagation();
      p.onClose();
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [p.onClose]);

  return createPortal(
    // a click on the backdrop closes it; one that comes up from a diagram's large view (a portal inside this one) is not the backdrop's
    <div className="tour-overlay text-large-overlay" role="dialog" aria-label="The step's text" data-part="text-large" onClick={(e) => e.target === e.currentTarget && p.onClose()}>
      <div className="text-large-box">
        <button type="button" className="tour-overlay-close" aria-label="Close" title="Close" data-part="text-large-close" onClick={p.onClose}>
          ✕
        </button>
        <div className="text-large-scroll" data-part="text-large-scroll">
          <div className="text-large-column" data-part="text-large-text">
            {look.title && step.title && <h3 className="text-large-title">{step.title}</h3>}
            {look.bars ? (
              <>
                <div className="stage-bars" aria-hidden>
                  <i />
                  <i />
                  <i />
                </div>
                <p className="stage-sentence" data-part="not-written">
                  {notWrittenSentence(view, stop, p.beat)}
                </p>
              </>
            ) : (
              <Rich text={step.text} className="text-large-md" diagrams="fit" />
            )}
          </div>
        </div>
        <div className="text-large-bar" data-part="text-large-bar">
          <span className="stage-position" data-part="text-large-position">
            {positionWords(view)}
          </span>
          <Foot view={view} next={p.next} onJump={p.onJump} onMove={p.onMove} />
        </div>
      </div>
    </div>,
    document.body,
  );
}
