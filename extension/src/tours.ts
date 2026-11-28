import * as path from "path";

import type { Events } from "@vnoc/shared/messages";
import type { ContextId, ContextState, Intent, Session } from "@vnoc/shared/session.ts";
import { isWriting, statusBarText, toAnnounce } from "@vnoc/shared/tourWriting.ts";
import type { AsWritten, Place, StopId, TourCallsAnswer, TourCoreRequests, TourHaltAnswer, TourId, TourMove, TourPinAnswer, TourPinParams, TourRow, TourUnreadable, TourView } from "@vnoc/shared/tours.ts";

import { askUntilAnswered } from "./askAgain.ts";

// The host's holder of tours (docs/26-tours/05-on-screen.md §5, §6). It asks the core, holds the open tour's `TourView` with its place, passes it to the pages, and sets
// the tour context's selection from the place. It computes nothing about a tour (P1): which stop is current, what comes next, whether anything changed are the core's
// answers. No `vscode` in this file: what the host gives it is in `ToursDeps`, so the decisions can be tested with `node --test`.

/** How often the open tour is asked for again when `.vnoc/` is above the opened folder (open check 11): the core answers from two files' lengths and times. */
export const REREAD_MS = 2000;

/** How often the open tour is asked for again while it is being written: `quiet` ("no news") is the file's age, and nothing changes in a file nobody writes, so no `vnoc/toursChanged` says it. */
export const QUIET_CHECK_MS = 30_000;

/** What the holder needs from the host. */
export interface ToursDeps {
  /** a request to the core about tours (`TourCoreRequests` has each method's params and answer) */
  request<M extends keyof TourCoreRequests>(method: M, params: TourCoreRequests[M]["params"]): Promise<TourCoreRequests[M]["result"]>;
  session(): Session;
  /** an intent for a context of the session */
  dispatch(intent: Intent, context: ContextId): void;
  /** to every open page */
  emit<E extends "tours" | "tour" | "tourCounts" | "tourDialog" | "tourAskDialog" | "toursWaiting">(name: E, data: Events[E]): void;
  /** `.vnoc/` is above the opened folder (`vnocIsAbove`): the host's file watcher cannot see it */
  vnocAbove(): boolean;
  /** waits `ms` (the host's timer) */
  sleep(ms: number): Promise<void>;
  /** runs `run` every `ms` until stopped */
  every(ms: number, run: () => void): { stop(): void };
  log(text: string): void;
  /** the status bar item: its text, or null to hide it (`▶ Tour 3/10`, design 04 §6). A click on it shows the canvas */
  statusBar(text: string | null): void;
  /** the one notification (W11): a tour started being written and it was not opened for the reader. It has **Open Tour**; nothing opens by itself */
  announce(row: TourRow): void;
  /** the suite's trail of what the holder asked the core and told the pages (`stageTrail`): a tour, and what happened to it. Not given outside the test api */
  trail?(tour: TourId, what: string): void;
  /** the canvas is open and in front, whatever its active context is */
  canvasVisible(): boolean;
  /** makes the tour the window's tour context, active, at the cover (W11: the canvas is visible and the window has no tour open) */
  open(row: TourRow): void;
}

/**
 * What a tour that appears and is being written does (W11, design 02 frame 2, design 05 §5): `open` its context when the canvas is visible and no tour is open; else `notify`, once per
 * tour, whatever the canvas shows (a second tour while one is open is announced, and the open tour stays).
 */
export type Appearance = "open" | "notify";

export function appearance(canvas: { visible: boolean; tourOpen: boolean }): Appearance {
  return canvas.visible && !canvas.tourOpen ? "open" : "notify";
}

/** The ids of the rows a list can ask the core to check: the ones that can be read, each once (a shared tour and its private copy are two rows with one id). */
export function readableIds(rows: readonly TourRow[]): TourId[] {
  return [...new Set(rows.filter((r) => r.readable).map((r) => r.id))];
}

// ── the decisions that need no host ──────────────────────────────────────────────────────────────────────────────────────

