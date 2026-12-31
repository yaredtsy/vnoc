import * as vscode from "vscode";

import { wantedCalls, wantedOnScreen } from "@vnoc/shared/calls.ts";
import { CallScheduler } from "@vnoc/shared/callScheduler.ts";
import { loadingLanguages, loadsFirst } from "@vnoc/shared/languages.ts";
import type { CallTreeResult, TreeNode } from "@vnoc/shared/messages";
import type { Session } from "@vnoc/shared/session.ts";
import { askUntilAnswered, saysUntrusted, wordsOf } from "@vnoc/host/askAgain.ts";
import type { Core } from "./core";
import { TrustNotice } from "@vnoc/host/trustNotice.ts";

/** What happened to the call trees, for the window suite (`callTreeLog`): a state change, a tree, a reset. */
export type CallLogEntry =
  | { kind: "state"; key: string; state: "loading" | "failed" | "idle"; message?: string }
  | { kind: "tree"; key: string; revision: number; epoch?: number }
  | { kind: "dropped"; key: string }
  | { kind: "probe"; key: string; count: number; revision: number }
  | { kind: "probeDropped"; key: string }
  | { kind: "reset" };

export interface CallTreeEvents {
  /** a tree arrived: tell the open canvases (and the session, which drops what no longer resolves) */
  tree(key: string, result: CallTreeResult): void;
  /** the host's work on this entry changed: the canvases draw spinners and failures from it */
  state(key: string, state: "loading" | "failed" | "idle", message?: string): void;
  /** a probe answered: opening this function would show `count` call cards */
  probe(key: string, count: number, revision: number, epoch: number): void;
  /** the host dropped its probe of this function */
  probeDropped(key: string): void;
  /** the host dropped this tree: the canvases drop theirs */
  dropped(key: string): void;
  /** every tree is gone (the core restarted): the canvases drop theirs */
  reset(): void;
  /** a tree somebody opened was refused because the folder is not trusted, and it is to be said (`TrustNotice`): `message` is the core's sentence */
  untrusted(message: string): void;
}

/**
 * The call trees the host holds and the fetching of them (docs/16-ui-redesign/05-calls-as-nodes.md §2): the host asks for what the session has open
 * (`wantedCalls`), two at a time, cancels what stops being wanted and fetches a stale tree again when the code settles. The decisions are
 * `shared/callScheduler.ts`'s; this class gives it the core as its request and the timers as its clock, and tells the canvases what happened.
 * Trees are not saved: they are large and mean nothing after a restart.
 */
export class CallTrees {
  private readonly scheduler: CallScheduler;
  private readonly loading = new Set<string>();
  /** the keys whose last tree was refused for trust: that refusal has its own message */
  private readonly refused = new Set<string>();
  private readonly trust = new TrustNotice();
  private endProgress: (() => void) | undefined;
  private holdMs = 0;
  /** the cards to probe: on screen, with nothing known of their calls */
  private drawn: string[] = [];
  /** every function and class card on screen: the prefetch of the selected one is for these */
  private onScreen: string[] = [];
  private readonly core: Core;
  private readonly waiting = new Map<string, ((r: Settled) => void)[]>();
  /** what happened, newest last (the window suite reads it) */
  readonly log: CallLogEntry[] = [];

  constructor(core: Core, private readonly events: CallTreeEvents) {
    this.core = core;
    this.scheduler = new CallScheduler({
      clock: { setTimeout: (fn, ms) => setTimeout(fn, ms), clearTimeout: (handle) => clearTimeout(handle as NodeJS.Timeout) },
      fetch: async (key, signal) => {
        this.refused.delete(key);
        const click = this.trust.starts(key);
        if (this.holdMs > 0) await sleep(this.holdMs, signal); // the window suite makes the answer slow enough to cancel
        const source = new vscode.CancellationTokenSource();
        const cancel = () => source.cancel(); // `$/cancelRequest`: the core stops the work under it
        signal.addEventListener("abort", cancel);
        try {
          const result = await this.untilAnswered(() => core.request<CallTreeResult>("vnoc/callTree", { key }, source.token), signal);
          return { ...result, epoch: core.epoch };
        } catch (e) {
          // only here: a probe and a tour's counts are asked by the canvas itself, and their refusals show nothing
          if (saysUntrusted(e) && !signal.aborted) {
            this.refused.add(key);
            if (this.trust.refused(click)) this.events.untrusted(wordsOf(e));
          }
          throw e;
        } finally {
          signal.removeEventListener("abort", cancel);
          source.dispose();
        }
      },
      probe: async (key, signal) => {
        const source = new vscode.CancellationTokenSource();
        const cancel = () => source.cancel();
        signal.addEventListener("abort", cancel);
        try {
          return await this.untilAnswered(() => core.request<{ revision: number; count: number }>("vnoc/hasCalls", { key }, source.token), signal);
        } finally {
          signal.removeEventListener("abort", cancel);
          source.dispose();
        }
      },
      loadsFirst: (key) => this.loadsFirst(key),
      onProbe: (key, result) => {
        this.note({ kind: "probe", key, count: result.count, revision: result.revision });
        this.events.probe(key, result.count, result.revision, core.epoch);
      },
      onProbeDropped: (key) => {
        this.note({ kind: "probeDropped", key });
        this.events.probeDropped(key);
      },
      onTree: (key, result) => {
        this.note({ kind: "tree", key, revision: result.revision, epoch: result.epoch });
        this.events.tree(key, result);
        this.settle(key, { state: "idle", result });
      },
      onState: (key, state, message) => {
        this.note({ kind: "state", key, state, message });
        this.events.state(key, state, message);
        this.progress(key, state === "loading");
        if (state === "failed") this.settle(key, { state: "failed", message: message ?? "", untrusted: this.refused.has(key) });
      },
      onDropped: (key) => {
        this.note({ kind: "dropped", key });
        this.events.dropped(key);
      },
      onReset: () => {
        this.note({ kind: "reset" });
        this.loading.clear();
        this.endProgress?.();
        this.events.reset();
      },
    });
  }

