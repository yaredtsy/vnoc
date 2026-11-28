// The webview's copy of the open tour (docs/26-tours/05-on-screen.md §5): what the host holds, as it sent it. Read-only here: the place moves by `tourGo` through the
// host, and the host sends the view back. Nothing is kept that the host does not have.

import { create } from "zustand";

import type { TourId, TourUnreadable, TourView } from "@vnoc/shared/tours.ts";
import { on, request } from "../host.ts";
import { overtaken } from "./overtaken.ts";

interface Held {
  id: TourId | null;
  view: TourView | TourUnreadable | null;
}

export const useTour = create<Held>(() => ({ id: null, view: null }));

/** How many `tour` events this page has had, and the number of the last one of each tour: a read the page asked for before an event came is older than it. */
let events = 0;
const lastEvent = new Map<TourId, number>();

on("tour", ({ id, view }) => {
  events++;
  if (id !== null) lastEvent.set(id, events);
  useTour.setState({ id, view });
});

/** Asks the host for a tour: it answers from what it holds when that is the open tour. An answer for a tour that is not the one wanted any more is dropped, and so is one that a `tour` event overtook. */
export function loadTour(id: TourId, still: () => boolean): void {
  const asked = events;
  const wanted = () => still() && !overtaken(asked, lastEvent.get(id));
  request("tour", { id }).then(
    (view) => wanted() && useTour.setState({ id, view }),
    (e: Error) => wanted() && useTour.setState({ id, view: { unreadable: e.message } }),
  );
}

/** The moves are sent one after the other: each is made against the place the one before left (`next`, `next`), and two sent together are two requests that can overtake each other. */
let moves: Promise<unknown> = Promise.resolve();

/** A move for the core, by the host: `next`, `prev`, `cover`, `end`, or a jump to a stop (`s4`). The view comes back as the host's `tour` event. */
export function go(id: TourId, move: string): void {
  moves = moves.then(() => request("tourGo", { id, move }).catch(() => {}));
}

/** A move first, then `then` (after the core has made it): a tour opened at a stop or at the cover (the second view of the TOURS list) is moved there before its context opens, so the view the host asks for is already there. */
export function goThen(id: TourId, move: string, then: () => void): void {
  moves = moves.then(() => request("tourGo", { id, move }).catch(() => {})).then(then);
}

/** ■ Stop: the core writes the halt (the agent answers it at its next command); the host asks for the tour again, and the view's state says `stopping`. */
export function halt(id: TourId): void {
  void request("tourHalt", { id }).catch(() => {});
}