/**
 * What `vnoc/toursChanged { ids }` makes the holder ask again: the open tour when it is named, and the list whenever one was held (any tour may be a row of it). A
 * change to a tour nobody has open and no page listed asks nothing.
 */
export function whatToAsk(ids: readonly TourId[], open: TourId | null, listHeld: boolean): { tour: boolean; list: boolean } {
  return { tour: open !== null && ids.includes(open), list: listHeld };
}

/**
 * Whether `.vnoc/` is above the opened folder: V-NOC's folder is at the git root, and the host's watcher only sees what is below the folder that was opened. So it is
 * when the git root is a folder above the opened one. Unknown until the core has said where the git root is (the first structure): not above.
 */
export function vnocIsAbove(openedFolder: string | undefined, gitRoot: string | undefined): boolean {
  if (!openedFolder || !gitRoot) return false;
  const way = path.relative(gitRoot, openedFolder);
  return way !== "" && !way.startsWith("..") && !path.isAbsolute(way);
}

/** The open tour is asked for again every `REREAD_MS` only while one is open and the watcher cannot see its files. */
export const shouldPoll = (open: boolean, vnocAbove: boolean): boolean => open && vnocAbove;

/** The open tour is asked for again every `QUIET_CHECK_MS` only while it is being written (`writing` or `stopping`): that is when a tour can go quiet. */
export const shouldCheckQuiet = (openState: TourView["state"] | null): boolean => openState !== null && isWriting({ state: openState });

/**
 * The key of the node the tour context selects for a place the host holds: the current stop's (`place.stop`, the core's), the first stop's at the cover and at the end.
 * `null` when that stop has no node in the tree (planned, or gone).
 */
export function selectionKey(view: TourView): string | null {
  const stop = view.place.stop === null ? view.stops[0] : view.stops.find((s) => s.id === view.place.stop);
  return stop?.key ?? null;
}

/**
 * One row of Open Tour…'s QuickPick (design 02 frame 10), in the core's own words and in its order: the label is the tour's title (its id for a tour that cannot be
 * read), the description the row's second line (`words`: the state word and the size), the detail the question the tour answers, or why it cannot be read.
 */
export function pickItem(row: TourRow): { label: string; description: string; detail?: string; row: TourRow } {
  // a tour on the node the picker was opened for says why (`on.words`: `starts here`, `stops 2 and 4 of 4`, `3 stops inside`), then what the row says of the tour
  return { label: row.title ?? row.id, description: row.on ? `${row.on.words} · ${row.words}` : row.words, detail: row.readable ? row.question : row.problem, row };
}

/** The context of the session that shows a tour: at most one. */
export const tourContext = (s: Session): ContextState | undefined => s.order.map((id) => s.contexts[id]).find((c) => c.kind === "tour");

// ── the holder ───────────────────────────────────────────────────────────────────────────────────────────────────────────

type Answer = TourView | TourUnreadable;

/**
 * The tour a window shows, as the core last said it. One of these lasts from the context opening to its closing: a read that was asked of an earlier opening of the same tour is
 * not this one's (it is told by the object, not by the id).
 */
interface Open {
  id: TourId;
  /** null until the first read is taken */
  view: Answer | null;
  raw: string;
  /** a place the core gave (a move's answer, `vnoc/tourPlaceChanged`) while no view was held: the first view is drawn with it */
  kept: Place | null;
  /** the read in flight: how the moves stood when it was sent, and who waits for it (`refresh`) */
  reading: { seq: number; moving: boolean; waiters: (() => void)[] } | null;
  /** a read is wanted after the one in flight (and when no move is in flight) */
  again: boolean;
  /** who waits for the next read that is sent (`refresh` asked while one was in flight) */
  next: (() => void)[];
  /** the pages' `get`s, waiting for the first view: it comes, or the read fails, or the tour closes */
  views: { done(): void; fail(e: unknown): void }[];
}

