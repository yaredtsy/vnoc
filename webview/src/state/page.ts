// Which page this is: the canvas, the docs tab beside an editor, or the browser's code editor (`data-mode` on the root; the STRUCTURE view is its own bundle and
// holds no drafts). The host keeps one list of drafts per page (docs/17-edit-in-canvas.md §8, 9.6), and one doc is edited on one page only.

import type { Page, PanelPage } from "@vnoc/shared/messages.ts";

const mode = document.getElementById("root")?.dataset.mode;
export const PAGE: Page = mode === "docs" ? "docs" : mode === "code" ? "code" : "canvas";
/** The one of the two pages a doc can be edited on that this is: docs are not edited in the code editor. */
export const PANEL: PanelPage = mode === "docs" ? "docs" : "canvas";
