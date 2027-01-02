// The page's side of the host's copy of the drafts (docs/17-edit-in-canvas.md E6, §7, 9.5c). It tells the host its whole list of drafts as they change, and when it
// starts it asks for the host's copy and keeps the newer of the two. What counts as a change, and which is newer, are the rules in `draftRules.ts`.

import { fromCopy } from "@vnoc/shared/drafts.ts";
import type { Draft } from "@vnoc/shared/messages.ts";

import { post, request } from "../host.ts";
import { feedFor, startDrafts } from "./draftRules.ts";
import { useDrafts } from "./drafts.ts";
import { earlierLoads, pageLoad } from "./loads.ts";
import { PAGE } from "./page.ts";

/** Typing reaches the host at most this long after a keystroke: what a closed tab or a killed browser can lose. */
export const TYPING_MS = 400;

let timer: ReturnType<typeof setTimeout> | undefined;
/** the host's copy was asked for and has answered: until then nothing is sent, as what is sent would replace what is about to be read */
let ready = false;
/** something changed that the host has not been told */
let pending = false;
/** the drafts are being set from the host's copy: that is not a change to tell it of */
let adopting = false;

/** Tells the host the whole list now. */
function send(by: string = pageLoad): void {
  clearTimeout(timer);
  timer = undefined;
  if (!ready) return void (pending = true);
  pending = false;
  post({ type: "drafts", page: PAGE, drafts: Object.values(useDrafts.getState().drafts), by });
}

/**
 * Starts telling the host this page's drafts, and takes its copy. `showTaken`: shows what the drafts that came from the host hold, which each page does in its
 * own way.
 */
export function startDraftFeed(showTaken: (taken: readonly Draft[]) => void): void {
  useDrafts.subscribe((state, before) => {
    if (adopting) return;
    const feed = feedFor(before.drafts, state.drafts);
    if (feed === "now") send();
    else if (feed === "later") {
      pending = true;
      // not started again by a later keystroke: none waits longer than this
      timer ??= setTimeout(send, TYPING_MS);
    }
  });

  // A page that is hidden or going away sends what typing was still waiting to send. Best effort: a panel that is closed may not get to run these. A frame that
  // loses the keyboard sends it too: the browser's shell takes a frame away, with a click on its ✕, before the frame is told that it goes.
  const flush = () => pending && send();
  document.addEventListener("visibilitychange", () => document.visibilityState === "hidden" && flush());
  window.addEventListener("pagehide", flush);
  window.addEventListener("blur", flush);

  // Asked once when the page starts, as `dirtyFiles` is (an event sent before a new page listens is lost). Its own saved drafts (a reload of its frame keeps them) and the
  // host's copy may differ: another tab had the project in between. `startDrafts` says which is kept.
  const kept = new Set(Object.keys(useDrafts.getState().drafts));
  request("drafts", { page: PAGE }).then(
    ({ drafts, by }) => {
      const own = useDrafts.getState().drafts;
      const next = startDrafts({ own, kept, theirs: fromCopy(drafts), by, loads: [...earlierLoads, pageLoad] });
      ready = true;
      const taken = Object.values(next.drafts).filter((d) => own[d.key] !== d);
      showTaken(taken);
      adopting = true;
      useDrafts.setState({ drafts: next.drafts });
      adopting = false;
      // the host's own copy is said back as it came, by whoever wrote it: nothing changes there, and the browser's shell knows that this page holds drafts
      if (next.send === "own") send();
      else if (pending) send();
      else if (drafts.length > 0) send(by);
    },
    () => {
      ready = true;
      flush();
    },
  );
}
