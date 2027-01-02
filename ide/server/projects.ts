import { createHash } from "node:crypto";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";

import type { CoreLink } from "@vnoc/host/core.ts";
import { DRAFTS_KEY } from "@vnoc/host/draftCopy.ts";
import { countingDrafts, readCopy } from "@vnoc/shared/drafts.ts";

import type { ListRow } from "../wire.ts";
import { createStore } from "./editor/store.ts";
import { type Home, isObject } from "./home.ts";
import { type LogLines, logLines } from "./logLines.ts";
import { type Project, createProject } from "./project.ts";
import type { Front, Lines } from "./socket.ts";
import { type OpenIn, createOpenIn } from "./openIn.ts";
import { type Themes, createThemes } from "./themes.ts";

// The projects the server knows (`projects.json`, docs/38-standalone/03-the-server.md §1) and those that are open, by id. A project opens, and its core
// starts, when a tab connects to it: never before, and never because of another one. One that no tab looks at is closed.

/** How long a project stays open with no tab. */
export const IDLE_PROJECT_MS = 10 * 60_000;

export interface Row {
  id: string;
  /** the folder's real path */
  path: string;
  /** ISO 8601 */
  lastOpened: string;
  /** whether the folder's programs may run: *Trust This Folder* */
  trusted: boolean;
}

/** A project's id: the start of the SHA-256 of its folder's real path. Two git worktrees are two projects. */
export const projectId = (folder: string) => createHash("sha256").update(folder).digest("hex").slice(0, 12);

const FILE = "projects.json";

const isRow = (row: unknown): row is Row =>
  isObject(row) && typeof row.id === "string" && /^[0-9a-f]{12}$/.test(row.id) && typeof row.path === "string" && typeof row.lastOpened === "string" && typeof row.trusted === "boolean";
const isList = (value: unknown): value is { version: 1; projects: Row[] } => isObject(value) && value.version === 1 && Array.isArray(value.projects) && value.projects.every(isRow);

/** A folder of the person's own is shown from `~`. */
const shownPath = (folder: string) => (folder.startsWith(os.homedir() + path.sep) ? `~${folder.slice(os.homedir().length)}` : folder);

const isFolder = (folder: string) => {
  try {
    return fs.statSync(folder).isDirectory();
  } catch {
    return false;
  }
};

export interface ProjectsOptions {
  home: Home;
  /** the line to a core of this folder, made when its first tab connects. `trusted` is read at each start of the core; `log` is the project's */
  link(folder: string, trusted: () => boolean, log: (line: string) => void): CoreLink;
  log(line: string): void;
  /** the colours, the same for every project */
  themes?: Themes;
  /** the editors of the computer */
  openIn?: OpenIn;
  /** what a person could act on: a file of the home folder that cannot be written */
  tell(line: string): void;
  idleMs?: number;
  /** a project has been closed */
  closed?(): void;
}

export interface Projects extends Lines {
  /** adds the folder (its real path), or says that it was opened now */
  add(folder: string): Row;
  /** the folders of the open projects */
  openFolders(): string[];
  /** those that are open or being closed */
  openCount(): number;
  /** stops every core, and writes what the windows remember */
  stop(): Promise<void>;
}

