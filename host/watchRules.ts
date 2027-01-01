import * as path from "path";

import { isInSkippedFolder } from "@vnoc/shared/languages.ts";

// Which files that changed the core is told of. Each side has its own watchers; what they see goes through these rules.
//
// Watched: the files of the glob (`watchGlob`), and every folder that appears or goes. A folder is reported too (a path with no extension: a deleted one cannot
// be asked). The extension pattern misses a folder moved with `git mv` (one event, for the folder), and on Linux a file written into a folder in the first
// moments after it was made. The core walks the whole project on any report, so the folder's own event is enough to find what is inside.

/** Saves arrive in bursts (a format-on-save, a `git checkout`): collect the touched files for this long, then send one message. */
export const CHANGE_DEBOUNCE_MS = 200;

/** The watched files that are no language's: they change which files are in scope. */
const SCOPE_FILES = [".gitignore", ".vnoc-id"];
/** V-NOC's own folder: everything in it is watched, and the folder itself. */
const VNOC_FOLDER = ".vnoc";

/** The watcher's glob: the extensions of the languages the core reads (with the dot), and the files that change which files are in scope. */
export function watchGlob(extensions: string[]): string {
  return `**/{${[...extensions.map((e) => `*${e}`), ...SCOPE_FILES, `${VNOC_FOLDER}/**`].join(",")}}`;
}

/** What `watchGlob` answers, for a side whose watcher takes no glob of ours: whether a file of this path counts. */
export function isWatched(file: string, extensions: readonly string[]): boolean {
  const parts = file.split(/[\\/]/);
  const name = parts[parts.length - 1];
  return parts.includes(VNOC_FOLDER) || SCOPE_FILES.includes(name) || extensions.some((e) => name.endsWith(e));
}

export interface WatchDeps {
  /** the opened folder, absolute */
  root(): string | undefined;
  /** the folders the scan skips (`vnoc/languages`, whatever driver names them): what happens in them changes nothing the core shows */
  skipped(): readonly string[];
  /** a file was touched, told at once (the doc panel wants the changes of `.md` and `.html` docs) */
  touched(file: string): void;
  /** the paths of the last burst, for the core */
  report(paths: string[]): void;
}

export interface WatchRules {
  /** a file of the glob was made, changed or deleted */
  file(path: string): void;
  /** anything was made or deleted: it counts when it looks like a folder */
  folder(path: string): void;
  /** what waits to be reported is dropped */
  dispose(): void;
}

export function watchRules(deps: WatchDeps): WatchRules {
  const paths = new Set<string>();
  let timer: ReturnType<typeof setTimeout> | undefined;
  const inSkippedFolder = (file: string) => {
    const root = deps.root();
    return root !== undefined && isInSkippedFolder(path.relative(root, file), deps.skipped());
  };
  const report = (file: string) => {
    paths.add(file);
    clearTimeout(timer);
    timer = setTimeout(() => {
      const burst = [...paths];
      paths.clear();
      deps.report(burst);
    }, CHANGE_DEBOUNCE_MS);
  };
  return {
    file: (file) => {
      if (inSkippedFolder(file)) return;
      deps.touched(file);
      report(file);
    },
    folder: (folder) => {
      if (path.extname(folder) === "" && !/[\\/]\.git[\\/]/.test(folder) && !inSkippedFolder(folder)) report(folder);
    },
    dispose: () => clearTimeout(timer),
  };
}
