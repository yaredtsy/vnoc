import type { PickItem } from "@vnoc/host/editor.ts";

/** The rows of a list that a typed text leaves, by their index: those whose label, or a field of `match`, has it; a heading only while rows below it are left. */
export function filterRows(items: PickItem[], query: string, match: ("description" | "detail")[]): number[] {
  const wanted = query.trim().toLowerCase();
  const fits = (item: PickItem) => wanted === "" || [item.label, ...match.map((field) => item[field])].some((text) => text?.toLowerCase().includes(wanted));
  const rows: number[] = [];
  let heading: number | undefined;
  items.forEach((item, at) => {
    if (item.heading) heading = at;
    else if (fits(item)) {
      if (heading !== undefined) rows.push(heading);
      heading = undefined;
      rows.push(at);
    }
  });
  return rows;
}
