import * as fs from "node:fs/promises";
import * as path from "node:path";

import type { AsyncSubscription, Event, subscribe as parcelSubscribe } from "@parcel/watcher";

import { isWatched, watchRules } from "@vnoc/host/watchRules.ts";

// The files of one project on disk, followed with `@parcel/watcher`, the watcher VS Code uses (docs/38-standalone/03-the-server.md §5). It does what
// `extension/src/watch.ts` does there: which of what it sees the core is told of is `host/watchRules.ts`'s. The system is given the folders it need not
// look into (`.git`, the folders that drivers skip, caches), and starts again when that list changes.

/** What `CACHEDIR.TAG` begins with in a folder that holds a cache: the same test as the core's scan (`crates/vnoc/src/scan.rs`). */
const CACHE_SIGNATURE = "Signature: 8a477f597d28d172789f06886806bc55";
/** How far below the project's folder a cache is looked for: its folders, and theirs (`target/`, `crate/target/`). */
const CACHE_DEPTH = 2;
/** What the system says when it lost events: the folders have to be read again (FSEvents, ReadDirectoryChangesW; inotify does not say). */
const LOST = /re-scanned|events may have been lost/i;

export type Subscribe = typeof parcelSubscribe;

export interface WatcherOptions {
  /** the project's folder, as a real path */
  folder: string;
  /** a watched file was touched, told at once */
  touched(file: string): void;
  /** the paths of a burst, for the core; an empty list: look again */
  report(paths: string[]): void;
  /** events were lost: what was read may be old */
  lost(): void;
  /** the folder is not followed: what to tell the person */
  failed(words: string): void;
  log(line: string): void;
  /** a test stands in for the system's watcher */
  subscribe?: Subscribe;
}

export interface Watcher {
  /** starts, or starts again when the extensions or the folders to skip are others: the new one first, then the old one ends */
  watch(extensions: string[], skipped: string[]): void;
  /** nothing is heard any more, and nothing of it keeps Node alive */
  stop(): Promise<void>;
}

/** The native part is loaded when it is first needed: a system it was not built for has no watcher, and everything else. */
const system: Subscribe = async (...args) => (await import("@parcel/watcher")).default.subscribe(...args);

/** What a person is told when the folder cannot be followed. */
export function cannotWatch(message: string, platform: NodeJS.Platform = process.platform): string {
  const why =
    platform === "linux" && /No space left on device/.test(message)
      ? "Linux has no file watches left. Raise the limit with sudo sysctl fs.inotify.max_user_watches=524288, then run vnoc ui stop and vnoc ui."
      : message;
  return `V-NOC cannot follow the files of this folder, so a change shows only after Refresh Structure. ${why}`;
}

async function isCache(folder: string): Promise<boolean> {
  const tag = path.join(folder, "CACHEDIR.TAG");
  try {
    // a plain file only, asked first: opening a pipe of that name would wait for a writer
    if (!(await fs.stat(tag)).isFile()) return false;
    const file = await fs.open(tag);
    try {
      const head = Buffer.alloc(CACHE_SIGNATURE.length);
      await file.read(head, 0, head.length, 0);
      return head.toString() === CACHE_SIGNATURE;
    } finally {
      await file.close();
    }
  } catch {
    return false;
  }
}

/** The folders below `folder` that are tagged as a cache, as far as `depth`. */
async function caches(folder: string, skipped: readonly string[], depth = CACHE_DEPTH): Promise<string[]> {
  const entries = await fs.readdir(folder, { withFileTypes: true }).catch(() => []);
  const found = await Promise.all(
    entries.map(async (entry) => {
      // a link is not entered
      if (!entry.isDirectory() || entry.name === ".git" || skipped.includes(entry.name)) return [];
      const below = path.join(folder, entry.name);
      if (await isCache(below)) return [below];
      return depth > 1 ? caches(below, skipped, depth - 1) : [];
    }),
  );
  return found.flat();
}

/** A folder's name in a glob, as itself. */
const literal = (name: string) => name.replace(/[*?[\]{}()!+@|]/g, "\\$&");

export function createWatcher({ folder, touched, report, lost, failed, log, subscribe = system }: WatcherOptions): Watcher {
  let extensions: string[] = [];
  let skipped: string[] = [];
  /** what was last asked for */
  let asked: string | undefined;
  let current: AsyncSubscription | undefined;
  let started = false;
  let stopped = false;
  /** one start or end at a time */
  let queue: Promise<void> = Promise.resolve();
  const then = (run: () => Promise<void>) => (queue = queue.then(run).catch((e) => log(`the watcher: ${String(e)}`)));
  const rules = watchRules({ root: () => folder, skipped: () => skipped, touched, report });

  const end = async (subscription: AsyncSubscription | undefined) => {
    await subscription?.unsubscribe().catch((e) => log(`a watcher did not end: ${String(e)}`));
  };

  function heard(error: Error | null, events: Event[]): void {
    if (stopped) return;
    // what is thrown here ends the process: the native part calls this
    try {
      for (const { path: file, type } of events) {
        if (isWatched(file, extensions)) rules.file(file);
        if (type !== "update") rules.folder(file);
      }
      if (error) wrong(error);
    } catch (e) {
      log(`the watcher: ${String(e)}`);
    }
  }

  function wrong(error: Error): void {
    log(`the watcher: ${error.message}`);
    if (LOST.test(error.message)) {
      lost();
      // on Windows it has ended with that
      void then(start);
    } else {
      failed(cannotWatch(error.message));
      void then(async () => {
        await end(current);
        current = undefined;
      });
    }
  }

  async function start(): Promise<void> {
    if (stopped) return;
    const ignore = ["**/.git/**", ...skipped.map((name) => `**/${literal(name)}/**`), ...(await caches(folder, skipped))];
    let next: AsyncSubscription;
    try {
      // a callback of its own: the one before it is ended by its own callback
      next = await subscribe(folder, (error, events) => heard(error, events), { ignore });
    } catch (e) {
      log(`the watcher did not start: ${String((e as Error).message ?? e)}`);
      // one that runs with the list from before is better than none
      if (!current) failed(cannotWatch(String((e as Error).message ?? e)));
      return;
    }
    const before = current;
    current = next;
    await end(before);
    // once: what changed before this one listened is not missed
    if (!started && !stopped) {
      started = true;
      report([]);
    }
  }

  return {
    watch(nextExtensions, nextSkipped) {
      const next = JSON.stringify([nextExtensions, nextSkipped]);
      if (stopped || next === asked) return;
      asked = next;
      void then(() => {
        extensions = nextExtensions;
        skipped = nextSkipped;
        return start();
      });
    },
    stop() {
      stopped = true;
      rules.dispose();
      return then(async () => {
        await end(current);
        current = undefined;
      });
    },
  };
}