export class Tours {
  /** the tour a window shows, as the core last said it */
  private open: Open | null = null;
  /** per tour: the moves asked of the core and not answered (one token each), and a number that changes whenever a move is asked, answered, failed or told (`placeChanged`) */
  private moving = new Map<TourId, Set<object>>();
  private moved = new Map<TourId, number>();
  /** per tour: the last move asked, so that the next is sent after it */
  private moves = new Map<TourId, Promise<unknown>>();
  /** counts the core's starts: what was asked of an earlier core is not counted, and an answer of its own is not taken */
  private core = 0;
  /** the plain list, once a page asked for it: the core's order, held so that a change can send it again */
  private rows: TourRow[] | null = null;
  /** the ids of the last list, for the tours that appear: null until a list was held (a window that starts with tours announces none of them) */
  private known: Set<TourId> | null = null;
  /** the tours the notification was shown for: once per tour */
  private announced = new Set<TourId>();
  /** how many tours pass through each node (`vnoc/tourCounts`), as the core last said; null until asked. Asked again on `toursChanged` and `indexChanged` (the keys are the structure's) */
  private counts: { counts: Record<string, number>; raw: string } | null = null;
  /** the tour **Commit and Pin…** was chosen for, until a page takes it (a page that is not started yet cannot hear the event) */
  private dialog: { id: TourId; title: string | null } | null = null;
  /** where **Ask for a Tour…** was chosen, until a page takes it (as `dialog`) */
  private asking: { key?: string; tour?: TourId } | null = null;
  private poll: { stop(): void } | undefined;
  private quietCheck: { stop(): void } | undefined;
  /** the last text given to the status bar item (undefined: none yet), so that it is told only what changed */
  private status: string | null | undefined;

  private readonly host: ToursDeps;
  private disposed = false;

  constructor(host: ToursDeps) {
    this.host = host;
  }

  /**
   * A request to the core that is asked again, every 2 s with no cap, while the core says to ask again and `wanted` holds (`askAgain.ts`). While it waits the pages are given the
   * core's words (`toursWaiting`), to draw as a quiet line.
   */
  private ask<M extends keyof TourCoreRequests>(method: M, params: TourCoreRequests[M]["params"], wanted: () => boolean = () => true): Promise<TourCoreRequests[M]["result"]> {
    return askUntilAnswered(() => this.host.request(method, params), () => !this.disposed && wanted(), {
      sleep: (ms) => this.host.sleep(ms),
      waiting: (words) => this.host.emit("toursWaiting", { words }),
    });
  }

  /** The tour the window shows now, from the session; the pages and the core are told when it changed. Called after every change of the session, and once at the start. */
  sync(): void {
    const want = tourContext(this.host.session())?.tour ?? null;
    const have = this.open?.id ?? null;
    if (want === have) return;
    if (have !== null) void this.tell(have, false);
    if (this.open) this.end(this.open);
    this.open = want === null ? null : { id: want, view: null, raw: "", kept: null, reading: null, again: false, next: [], views: [] };
    this.recheck();
    this.showStatus();
    this.checkQuiet();
    if (want === null) return this.host.emit("tour", { id: null, view: null });
    void this.tell(want, true).then(() => this.refresh(want));
  }

  /** The 2-second re-read is on or off by whether a tour is open and `.vnoc/` is above the opened folder; asked again when the git root becomes known. */
  recheck(): void {
    const want = shouldPoll(this.open !== null, this.host.vnocAbove());
    if (want && !this.poll) this.poll = this.host.every(REREAD_MS, () => (this.open ? void this.refresh(this.open.id) : undefined));
    if (!want && this.poll) {
      this.poll.stop();
      this.poll = undefined;
    }
  }

  /** The list, asked once at the start so that tours that appear later are known as new (and `toursChanged` always has a list to ask again for). Nothing is announced for what is there. */
  start(): void {
    void this.list().catch((e) => this.host.log(`vnoc/tours: ${String((e as Error).message ?? e)}`));
    void this.askCounts();
  }

  /** **Commit and Pin…** was chosen for a tour (the row's menu, the **Pin** message): the pages are told, and one that starts later finds it with `takeDialog`. */
  askDialog(id: TourId, title: string | null): void {
    this.dialog = { id, title };
    this.host.emit("tourDialog", { id, title });
  }

