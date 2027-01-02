import * as vscode from "vscode";

import { languageExtensions, skippedFolderNames } from "@vnoc/shared/languages.ts";
import type { Core } from "@vnoc/host/core.ts";
import { watchGlob, watchRules } from "@vnoc/host/watchRules.ts";

/**
 * VS Code's watchers for the files that changed; which of them the core is told of is `host/watchRules.ts`'s. The glob comes from `vnoc/languages` (`watchGlob`),
 * made again when the list changes; until the core has said, only V-NOC's own files and `.gitignore` are watched. `.gitignore` is watched because it changes which
 * files are in scope; `.vnoc/**` and `.vnoc-id` are V-NOC's own files: a doc added by a teammate's `git pull` shows up like one added here. `onTouched` hears
 * every file at once (the doc panel), and `onReported` the paths of a burst once the core was told of them (the cards that show code).
 */
export function watchFiles(core: Core, onTouched: (fsPath: string) => void, onReported: (paths: string[]) => void): vscode.Disposable {
  const folders = vscode.workspace.createFileSystemWatcher("**/*", false, true, false); // created and deleted: a folder's content is not its own change
  const rules = watchRules({
    root: () => vscode.workspace.workspaceFolders?.[0]?.uri.fsPath,
    skipped: () => skippedFolderNames(core.languages),
    touched: onTouched,
    report: (paths) => void core.notify("vnoc/filesChanged", { paths }).then(() => onReported(paths)),
  });
  const touch = (uri: vscode.Uri) => rules.file(uri.fsPath);
  const folder = (uri: vscode.Uri) => rules.folder(uri.fsPath);
  let glob: string | undefined;
  let files: vscode.Disposable | undefined;
  const watch = (extensions: string[]) => {
    const next = watchGlob(extensions);
    if (next === glob) return;
    glob = next;
    files?.dispose();
    const watcher = vscode.workspace.createFileSystemWatcher(next);
    files = vscode.Disposable.from(watcher, watcher.onDidCreate(touch), watcher.onDidChange(touch), watcher.onDidDelete(touch));
  };
  watch(languageExtensions(core.languages).all);
  return vscode.Disposable.from(
    core.onLanguages((languages) => watch(languageExtensions(languages).all)),
    { dispose: () => files?.dispose() },
    folders,
    folders.onDidCreate(folder),
    folders.onDidDelete(folder),
    { dispose: () => rules.dispose() },
  );
}
