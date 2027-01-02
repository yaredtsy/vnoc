import { listedSites, siteChoice } from "@vnoc/shared/calls.ts";
import type { CallTreeNode, Range } from "@vnoc/shared/messages";

import { fileIn } from "./inFolder.ts";
import type { Pieces } from "./index.ts";
import { nodeCommands } from "./nodes.ts";

// Where a call is made: its sites.

type Site = { path: string; range: Range };

export function callCommands(pieces: Pieces) {
  const { editor } = pieces;
  const { openAt } = nodeCommands(pieces);

  /**
   * Go to Call Site when a call has several sites (04 §2.1): a list with the line, the file and the line's own text; **moving through it previews each site** in the editor beside the
   * canvas (the keyboard stays in the list), as Go to References does; picking one goes there for good, dismissing the list leaves the editor as it was. Resolves when the list is
   * shown, not when a site is picked.
   */
  async function pickCallSite(sites: Site[]): Promise<void> {
    if (!editor.folder) throw new Error("Open a folder first.");
    const lineText = async (file: string, line: number) => {
      try {
        const doc = await editor.files.open(fileIn(editor.folder, file));
        return doc.text({ start: { line, character: 0 }, end: { line: line + 1, character: 0 } });
      } catch {
        return "";
      }
    };
    const items = await Promise.all(sites.map(async (site) => ({ site, ...siteChoice({ ...site.range, path: site.path }, null, await lineText(site.path, site.range.start.line)) })));
    const go = (site: Site, how?: { keepFocus?: boolean }) => void openAt(site.path, site.range, how).catch(() => {});
    void editor.dialogs
      .pick(items, { title: "Go to Call Site", match: ["detail"], onActive: (item) => go(item.site, { keepFocus: true }) })
      .then((picked) => picked && go(picked.site))
      .catch((e) => editor.log(String((e as Error).message ?? e)));
  }

  /** Go to Call Site (08 §3): one site goes there; several are a list that previews each. A call whose sites name no file of the project has nowhere to go. */
  async function goToCallSite(node: CallTreeNode | undefined): Promise<void> {
    const sites = node ? listedSites(node).map((site) => ({ path: site.path, range: { start: site.start, end: site.end } })) : [];
    if (sites.length === 0) throw new Error("This call has no site to go to: its calls are not loaded yet, or none is in a file of the project.");
    if (sites.length === 1) return openAt(sites[0].path, sites[0].range);
    return pickCallSite(sites);
  }

  return { pickCallSite, goToCallSite };
}