  /** **Ask for a Tour…** was chosen (`＋`, a node's menu, a row's **Ask for a New Tour**): the pages are told, and one that starts later finds it with `takeAsk`. `key` is a node, `tour` a row's tour. */
  askForm(from: { key?: string; tour?: TourId }): void {
    this.asking = from;
    this.host.emit("tourAskDialog", from);
  }

  /** Where the ask dialog was asked for and no page has taken, once. */
  takeAsk(): { key?: string; tour?: TourId } | null {
    const taken = this.asking;
    this.asking = null;
    return taken;
  }

  /** The tour the dialog was asked for and no page has taken, once. */
  takeDialog(): { id: TourId; title: string | null } | null {
    const taken = this.dialog;
    this.dialog = null;
    return taken;
  }

  /** The page's `tourCounts`: what the host holds, asked for if nothing has been yet. */
  async countsOf(): Promise<{ counts: Record<string, number> }> {
    if (this.counts === null) await this.askCounts();
    return { counts: this.counts?.counts ?? {} };
  }

  /** `vnoc/indexChanged`: the structure's keys moved, and the counts are by key. Asked also when none are held yet (the first ask may still be waiting for the first build). */
  indexChanged(): void {
    void this.askCounts();
  }

  /** Asks the core for the counts; the pages are told only when the answer is not the one they have. A failure keeps what was held (the core is restarting, or not ready). */
  private async askCounts(): Promise<void> {
    try {
      const answer = await this.ask("vnoc/tourCounts", undefined);
      const raw = JSON.stringify(answer.counts);
      if (raw === this.counts?.raw) return;
      this.counts = { counts: answer.counts, raw };
      this.host.emit("tourCounts", { counts: answer.counts });
    } catch (e) {
      this.host.log(`vnoc/tourCounts: ${String((e as Error).message ?? e)}`);
    }
  }

  /** The core started again: it does not know a window shows a tour. Told again, and the tour asked for again (the core's answer may differ: the files were read anew). */
  restarted(): void {
    if (this.counts !== null) void this.askCounts();
    // what the old core was asked is not counted, and nothing it was asked holds a move or a read up
    this.core++;
    this.moving.clear();
    this.moves.clear();
    const open = this.open;
    if (!open) return;
    if (open.reading) open.next.push(...open.reading.waiters);
    open.reading = null;
    open.again = false;
    void this.tell(open.id, true).then(() => this.refresh(open.id));
  }

  /** `vnoc/toursChanged`. */
  toursChanged(ids: readonly TourId[]): void {
    const ask = whatToAsk(ids, this.open?.id ?? null, this.rows !== null);
    void this.askCounts(); // any tour may have gone or come: the counts are of all of them
    if (ask.tour && this.open) void this.refresh(this.open.id);
    if (ask.list) void this.list();
  }

  /** `vnoc/tourPlaceChanged`: the place of a tour moved from outside. Taken for the open tour; a tour that is not on screen is not opened. */
  placeChanged(id: TourId, place: Place): void {
    this.host.trail?.(id, `the core's tourPlaceChanged: ${place.at}${this.open?.id === id ? "" : " (not the open tour: ignored)"}`);
    this.bump(id);
    if (this.open?.id !== id) return;
    this.setPlace(this.open, place);
    // the notice may be older than a move the core made since, or newer than the last read: the core's word is asked for, once
    void this.refresh(id);
  }

