import type { LanguageInfo, LoadingLanguages } from "./messages.ts";

/**
 * What the core's `vnoc/languages` says about the files: the extensions of the drivers that run, with the dot (`.bend`), and those among them whose driver has call
 * trees. The menus, the watcher and "Show Calls" are made from these; a driver that failed has no files here.
 */
export function languageExtensions(languages: LanguageInfo[]): { all: string[]; callTree: string[] } {
  const dotted = (l: LanguageInfo) => l.extensions.map((e) => `.${e}`);
  const running = languages.filter((l) => l.state === "running");
  return {
    all: [...new Set(running.flatMap(dotted))].sort(),
    callTree: [...new Set(running.filter((l) => l.capabilities.callTree === true).flatMap(dotted))].sort(),
  };
}

/** The languages that load their project before they answer a call tree (`callTreeSeconds`), by extension. */
export function loadingLanguages(languages: LanguageInfo[]): LoadingLanguages {
  return Object.fromEntries(
    languages
      .filter((l) => l.state === "running" && l.callTreeSeconds !== undefined && l.capabilities.callTree === true)
      .flatMap((l) => l.extensions.map((e) => [`.${e}`, l.name.charAt(0).toUpperCase() + l.name.slice(1)])),
  );
}

/** The name of the language that loads first, for a file or a location key (`path::qualname`); null for every other. */
export function loadsFirst(loading: LoadingLanguages, pathOrKey: string | null): string | null {
  const file = (pathOrKey ?? "").split("::")[0];
  const name = file.slice(file.lastIndexOf("/") + 1);
  const dot = name.lastIndexOf(".");
  return dot > 0 ? (loading[name.slice(dot)] ?? null) : null;
}

/** The folder names some driver asks the scan to skip (`vnoc/languages` `skipDirs`), whatever the driver's state: the core's scan uses what each handshake said. */
export function skippedFolderNames(languages: LanguageInfo[]): string[] {
  return [...new Set(languages.flatMap((l) => l.skipDirs ?? []))].sort();
}

/**
 * Whether a path inside the opened folder lies in, or is, a folder the scan skips: one of its components, compared exactly (case-sensitive), is a skipped name.
 * `relative` is relative to the opened folder (either slash); the opened folder's own name never counts, and a path outside it (`..`) is never skipped.
 */
export function isInSkippedFolder(relative: string, skipped: readonly string[]): boolean {
  if (skipped.length === 0) return false;
  const parts = relative.split(/[\\/]/);
  if (parts[0] === "..") return false;
  return parts.some((part) => skipped.includes(part));
}