  /** A request that is asked again while the core says to (the first build is still running) and the entry is still wanted (`signal` has not fired): the spinner stays, no failure is drawn. */
  private untilAnswered<T>(ask: () => Promise<T>, signal: AbortSignal): Promise<T> {
    return askUntilAnswered(ask, () => !signal.aborted, { sleep: (ms) => sleep(ms, signal) });
  }

  all(): Record<string, CallTreeResult> {
    return this.scheduler.all();
  }

  /** The language of this key when it loads its project first (`callTreeSeconds`), else null. */
  private loadsFirst(key: string): string | null {
    return loadsFirst(loadingLanguages(this.core.languages), key);
  }

  /**
   * What the session has open or selected changed, or a tree arrived: ask for what is wanted now (the prefetch only for a card on screen), and probe the
   * cards that are on screen. `byPerson`: a person's click opened something.
   */
  update(session: Session, tree: TreeNode, byPerson = false): void {
    // no prefetch for a language that loads first, nor before the core has said which do: only a click may make it load
    const unasked = (key: string) => this.core.languages.length === 0 || this.loadsFirst(key) !== null;
    const wanted = wantedOnScreen(wantedCalls(session, tree, this.scheduler.all(), unasked), this.onScreen);
    this.trust.want(wanted.map((w) => w.key), byPerson); // before the scheduler, which starts the requests
    this.scheduler.setWanted(wanted, this.drawn);
  }

  /**
   * The cards on the canvas's screen (the viewport and a margin). `keys`: the function and class cards to probe, the one to look at first first; `onScreen`: all
   * of them, which `keys` leaves the ones with structure children out of. A page that opened later is told the probes already held for `keys`.
   */
  setDrawn(keys: readonly string[], onScreen: readonly string[] = keys): void {
    this.drawn = [...keys];
    this.onScreen = [...onScreen];
    const held = this.scheduler.allProbes();
    for (const key of keys) {
      const probe = held[key];
      if (probe) this.events.probe(key, probe.count, probe.revision, this.core.epoch);
    }
  }

  /** The probes held, by key. */
  probes(): Record<string, { revision: number; count: number }> {
    return this.scheduler.allProbes();
  }

  /** The core's index changed: stale trees are dealt with 800 ms after the last change. */
  indexChanged(revision: number): void {
    this.scheduler.indexChanged(revision);
  }

  /** The core was restarted: drop every tree, fetch the wanted ones again. */
  restarted(): void {
    this.trust.restarted();
    this.scheduler.restarted();
  }

  retry(key: string): void {
    this.trust.retry(key);
    this.scheduler.retry(key);
  }

  /** Resolves when the entry's tree has arrived, or its request failed. It does not resolve when the request is cancelled. */
  settled(key: string): Promise<Settled> {
    const held = this.scheduler.tree(key);
    if (held && this.scheduler.stateOf(key) === "idle") return Promise.resolve({ state: "idle", result: held });
    return new Promise((resolve) => this.waiting.set(key, [...(this.waiting.get(key) ?? []), resolve]));
  }

  /** For the window suite: every answer takes at least this long, so a test can cancel a request before it is made. */
  hold(ms: number): void {
    this.holdMs = ms;
  }

  private settle(key: string, outcome: Settled): void {
    for (const resolve of this.waiting.get(key) ?? []) resolve(outcome);
    this.waiting.delete(key);
  }

  private note(entry: CallLogEntry): void {
    this.log.push(entry);
    if (this.log.length > 500) this.log.splice(0, this.log.length - 500);
  }

  /** The view's own thin progress line while anything is being fetched: no notification, a click on a chevron is not worth a toast. */
  private progress(key: string, on: boolean): void {
    const before = this.loading.size;
    if (on) this.loading.add(key);
    else this.loading.delete(key);
    if (before === 0 && this.loading.size > 0) {
      void vscode.window.withProgress({ location: { viewId: "vnoc.structure" } }, () => new Promise<void>((resolve) => (this.endProgress = resolve)));
    } else if (before > 0 && this.loading.size === 0) {
      this.endProgress?.();
    }
  }
}

export type Settled = { state: "idle"; result: CallTreeResult } | { state: "failed"; message: string; untrusted?: boolean };

/** A sleep that ends early when the signal fires (the request was cancelled before it was made). */
const sleep = (ms: number, signal: AbortSignal) =>
  new Promise<void>((resolve, reject) => {
    const timer = setTimeout(resolve, ms);
    signal.addEventListener("abort", () => (clearTimeout(timer), reject(new Error("cancelled"))), { once: true });
  });