  /**
   * The page's `tours`: the core's list. The plain list is held, and sent again when the core says a tour changed. It is asked with `check`: the ids of the rows held, so their
   * `words` say `changed` when the core's check says so (rung 1 or 2 answers: nothing is read for a tour no file of which changed). The first list in a window holds no rows and
   * asks twice: plain (sent at once), then with the ids it answered (the same, with the check). A tour the list did not have yet is checked at the next list. With `on` (a
   * structure key) it is the tours on that node, and nothing is held.
   */
  async list(params?: { on?: string; check?: TourId[] }): Promise<TourRow[]> {
    if (params?.on !== undefined) return (await this.ask("vnoc/tours", { on: params.on, ...(params.check ? { check: params.check } : {}) })).tours;
    const checked = new Set(params?.check ?? readableIds(this.rows ?? []));
    const ask = async (ids: Set<TourId>) => (await this.ask("vnoc/tours", ids.size > 0 ? { check: [...ids] } : undefined)).tours;
    let tours = await ask(checked);
    const unchecked = readableIds(tours).filter((id) => !checked.has(id));
    if (unchecked.length > 0) {
      this.publish(tours);
      tours = await ask(new Set(readableIds(tours)));
    }
    this.publish(tours);
    return tours;
  }

  /** **Check All Tours**: every tour is checked anew (`vnoc/tours { check_all }`, asked again while the core says to), and the rows it answered are what the pages draw; the core's one sentence of what it found goes with them. */
  async checkAll(): Promise<{ tours: TourRow[]; words: string | undefined }> {
    const { tours, words } = await this.ask("vnoc/tours", { check_all: true });
    this.publish(tours);
    return { tours, words };
  }

  private publish(tours: TourRow[]): void {
    this.rows = tours;
    this.notice(tours);
    this.host.emit("tours", { tours });
  }

  /** The page's `tourCode`: one stop as it was written (`vnoc/tourCode`), `null` when the core has none to give. */
  async code(id: TourId, stop: StopId): Promise<AsWritten | null> {
    return this.ask("vnoc/tourCode", { id, stop });
  }

  /** The page's `tourPin`: a dry one (why the tour is not pinned) is asked again while the core says to; a commit is asked once and its refusal is the user's. */
  async pin(params: TourPinParams): Promise<TourPinAnswer> {
    return params.dry ? this.ask("vnoc/tourPin", params) : this.host.request("vnoc/tourPin", params);
  }

  /** The page's `tourCalls`: the calls of the tour's written stops that are not on it (`vnoc/tourCalls`). */
  async calls(id: TourId): Promise<TourCallsAnswer> {
    return this.host.request("vnoc/tourCalls", { id });
  }

  /**
   * A tour that was not in the last list and is being written, once (W11): with the canvas visible and no tour open it becomes the window's tour context, at the cover; otherwise it is
   * announced, whatever the canvas shows. Nothing already open is replaced.
   */
  private notice(tours: TourRow[]): void {
    const fresh = toAnnounce(tours, this.known, this.announced);
    this.known = new Set(tours.map((r) => r.id));
    let tourOpen = tourContext(this.host.session()) !== undefined;
    for (const row of fresh) {
      this.announced.add(row.id);
      const what = appearance({ visible: this.host.canvasVisible(), tourOpen });
      if (what === "open") {
        tourOpen = true; // the next one of this list finds a tour open
        this.host.open(row);
      } else if (what === "notify") this.host.announce(row);
    }
  }

  /** The status bar item: `▶ Tour 3/10` while a tour is open (the agent's words after it while it writes), nothing when none is. Told only when the text changed. */
  private showStatus(): void {
    const open = this.open;
    const view = open?.view && "stops" in open.view ? open.view : null;
    const text = open === null ? null : view === null ? "▶ Tour" : statusBarText(view);
    if (text === this.status) return;
    this.status = text;
    this.host.statusBar(text);
  }

  /** The open tour is asked for again every 30 s while it is being written (see `QUIET_CHECK_MS`); the timer stops when it is finished or stopped, or closed. */
  private checkQuiet(): void {
    const view = this.open?.view;
    const want = shouldCheckQuiet(view && "stops" in view ? view.state : null);
    if (want && !this.quietCheck) this.quietCheck = this.host.every(QUIET_CHECK_MS, () => (this.open ? void this.refresh(this.open.id) : undefined));
    if (!want && this.quietCheck) {
      this.quietCheck.stop();
      this.quietCheck = undefined;
    }
  }

