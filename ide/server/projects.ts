import { createHash } from "node:crypto";
import * as fs from "node:fs";
import * as path from "node:path";

import type { CoreLink } from "@vnoc/host/core.ts";

import { createStore } from "./editor/store.ts";
import { type Home, isObject } from "./home.ts";
import { type Project, createProject } from "./project.ts";
import type { Lines } from "./socket.ts";

// The projects the server knows (`projects.json`, docs/38-standalone/03-the-server.md §1) and those that are open, by id. A project opens, and its core
// starts, when a tab connects to it: never before, and never because of another one.

export interface Row {
  id: string;
  /** the folder's real path */
  path: string;
  /** ISO 8601 */
  lastOpened: string;
  /** whether the folder's programs may run; *Trust This Folder* is S4b */
  trusted: boolean;
}

/** A project's id: the start of the SHA-256 of its folder's real path. Two git worktrees are two projects. */
export const projectId = (folder: string) => createHash("sha256").update(folder).digest("hex").slice(0, 12);

const FILE = "projects.json";

const isRow = (row: unknown): row is Row =>
  isObject(row) && typeof row.id === "string" && /^[0-9a-f]{12}$/.test(row.id) && typeof row.path === "string" && typeof row.lastOpened === "string" && typeof row.trusted === "boolean";
const isList = (value: unknown): value is { version: 1; projects: Row[] } => isObject(value) && value.version === 1 && Array.isArray(value.projects) && value.projects.every(isRow);

const isFolder = (folder: string) => {
  try {
    return fs.statSync(folder).isDirectory();
  } catch {
    return false;
  }
};

export interface ProjectsOptions {
  home: Home;
  /** the line to a core of this folder, made when its first tab connects */
  link(folder: string): CoreLink;
  log(line: string): void;
  tell(line: string): void;
}

export interface Projects extends Lines {
  /** adds the folder (its real path), or says that it was opened now */
  add(folder: string): Row;
  /** the folder's name; `undefined`: there is no such project */
  name(id: string): string | undefined;
  /** stops every core, and writes what the windows remember */
  stop(): Promise<void>;
}

export function createProjects({ home, link, log, tell }: ProjectsOptions): Projects {
  const open = new Map<string, Project>();
  /** those that were stopped because their folder went */
  const ending: Promise<void>[] = [];

  // read each time: the file is small, and what is in it is never older than it
  const rows = () => home.read(FILE, isList)?.projects ?? [];
  const row = (id: string) => rows().find((r) => r.id === id);

  return {
    add(folder) {
      const id = projectId(folder);
      const list = rows();
      const held = list.find((r) => r.id === id);
      const added: Row = { id, path: folder, lastOpened: new Date().toISOString(), trusted: held?.trusted ?? false };
      home.write(FILE, { version: 1, projects: held ? list.map((r) => (r === held ? added : r)) : [...list, added] });
      return added;
    },
    name(id) {
      const held = row(id);
      return held && path.basename(held.path);
    },
    open(id) {
      const held = row(id);
      if (!held) return undefined;
      let project = open.get(id);
      if (!isFolder(held.path)) {
        // its row stays: the folder may come back
        if (project) {
          open.delete(id);
          ending.push(project.stop());
        }
        return { gone: held.path };
      }
      if (!project) {
        const store = createStore(home, `windows/${id}.json`, tell);
        project = createProject({ folder: held.path, store, link: () => link(held.path), log: (line) => log(`[${path.basename(held.path)}] ${line}`), tell });
        open.set(id, project);
      }
      return { name: path.basename(held.path), front: project };
    },
    async stop() {
      const all = [...open.values()].map((project) => project.stop());
      open.clear();
      await Promise.all([...all, ...ending]);
    },
  };
}
