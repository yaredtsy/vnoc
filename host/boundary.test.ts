import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import * as path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import ts from "typescript";

// Rules 1 and 2 of docs/38-standalone/02-the-parts.md, checked on every import: `host/` runs in no editor and no page, and its two
// sides, `extension/` and `ide/` (not there yet), do not know each other.

const PLAN = "docs/38-standalone/02-the-parts.md";
const root = fileURLToPath(new URL("..", import.meta.url));

/** What needs an editor, a socket's server or a page. */
const NOT_IN_HOST = /^(vscode(-[^/]*)?|ws|react|react-dom)(\/|$)/;

/** The name each of these folders is imported by, when it is not by a relative path. */
const PACKAGE_OF = { extension: "vnoc", ide: "@vnoc/ide", webview: "vnoc-webview" };
type Side = keyof typeof PACKAGE_OF;

/** The TypeScript files below a folder, relative to the repository, with `/` on every system. */
function sources(folder: string): string[] {
  if (!existsSync(path.join(root, folder))) return [];
  return readdirSync(path.join(root, folder), { withFileTypes: true }).flatMap((entry) => {
    const name = `${folder}/${entry.name}`;
    if (entry.isDirectory()) return ["node_modules", "dist", "out"].includes(entry.name) ? [] : sources(name);
    return /\.[cm]?tsx?$/.test(entry.name) ? [name] : [];
  });
}

/** Whether an import of `file` ends in that folder of the repository. */
function reaches(file: string, spec: string, side: Side): boolean {
  if (spec.startsWith(".")) return path.posix.join(path.posix.dirname(file), spec).split("/")[0] === side;
  return spec === PACKAGE_OF[side] || spec.startsWith(`${PACKAGE_OF[side]}/`);
}

/** One line for each import that `wrong` names: `import`, `export … from`, `import()`, `require()`, types too. */
function found(files: string[], wrong: (file: string, spec: string) => boolean): string[] {
  return files.flatMap((file) => {
    const read = ts.preProcessFile(readFileSync(path.join(root, file), "utf8"), true, true);
    return [...read.importedFiles, ...read.typeReferenceDirectives].filter(({ fileName }) => wrong(file, fileName)).map(({ fileName }) => `${file} imports "${fileName}"`);
  });
}

function refuse(lines: string[], rule: string): void {
  assert.ok(lines.length === 0, `${lines.join("\n")}\n${rule}: see ${PLAN}`);
}

test("host/ imports no editor, no socket, no page and neither side", () => {
  const files = sources("host");
  assert.ok(files.includes("host/relay.ts"), "host/ was not read");
  const sides = Object.keys(PACKAGE_OF) as Side[];
  refuse(found(files, (file, spec) => NOT_IN_HOST.test(spec) || sides.some((side) => reaches(file, spec, side))), "host/ does not know what it runs in");
});

test("extension/ and ide/ do not import each other", () => {
  const extension = sources("extension/src");
  assert.ok(extension.includes("extension/src/extension.ts"), "extension/src/ was not read");
  refuse(
    [...found(extension, (file, spec) => reaches(file, spec, "ide")), ...found(sources("ide"), (file, spec) => reaches(file, spec, "extension"))],
    "what both sides need goes into host/ or shared/",
  );
});