  /** ■ Stop: the core writes the halt, and the tour is asked for again, so the state says `stopping` at once. What the agent does with it is the core's (`stopped` comes when it answers). */
  async halt(id: TourId): Promise<TourHaltAnswer> {
    const answer = await this.host.request("vnoc/tourHalt", { id });
    if (this.open?.id === id) await this.refresh(id);
    return answer;
  }

  /**
   * The page's `tour`: what the host holds when that is the open tour. While the host holds no view yet it waits for its own read (it sends none of its own) and gives what the host
   * holds when that is taken; a read that fails makes it fail. A tour that is not open, or that closes meanwhile, is the core's answer.
   */
  async get(id: TourId): Promise<Answer> {
    const open = this.open;
    if (open?.id === id) {
      if (!open.view) await new Promise<void>((done, fail) => open.views.push({ done, fail }));
      if (this.open === open && open.view) return open.view;
    }
    return this.ask("vnoc/tour", { id });
  }

  /**
   * The page's `tourGo`: the core makes the move; the place it answers is taken as the place. The moves of a tour are sent one after the other, whoever asks (each is made against the
   * place the one before left, and two sent together can be answered in the other order); one that fails lets the next go.
   */
  go(id: TourId, move: TourMove): Promise<Place> {
    const token = {};
    const set = this.moving.get(id) ?? new Set<object>();
    this.moving.set(id, set);
    set.add(token);
    this.bump(id);
    const core = this.core;
    const made = (this.moves.get(id) ?? Promise.resolve()).then(() => this.makeMove(id, move, core));
    const tail = made.then(
      () => undefined,
      () => undefined,
    );
    this.moves.set(id, tail);
    const finished = () => {
      this.moving.get(id)?.delete(token);
      if (this.moves.get(id) === tail) this.moves.delete(id);
      if (this.moving.get(id)?.size === 0) this.moving.delete(id);
      this.bump(id);
      const open = this.open;
      if (open?.id === id && open.again && !open.reading && this.moving.get(id) === undefined) this.startRead(open);
    };
    return made.finally(finished);
  }

  private async makeMove(id: TourId, move: TourMove, core: number): Promise<Place> {
    // a move that waited behind one the old core never answered is not sent to the new one: it was asked of the core that went
    if (core !== this.core) throw new Error("the core started again before the move was sent");
    this.host.trail?.(id, `vnoc/tourGo asked: ${move}`);
    let place: Place;
    try {
      place = await this.host.request("vnoc/tourGo", { id, move });
    } catch (e) {
      this.host.trail?.(id, `vnoc/tourGo ${move} failed: ${(e as Error).message}`);
      throw e;
    }
    this.host.trail?.(id, `vnoc/tourGo ${move} answered: ${place.at}`);
    this.bump(id);
    if (this.open?.id === id && core === this.core) this.setPlace(this.open, place);
    return place;
  }

  /** The id of the open tour, for the suite's trail: `null` when none is open. */
  openId(): TourId | null {
    return this.open?.id ?? null;
  }

  /** The open tour as the pages were last sent it, for the test suite: `null` when none is open or nothing was answered yet. */
  heldTour(): Answer | null {
    return this.open?.view ?? null;
  }

  /** The window is going: the core is told the tour is not shown any more. */
  dispose(): void {
    this.disposed = true;
    this.poll?.stop();
    this.poll = undefined;
    this.quietCheck?.stop();
    this.quietCheck = undefined;
    this.host.statusBar(null);
    if (this.open) {
      void this.tell(this.open.id, false);
      this.end(this.open);
    }
    this.open = null;
  }

  // ── inside ──

  private async tell(id: TourId, open: boolean): Promise<void> {
    try {
      await this.host.request("vnoc/tourOpen", { id, open });
    } catch (e) {
      this.host.log(`vnoc/tourOpen ${id} ${open}: ${String((e as Error).message ?? e)}`);
    }
  }