export function createProjects({ home, link, log, tell, themes = createThemes(home), openIn = createOpenIn(home), idleMs = IDLE_PROJECT_MS, closed = () => {} }: ProjectsOptions): Projects {
  /** `timer`: runs while no tab has the project */
  interface Held {
    folder: string;
    project: Project;
    timer?: NodeJS.Timeout;
  }
  const open = new Map<string, Held>();
  /** what each project has said, by id: kept when it is closed, for when it opens again */
  const logs = new Map<string, LogLines>();
  /** those that are being closed */
  const closing = new Map<string, Promise<void>>();

  // read each time: the file is small, and what is in it is never older than it
  const rows = () => home.read(FILE, isList)?.projects ?? [];
  const row = (id: string) => rows().find((r) => r.id === id);

  /** Writes what the window remembers and ends its core, watcher and window. */
  function close(id: string): void {
    const held = open.get(id);
    if (!held) return;
    open.delete(id);
    clearTimeout(held.timer);
    const done: Promise<void> = held.project
      .stop()
      .catch((e) => log(`a project could not be closed: ${String(e)}`))
      .finally(() => {
        if (closing.get(id) === done) closing.delete(id);
        closed();
      });
    closing.set(id, done);
  }

  const unseen = (id: string, held: Held) => {
    clearTimeout(held.timer);
    held.timer = setTimeout(() => close(id), idleMs);
  };

  /** those that are told when the list is another one */
  const watchers = new Set<() => void>();
  const save = (projects: Row[]) => {
    home.write(FILE, { version: 1, projects });
    for (const watcher of watchers) watcher();
  };

  const trust = (id: string) => save(rows().map((r) => (r.id === id ? { ...r, trusted: true } : r)));

  const front = (id: string, held: Held): Front => ({
    connect(send, frames) {
      clearTimeout(held.timer);
      const tab = held.project.connect(send, frames);
      return {
        receive: (message) => tab.receive(message),
        gone: () => {
          tab.gone();
          // one that was closed already has no clock: it would close the one that came after it
          if (open.get(id) === held) unseen(id, held);
        },
      };
    },
  });

  return {
    add(folder) {
      const id = projectId(folder);
      const list = rows();
      const held = list.find((r) => r.id === id);
      const added: Row = { id, path: folder, lastOpened: new Date().toISOString(), trusted: held?.trusted ?? false };
      save(held ? list.map((r) => (r === held ? added : r)) : [...list, added]);
      return added;
    },
    open(id) {
      const known = row(id);
      if (!known) return undefined;
      if (!isFolder(known.path)) {
        close(id); // its row stays: the folder may come back
        return { gone: known.path };
      }
      let held = open.get(id);
      if (!held) {
        const store = createStore(home, `windows/${id}.json`, tell);
        const kept = logs.get(id) ?? logLines();
        logs.set(id, kept);
        const said = (line: string) => {
          kept.add(line);
          log(`[${path.basename(known.path)}] ${line}`);
        };
        const project = createProject({
          folder: known.path,
          store,
          link: () => link(known.path, () => row(id)?.trusted === true, said),
          trust: () => trust(id),
          trusted: () => row(id)?.trusted === true,
          log: said,
          logText: kept.text,
          themes,
          openIn,
        });
        held = { folder: known.path, project };
        open.set(id, held);
        unseen(id, held);
      }
      return { name: path.basename(known.path), front: front(id, held) };
    },
    ending: (id) => closing.get(id),
    list: () =>
      rows()
        .sort((a, b) => b.lastOpened.localeCompare(a.lastOpened))
        .map((r) => ({ id: r.id, name: path.basename(r.path), path: shownPath(r.path), lastOpened: r.lastOpened, found: isFolder(r.path) })),
    async remove(id) {
      const known = row(id);
      if (!known || isFolder(known.path)) return;
      // its window writes what it remembers when it closes: that comes before the file is removed
      close(id);
      await closing.get(id);
      if (isFolder(known.path)) return;
      logs.delete(id);
      // what a person typed and did not save is not removed with a row: the same folder, added again, has it again
      const kept = countingDrafts(Object.values(readCopy(home.read(`windows/${id}.json`, isObject)?.[DRAFTS_KEY])).flat());
      if (kept.length === 0) home.remove(`windows/${id}.json`);
      save(rows().filter((r) => r.id !== id));
      log(`removed ${known.path} from the list${kept.length === 0 ? "" : `; its ${kept.length === 1 ? "draft is" : `${kept.length} drafts are`} kept`}`);
    },
    onChange(run) {
      watchers.add(run);
      return () => void watchers.delete(run);
    },
    openFolders: () => [...open.values()].map((held) => held.folder),
    openCount: () => open.size + closing.size,
    async stop() {
      for (const id of [...open.keys()]) close(id);
      await Promise.all(closing.values());
    },
  };
}