  /**
   * Asks the core for the open tour and takes the answer; resolves when a read sent after this call has been taken. One read is in flight at a time: what asks meanwhile makes one more
   * after it (not one for each). A tour the core cannot find is shown as unreadable, with its words.
   */
  private refresh(id: TourId): Promise<void> {
    const open = this.open;
    if (!open || open.id !== id) return Promise.resolve();
    return new Promise((done) => {
      open.next.push(done);
      if (open.reading) open.again = true;
      else this.startRead(open);
    });
  }

  /** Sends the read: `open.reading` is empty. The moves as they stand are written down, to know at the answer whether a move came between. */
  private startRead(open: Open): void {
    const reading = { seq: this.moved.get(open.id) ?? 0, moving: this.moving.has(open.id), waiters: open.next };
    open.next = [];
    open.again = false;
    open.reading = reading;
    void this.read(open, reading);
  }

  private async read(open: Open, reading: NonNullable<Open["reading"]>): Promise<void> {
    const id = open.id;
    let answer: Answer;
    let failure: { error: unknown } | null = null;
    try {
      answer = await this.ask("vnoc/tour", { id }, () => this.open === open && open.reading === reading); // not the one in flight any more (the core started again): it does not ask the new core
    } catch (e) {
      failure = { error: e };
      answer = { unreadable: String((e as Error).message ?? e) };
    }
    // the tour closed (or opened again), or the core started again: this answer is not for what is shown
    if (this.open !== open || open.reading !== reading) return;
    open.reading = null;
    // a move asked, answered, failed or told since the read was sent (or in flight now) may have changed the place after the core read it: the read gives its content, and the place
    // held; the core is asked once more when no move is in flight
    const overlapped = reading.moving || reading.seq !== (this.moved.get(id) ?? 0) || this.moving.has(id);
    let given = answer;
    if (overlapped) {
      open.again = true;
      const held = open.kept ?? (open.view && "stops" in open.view ? open.view.place : null);
      if (held && "stops" in answer) given = { ...answer, place: held };
      this.host.trail?.(id, `a read was overlapped by a move: its content, with the place ${held?.at ?? "of its own"}`);
    }
    const waiting = open.views;
    open.views = [];
    this.take(given);
    for (const waiter of waiting) failure ? waiter.fail(failure.error) : waiter.done();
    for (const done of reading.waiters) done();
    if (open.again && !this.moving.has(id)) this.startRead(open);
  }

  /** A place the core gave: it is the view's, or, while no view is held, kept for the first. */
  private setPlace(open: Open, place: Place): void {
    const view = open.view;
    if (view && "stops" in view) this.take({ ...view, place });
    else if (!view) open.kept = place;
  }

  /** A move (asked, answered, failed or told) of the tour: a read that was sent before it, and answers after, does not decide the place. */
  private bump(id: TourId): void {
    this.moved.set(id, (this.moved.get(id) ?? 0) + 1);
  }

  /** The open tour is not shown any more: nobody waits for it. A `get` that waited is the core's answer. */
  private end(open: Open): void {
    const waiting = [...(open.reading?.waiters ?? []), ...open.next];
    open.reading = null;
    open.next = [];
    open.again = false;
    const views = open.views;
    open.views = [];
    for (const done of waiting) done();
    for (const view of views) view.done();
  }

  /** The answer is what the pages draw. One that is the same text as the last (a re-read that found nothing) sends nothing. After it, the selection follows the place. */
  private take(answer: Answer): void {
    const open = this.open;
    if (!open) return;
    const raw = JSON.stringify(answer);
    if (raw === open.raw) return;
    open.view = answer;
    open.raw = raw;
    open.kept = null;
    this.host.trail?.(open.id, `told the pages: ${"place" in answer ? `place ${answer.place.at}` : "a tour that cannot be read"}`);
    this.select(answer);
    this.checkQuiet();
    this.showStatus();
    this.host.emit("tour", { id: open.id, view: answer });
  }

  /** The tour context's selection is the current stop's node: the ring, the heavy edges and the docs panel follow it as they follow any selection. */
  private select(answer: Answer): void {
    const context = tourContext(this.host.session());
    if (context && "stops" in answer) this.host.dispatch({ type: "tourSelect", key: selectionKey(answer) }, context.id);
  }
}
